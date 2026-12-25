// DIOS 2D GPU Renderer Shader: Carbon Rects, Hairlines, Circles & R8Unorm Font Atlas

struct UiUniforms {
    viewport: vec4<f32>, // [width, height, 0.0, 0.0]
};

@group(0) @binding(0)
var<uniform> u_ui: UiUniforms;

@group(0) @binding(1)
var t_atlas: texture_2d<f32>;

@group(0) @binding(2)
var s_atlas: sampler;

struct VsIn {
    @location(0) pos: vec2<f32>,
    @location(1) uv: vec2<f32>,
    @location(2) local: vec2<f32>,
    @location(3) color: vec4<f32>,
    @location(4) params: vec4<f32>, // [mode, half_w, half_h, stroke_w]
};

struct VsOut {
    @builtin(position) clip_pos: vec4<f32>,
    @location(0) uv: vec2<f32>,
    @location(1) local: vec2<f32>,
    @location(2) color: vec4<f32>,
    @location(3) params: vec4<f32>,
};

@vertex
fn vs_main(in: VsIn) -> VsOut {
    let ndc_x = (in.pos.x / max(u_ui.viewport.x, 1.0)) * 2.0 - 1.0;
    let ndc_y = 1.0 - (in.pos.y / max(u_ui.viewport.y, 1.0)) * 2.0;

    var out: VsOut;
    out.clip_pos = vec4<f32>(ndc_x, ndc_y, 0.0, 1.0);
    out.uv = in.uv;
    out.local = in.local;
    out.color = in.color;
    out.params = in.params;
    return out;
}

@fragment
fn fs_main(in: VsOut) -> @location(0) vec4<f32> {
    let mode = i32(in.params.x + 0.5);
    let half_w = in.params.y;
    let half_h = in.params.z;
    let stroke_w = in.params.w;
    var alpha = in.color.a;

    if (mode == 1) {
        // StrokeRect: 1px hairline border (0px radius)
        let dx = half_w - abs(in.local.x);
        let dy = half_h - abs(in.local.y);
        let edge_dist = min(dx, dy);
        if (edge_dist > stroke_w) {
            discard;
        }
    } else if (mode == 2) {
        // FillCircle
        let dist = length(in.local) - half_w;
        alpha *= 1.0 - smoothstep(-0.75, 0.75, dist);
    } else if (mode == 3) {
        // StrokeCircle
        let dist = abs(length(in.local) - half_w) - stroke_w * 0.5;
        alpha *= 1.0 - smoothstep(-0.75, 0.75, dist);
    } else if (mode == 4) {
        // Glyph Atlas (R8Unorm)
        let cov = textureSample(t_atlas, s_atlas, in.uv).r;
        alpha *= cov;
    }

    if (alpha <= 0.002) {
        discard;
    }
    return vec4<f32>(in.color.rgb, alpha);
}
