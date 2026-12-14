//! The patches of a 1-D convolution over `[time, channels]`: output row `r`
//! holds input rows `r * stride + j * dilation - padding` for each tap `j`,
//! side by side, zero outside the input. Writes `out_len` rows from
//! `first_row` on.

struct Info {
    len: u32,
    channels: u32,
    kernel: u32,
    stride: u32,
    padding: u32,
    dilation: u32,
    out_len: u32,
    first_row: u32,
}

@group(0) @binding(0) var<uniform> info: Info;
@group(0) @binding(1) var<storage, read> input: array<f32>;      // [len, channels]
@group(0) @binding(2) var<storage, read_write> patches: array<f32>; // [out_len, kernel * channels]

@compute @workgroup_size(256)
fn main(
    @builtin(workgroup_id) wg: vec3<u32>,
    @builtin(local_invocation_id) lid: vec3<u32>,
    @builtin(num_workgroups) grid: vec3<u32>,
) {
    let idx = (wg.y * grid.x + wg.x) * 256u + lid.x;
    let width = info.kernel * info.channels;
    if (idx >= info.out_len * width) { return; }
    let c = idx % info.channels;
    let j = (idx / info.channels) % info.kernel;
    let r = info.first_row + idx / width;
    let t = i32(r * info.stride + j * info.dilation) - i32(info.padding);
    var value = 0.0;
    if (t >= 0 && t < i32(info.len)) {
        value = input[u32(t) * info.channels + c];
    }
    patches[idx] = value;
}
