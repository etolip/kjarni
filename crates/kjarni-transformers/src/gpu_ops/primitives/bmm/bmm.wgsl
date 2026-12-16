struct MatmulInfo {
    b: u32,
    m: u32,
    k: u32,
    n: u32,
    a_stride_batch: u32,
    b_stride_batch: u32,
    b_stride_row: u32,
    b_stride_col: u32,
}

@group(0) @binding(0) var<uniform> info: MatmulInfo;
@group(0) @binding(1) var<storage, read> a_in: array<f32>;
@group(0) @binding(2) var<storage, read> b_in: array<f32>;
@group(0) @binding(3) var<storage, read_write> c_out: array<f32>;

var<workgroup> a_tile: array<array<f32, 32>, 32>;
var<workgroup> b_tile: array<array<f32, 32>, 32>;

@compute @workgroup_size(32, 32, 1)
fn main(
    @builtin(workgroup_id) group_id: vec3<u32>,
    @builtin(local_invocation_id) local_id: vec3<u32>
) {
    let b_idx = group_id.z;

    // Use strides from uniforms to calculate the base offset for this batch item.
    // If b_stride_batch is 0, b_batch_offset will always be 0 (broadcasting).
    let a_batch_offset = b_idx * info.a_stride_batch;
    let b_batch_offset = b_idx * info.b_stride_batch;
    let c_batch_offset = b_idx * info.m * info.n;

    let global_row = group_id.y * 32u + local_id.y;
    let global_col = group_id.x * 32u + local_id.x;

    var acc = 0.0;
    let num_tiles = (info.k + 31u) / 32u;

    for (var t = 0u; t < num_tiles; t = t + 1u) {
        let a_col = t * 32u + local_id.x;
        let b_row = t * 32u + local_id.y;

        // Load tile for A from its batch
        if (global_row < info.m && a_col < info.k) {
            a_tile[local_id.y][local_id.x] = a_in[a_batch_offset + global_row * info.k + a_col];
        } else {
            a_tile[local_id.y][local_id.x] = 0.0;
        }

        // Load tile for B from its (potentially broadcasted) batch
        // if (b_row < info.k && global_col < info.n) {
        //     b_tile[local_id.y][local_id.x] = b_in[b_batch_offset + b_row * info.n + global_col];
        // } else {
        //     b_tile[local_id.y][local_id.x] = 0.0;
        // }
        if (b_row < info.k && global_col < info.n) {
            let b_idx = b_batch_offset + 
                        b_row * info.b_stride_row +     // Row stride
                        global_col * info.b_stride_col;  // Column stride
            b_tile[local_id.y][local_id.x] = b_in[b_idx];
        } else {
            b_tile[local_id.y][local_id.x] = 0.0;
        }

        workgroupBarrier();

        // todo: unroll loop
         for (var i = 0u; i < 32u; i = i + 1u) {
            acc = acc + a_tile[local_id.y][i] * b_tile[i][local_id.x];
        }
        
        workgroupBarrier();
    }
    
    if (global_row < info.m && global_col < info.n) {
        c_out[c_batch_offset + global_row * info.n + global_col] = acc;
    }
}

/// The same multiply for few rows and a short inner dimension: one thread per output,
/// reading both operands directly. See FEW_ROWS.
@compute @workgroup_size(32)
fn main_few_rows(
    @builtin(workgroup_id) wg: vec3<u32>,
    @builtin(local_invocation_id) lid: vec3<u32>,
    @builtin(num_workgroups) grid: vec3<u32>,
) {
    let idx = (wg.y * grid.x + wg.x) * 32u + lid.x;
    if (idx >= info.b * info.m * info.n) { return; }

    let col = idx % info.n;
    let row = (idx / info.n) % info.m;
    let batch = idx / (info.n * info.m);

    let a_base = batch * info.a_stride_batch + row * info.k;
    let b_base = batch * info.b_stride_batch + col * info.b_stride_col;

    var acc = 0.0;
    for (var k = 0u; k < info.k; k++) {
        acc += a_in[a_base + k] * b_in[b_base + k * info.b_stride_row];
    }
    c_out[batch * info.m * info.n + row * info.n + col] = acc;
}

// ---------------------------------------------------------------------------
// The tiled multiply for large outputs: a 64x64 tile per workgroup, each of the
// 256 threads holding 4x4 outputs in registers. `main` keeps one output per
// thread and reads two shared values per multiply-add; this reads eight per
// sixteen. Tiles are loaded so that consecutive threads read consecutive
// addresses whichever way B is strided, and the shared rows are padded by one
// so that those threads write to different banks.
// ---------------------------------------------------------------------------
const BIG_TILE = 64u;
const BIG_K = 16u;
const BIG_ROW = 65u;

var<workgroup> a_big: array<f32, 1040>; // [BIG_K][BIG_ROW], A transposed
var<workgroup> b_big: array<f32, 1040>; // [BIG_K][BIG_ROW]

@compute @workgroup_size(16, 16, 1)
fn main_big(
    @builtin(workgroup_id) group_id: vec3<u32>,
    @builtin(local_invocation_id) local_id: vec3<u32>
) {
    let batch = group_id.z;
    let a_base = batch * info.a_stride_batch;
    let b_base = batch * info.b_stride_batch;
    let c_base = batch * info.m * info.n;
    let row0 = group_id.y * BIG_TILE;
    let col0 = group_id.x * BIG_TILE;
    let tid = local_id.y * 16u + local_id.x;
    let b_by_col = info.b_stride_col == 1u;

    var acc0 = vec4<f32>(0.0);
    var acc1 = vec4<f32>(0.0);
    var acc2 = vec4<f32>(0.0);
    var acc3 = vec4<f32>(0.0);

    for (var k0 = 0u; k0 < info.k; k0 += BIG_K) {
        for (var i = 0u; i < 4u; i++) {
            let e = tid + i * 256u;
            // A is row-major: consecutive threads take consecutive k.
            let r = e / BIG_K;
            let kk = e % BIG_K;
            let gr = row0 + r;
            let gk = k0 + kk;
            var v = 0.0;
            if (gr < info.m && gk < info.k) {
                v = a_in[a_base + gr * info.k + gk];
            }
            a_big[kk * BIG_ROW + r] = v;

            var c = e % BIG_TILE;
            var bk = e / BIG_TILE;
            if (!b_by_col) {
                c = e / BIG_K;
                bk = e % BIG_K;
            }
            let gc = col0 + c;
            let gbk = k0 + bk;
            var w = 0.0;
            if (gc < info.n && gbk < info.k) {
                w = b_in[b_base + gbk * info.b_stride_row + gc * info.b_stride_col];
            }
            b_big[bk * BIG_ROW + c] = w;
        }
        workgroupBarrier();

        for (var kk = 0u; kk < BIG_K; kk++) {
            let ar = kk * BIG_ROW + local_id.y * 4u;
            let br = kk * BIG_ROW + local_id.x * 4u;
            let b = vec4<f32>(b_big[br], b_big[br + 1u], b_big[br + 2u], b_big[br + 3u]);
            acc0 += a_big[ar] * b;
            acc1 += a_big[ar + 1u] * b;
            acc2 += a_big[ar + 2u] * b;
            acc3 += a_big[ar + 3u] * b;
        }
        workgroupBarrier();
    }

    let r0 = row0 + local_id.y * 4u;
    let c0 = col0 + local_id.x * 4u;
    big_store(c_base, r0, c0, acc0);
    big_store(c_base, r0 + 1u, c0, acc1);
    big_store(c_base, r0 + 2u, c0, acc2);
    big_store(c_base, r0 + 3u, c0, acc3);
}

fn big_store(c_base: u32, row: u32, col: u32, v: vec4<f32>) {
    if (row >= info.m) { return; }
    let at = c_base + row * info.n + col;
    if (col < info.n) { c_out[at] = v.x; }
    if (col + 1u < info.n) { c_out[at + 1u] = v.y; }
    if (col + 2u < info.n) { c_out[at + 2u] = v.z; }
    if (col + 3u < info.n) { c_out[at + 3u] = v.w; }
}
