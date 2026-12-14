//! First pass of the instance norm's statistics: for each block of `rows`
//! rows and each channel, the block's mean and its sum of squared
//! deviations from that mean.

struct Info {
    len: u32,
    channels: u32,
    rows: u32,
    _pad: u32,
}

@group(0) @binding(0) var<uniform> info: Info;
@group(0) @binding(1) var<storage, read> x: array<f32>;            // [len, channels]
@group(0) @binding(2) var<storage, read_write> partial: array<f32>; // [blocks, channels, 2]

@compute @workgroup_size(64)
fn main(
    @builtin(workgroup_id) wg: vec3<u32>,
    @builtin(local_invocation_id) lid: vec3<u32>,
) {
    let c = wg.x * 64u + lid.x;
    if (c >= info.channels) { return; }
    let block = wg.y;
    let start = block * info.rows;
    let end = min(start + info.rows, info.len);
    var sum = 0.0;
    for (var t = start; t < end; t++) {
        sum += x[t * info.channels + c];
    }
    let mean = sum / f32(end - start);
    var m2 = 0.0;
    for (var t = start; t < end; t++) {
        let d = x[t * info.channels + c] - mean;
        m2 += d * d;
    }
    let o = (block * info.channels + c) * 2u;
    partial[o] = mean;
    partial[o + 1u] = m2;
}
