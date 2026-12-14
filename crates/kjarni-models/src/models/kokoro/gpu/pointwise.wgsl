//! In-place elementwise steps on `a`, `[rows, cols]`:
//! op 0: `a = (a + b) * mul / div`, `b` the same shape;
//! op 1: leaky ReLU with `slope`;
//! op 2: `a += b` with `b` one value per column (a bias).

struct Info {
    rows: u32,
    cols: u32,
    op: u32,
    _pad: u32,
    mul: f32,
    div: f32,
    slope: f32,
    _pad1: u32,
}

@group(0) @binding(0) var<uniform> info: Info;
@group(0) @binding(1) var<storage, read_write> a: array<f32>;
@group(0) @binding(2) var<storage, read> b: array<f32>;

@compute @workgroup_size(256)
fn main(
    @builtin(workgroup_id) wg: vec3<u32>,
    @builtin(local_invocation_id) lid: vec3<u32>,
    @builtin(num_workgroups) grid: vec3<u32>,
) {
    let idx = (wg.y * grid.x + wg.x) * 256u + lid.x;
    if (idx >= info.rows * info.cols) { return; }
    let v = a[idx];
    if (info.op == 0u) {
        a[idx] = (v + b[idx]) * info.mul / info.div;
    } else if (info.op == 1u) {
        a[idx] = select(v * info.slope, v, v > 0.0);
    } else {
        a[idx] = v + b[idx % info.cols];
    }
}
