//! A transposed convolution's overlap-add: `taps` holds, for each input row,
//! its contribution through every tap, `[len, kernel * channels]`, and output
//! row `i` sums the taps that land on it, plus the bias.

struct Info {
    len: u32,
    kernel: u32,
    stride: u32,
    padding: u32,
    channels: u32,
    out_len: u32,
    _pad0: u32,
    _pad1: u32,
}

@group(0) @binding(0) var<uniform> info: Info;
@group(0) @binding(1) var<storage, read> taps: array<f32>;
@group(0) @binding(2) var<storage, read> bias: array<f32>;
@group(0) @binding(3) var<storage, read_write> out: array<f32>; // [out_len, channels]

@compute @workgroup_size(256)
fn main(
    @builtin(workgroup_id) wg: vec3<u32>,
    @builtin(local_invocation_id) lid: vec3<u32>,
    @builtin(num_workgroups) grid: vec3<u32>,
) {
    let idx = (wg.y * grid.x + wg.x) * 256u + lid.x;
    if (idx >= info.out_len * info.channels) { return; }
    let c = idx % info.channels;
    let tau = idx / info.channels + info.padding;
    var lo = 0u;
    if (tau + 1u > info.kernel) {
        lo = (tau + 1u - info.kernel + info.stride - 1u) / info.stride;
    }
    let hi = min(tau / info.stride + 1u, info.len);
    var sum = 0.0;
    for (var t = lo; t < hi; t++) {
        let j = tau - t * info.stride;
        sum += taps[t * info.kernel * info.channels + j * info.channels + c];
    }
    out[idx] = sum + bias[c];
}
