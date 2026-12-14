//! A transposed convolution with one group per channel, `[len, channels]` to
//! `[out_len, channels]`.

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
@group(0) @binding(1) var<storage, read> x: array<f32>;
@group(0) @binding(2) var<storage, read> weight: array<f32>; // [channels, kernel]
@group(0) @binding(3) var<storage, read> bias: array<f32>;
@group(0) @binding(4) var<storage, read_write> out: array<f32>;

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
        sum += x[t * info.channels + c] * weight[c * info.kernel + tau - t * info.stride];
    }
    out[idx] = sum + bias[c];
}
