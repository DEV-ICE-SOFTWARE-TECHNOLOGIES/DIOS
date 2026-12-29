// DIOS 2D GPU Renderer Shader: SDF Per-Corner Rounded Rects, Squircles, Anti-Aliased
// Hairlines/Circles, Dual Monochrome+Color Glyph Atlases, RGBA Images & Backdrop Blur Composite.

struct UiUniforms {
    viewport: vec4<f32>, // [logical_w, logical_h, scale_factor, 0.0]
};

@group(0) @binding(0)
var<uniform> u_ui: UiUniforms;

@group(0) @binding(1)
var t_mono_atlas: texture_2d<f32>;

@group(0) @binding(2)
var t_color_atlas: texture_2d<f32>;

@group(0) @binding(3)
var s_linear: sampler;

@group(1) @binding(0)
var t_image: texture_2d<f32>;

struct VsIn {
    @location(0) pos: vec2<f32>,
    @location(1) uv: vec2<f32>,
    @location(2) local: vec2<f32>,
    @location(3) color: vec4<f32>,
    @location(4) params: vec4<f32>, // [mode, half_w, half_h, stroke_w_or_squircle]
    @location(5) radii: vec4<f32>,  // [tl, tr, br, bl]
};

struct VsOut {
    @builtin(position) clip_pos: vec4<f32>,
    @location(0) uv: vec2<f32>,
    @location(1) local: vec2<f32>,
    @location(2) color: vec4<f32>,
    @location(3) params: vec4<f32>,
    @location(4) radii: vec4<f32>,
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
    out.radii = in.radii;
    return out;
}

// Select corner radius for quadrant given `radii = [tl, tr, br, bl]`.
// In local space, -y is top and +y is bottom.
fn pick_corner_radius(p: vec2<f32>, r: vec4<f32>) -> f32 {
    if (p.x >= 0.0) {
        return select(r.y, r.z, p.y >= 0.0); // tr / br
    } else {
        return select(r.x, r.w, p.y >= 0.0); // tl / bl
    }
}

// Signed distance to a rounded box with independent per-corner radii and optional
// squircle/superellipse corner shaping (`squircle` in [0.0, 1.0]).
fn sd_rounded_box(p: vec2<f32>, b: vec2<f32>, radii: vec4<f32>, squircle: f32) -> f32 {
    let max_r = min(b.x, b.y);
    let r = clamp(pick_corner_radius(p, radii), 0.0, max_r);
    let q = abs(p) - b + vec2<f32>(r, r);
    let inside = min(max(q.x, q.y), 0.0);
    let outside_v = max(q, vec2<f32>(0.0, 0.0));
    if (squircle <= 0.001) {
        return inside + length(outside_v) - r;
    }
    let exp_n = mix(2.0, 4.2, clamp(squircle, 0.0, 1.0));
    let ox = max(outside_v.x, 1e-6);
    let oy = max(outside_v.y, 1e-6);
    let has_outside = (outside_v.x > 0.0 || outside_v.y > 0.0);
    let lp = select(0.0, pow(pow(ox, exp_n) + pow(oy, exp_n), 1.0 / exp_n), has_outside);
    return inside + lp - r;
}

@fragment
fn fs_main(in: VsOut) -> @location(0) vec4<f32> {
    let mode = i32(in.params.x + 0.5);
    let half_w = in.params.y;
    let half_h = in.params.z;
    let p3 = in.params.w;
    let aa = 0.75 / max(u_ui.viewport.z, 1.0);

    // Sample all textures uniformly at mip 0 for WebGPU / Vulkan / GLES uniformity.
    let mono_cov = textureSampleLevel(t_mono_atlas, s_linear, in.uv, 0.0).r;
    let color_glyph = textureSampleLevel(t_color_atlas, s_linear, in.uv, 0.0);
    let img_sample = textureSampleLevel(t_image, s_linear, in.uv, 0.0);

    var rgb = in.color.rgb;
    var alpha = in.color.a;

    if (mode == 1) {
        // StrokeRect: sharp hairline border (0px radius)
        let dx = half_w - abs(in.local.x);
        let dy = half_h - abs(in.local.y);
        let edge_dist = min(dx, dy);
        if (edge_dist > p3) {
            discard;
        }
    } else if (mode == 2) {
        // FillCircle (AA SDF)
        let dist = length(in.local) - half_w;
        alpha *= 1.0 - smoothstep(-aa, aa, dist);
    } else if (mode == 3) {
        // StrokeCircle (AA SDF)
        let dist = abs(length(in.local) - half_w) - p3 * 0.5;
        alpha *= 1.0 - smoothstep(-aa, aa, dist);
    } else if (mode == 4) {
        // Monochrome Glyph Atlas (R8Unorm) with luminance-aware Skia-style gamma correction.
        // Prevents white-on-dark blooming/thickening and dark-on-light thinning in linear space.
        let fg_luma = dot(rgb, vec3<f32>(0.2126, 0.7152, 0.0722));
        let glyph_gamma = mix(0.72, 1.35, clamp(sqrt(fg_luma), 0.0, 1.0));
        alpha *= pow(clamp(mono_cov, 0.0, 1.0), glyph_gamma);
    } else if (mode == 5) {
        // Color Emoji Glyph Atlas (Rgba8UnormSrgb — preserve emoji RGB)
        rgb = color_glyph.rgb;
        alpha = color_glyph.a * in.color.a;
    } else if (mode == 6) {
        // FillRoundedRect / Squircle (per-corner [tl, tr, br, bl], AA SDF)
        let dist = sd_rounded_box(in.local, vec2<f32>(half_w, half_h), in.radii, p3);
        alpha *= 1.0 - smoothstep(-aa, aa, dist);
    } else if (mode == 7) {
        // StrokeRoundedRect (inner stroke, per-corner [tl, tr, br, bl], AA SDF)
        let outer = sd_rounded_box(in.local, vec2<f32>(half_w, half_h), in.radii, 0.0);
        let dist = abs(outer + p3 * 0.5) - p3 * 0.5;
        alpha *= 1.0 - smoothstep(-aa, aa, dist);
    } else if (mode == 10) {
        // StrokeSquircle (inner stroke matching fill_squircle curvature)
        let outer = sd_rounded_box(in.local, vec2<f32>(half_w, half_h), in.radii, 1.0);
        let dist = abs(outer + p3 * 0.5) - p3 * 0.5;
        alpha *= 1.0 - smoothstep(-aa, aa, dist);
    } else if (mode == 8) {
        // DrawImage (RGBA texture tinted by in.color, rounded SDF clip)
        let dist = sd_rounded_box(in.local, vec2<f32>(half_w, half_h), in.radii, 0.0);
        let mask = 1.0 - smoothstep(-aa, aa, dist);
        rgb = img_sample.rgb * in.color.rgb;
        alpha = img_sample.a * in.color.a * mask;
    } else if (mode == 9) {
        // BackdropBlurComposite: blurred backdrop tinted with SrcOver in linear space
        let dist = sd_rounded_box(in.local, vec2<f32>(half_w, half_h), in.radii, 0.0);
        let mask = 1.0 - smoothstep(-aa, aa, dist);
        let tint_a = in.color.a;
        rgb = in.color.rgb * tint_a + img_sample.rgb * (1.0 - tint_a);
        alpha = mask;
    } else if (mode == 11) {
        // Anti-aliased SDF capsule segment (half_w = half_len, half_h = stroke_radius)
        let qx = abs(in.local.x) - half_w;
        let dist = length(vec2<f32>(max(qx, 0.0), in.local.y)) - half_h;
        alpha *= 1.0 - smoothstep(-aa, aa, dist);
    } else if (mode == 12) {
        // M3 Touch Ripple clipped to per-corner rounded rect SDF
        let box_dist = sd_rounded_box(in.local, vec2<f32>(half_w, half_h), in.radii, 0.0);
        let clip_mask = 1.0 - smoothstep(-aa, aa, box_dist);
        let d_origin = length(in.local - in.uv);
        let feather = max(p3 * 0.25, 16.0);
        let wave = 1.0 - smoothstep(max(p3 - feather, 0.0), p3, d_origin);
        alpha *= clip_mask * wave;
    }

    if (alpha <= 0.002) {
        discard;
    }
    return vec4<f32>(rgb, alpha);
}
