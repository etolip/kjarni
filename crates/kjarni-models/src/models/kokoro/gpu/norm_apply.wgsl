//! AdaIN: `scale * (x - mean) / std + shift` per channel, the scale and shift
//! from the style, then nothing, a leaky ReLU, or Snake
//! (`v + sin(alpha * v)^2 / alpha`).

struct Info {
    len: u32,
    channels: u32,
    /// Where this norm's scales start in `styles`; its shifts follow them.
    offset: u32,
    /// 0 none, 1 leaky ReLU, 2 Snake.
    mode: u32,
    slope: f32,
    _pad0: u32,
    _pad1: u32,
    _pad2: u32,
}

@group(0) @binding(0) var<uniform> info: Info;
@group(0) @binding(1) var<storage, read> x: array<f32>;
@group(0) @binding(2) var<storage, read> stats: array<f32>;  // [channels, 2]
@group(0) @binding(3) var<storage, read> styles: array<f32>;
@group(0) @binding(4) var<storage, read> alpha: array<f32>;  // [channels], for Snake
@group(0) @binding(5) var<storage, read_write> out: array<f32>;

@compute @workgroup_size(256)
fn main(
    @builtin(workgroup_id) wg: vec3<u32>,
    @builtin(local_invocation_id) lid: vec3<u32>,
    @builtin(num_workgroups) grid: vec3<u32>,
) {
    let idx = (wg.y * grid.x + wg.x) * 256u + lid.x;
    if (idx >= info.len * info.channels) { return; }
    let c = idx % info.channels;
    let scale = styles[info.offset + c];
    let shift = styles[info.offset + info.channels + c];
    var v = scale * ((x[idx] - stats[c * 2u]) * stats[c * 2u + 1u]) + shift;
    if (info.mode == 1u) {
        v = select(v * info.slope, v, v > 0.0);
    } else if (info.mode == 2u) {
        let a = alpha[c];
        let s = sin(a * v);
        v = v + (1.0 / a) * (s * s);
    }
    out[idx] = v;
}
