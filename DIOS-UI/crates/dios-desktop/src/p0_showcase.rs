//! P0 Verification Showcase rendering all new Pixel-17 foundation capabilities:
//! - Warm-Amber RGBA wallpaper + 34dp Dual-Kawase backdrop blur glass panel
//! - SDF per-corner rounded rects, continuous corner-radius morphing, squircle & AA strokes
//! - Segmented M3E card stack (`[28,28,4,4]`, `[4,4,4,4]`, `[4,4,28,28]`, `2dp` gap)
//! - Uploaded RGBA8 app icons rendered via `DrawImage` with rounded/circle SDF clip
//! - `cosmic-text` shaping (4 weights, German Umlauts, color emojis)
//! - Dark & Light Monet color role swatch strips + Pixel-17 cutout/nav safe-area guides

use dios_tokens::{
    BlurTokens, CornerRadii, FontFace, M3ColorScheme, M3ERadii, M3ESpace, MonetPreset,
    Pixel17Display, Rect, Rgba,
};
use dios_widgets::{Canvas, TextAlign, TextureId};

/// Generate a crisp 96×96 procedural RGBA8 icon badge for `DrawImage` verification.
pub fn generate_test_icon(
    size: u32,
    top: Rgba,
    bottom: Rgba,
    glyph_color: Rgba,
    kind: u8,
) -> Vec<u8> {
    let s = size.max(16) as usize;
    let mut out = Vec::with_capacity(s * s * 4);
    let c = (s as f32) * 0.5;
    for y in 0..s {
        let ny = y as f32 / (s - 1) as f32;
        for x in 0..s {
            let nx = x as f32 / (s - 1) as f32;
            let bg = top.lerp(bottom, ny * 0.85 + nx * 0.15);
            let dx = x as f32 + 0.5 - c;
            let dy = y as f32 + 0.5 - c;
            let d = (dx * dx + dy * dy).sqrt() / c;
            let mark = match kind % 4 {
                0 => (d - 0.42).abs() < 0.10,                            // ring
                1 => dx.abs() < c * 0.14 || dy.abs() < c * 0.14,         // cross
                2 => dx.abs() + dy.abs() < c * 0.56,                     // diamond
                _ => (nx - 0.5).abs() < 0.24 && (ny - 0.5).abs() < 0.24, // square
            };
            let px = if mark && d < 0.72 { glyph_color } else { bg };
            out.extend_from_slice(&[px.r, px.g, px.b, 255]);
        }
    }
    out
}

/// Build the P0 Showcase display list on the logical Pixel 7 Pro viewport (`411.43×891.43dp`).
pub fn build_p0_showcase_canvas(
    logical_w: f32,
    logical_h: f32,
    is_dark: bool,
    icons: &[TextureId; 4],
) -> Canvas {
    let mut canvas = Canvas::new(logical_w, logical_h);
    let scheme = M3ColorScheme::for_preset(MonetPreset::WarmAmberFeather, is_dark);
    let pad = M3ESpace::SMALL_1; // 16dp
    let inner_w = (logical_w - pad * 2.0).max(120.0);

    // Subtle Pixel-17 safe-area guides: 41.14dp statusbar + punch-hole cutout
    let sb_h = Pixel17Display::STATUS_BAR_INSET_DP;
    let status_tint = if is_dark {
        Rgba::from_rgba(0, 0, 0, 64)
    } else {
        Rgba::from_rgba(255, 255, 255, 96)
    };
    canvas.fill_rect(Rect::new(0.0, 0.0, logical_w, sb_h), status_tint);
    let fg_status = if is_dark {
        Rgba::rgb(255, 255, 255)
    } else {
        Rgba::rgb(28, 22, 16)
    };
    canvas.draw_text(
        Rect::new(pad, 8.0, 90.0, 26.0),
        "18:36",
        FontFace::PlexSansMedium,
        14.0,
        fg_status,
        TextAlign::Left,
    );
    canvas.draw_text(
        Rect::new(logical_w - pad - 120.0, 8.0, 120.0, 26.0),
        "5G  88%",
        FontFace::PlexSansMedium,
        13.0,
        fg_status,
        TextAlign::Right,
    );
    // Punch-hole camera indicator
    let cx = logical_w * 0.5;
    let cy = Pixel17Display::CUTOUT_CENTER_Y_DP.min(sb_h * 0.5);
    canvas.fill_circle(cx, cy, Pixel17Display::CUTOUT_RADIUS_DP, Rgba::rgb(0, 0, 0));
    canvas.stroke_circle(
        cx,
        cy,
        Pixel17Display::CUTOUT_RADIUS_DP + 1.0,
        0.75,
        scheme.outline_variant,
    );

    // Main 34dp Dual-Kawase frosted glass sheet
    let sheet_y = sb_h + 16.0;
    let sheet_h =
        (logical_h - sheet_y - Pixel17Display::NAV_BAR_HEIGHT_GESTURAL_DP - 16.0).max(200.0);
    let sheet_rect = Rect::new(pad, sheet_y, inner_w, sheet_h);
    let sheet_radii = CornerRadii::uniform(M3ERadii::EXTRA_LARGE_1).to_array();
    canvas.backdrop_blur_layered(
        sheet_rect,
        sheet_radii,
        BlurTokens::SHADE_MAX_DP,
        scheme.surface_effects.effect_1,
        scheme.surface_effects.effect_2,
    );
    canvas.stroke_rounded_rect(
        sheet_rect,
        sheet_radii,
        1.0,
        scheme.outline_variant.with_alpha(150),
    );

    let mut y = sheet_y + 18.0;
    let cx_left = pad + 16.0;
    let cw = inner_w - 32.0;

    // Header
    let mode_label = if is_dark {
        "DIOS P0 · PIXEL 17 DARK"
    } else {
        "DIOS P0 · PIXEL 17 LIGHT"
    };
    canvas.draw_text(
        Rect::new(cx_left, y, cw, 26.0),
        mode_label,
        FontFace::PlexSansMedium,
        18.0,
        scheme.on_surface,
        TextAlign::Left,
    );
    y += 26.0;
    canvas.draw_text(
        Rect::new(cx_left, y, cw, 18.0),
        "Dual-Kawase 34dp · SDF Morph · cosmic-text",
        FontFace::PlexMonoRegular,
        11.0,
        scheme.on_surface_variant,
        TextAlign::Left,
    );
    y += 30.0;

    // Section 1: SDF Corner-Radius-Morphing (36 -> 26 -> 18 -> Squircle)
    canvas.draw_text(
        Rect::new(cx_left, y, cw, 16.0),
        "SDF CORNER MORPHING & SQUIRCLE",
        FontFace::PlexSansMedium,
        10.5,
        scheme.on_surface_variant,
        TextAlign::Left,
    );
    y += 22.0;
    let gap = 8.0;
    let tile_w = (cw - gap * 3.0) / 4.0;
    let tile_h = 64.0;
    let morph_specs: &[(f32, f32, &str, bool)] = &[
        (32.0, 0.0, "Pill", false),
        (24.0, 0.0, "24dp", true),
        (16.0, 0.0, "16dp", true),
        (22.0, 1.0, "Sqrc", true),
    ];
    for (idx, &(r, sq, label, active)) in morph_specs.iter().enumerate() {
        let tx = cx_left + idx as f32 * (tile_w + gap);
        let trect = Rect::new(tx, y, tile_w, tile_h);
        let fill = if active {
            scheme.primary
        } else {
            scheme.surface_container_highest
        };
        let fg = if active {
            scheme.on_primary
        } else {
            scheme.on_surface
        };
        if sq > 0.0 {
            canvas.fill_squircle(trect, r, sq, fill);
            canvas.stroke_squircle(
                trect,
                [r; 4],
                sq,
                1.0,
                scheme.outline_variant.with_alpha(120),
            );
        } else {
            canvas.fill_rounded_rect(trect, [r; 4], fill);
            canvas.stroke_rounded_rect(trect, [r; 4], 1.0, scheme.outline_variant.with_alpha(120));
        }
        canvas.draw_text(
            Rect::new(tx, y + 18.0, tile_w, 28.0),
            label,
            FontFace::PlexSansMedium,
            12.0,
            fg,
            TextAlign::Center,
        );
    }
    y += tile_h + 24.0;

    // Section 2: Segmented M3E Card Stack ([28,28,4,4], [4,4,4,4], [4,4,28,28], 2dp gap)
    canvas.draw_text(
        Rect::new(cx_left, y, cw, 16.0),
        "M3E SEGMENTED STACK (28 / 4 / 2dp)",
        FontFace::PlexSansMedium,
        10.5,
        scheme.on_surface_variant,
        TextAlign::Left,
    );
    y += 22.0;
    let stack_items = [
        ("Einstellungen · ÄÖÜäöüß", "28dp outer top, 4dp inner"),
        ("WLAN & Bluetooth", "4dp uniform middle card"),
        ("Akku & Laden · 88%", "4dp inner, 28dp outer bottom"),
    ];
    for (idx, (title, sub)) in stack_items.iter().enumerate() {
        let ch = 58.0;
        let crect = Rect::new(cx_left, y, cw, ch);
        let radii = CornerRadii::segmented(
            idx,
            stack_items.len(),
            M3ERadii::NOTIF_OUTER,
            M3ERadii::NOTIF_INNER,
        )
        .to_array();
        canvas.fill_rounded_rect(crect, radii, scheme.surface_container_high);
        canvas.fill_circle(
            cx_left + 28.0,
            y + ch * 0.5,
            16.0,
            if idx == 0 {
                scheme.primary_container
            } else if idx == 1 {
                scheme.secondary_container
            } else {
                scheme.tertiary_container
            },
        );
        canvas.draw_text(
            Rect::new(cx_left + 54.0, y + 10.0, cw - 66.0, 20.0),
            *title,
            FontFace::PlexSansMedium,
            13.5,
            scheme.on_surface,
            TextAlign::Left,
        );
        canvas.draw_text(
            Rect::new(cx_left + 54.0, y + 30.0, cw - 66.0, 18.0),
            *sub,
            FontFace::PlexSansRegular,
            11.0,
            scheme.on_surface_variant,
            TextAlign::Left,
        );
        y += ch + 2.0;
    }
    y += 22.0;

    // Section 3: RGBA8 Uploaded App Icons (DrawImage + rounded/circle SDF clip)
    canvas.draw_text(
        Rect::new(cx_left, y, cw, 16.0),
        "RGBA8 TEXTURE / ICON PIPELINE",
        FontFace::PlexSansMedium,
        10.5,
        scheme.on_surface_variant,
        TextAlign::Left,
    );
    y += 22.0;
    let icon_sz = 58.0;
    let icon_spacing = (cw - icon_sz * 4.0) / 3.0;
    let icon_radii = [icon_sz * 0.5, 20.0, 14.0, icon_sz * 0.5];
    let icon_labels = ["Phone", "Camera", "Files", "DIOS"];
    for (idx, &tex) in icons.iter().enumerate() {
        let ix = cx_left + idx as f32 * (icon_sz + icon_spacing);
        canvas.draw_image(
            Rect::new(ix, y, icon_sz, icon_sz),
            tex,
            [icon_radii[idx]; 4],
            Rgba::rgb(255, 255, 255),
        );
        canvas.draw_text(
            Rect::new(ix - 4.0, y + icon_sz + 4.0, icon_sz + 8.0, 16.0),
            icon_labels[idx],
            FontFace::PlexSansRegular,
            10.5,
            scheme.on_surface_variant,
            TextAlign::Center,
        );
    }
    y += icon_sz + 36.0;

    // Section 4: cosmic-text Typography & Color Emojis
    canvas.draw_text(
        Rect::new(cx_left, y, cw, 16.0),
        "COSMIC-TEXT (WEIGHTS, UMLAUTS, EMOJI)",
        FontFace::PlexSansMedium,
        10.5,
        scheme.on_surface_variant,
        TextAlign::Left,
    );
    y += 22.0;
    let typo_box = Rect::new(cx_left, y, cw, 118.0);
    canvas.fill_rounded_rect(typo_box, [20.0; 4], scheme.surface_container);
    canvas.draw_text(
        Rect::new(cx_left + 14.0, y + 10.0, cw - 28.0, 22.0),
        "Light: Größe · Straße · Über",
        FontFace::PlexSansLight,
        14.0,
        scheme.on_surface,
        TextAlign::Left,
    );
    canvas.draw_text(
        Rect::new(cx_left + 14.0, y + 34.0, cw - 28.0, 22.0),
        "Regular: ÄÖÜäöüß · 411.43×891.43dp",
        FontFace::PlexSansRegular,
        13.5,
        scheme.on_surface,
        TextAlign::Left,
    );
    canvas.draw_text(
        Rect::new(cx_left + 14.0, y + 58.0, cw - 28.0, 22.0),
        "Medium: 120 Hz · M3E Springs (12)",
        FontFace::PlexSansMedium,
        13.5,
        scheme.primary,
        TextAlign::Left,
    );
    canvas.draw_text(
        Rect::new(cx_left + 14.0, y + 84.0, cw - 28.0, 24.0),
        "Emoji: 🔋 📶 🌙 🔥 ☀️",
        FontFace::PlexSansRegular,
        16.0,
        scheme.on_surface,
        TextAlign::Left,
    );
    y += 136.0;

    // Section 5: Monet Color Role Swatches & Surface Container Ramp
    canvas.draw_text(
        Rect::new(cx_left, y, cw, 16.0),
        "MONET WARM-AMBER ROLES & SURFACE RAMP",
        FontFace::PlexSansMedium,
        10.5,
        scheme.on_surface_variant,
        TextAlign::Left,
    );
    y += 22.0;
    let role_colors = [
        scheme.primary,
        scheme.primary_container,
        scheme.secondary_container,
        scheme.tertiary_container,
        scheme.error,
    ];
    let sw = (cw - 6.0 * 4.0) / 5.0;
    for (idx, col) in role_colors.iter().enumerate() {
        let sx = cx_left + idx as f32 * (sw + 6.0);
        canvas.fill_rounded_rect(Rect::new(sx, y, sw, 30.0), [12.0; 4], *col);
    }
    y += 38.0;
    let ramp = [
        scheme.surface_container_lowest,
        scheme.surface_container_low,
        scheme.surface_container,
        scheme.surface_container_high,
        scheme.surface_container_highest,
    ];
    let rw = (cw - 4.0 * 4.0) / 5.0;
    for (idx, col) in ramp.iter().enumerate() {
        let rx = cx_left + idx as f32 * (rw + 4.0);
        canvas.fill_rounded_rect(Rect::new(rx, y, rw, 22.0), [8.0; 4], *col);
        canvas.stroke_rounded_rect(
            Rect::new(rx, y, rw, 22.0),
            [8.0; 4],
            0.75,
            scheme.outline_variant,
        );
    }

    // Bottom 24dp gestural nav bar & 108dp home pill
    let nav_h = Pixel17Display::NAV_BAR_HEIGHT_GESTURAL_DP;
    let pill_w = Pixel17Display::HOME_HANDLE_WIDTH_DP;
    let pill_h = Pixel17Display::HOME_HANDLE_THICKNESS_DP;
    canvas.fill_pill(
        Rect::new(
            (logical_w - pill_w) * 0.5,
            logical_h - nav_h * 0.5 - pill_h * 0.5,
            pill_w,
            pill_h,
        ),
        fg_status.with_alpha(220),
    );

    canvas
}
