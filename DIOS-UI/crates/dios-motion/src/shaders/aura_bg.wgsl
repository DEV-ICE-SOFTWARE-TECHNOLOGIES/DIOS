// DIOS Procedural AURA Background Shader (IBM Carbon x AURA Kinetic Language)

struct AuraUniforms {
    resolution_time: vec4<f32>,   // [w, h, time, reduced_motion]
    chapter_weights_0: vec4<f32>, // [w0, w1, w2, w3]
    chapter_weights_1: vec4<f32>, // [w4, gyro_x, gyro_y, battery_pulse]
    bg_color: vec4<f32>,
    accent_primary: vec4<f32>,
    accent_secondary: vec4<f32>,
    dot_color: vec4<f32>,
    impulses: array<vec4<f32>, 4>, // [x, y, age_norm, seed]
    env_params: vec4<f32>,         // [audio_level, time_of_day, charging_level, oled_mode]
    drift_edge: vec4<f32>,         // [drift_x, drift_y, edge_tension, grid_phase]
    arch_params: vec4<f32>,        // [w5 (Architectural Axis), 0, 0, 0]
};

@group(0) @binding(0)
var<uniform> u: AuraUniforms;

struct VsOut {
    @builtin(position) pos: vec4<f32>,
};

@vertex
fn vs_main(@builtin(vertex_index) vid: u32) -> VsOut {
    var positions = array<vec2<f32>, 3>(
        vec2<f32>(-1.0, -1.0),
        vec2<f32>(3.0, -1.0),
        vec2<f32>(-1.0, 3.0),
    );
    var out: VsOut;
    out.pos = vec4<f32>(positions[vid], 0.0, 1.0);
    return out;
}

fn ring_sdf(p: vec2<f32>, center: vec2<f32>, radius: f32, thickness: f32) -> f32 {
    let d = abs(length(p - center) - radius);
    return 1.0 - smoothstep(0.0, thickness, d);
}

fn box_frame_sdf(p: vec2<f32>, half_size: vec2<f32>, thickness: f32) -> f32 {
    let d = abs(p) - half_size;
    let outer = length(max(d, vec2<f32>(0.0))) + min(max(d.x, d.y), 0.0);
    return 1.0 - smoothstep(0.0, thickness, abs(outer));
}

fn segment_sdf(p: vec2<f32>, a: vec2<f32>, b: vec2<f32>, thickness: f32) -> f32 {
    let pa = p - a;
    let ba = b - a;
    let h = clamp(dot(pa, ba) / max(dot(ba, ba), 0.0001), 0.0, 1.0);
    let d = length(pa - ba * h);
    return 1.0 - smoothstep(0.0, thickness, d);
}

@fragment
fn fs_main(in: VsOut) -> @location(0) vec4<f32> {
    let res = u.resolution_time.xy;
    let t = u.resolution_time.z;
    let reduced = u.resolution_time.w;
    let frag = in.pos.xy;

    let min_dim = min(res.x, res.y);
    let drift = u.drift_edge.xy;
    let edge_tension = u.drift_edge.z;
    let audio_lv = u.env_params.x;
    let charging = u.env_params.z;
    let oled_mode = u.env_params.w;

    let center = vec2<f32>(res.x * 0.5, res.y * 0.48) + u.chapter_weights_1.yz * 18.0 + drift;
    let p = (frag - center) / max(min_dim, 1.0);

    var col = mix(u.bg_color.rgb, vec3<f32>(0.0, 0.0, 0.0), oled_mode);

    // 1. Subtle architectural IBM 24px dot-matrix grid with elastic edge-tension compression
    let grid_step = 24.0 * (1.0 - abs(edge_tension) * 0.08);
    let drifted_frag = frag - drift * 0.5;
    let cell = (drifted_frag % grid_step) - vec2<f32>(grid_step * 0.5);
    let dot_dist = length(cell);
    let wave = 0.5 + 0.5 * sin(frag.x * 0.012 + frag.y * 0.009 - t * 0.85);
    let dot_mask = (1.0 - smoothstep(0.8, 1.8, dot_dist))
        * mix(0.10, 0.24, wave)
        * (1.0 - reduced * 0.55)
        * (1.0 - oled_mode * 0.65);
    col = mix(col, u.dot_color.rgb, dot_mask);

    // 2. Evolving procedural geometric chapters (crossfaded)
    let px_thick = 1.5 / max(min_dim, 1.0);
    var geo_primary = 0.0;
    var geo_secondary = 0.0;

    // Chapter 0: Orbital Bonds (interlocking IBM Venn rings)
    let w0 = u.chapter_weights_0.x;
    if (w0 > 0.005) {
        let r = 0.24 + 0.02 * sin(t * 0.618);
        let sep = 0.13 * cos(t * 0.414);
        let c1 = vec2<f32>(-sep, 0.0);
        let c2 = vec2<f32>(sep, 0.0);
        let rings = max(ring_sdf(p, c1, r, px_thick), ring_sdf(p, c2, r, px_thick));
        geo_primary += rings * w0 * 0.40;
    }

    // Chapter 1: Infinite Lemniscate (dual harmonic orbital lobes)
    let w1 = u.chapter_weights_0.y;
    if (w1 > 0.005) {
        let a = t * 0.72;
        let n1 = vec2<f32>(sin(a) * 0.28, sin(2.0 * a) * 0.14);
        let n2 = vec2<f32>(sin(a + 3.14159) * 0.28, sin(2.0 * (a + 3.14159)) * 0.14);
        let d1 = 1.0 - smoothstep(0.0, 0.032, length(p - n1));
        let d2 = 1.0 - smoothstep(0.0, 0.032, length(p - n2));
        let track = ring_sdf(vec2<f32>(p.x * 0.68, p.y), vec2<f32>(0.0), 0.22, px_thick);
        geo_secondary += (d1 + d2) * w1 * 0.36;
        geo_primary += track * w1 * 0.26;
    }

    // Chapter 2: Quantum Lattice (breathing Carbon square frames)
    let w2 = u.chapter_weights_0.z;
    if (w2 > 0.005) {
        let s1 = 0.22 + 0.03 * sin(t * 0.7);
        let s2 = 0.34 + 0.03 * cos(t * 0.5);
        let f1 = box_frame_sdf(p, vec2<f32>(s1), px_thick);
        let f2 = box_frame_sdf(p, vec2<f32>(s2), px_thick);
        geo_primary += f1 * w2 * 0.36;
        geo_secondary += f2 * w2 * 0.22;
    }

    // Chapter 3: Concentric Pulse (IBM radar rings)
    let w3 = u.chapter_weights_0.w;
    if (w3 > 0.005) {
        var r_acc = 0.0;
        for (var i = 0; i < 3; i = i + 1) {
            let phase = fract(t * 0.18 + f32(i) * 0.333);
            let rad = 0.08 + phase * 0.38;
            let fade = (1.0 - phase) * phase * 3.6;
            r_acc = max(r_acc, ring_sdf(p, vec2<f32>(0.0), rad, px_thick) * fade);
        }
        geo_primary += r_acc * w3 * 0.44;
    }

    // Chapter 4: Golden Arc Dial (rotating precision arcs)
    let w4 = u.chapter_weights_1.x;
    if (w4 > 0.005) {
        let ang = atan2(p.y, p.x);
        let arc_mask = smoothstep(0.0, 0.4, sin(ang * 2.0 + t * 0.9));
        let outer = ring_sdf(p, vec2<f32>(0.0), 0.31, px_thick) * arc_mask;
        let inner = ring_sdf(p, vec2<f32>(0.0), 0.19, px_thick);
        geo_secondary += outer * w4 * 0.38;
        geo_primary += inner * w4 * 0.28;
    }

    // Chapter 5: Architectural Axis (morphing IBM frame, inscribed precision circle & diagonal vectors)
    let w5 = u.arch_params.x;
    if (w5 > 0.005) {
        let rot = t * 0.18;
        let cs = cos(rot);
        let sn = sin(rot);
        let pr = vec2<f32>(p.x * cs - p.y * sn, p.x * sn + p.y * cs);
        let half = 0.25 + 0.025 * sin(t * 0.55);
        let frame = box_frame_sdf(pr, vec2<f32>(half), px_thick);
        let inscribed = ring_sdf(p, vec2<f32>(0.0), half * 0.84, px_thick);
        let diag1 = segment_sdf(pr, vec2<f32>(-half, -half), vec2<f32>(half, half), px_thick * 0.9);
        let diag2 = segment_sdf(pr, vec2<f32>(-half, half), vec2<f32>(half, -half), px_thick * 0.9);
        geo_primary += max(frame, inscribed) * w5 * 0.42;
        geo_secondary += max(diag1, diag2) * w5 * 0.28;
    }

    let motion_scale = (1.0 - reduced * 0.65) * (1.0 + audio_lv * 0.35 + charging * u.chapter_weights_1.w * 0.14);
    let oled_dim = 1.0 - oled_mode * 0.42;
    col = mix(col, u.accent_primary.rgb, clamp(geo_primary * motion_scale * oled_dim, 0.0, 0.62));
    col = mix(col, u.accent_secondary.rgb, clamp(geo_secondary * motion_scale * oled_dim, 0.0, 0.52));

    // 3. Interactive geometric touch impulses (expanding IBM square frames)
    for (var i = 0; i < 4; i = i + 1) {
        let imp = u.impulses[i];
        let age = imp.z;
        if (age > 0.0 && age < 1.0) {
            let half = vec2<f32>(12.0 + age * 110.0);
            let box_m = box_frame_sdf(frag - imp.xy, half, 1.5);
            let fade = (1.0 - age) * (1.0 - age);
            col = mix(col, u.accent_secondary.rgb, box_m * fade * 0.70);
        }
    }

    return vec4<f32>(col, 1.0);
}
