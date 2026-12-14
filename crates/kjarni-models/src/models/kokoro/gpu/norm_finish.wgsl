//! Second pass of the instance norm's statistics: the blocks' means and
//! squared deviations merged per channel (Chan et al.), to the mean and
//! 1 / sqrt(variance + eps).

struct Info {
    len: u32,
    channels: u32,
    rows: u32,
    blocks: u32,
}

@group(0) @binding(0) var<uniform> info: Info;
@group(0) @binding(1) var<storage, read> partial: array<f32>;    // [blocks, channels, 2]
@group(0) @binding(2) var<storage, read_write> stats: array<f32>; // [channels, 2]

@compute @workgroup_size(64)
fn main(
    @builtin(workgroup_id) wg: vec3<u32>,
    @builtin(local_invocation_id) lid: vec3<u32>,
    @builtin(num_workgroups) grid: vec3<u32>,
) {
    let c = (wg.y * grid.x + wg.x) * 64u + lid.x;
    if (c >= info.channels) { return; }
    var n = 0.0;
    var mean = 0.0;
    var m2 = 0.0;
    for (var b = 0u; b < info.blocks; b++) {
        let nb = f32(min(info.rows, info.len - b * info.rows));
        let o = (b * info.channels + c) * 2u;
        let delta = partial[o] - mean;
        let total = n + nb;
        mean += delta * (nb / total);
        m2 += partial[o + 1u] + delta * delta * (n * nb / total);
        n = total;
    }
    stats[c * 2u] = mean;
    stats[c * 2u + 1u] = 1.0 / sqrt(m2 / f32(info.len) + 1e-5);
}
