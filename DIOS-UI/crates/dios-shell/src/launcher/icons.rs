//! Adaptive circular app icons (`TextureStore` + crisp Pixel 17 vector/monogram fallbacks),
//! closed 2×2 folder preview icon, and Pixel Search Pill (QSB).

use std::collections::HashMap;

use dios_ipc::{AppEntry, FolderEntry, SystemState};
use dios_tokens::{FontFace, M3ColorScheme, Rect, Rgba, truncate_to_width};
use dios_widgets::{Canvas, CarbonIcon, TextAlign, TextureId, draw_icon};

use super::LauncherPalette;
use crate::{HitAction, HitRegion};

const G_BLUE: Rgba = Rgba::from_rgb_hex(0x4285F4);
const G_RED: Rgba = Rgba::from_rgb_hex(0xEA4335);
const G_YELLOW: Rgba = Rgba::from_rgb_hex(0xFBBC04);
const G_GREEN: Rgba = Rgba::from_rgb_hex(0x34A853);
const BADGE_LIME: Rgba = Rgba::from_rgb_hex(0xDCE8AC);

/// Draw a circular Stock-Pixel-17 adaptive app icon, preferring a GPU `TextureId` if uploaded.
pub fn draw_adaptive_app_icon(
    canvas: &mut Canvas,
    rect: Rect,
    app: &AppEntry,
    textures: &HashMap<String, TextureId>,
    scheme: &M3ColorScheme,
) {
    let d = rect.w.min(rect.h);
    if d <= 2.0 {
        return;
    }
    let cx = rect.x + rect.w * 0.5;
    let cy = rect.y + rect.h * 0.5;
    let r = d * 0.5;
    let box_r = Rect::new(cx - r, cy - r, d, d);

    let tex = textures
        .get(&app.package)
        .copied()
        .or_else(|| app.icon_key.as_ref().and_then(|k| textures.get(k).copied()));
    if let Some(tex_id) = tex {
        canvas.draw_image(box_r, tex_id, [r; 4], Rgba::rgb(255, 255, 255));
    } else {
        draw_fallback_vector_icon(canvas, cx, cy, r, app, scheme);
    }

    // Notification badge dot top-right (matches Play Store dot in 02_homescreen & 03_app_drawer)
    if app.badge_count > 0 && d >= 28.0 {
        let br = (d * 0.125).clamp(4.5, 7.5);
        let bx = cx + r * 0.68;
        let by = cy - r * 0.68;
        canvas.fill_circle(bx, by, br + 1.0, Rgba::from_rgba(0, 0, 0, 65));
        canvas.fill_circle(bx, by, br, BADGE_LIME);
    }
}

/// Draw a compact 2×2 circular folder preview icon for the Homescreen.
pub(crate) fn draw_folder_preview_icon(
    canvas: &mut Canvas,
    rect: Rect,
    folder: &FolderEntry,
    state: &SystemState,
    textures: &HashMap<String, TextureId>,
    lp: &LauncherPalette,
    scheme: &M3ColorScheme,
) {
    let d = rect.w.min(rect.h);
    let cx = rect.x + rect.w * 0.5;
    let cy = rect.y + rect.h * 0.5;
    let r = d * 0.5;
    let circle_r = Rect::new(cx - r, cy - r, d, d);

    canvas.fill_rounded_rect(circle_r, [r; 4], lp.folder_closed_bg);
    canvas.stroke_rounded_rect(circle_r, [r; 4], 1.0, lp.folder_closed_rim);

    let mini = d * 0.34;
    let gap = d * 0.08;
    let start_x = cx - mini - gap * 0.5;
    let start_y = cy - mini - gap * 0.5;
    for (i, pkg) in folder.apps.iter().take(4).enumerate() {
        let col = (i % 2) as f32;
        let row = (i / 2) as f32;
        let mr = Rect::new(
            start_x + col * (mini + gap),
            start_y + row * (mini + gap),
            mini,
            mini,
        );
        let fallback_app = AppEntry {
            package: pkg.clone(),
            label: pkg.clone(),
            pinned: false,
            icon_key: None,
            icon_path: None,
            icon_color: None,
            badge_count: 0,
        };
        let app = state
            .apps
            .iter()
            .find(|a| &a.package == pkg)
            .unwrap_or(&fallback_app);
        // Suppress mini-badges inside folder preview
        let mut preview_app = app.clone();
        preview_app.badge_count = 0;
        draw_adaptive_app_icon(canvas, mr, &preview_app, textures, scheme);
    }
}

/// Draw a clean OS Search Pill (Material magnifying glass + placeholder + clear button)
/// used at the top of the App Drawer.
#[allow(clippy::too_many_arguments)]
pub(crate) fn draw_os_search_pill(
    canvas: &mut Canvas,
    rect: Rect,
    query: &str,
    placeholder: &str,
    bg_color: Rgba,
    lp: &LauncherPalette,
    tap_action: HitAction,
    clear_action: Option<HitAction>,
    hits: &mut Vec<HitRegion>,
) {
    let rad = rect.h * 0.5;
    canvas.fill_rounded_rect(rect, [rad; 4], bg_color);
    canvas.stroke_rounded_rect(rect, [rad; 4], 0.8, Rgba::from_rgba(255, 255, 255, 20));
    hits.push(HitRegion {
        rect,
        action: tap_action,
    });

    let icon_sz = (rect.h * 0.40).clamp(18.0, 22.0);
    let cy = rect.y + rect.h * 0.5;
    draw_icon(
        canvas,
        CarbonIcon::Search,
        rect.x + 18.0,
        cy - icon_sz * 0.5,
        icon_sz,
        lp.drawer_fg_muted,
    );

    let mut rx = rect.x + rect.w - 18.0;
    if !query.is_empty() {
        let cr = Rect::new(
            rx - icon_sz - 6.0,
            rect.y + 4.0,
            icon_sz + 12.0,
            rect.h - 8.0,
        );
        draw_icon(
            canvas,
            CarbonIcon::Close,
            rx - icon_sz,
            cy - icon_sz * 0.5,
            icon_sz,
            lp.drawer_fg_muted,
        );
        if let Some(act) = clear_action {
            hits.push(HitRegion {
                rect: cr,
                action: act,
            });
        }
        rx -= icon_sz + 12.0;
    }

    let text_x = rect.x + 18.0 + icon_sz + 14.0;
    let text_w = (rx - text_x - 8.0).max(24.0);
    if !query.is_empty() {
        canvas.draw_text(
            Rect::new(text_x, rect.y, text_w, rect.h),
            truncate_to_width(query, FontFace::PlexSansRegular, 15.5, text_w),
            FontFace::PlexSansRegular,
            15.5,
            lp.drawer_fg,
            TextAlign::Left,
        );
    } else if !placeholder.is_empty() {
        canvas.draw_text(
            Rect::new(text_x, rect.y, text_w, rect.h),
            placeholder,
            FontFace::PlexSansRegular,
            15.5,
            lp.qsb_hint,
            TextAlign::Left,
        );
    }
}

/// Draw the Pixel Search Pill (QSB) used on legacy Homescreen reference layout.
#[allow(clippy::too_many_arguments)]
pub(crate) fn draw_qsb_pill(
    canvas: &mut Canvas,
    rect: Rect,
    query: &str,
    placeholder: &str,
    show_ai_shortcut: bool,
    bg_color: Rgba,
    lp: &LauncherPalette,
    tap_action: HitAction,
    clear_action: Option<HitAction>,
    hits: &mut Vec<HitRegion>,
) {
    let rad = rect.h * 0.5;
    canvas.fill_rounded_rect(rect, [rad; 4], bg_color);

    // Subtle top rim highlight for glass polish
    canvas.stroke_rounded_rect(rect, [rad; 4], 0.8, Rgba::from_rgba(255, 255, 255, 20));

    hits.push(HitRegion {
        rect,
        action: tap_action,
    });

    // Colorful 'G' emblem on left
    let g_sz = (rect.h * 0.52).clamp(18.0, 26.0);
    let g_cx = rect.x + rect.h * 0.52;
    let g_cy = rect.y + rect.h * 0.5;
    draw_google_g_emblem(canvas, g_cx, g_cy, g_sz * 0.5, bg_color);

    // Right icons
    let icon_sz = (rect.h * 0.42).clamp(18.0, 22.0);
    let mut rx = rect.x + rect.w - rect.h * 0.36;
    if !query.is_empty() {
        let cr = Rect::new(
            rx - icon_sz - 6.0,
            rect.y + 4.0,
            icon_sz + 12.0,
            rect.h - 8.0,
        );
        draw_icon(
            canvas,
            CarbonIcon::Close,
            rx - icon_sz,
            g_cy - icon_sz * 0.5,
            icon_sz,
            lp.qsb_icon,
        );
        if let Some(act) = clear_action {
            hits.push(HitRegion {
                rect: cr,
                action: act,
            });
        }
        rx -= icon_sz + 16.0;
    } else {
        rx -= icon_sz;
        draw_icon(
            canvas,
            CarbonIcon::Lens,
            rx,
            g_cy - icon_sz * 0.5,
            icon_sz,
            lp.qsb_icon,
        );
        rx -= icon_sz + 24.0;
        draw_icon(
            canvas,
            CarbonIcon::Mic,
            rx,
            g_cy - icon_sz * 0.5,
            icon_sz,
            lp.qsb_icon,
        );
        if show_ai_shortcut {
            rx -= icon_sz + 24.0;
            draw_icon(
                canvas,
                CarbonIcon::SparkleSearch,
                rx,
                g_cy - icon_sz * 0.5,
                icon_sz,
                lp.qsb_icon,
            );
        }
    }

    // Query or placeholder text
    let text_x = rect.x + rect.h * 0.98;
    let text_w = (rx - text_x - 8.0).max(24.0);
    if !query.is_empty() {
        canvas.draw_text(
            Rect::new(text_x, rect.y, text_w, rect.h),
            truncate_to_width(query, FontFace::PlexSansRegular, 15.5, text_w),
            FontFace::PlexSansRegular,
            15.5,
            lp.drawer_fg,
            TextAlign::Left,
        );
    } else if !placeholder.is_empty() {
        canvas.draw_text(
            Rect::new(text_x, rect.y, text_w, rect.h),
            placeholder,
            FontFace::PlexSansRegular,
            15.5,
            lp.qsb_hint,
            TextAlign::Left,
        );
    }
}

/// Crisp 4-color circular 'G' mark rendered without outer halo artifacts over translucent pills.
pub fn draw_google_g_emblem(canvas: &mut Canvas, cx: f32, cy: f32, r: f32, cutout_bg: Rgba) {
    let sw = r * 0.38;
    // Exact circular quadrant decomposition matching radius `r` so zero corners protrude.
    canvas.fill_rounded_rect(Rect::new(cx - r, cy - r, r, r), [r, 0.0, 0.0, 0.0], G_RED);
    canvas.fill_rounded_rect(
        Rect::new(cx, cy - r, r * 0.72, sw),
        [0.0, sw * 0.5, sw * 0.5, 0.0],
        G_RED,
    );
    canvas.fill_rounded_rect(
        Rect::new(cx - r, cy - r * 0.35, sw, r * 0.7),
        [sw * 0.3, 0.0, 0.0, sw * 0.3],
        G_YELLOW,
    );
    canvas.fill_rounded_rect(Rect::new(cx - r, cy, r, r), [0.0, 0.0, 0.0, r], G_GREEN);
    canvas.fill_rounded_rect(Rect::new(cx, cy, r, r), [0.0, 0.0, r, 0.0], G_BLUE);
    // Inner circular cutout
    let inner_r = (r - sw).max(1.0);
    canvas.fill_circle(cx, cy, inner_r, cutout_bg);
    // Open upper-right mouth
    canvas.fill_rect(
        Rect::new(
            cx + inner_r * 0.25,
            cy - inner_r - sw * 0.2,
            r,
            inner_r + sw * 0.2 - sw * 0.35,
        ),
        cutout_bg,
    );
    // Crisp blue horizontal crossbar
    canvas.fill_rounded_rect(
        Rect::new(cx + r * 0.02, cy - sw * 0.44, r * 0.96, sw * 0.88),
        [0.0, sw * 0.25, sw * 0.25, 0.0],
        G_BLUE,
    );
}

fn draw_fallback_vector_icon(
    canvas: &mut Canvas,
    cx: f32,
    cy: f32,
    r: f32,
    app: &AppEntry,
    _scheme: &M3ColorScheme,
) {
    let key = app.label.to_ascii_lowercase();
    let white = Rgba::rgb(255, 255, 255);
    let soft_bg = Rgba::from_rgb_hex(app.icon_color.unwrap_or(0x4285F4));
    let s = r * 2.0 / 58.0; // scale relative to 58dp reference icon

    match key.as_str() {
        "play store" => {
            canvas.fill_circle(cx, cy, r, white);
            let left = cx - 10.5 * s;
            let top = cy - 12.5 * s;
            let h = 25.0 * s;
            canvas.fill_rounded_rect(Rect::new(left, top, 11.0 * s, h), [2.5 * s; 4], G_BLUE);
            canvas.fill_circle(cx - 2.0 * s, cy - 5.5 * s, 6.2 * s, G_GREEN);
            canvas.fill_circle(cx - 2.0 * s, cy + 5.5 * s, 6.2 * s, G_RED);
            canvas.fill_circle(cx + 6.5 * s, cy, 5.2 * s, G_YELLOW);
        }
        "gmail" => {
            canvas.fill_circle(cx, cy, r, white);
            let w = 28.0 * s;
            let h = 20.0 * s;
            let x0 = cx - w * 0.5;
            let y0 = cy - h * 0.5;
            let t = 5.4 * s;
            canvas.fill_rounded_rect(Rect::new(x0, y0, t, h), [2.0 * s; 4], G_BLUE);
            canvas.fill_rounded_rect(Rect::new(x0 + w - t, y0, t, h), [2.0 * s; 4], G_GREEN);
            canvas.stroke_line(x0 + t * 0.5, y0 + t * 0.5, cx, cy + 1.5 * s, t, G_RED);
            canvas.stroke_line(
                x0 + w - t * 0.5,
                y0 + t * 0.5,
                cx,
                cy + 1.5 * s,
                t,
                G_YELLOW,
            );
        }
        "photos" => {
            canvas.fill_circle(cx, cy, r, white);
            let pr = 8.2 * s;
            canvas.fill_rounded_rect(
                Rect::new(cx - pr * 1.15, cy - pr * 1.15, pr * 1.15, pr * 1.15),
                [pr * 0.6, pr * 0.6, 0.0, pr * 0.6],
                G_YELLOW,
            );
            canvas.fill_rounded_rect(
                Rect::new(cx, cy - pr * 1.15, pr * 1.15, pr * 1.15),
                [pr * 0.6, pr * 0.6, pr * 0.6, 0.0],
                G_RED,
            );
            canvas.fill_rounded_rect(
                Rect::new(cx, cy, pr * 1.15, pr * 1.15),
                [0.0, pr * 0.6, pr * 0.6, pr * 0.6],
                G_BLUE,
            );
            canvas.fill_rounded_rect(
                Rect::new(cx - pr * 1.15, cy, pr * 1.15, pr * 1.15),
                [pr * 0.6, 0.0, pr * 0.6, pr * 0.6],
                G_GREEN,
            );
        }
        "youtube" => {
            canvas.fill_circle(cx, cy, r, white);
            let w = 31.0 * s;
            let h = 21.5 * s;
            canvas.fill_rounded_rect(
                Rect::new(cx - w * 0.5, cy - h * 0.5, w, h),
                [5.5 * s; 4],
                Rgba::from_rgb_hex(0xFF0000),
            );
            draw_icon(
                canvas,
                CarbonIcon::Play,
                cx - 5.5 * s,
                cy - 6.0 * s,
                12.0 * s,
                white,
            );
        }
        "yt music" => {
            canvas.fill_circle(cx, cy, r, Rgba::from_rgb_hex(0xFF0000));
            canvas.stroke_circle(cx, cy, 13.0 * s, 2.2 * s, white);
            draw_icon(
                canvas,
                CarbonIcon::Play,
                cx - 5.5 * s,
                cy - 6.5 * s,
                13.0 * s,
                white,
            );
        }
        "phone" | "dialer" => {
            canvas.fill_circle(cx, cy, r, white);
            draw_icon(
                canvas,
                CarbonIcon::Phone,
                cx - 13.5 * s,
                cy - 13.5 * s,
                27.0 * s,
                Rgba::from_rgb_hex(0x1A73E8),
            );
        }
        "messages" => {
            canvas.fill_circle(cx, cy, r, white);
            let br = Rect::new(cx - 14.0 * s, cy - 11.5 * s, 28.0 * s, 20.0 * s);
            canvas.fill_rounded_rect(br, [10.0 * s; 4], Rgba::from_rgb_hex(0x3B82F6));
            canvas.fill_rounded_rect(
                Rect::new(cx - 9.0 * s, cy - 6.0 * s, 22.0 * s, 14.0 * s),
                [7.0 * s; 4],
                Rgba::from_rgb_hex(0x1D4ED8),
            );
            canvas.fill_rounded_rect(
                Rect::new(cx - 10.0 * s, cy + 5.5 * s, 8.0 * s, 6.5 * s),
                [1.5 * s; 4],
                Rgba::from_rgb_hex(0x3B82F6),
            );
        }
        "chrome" | "browser" => {
            // Pure circular outer mask with zero protruding quadrant corners
            canvas.fill_circle(cx, cy, r, white);
            let ring_r = r * 0.74;
            let ring_w = r * 0.50;
            let mut arc_span = |a0: f32, a1: f32, col: Rgba| {
                let steps = 16usize;
                let mut pts = Vec::with_capacity(steps + 1);
                for i in 0..=steps {
                    let a = (a0 + (a1 - a0) * (i as f32 / steps as f32)).to_radians();
                    pts.push((cx + ring_r * a.cos(), cy + ring_r * a.sin()));
                }
                canvas.stroke_polyline(&pts, false, ring_w, col);
            };
            arc_span(-150.0, -30.0, G_RED);
            arc_span(-30.0, 90.0, G_YELLOW);
            arc_span(90.0, 210.0, G_GREEN);
            canvas.fill_circle(cx, cy, r * 0.48, white);
            canvas.fill_circle(cx, cy, r * 0.36, G_BLUE);
        }
        "camera" => {
            canvas.fill_circle(cx, cy, r, white);
            let body = Rect::new(cx - 16.0 * s, cy - 10.5 * s, 32.0 * s, 22.0 * s);
            canvas.fill_rounded_rect(body, [4.5 * s; 4], Rgba::from_rgb_hex(0x3C4043));
            canvas.fill_rounded_rect(
                Rect::new(cx - 6.5 * s, cy - 14.0 * s, 13.0 * s, 5.5 * s),
                [2.0 * s; 4],
                Rgba::from_rgb_hex(0x3C4043),
            );
            canvas.fill_circle(cx, cy + 0.5 * s, 7.2 * s, Rgba::from_rgb_hex(0x8AB4F8));
            canvas.fill_circle(cx, cy + 0.5 * s, 4.4 * s, Rgba::from_rgb_hex(0x4285F4));
        }
        "calculator" => {
            // Pure circular mask with clean inner operator accents (zero squircle/quadrant seams)
            canvas.fill_circle(cx, cy, r, Rgba::from_rgb_hex(0x2D3035));
            canvas.fill_circle(cx + 9.5 * s, cy + 9.5 * s, 9.2 * s, G_BLUE);
            for (lx, ly, sym) in [
                (cx - 9.5 * s, cy - 9.5 * s, "+"),
                (cx + 9.5 * s, cy - 9.5 * s, "−"),
                (cx - 9.5 * s, cy + 9.5 * s, "×"),
                (cx + 9.5 * s, cy + 9.5 * s, "="),
            ] {
                canvas.draw_text(
                    Rect::new(lx - 8.0 * s, ly - 8.0 * s, 16.0 * s, 16.0 * s),
                    sym,
                    FontFace::PlexSansMedium,
                    (13.0 * s).max(8.0),
                    white,
                    TextAlign::Center,
                );
            }
        }
        "calendar" => {
            canvas.fill_circle(cx, cy, r, white);
            let fr = Rect::new(cx - 13.5 * s, cy - 13.5 * s, 27.0 * s, 27.0 * s);
            canvas.fill_rounded_rect(fr, [5.0 * s; 4], G_BLUE);
            canvas.fill_rounded_rect(
                Rect::new(cx - 8.5 * s, cy - 8.5 * s, 17.0 * s, 17.0 * s),
                [2.0 * s; 4],
                white,
            );
            canvas.fill_rect(
                Rect::new(cx - 13.5 * s, cy + 8.0 * s, 18.0 * s, 5.5 * s),
                G_GREEN,
            );
            canvas.fill_rect(
                Rect::new(cx + 4.5 * s, cy + 8.0 * s, 9.0 * s, 5.5 * s),
                G_RED,
            );
            if r >= 14.0 {
                canvas.draw_text(
                    Rect::new(cx - 9.0 * s, cy - 9.0 * s, 18.0 * s, 18.0 * s),
                    "25",
                    FontFace::PlexSansMedium,
                    (12.0 * s).max(7.0),
                    G_BLUE,
                    TextAlign::Center,
                );
            }
        }
        "clock" => {
            canvas.fill_circle(cx, cy, r, white);
            canvas.fill_circle(cx, cy, 17.5 * s, Rgba::from_rgb_hex(0x4E6EF2));
            canvas.stroke_line(cx, cy, cx, cy - 9.0 * s, 2.6 * s, white);
            canvas.stroke_line(
                cx,
                cy,
                cx + 8.0 * s,
                cy - 4.0 * s,
                2.6 * s,
                Rgba::from_rgb_hex(0x1E2650),
            );
            canvas.fill_circle(cx, cy, 2.6 * s, white);
        }
        "contacts" => {
            canvas.fill_circle(cx, cy, r, white);
            let c = Rgba::from_rgb_hex(0x1A73E8);
            canvas.fill_circle(cx, cy - 6.5 * s, 6.2 * s, c);
            canvas.fill_rounded_rect(
                Rect::new(cx - 11.5 * s, cy + 1.5 * s, 23.0 * s, 13.0 * s),
                [7.0 * s, 7.0 * s, 4.0 * s, 4.0 * s],
                c,
            );
        }
        "drive" => {
            canvas.fill_circle(cx, cy, r, white);
            canvas.fill_rounded_rect(
                Rect::new(cx - 12.0 * s, cy + 3.0 * s, 24.0 * s, 8.5 * s),
                [4.0 * s; 4],
                G_BLUE,
            );
            canvas.fill_rounded_rect(
                Rect::new(cx - 13.0 * s, cy - 9.0 * s, 11.5 * s, 18.0 * s),
                [5.0 * s; 4],
                G_GREEN,
            );
            canvas.fill_rounded_rect(
                Rect::new(cx - 1.5 * s, cy - 11.0 * s, 14.0 * s, 18.0 * s),
                [6.0 * s; 4],
                G_YELLOW,
            );
        }
        "files" => {
            canvas.fill_circle(cx, cy, r, white);
            canvas.fill_rounded_rect(
                Rect::new(cx - 14.0 * s, cy - 10.5 * s, 28.0 * s, 22.0 * s),
                [4.0 * s; 4],
                G_BLUE,
            );
            canvas.fill_rounded_rect(
                Rect::new(cx - 14.0 * s, cy - 10.5 * s, 11.0 * s, 10.5 * s),
                [3.0 * s, 0.0, 4.0 * s, 0.0],
                G_GREEN,
            );
            canvas.fill_rounded_rect(
                Rect::new(cx - 12.0 * s, cy - 8.5 * s, 7.5 * s, 7.0 * s),
                [2.0 * s; 4],
                G_YELLOW,
            );
        }
        "google" => {
            canvas.fill_circle(cx, cy, r, white);
            draw_google_g_emblem(canvas, cx, cy, 16.5 * s, white);
        }
        "google tv" => {
            canvas.fill_circle(cx, cy, r, white);
            let fr = Rect::new(cx - 14.5 * s, cy - 10.5 * s, 29.0 * s, 21.0 * s);
            canvas.stroke_rounded_rect(fr, [4.5 * s; 4], 4.0 * s, G_BLUE);
            canvas.fill_rect(
                Rect::new(cx - 14.5 * s, cy - 10.5 * s, 15.0 * s, 4.0 * s),
                G_GREEN,
            );
            canvas.fill_rect(
                Rect::new(cx + 0.5 * s, cy - 10.5 * s, 14.0 * s, 4.0 * s),
                G_YELLOW,
            );
            canvas.fill_rect(
                Rect::new(cx + 10.5 * s, cy - 6.5 * s, 4.0 * s, 13.0 * s),
                G_RED,
            );
        }
        "maps" => {
            canvas.fill_circle(cx, cy, r, white);
            canvas.fill_circle(cx, cy - 3.5 * s, 11.5 * s, G_GREEN);
            canvas.fill_circle(cx, cy - 5.5 * s, 9.0 * s, G_RED);
            canvas.fill_rounded_rect(
                Rect::new(cx - 6.0 * s, cy + 4.0 * s, 12.0 * s, 11.5 * s),
                [2.0 * s, 2.0 * s, 6.0 * s, 6.0 * s],
                G_YELLOW,
            );
            canvas.fill_circle(cx, cy - 3.5 * s, 6.0 * s, white);
            canvas.fill_circle(cx + 3.0 * s, cy - 6.0 * s, 3.0 * s, G_BLUE);
        }
        "my pixel" => {
            canvas.fill_circle(cx, cy, r, white);
            canvas.fill_rounded_rect(
                Rect::new(cx - 10.5 * s, cy - 16.0 * s, 21.0 * s, 32.0 * s),
                [4.0 * s; 4],
                Rgba::from_rgb_hex(0x3B5BDB),
            );
            canvas.fill_rounded_rect(
                Rect::new(cx - 10.5 * s, cy - 9.5 * s, 21.0 * s, 4.5 * s),
                [2.0 * s; 4],
                Rgba::from_rgb_hex(0x1E2650),
            );
        }
        "now playing" => {
            canvas.fill_circle(cx, cy, r, white);
            canvas.fill_circle(cx - 6.0 * s, cy + 6.5 * s, 6.5 * s, G_BLUE);
            canvas.fill_rounded_rect(
                Rect::new(cx - 1.5 * s, cy - 12.5 * s, 4.5 * s, 19.0 * s),
                [2.2 * s; 4],
                G_BLUE,
            );
            canvas.fill_rounded_rect(
                Rect::new(cx + 5.5 * s, cy - 8.5 * s, 4.5 * s, 12.5 * s),
                [2.2 * s; 4],
                Rgba::from_rgb_hex(0x8AB4F8),
            );
        }
        "recorder" => {
            canvas.fill_circle(cx, cy, r, Rgba::from_rgb_hex(0xD93025));
            for (dx, hh) in [
                (-12.0, 6.0),
                (-7.0, 14.0),
                (-2.0, 22.0),
                (3.0, 16.0),
                (8.0, 20.0),
                (13.0, 8.0),
            ] {
                canvas.fill_rounded_rect(
                    Rect::new(cx + dx * s - 1.2 * s, cy - hh * 0.5 * s, 2.4 * s, hh * s),
                    [1.2 * s; 4],
                    white,
                );
            }
        }
        "safety" => {
            canvas.fill_circle(cx, cy, r, white);
            canvas.fill_rounded_rect(
                Rect::new(cx - 3.5 * s, cy - 15.0 * s, 7.0 * s, 30.0 * s),
                [3.5 * s; 4],
                G_RED,
            );
            canvas.fill_rounded_rect(
                Rect::new(cx - 14.0 * s, cy - 3.5 * s, 28.0 * s, 7.0 * s),
                [3.5 * s; 4],
                G_BLUE,
            );
        }
        "settings" => {
            canvas.fill_circle(cx, cy, r, white);
            draw_icon(
                canvas,
                CarbonIcon::Gear,
                cx - 16.5 * s,
                cy - 16.5 * s,
                33.0 * s,
                Rgba::from_rgb_hex(0x5E7CE2),
            );
        }
        "weather" => {
            canvas.fill_circle(cx, cy, r, G_BLUE);
            canvas.fill_circle(cx - 3.0 * s, cy - 2.0 * s, 12.5 * s, G_YELLOW);
            canvas.fill_rounded_rect(
                Rect::new(cx - 2.0 * s, cy + 1.0 * s, 19.0 * s, 12.0 * s),
                [6.0 * s; 4],
                white,
            );
        }
        _ => {
            // Crisp colored monogram disc fallback for unknown apps
            canvas.fill_circle(cx, cy, r, soft_bg);
            let ch = app
                .label
                .chars()
                .next()
                .unwrap_or('?')
                .to_ascii_uppercase()
                .to_string();
            canvas.draw_text(
                Rect::new(cx - r, cy - r, r * 2.0, r * 2.0),
                ch,
                FontFace::PlexSansMedium,
                (r * 0.92).max(10.0),
                white,
                TextAlign::Center,
            );
        }
    }
}
