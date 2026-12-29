//! Stock Pixel Android 17 App Drawer (`03_app_drawer.png` / `03_app_drawer.xml`).
//!
//! Uses `30dp` Dual-Kawase blur sheet with `28dp` top corners, recessed search pill
//! with live filtering (name or package), predicted apps row, `"All apps"` divider,
//! 4-column alphabetical grid, overscroll damping, and right-edge fast-scroll thumb.

use dios_ipc::{AppEntry, SystemState};
use dios_tokens::{
    BlurTokens, FontFace, M3ColorScheme, M3ERadii, Palette, Pixel17Display, Rect, truncate_to_width,
};
use dios_widgets::{Canvas, TextAlign};

use super::icons::{draw_adaptive_app_icon, draw_os_search_pill};
use super::{LauncherPalette, LauncherState, eval_thumb_calc, launcher_scale};
use crate::layouts::LayoutMetrics;
use crate::{HitAction, HitRegion};

/// Filter and sort apps matching the drawer search query (label OR package, case-insensitive).
pub fn filtered_drawer_apps<'a>(state: &'a SystemState, search_query: &str) -> Vec<&'a AppEntry> {
    let trimmed = search_query.trim();
    let is_special = trimmed.starts_with('=') || trimmed.starts_with('>');
    let q = if is_special {
        String::new()
    } else {
        trimmed.to_ascii_lowercase()
    };
    let mut apps: Vec<&AppEntry> = state
        .apps
        .iter()
        .filter(|a| {
            q.is_empty()
                || a.label.to_ascii_lowercase().contains(&q)
                || a.package.to_ascii_lowercase().contains(&q)
        })
        .collect();
    apps.sort_by(|a, b| {
        a.label
            .to_ascii_lowercase()
            .cmp(&b.label.to_ascii_lowercase())
    });
    apps
}

#[allow(clippy::too_many_arguments)]
pub fn render_app_drawer(
    canvas: &mut Canvas,
    _pal: &Palette,
    metrics: &LayoutMetrics,
    state: &SystemState,
    launcher: &mut LauncherState,
    search_query: &str,
    scheme: &M3ColorScheme,
    hits: &mut Vec<HitRegion>,
) {
    let frac = launcher.drawer_fraction();
    if frac <= 0.01 {
        return;
    }

    let vp = metrics.viewport;
    let (sx, sy) = launcher_scale(vp);
    let lp = LauncherPalette::from_scheme(scheme);

    // Subtle veil behind sheet top corners under the 41.14dp status bar
    canvas.fill_rect(vp, lp.drawer_top_scrim.with_alpha_f32(frac));

    let top_inset = Pixel17Display::STATUS_BAR_INSET_DP;
    let sheet_top = vp.y + top_inset + (1.0 - frac) * (vp.h - top_inset);
    let sheet_rect = Rect::new(vp.x, sheet_top, vp.w, (vp.y + vp.h - sheet_top).max(0.0));
    let top_r = M3ERadii::DRAWER_SHEET_TOP;

    // 30dp Dual-Kawase blur sheet
    canvas.backdrop_blur_layered(
        sheet_rect,
        [top_r, top_r, 0.0, 0.0],
        BlurTokens::DEPTH_BLUR_ENHANCED_DP * frac,
        lp.drawer_blur_tint_1.with_alpha_f32(frac),
        lp.drawer_blur_tint_2.with_alpha_f32(frac),
    );

    // Absorb background taps inside the sheet so they don't fall through to Homescreen
    hits.push(HitRegion {
        rect: sheet_rect,
        action: HitAction::NoOp,
    });

    // Clip all drawer chrome strictly inside the rising sheet and fade in over 0.12..0.55
    let content_alpha = ((frac - 0.12) / 0.43).clamp(0.0, 1.0);
    if content_alpha <= 0.01 {
        return;
    }
    canvas.push_clip(sheet_rect);

    // Centered drag handle pill (32×4dp matching 03_app_drawer.xml: y=57.1dp -> +16dp from sheet_top)
    let handle_w = 32.0;
    let handle_h = 4.0;
    canvas.fill_rounded_rect(
        Rect::new(
            vp.x + (vp.w - handle_w) * 0.5,
            sheet_top + 16.0,
            handle_w,
            handle_h,
        ),
        [2.0; 4],
        lp.drawer_handle.with_alpha_f32(content_alpha),
    );

    // Search bar pill (`all_apps_search_bar_field_height = 48dp`, top padding `36dp`)
    let search_w = (352.0 * sx).min(vp.w - 32.0);
    let search_h = 48.0;
    let search_rect = Rect::new(
        vp.x + (vp.w - search_w) * 0.5,
        sheet_top + 36.0,
        search_w,
        search_h,
    );
    draw_os_search_pill(
        canvas,
        search_rect,
        search_query,
        "Search apps",
        lp.drawer_search_bg.with_alpha_f32(content_alpha),
        &lp,
        HitAction::FocusAppSearch,
        Some(HitAction::ClearAppSearch),
        hits,
    );

    let trimmed = search_query.trim();
    let is_calc = trimmed.starts_with('=');
    let is_cmd = trimmed.starts_with('>');
    let apps = filtered_drawer_apps(state, search_query);

    // `all_apps_header_bottom_padding = 14dp`
    let list_top = sheet_top + 36.0 + search_h + 14.0;
    let list_rect = Rect::new(vp.x, list_top, vp.w, (vp.y + vp.h - list_top).max(60.0));
    canvas.push_clip(list_rect);

    let scroll_y = launcher.drawer_scroll_y;
    let overscroll = launcher.drawer_overscroll.value;
    let mut cursor_y = list_top - scroll_y + overscroll;

    // Optional Thumb-CLI / Calc banner (kept completely invisible during default Pixel 17 browsing)
    if is_calc {
        let banner = Rect::new(vp.x + 16.0, cursor_y + 8.0, vp.w - 32.0, 44.0);
        canvas.fill_rounded_rect(banner, [16.0; 4], scheme.surface_container_high);
        let res_str = match eval_thumb_calc(&trimmed[1..]) {
            Some(val) => format!("Ergebnis = {val:.4}")
                .trim_end_matches('0')
                .trim_end_matches('.')
                .to_string(),
            None => "Rechner: Ausdruck eingeben (z. B. =128*4)".to_string(),
        };
        canvas.draw_text(
            banner.inset(10.0),
            res_str,
            FontFace::PlexMonoRegular,
            14.0,
            scheme.primary,
            TextAlign::Left,
        );
        cursor_y += 60.0;
    } else if is_cmd {
        let banner = Rect::new(vp.x + 16.0, cursor_y + 8.0, vp.w - 32.0, 44.0);
        canvas.fill_rounded_rect(banner, [16.0; 4], scheme.surface_container_high);
        canvas.draw_text(
            banner.inset(10.0),
            format!("Run [Enter]: {trimmed} (>hz · >bt · >wifi · >torch)"),
            FontFace::PlexMonoRegular,
            12.0,
            scheme.primary,
            TextAlign::Left,
        );
        cursor_y += 60.0;
    }

    let side_pad = 11.4 * sx;
    let cols = if metrics.is_master_detail { 6 } else { 4 };
    let cell_w = (vp.w - side_pad * 2.0) / cols as f32;
    let cell_h = 104.4 * sy.min(1.15);
    let base_icon = if vp.w >= 406.0 { 56.0 } else { 54.0 };
    let icon_sz = (base_icon * sx.min(1.18)).max(44.0);

    // Predicted apps row + "All apps" divider (exact match to 03_app_drawer.xml when query empty)
    if trimmed.is_empty() && !state.launcher.predicted_apps.is_empty() {
        let pred_y = cursor_y + 10.0;
        for (i, pkg) in state.launcher.predicted_apps.iter().take(cols).enumerate() {
            if let Some(app) = state.apps.iter().find(|a| &a.package == pkg) {
                let x = vp.x + side_pad + i as f32 * cell_w;
                let cell = Rect::new(x, pred_y, cell_w, 102.0);
                let icon_r =
                    Rect::new(x + (cell_w - icon_sz) * 0.5, pred_y + 8.0, icon_sz, icon_sz);
                let label_r = Rect::new(x + 2.0, pred_y + 8.0 + icon_sz + 8.0, cell_w - 4.0, 20.0);
                draw_adaptive_app_icon(canvas, icon_r, app, &launcher.app_icon_textures, scheme);
                canvas.draw_text(
                    label_r,
                    truncate_to_width(&app.label, FontFace::PlexSansRegular, 13.0, label_r.w),
                    FontFace::PlexSansRegular,
                    13.0,
                    lp.drawer_fg,
                    TextAlign::Center,
                );
                if let Some(sorted_idx) = apps.iter().position(|a| a.package == app.package) {
                    hits.push(HitRegion {
                        rect: cell,
                        action: HitAction::LaunchAppIndex(sorted_idx),
                    });
                }
            }
        }
        cursor_y = pred_y + 108.0;

        // "All apps" centered section title (03_app_drawer.xml: h=43dp)
        canvas.draw_text(
            Rect::new(vp.x, cursor_y, vp.w, 42.0),
            "All apps",
            FontFace::PlexSansMedium,
            15.0,
            lp.drawer_fg,
            TextAlign::Center,
        );
        cursor_y += 44.0;
    } else {
        cursor_y += 10.0;
    }

    if apps.is_empty() {
        canvas.draw_text(
            Rect::new(vp.x + 24.0, cursor_y + 32.0, vp.w - 48.0, 28.0),
            format!("No apps matching \"{trimmed}\""),
            FontFace::PlexSansRegular,
            14.5,
            lp.drawer_fg_muted,
            TextAlign::Center,
        );
        launcher.drawer_max_scroll = 0.0;
    } else {
        let rows = apps.len().div_ceil(cols);
        let content_end = cursor_y + rows as f32 * cell_h + 24.0;
        let visible_end = list_rect.y + list_rect.h;
        let total_content_h = content_end - (list_top - scroll_y + overscroll);
        launcher.drawer_max_scroll = (total_content_h - list_rect.h).max(0.0);

        for (idx, app) in apps.iter().enumerate() {
            let col = idx % cols;
            let row = idx / cols;
            let x = vp.x + side_pad + col as f32 * cell_w;
            let y = cursor_y + row as f32 * cell_h;
            if y + cell_h < list_rect.y || y > visible_end {
                continue;
            }
            let cell = Rect::new(x, y, cell_w, cell_h);
            let icon_r = Rect::new(x + (cell_w - icon_sz) * 0.5, y + 8.0, icon_sz, icon_sz);
            let label_r = Rect::new(x + 2.0, y + 8.0 + icon_sz + 8.0, cell_w - 4.0, 20.0);

            draw_adaptive_app_icon(canvas, icon_r, app, &launcher.app_icon_textures, scheme);
            canvas.draw_text(
                label_r,
                truncate_to_width(&app.label, FontFace::PlexSansRegular, 13.0, label_r.w),
                FontFace::PlexSansRegular,
                13.0,
                lp.drawer_fg,
                TextAlign::Center,
            );
            hits.push(HitRegion {
                rect: cell,
                action: HitAction::LaunchAppIndex(idx),
            });
        }
    }

    canvas.pop_clip();

    // Right-edge fast-scroll thumb (matches peach/primary pill thumb in 03_app_drawer.png)
    let track_top = list_top + 14.0;
    let track_h = (list_rect.h - 42.0).max(80.0);
    let thumb_h = 54.0;
    let scroll_norm = if launcher.drawer_max_scroll > 1.0 {
        (launcher.drawer_scroll_y / launcher.drawer_max_scroll).clamp(0.0, 1.0)
    } else {
        0.0
    };
    let thumb_y = track_top + scroll_norm * (track_h - thumb_h).max(0.0);
    let thumb_rect = Rect::new(vp.x + vp.w - 7.5, thumb_y, 5.0, thumb_h);
    canvas.fill_rounded_rect(thumb_rect, [2.5; 4], scheme.primary.with_alpha_f32(frac));

    hits.push(HitRegion {
        rect: Rect::new(vp.x + vp.w - 28.0, track_top, 28.0, track_h),
        action: HitAction::FastScrollTrack,
    });

    // Alphabetical bubble when scrubbing fast-scroll track
    if let Some(ch) = launcher.fast_scroll_letter {
        let bubble = Rect::new(
            vp.x + vp.w - 74.0,
            (launcher.fast_scroll_y - 24.0).clamp(track_top, track_top + track_h - 48.0),
            48.0,
            48.0,
        );
        canvas.fill_rounded_rect(bubble, [24.0; 4], scheme.primary);
        canvas.draw_text(
            bubble,
            ch.to_string(),
            FontFace::PlexSansMedium,
            20.0,
            scheme.on_primary,
            TextAlign::Center,
        );
    }

    canvas.pop_clip();
}
