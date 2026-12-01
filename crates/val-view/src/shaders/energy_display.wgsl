struct Dim {
    dims: vec4<u32>,
    spacing: vec4<f32>,
};
struct Play {
    t_us: f32,
    freq: f32,
    shell_thickness_m: f32,
    fade_us: f32,
    source: vec4<f32>,
    visual: vec4<f32>,
    emission: vec4<f32>,
    history: vec4<f32>, // x=bin width us, z=inverse fixed-point scale, w=max felt alpha
    visual2: vec4<f32>, // xyz=energy hot color (linear RGB), w=max air-wave alpha
    history_counts: vec4<u32>, // x=time bins, y=selected channel, z=channel count, w=1 sum all channels
    emitter_freqs: array<vec4<f32>, 4>, // Hz for up to 16 emitters
};

@group(0) @binding(0) var<storage, read> energy_hist: array<u32>;
@group(0) @binding(1) var<uniform> dim: Dim;
@group(0) @binding(2) var<uniform> play: Play;
@group(0) @binding(3) var energy_out: texture_storage_3d<rgba32float, write>;

fn hsv2rgb(h: f32, s: f32, v: f32) -> vec3<f32> {
    let i = floor(h * 6.0);
    let f = h * 6.0 - i;
    let p = v * (1.0 - s);
    let q = v * (1.0 - f * s);
    let t = v * (1.0 - (1.0 - f) * s);
    switch i32(i) % 6 {
        case 0: { return vec3<f32>(v, t, p); }
        case 1: { return vec3<f32>(q, v, p); }
        case 2: { return vec3<f32>(p, v, t); }
        case 3: { return vec3<f32>(p, q, v); }
        case 4: { return vec3<f32>(t, p, v); }
        default: { return vec3<f32>(v, p, q); }
    }
}

// Colour of one emitter, from its own frequency (same mapping the volume shader used globally).
fn emitter_color(channel: u32) -> vec3<f32> {
    let j = min(channel, 15u);
    let freq = play.emitter_freqs[j / 4u][j % 4u];
    let position = clamp((log2(max(freq, 100.0) / 1000.0) + 1.0) / 6.0, 0.0, 1.0);
    return hsv2rgb(fract(0.54 + 0.48 * position), 0.78, 1.0);
}

@compute @workgroup_size(4, 4, 4)
fn main(@builtin(global_invocation_id) gid: vec3<u32>) {
    let dims = dim.dims.xyz;
    if (any(gid >= dims)) { return; }

    let cell_index = gid.x + gid.y * dims.x + gid.z * dims.x * dims.y;
    let world_cells = dims.x * dims.y * dims.z;
    let channel_stride = world_cells * play.history_counts.x;
    let all_channels = play.history_counts.w != 0u;
    let first_channel = select(play.history_counts.y, 0u, all_channels);
    let channel_total = select(1u, max(play.history_counts.z, 1u), all_channels);
    let bin_width = max(play.history.x, 0.001);
    let bin_count = play.history_counts.x;
    let now_us = max(play.t_us, 0.0);
    let current_bin = u32(floor(now_us / bin_width));
    let fade_us = max(play.fade_us, 1.0);
    // Three time constants retain 95% of the exponential visual tail while
    // limiting history reads. The current bin is included for short fades.
    let fade_bins = min(bin_count, max(1u, u32(ceil(3.0 * fade_us / bin_width)) + 1u));
    var energy = 0.0;
    var chroma_sum = vec3<f32>(0.0);

    for (var ch = 0u; ch < channel_total; ch = ch + 1u) {
        let channel_offset = (first_channel + ch) * channel_stride;
        var channel_energy = 0.0;
        for (var age_bin = 0u; age_bin < fade_bins; age_bin = age_bin + 1u) {
            if (age_bin <= current_bin) {
                let bin = current_bin - age_bin;
                if (bin < bin_count) {
                    let raw = energy_hist[channel_offset + cell_index * bin_count + bin];
                    let bin_start = f32(bin) * bin_width;
                    let bin_end = bin_start + bin_width;
                    // Deposits are uniform within a bin: ramp 0..1 to avoid popping.
                    let fill_fraction = clamp((now_us - bin_start) / bin_width, 0.0, 1.0);
                    let age_after_bin = max(now_us - bin_end, 0.0);
                    let fade = exp(-age_after_bin / fade_us);
                    channel_energy += f32(raw) * play.history.z * fill_fraction * fade;
                }
            }
        }
        energy += channel_energy;
        chroma_sum += channel_energy * emitter_color(first_channel + ch);
    }

    // r = total energy, gba = energy-weighted emitter colour (additive blend of overlapping emitters).
    let chroma = select(vec3<f32>(0.0), chroma_sum / energy, energy > 1e-12);
    textureStore(energy_out, vec3<i32>(gid), vec4<f32>(energy, chroma));
}
