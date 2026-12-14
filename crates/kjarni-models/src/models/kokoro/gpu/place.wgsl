//! Copies rows of `src` into a block of columns of `dst`: dst row
//! `dst_row + r`, columns `col..col + src_cols`, gets src row
//! `src_row + r / repeat`.

struct Info {
    rows: u32,
    src_cols: u32,
    dst_cols: u32,
    col: u32,
    dst_row: u32,
    src_row: u32,
    repeat: u32,
    _pad: u32,
}

@group(0) @binding(0) var<uniform> info: Info;
@group(0) @binding(1) var<storage, read> src: array<f32>;
@group(0) @binding(2) var<storage, read_write> dst: array<f32>;

@compute @workgroup_size(256)
fn main(
    @builtin(workgroup_id) wg: vec3<u32>,
    @builtin(local_invocation_id) lid: vec3<u32>,
    @builtin(num_workgroups) grid: vec3<u32>,
) {
    let idx = (wg.y * grid.x + wg.x) * 256u + lid.x;
    if (idx >= info.rows * info.src_cols) { return; }
    let c = idx % info.src_cols;
    let r = idx / info.src_cols;
    dst[(info.dst_row + r) * info.dst_cols + info.col + c] =
        src[(info.src_row + r / info.repeat) * info.src_cols + c];
}
