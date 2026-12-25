// 120-Hz Dual-Kawase Blur & Texture Blit Shader (Android 17 30dp / 34dp backdrop blur).

struct KawaseUniforms {
    halfpixel: vec2<f32>,
    offset: f32,
    _pad: f32,
};

@group(0) @binding(0)
var t_src: texture_2d<f32>;

@group(0) @binding(1)
var s_linear: sampler;

@group(0) @binding(2)
var<uniform> u_kawase: KawaseUniforms;

struct VsOut {
    @builtin(position) clip_pos: vec4<f32>,
    @location(0) uv: vec2<f32>,
};

@vertex
fn vs_fullscreen(@builtin(vertex_index) idx: u32) -> VsOut {
    let x = f32((idx << 1u) & 2u);
    let y = f32(idx & 2u);
    var out: VsOut;
    out.clip_pos = vec4<f32>(x * 2.0 - 1.0, 1.0 - y * 2.0, 0.0, 1.0);
    out.uv = vec2<f32>(x, y);
    return out;
}

// 5-tap Kawase downsample pass.
@fragment
fn fs_downsample(in: VsOut) -> @location(0) vec4<f32> {
    let hp = u_kawase.halfpixel * u_kawase.offset;
    let uv = in.uv;
    var sum = textureSampleLevel(t_src, s_linear, uv, 0.0) * 4.0;
    sum += textureSampleLevel(t_src, s_linear, uv - hp, 0.0);
    sum += textureSampleLevel(t_src, s_linear, uv + hp, 0.0);
    sum += textureSampleLevel(t_src, s_linear, uv + vec2<f32>(hp.x, -hp.y), 0.0);
    sum += textureSampleLevel(t_src, s_linear, uv - vec2<f32>(hp.x, -hp.y), 0.0);
    return sum * (1.0 / 8.0);
}

// 8-tap Dual-Kawase upsample pass.
@fragment
fn fs_upsample(in: VsOut) -> @location(0) vec4<f32> {
    let hp = u_kawase.halfpixel * u_kawase.offset;
    let uv = in.uv;
    var sum = textureSampleLevel(t_src, s_linear, uv + vec2<f32>(-hp.x * 2.0, 0.0), 0.0);
    sum += textureSampleLevel(t_src, s_linear, uv + vec2<f32>(-hp.x, hp.y), 0.0) * 2.0;
    sum += textureSampleLevel(t_src, s_linear, uv + vec2<f32>(0.0, hp.y * 2.0), 0.0);
    sum += textureSampleLevel(t_src, s_linear, uv + vec2<f32>(hp.x, hp.y), 0.0) * 2.0;
    sum += textureSampleLevel(t_src, s_linear, uv + vec2<f32>(hp.x * 2.0, 0.0), 0.0);
    sum += textureSampleLevel(t_src, s_linear, uv + vec2<f32>(hp.x, -hp.y), 0.0) * 2.0;
    sum += textureSampleLevel(t_src, s_linear, uv + vec2<f32>(0.0, -hp.y * 2.0), 0.0);
    sum += textureSampleLevel(t_src, s_linear, uv + vec2<f32>(-hp.x, -hp.y), 0.0) * 2.0;
    return sum * (1.0 / 12.0);
}

// Straight full-screen texture blit (scene copy or wallpaper background).
@fragment
fn fs_blit(in: VsOut) -> @location(0) vec4<f32> {
    return textureSampleLevel(t_src, s_linear, in.uv, 0.0);
}
