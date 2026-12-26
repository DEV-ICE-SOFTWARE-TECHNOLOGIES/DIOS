//! Stock Pixel Android 17 Recents / Overview (`07_recents.png` / `07_recents.xml`).
//!
//! `30dp` Dual-Kawase blurred backdrop, horizontal task carousel (`279.6×605.7dp` cards
//! with newest centered and older peeking on the left), floating app header chips,
//! swipe-up dismiss, `Clear all`, `Screenshot`/`Select` action pills, and empty state.

use dios_ipc::{AppEntry, RecentTaskInfo, SystemState};
use dios_tokens::{
    BlurTokens, FontFace, LauncherGeometry, M3ColorScheme, M3ERadii, Palette, Rect, Rgba,
    measure_text, truncate_to_width,
};
use dios_widgets::{Canvas, CarbonIcon, TextAlign, draw_icon};

use super::icons::draw_adaptive_app_icon;
use super::{LauncherPalette, LauncherState, RecentsState, launcher_scale};
use crate::layouts::LayoutMetrics;
use crate::{HitAction, HitRegion};

/// Build the effective task list from `launcher.recent_tasks`, falling back to `recent_apps`.
pub fn effective_recent_tasks(state: &SystemState) -> Vec<RecentTaskInfo> {
    if !state.launcher.recent_tasks.is_empty() {
        return state.launcher.recent_tasks.clone();
    }
    state
        .recent_apps
        .iter()
        .enumerate()
        .map(|(i, pkg)| {
            let app = state.apps.iter().find(|a| &a.package == pkg);
            RecentTaskInfo {
                task_id: (i as i32) + 1,
                package: pkg.clone(),
                label: app.map(|a| a.label.clone()).unwrap_or_else(|| pkg.clone()),
                snapshot_key: Some(pkg.clone()),
                accent_color: app.and_then(|a| a.icon_color),
            }
        })
        .collect()
}

#[allow(clippy::too_many_arguments)]
pub fn render_recents(
    canvas: &mut Canvas,
    _pal: &Palette,
    metrics: &LayoutMetrics,
    state: &SystemState,
    launcher: &LauncherState,
    recents: &mut RecentsState,
    scheme: &M3ColorScheme,
    hits: &mut Vec<HitRegion>,
) {
    let vp = metrics.viewport;
    let (sx, sy) = launcher_scale(vp);
    let lp = LauncherPalette::from_scheme(scheme);

    // 30dp Dual-Kawase blur backdrop over wallpaper
    canvas.backdrop_blur_layered(
        vp,
        [0.0; 4],
        BlurTokens::DEPTH_BLUR_ENHANCED_DP,
        lp.recents_blur_tint_1,
        lp.recents_blur_tint_2,
    );
    // Tap on blurred backdrop returns to Homescreen
    hits.push(HitRegion {
        rect: vp,
        action: HitAction::GoHomescreen,
    });

    let tasks = effective_recent_tasks(state);
    if tasks.is_empty() {
        canvas.draw_text(
            Rect::new(vp.x + 24.0, vp.y + vp.h * 0.44, vp.w - 48.0, 32.0),
            "No recent items",
            FontFace::PlexSansRegular,
            16.5,
            lp.recents_fg.with_alpha(200),
            TextAlign::Center,
        );
        return;
    }

    // Exact Pixel 17 card bounds (279.6×605.7dp @ y=103.2dp, gap=16dp)
    let card_w = (LauncherGeometry::RECENTS_SNAPSHOT_CARD_DP.0 * sx).min(vp.w - 96.0);
    let card_h = (LauncherGeometry::RECENTS_SNAPSHOT_CARD_DP.1 * sy).min(vp.h - 210.0);
    let card_y = vp.y + (LauncherGeometry::RECENTS_SNAPSHOT_ORIGIN_DP.1 * sy).min(110.0);
    let gap = 16.0 * sx;
    let stride = card_w + gap;
    recents.card_stride = stride;
    let center_x = vp.x + (vp.w - card_w) * 0.5;
    let card_r = M3ERadii::RECENTS_TASK;
    let scroll = recents.scroll_spring.value;

    // Carousel: index 0 centered at scroll=0, older tasks extend to the LEFT (matches 07_recents.png)
    for (idx, task) in tasks.iter().enumerate() {
        let base_x = center_x - (idx as f32 * stride - scroll);
        if base_x + card_w < vp.x - 24.0 || base_x > vp.x + vp.w + 24.0 {
            continue;
        }
        let dismiss_dy = if recents.dismiss_index == Some(idx) {
            recents.dismiss_offset_y.min(0.0)
        } else {
            0.0
        };
        let dismiss_alpha = (1.0 - dismiss_dy.abs() / (card_h * 0.65)).clamp(0.15, 1.0);
        let card = Rect::new(base_x, card_y + dismiss_dy, card_w, card_h);

        let app_meta = state
            .apps
            .iter()
            .find(|a| a.package == task.package)
            .cloned()
            .unwrap_or_else(|| AppEntry {
                package: task.package.clone(),
                label: task.label.clone(),
                pinned: false,
                icon_key: task.snapshot_key.clone(),
                icon_color: task.accent_color,
                badge_count: 0,
            });

        // Snapshot texture or rich Material 3 task preview card
        let snap_tex = launcher
            .snapshot_textures
            .get(&task.package)
            .copied()
            .or_else(|| {
                task.snapshot_key
                    .as_ref()
                    .and_then(|k| launcher.snapshot_textures.get(k).copied())
            });
        if let Some(tex_id) = snap_tex {
            canvas.draw_image(
                card,
                tex_id,
                [card_r; 4],
                Rgba::from_rgba(255, 255, 255, (dismiss_alpha * 255.0) as u8),
            );
        } else {
            draw_mock_task_preview(canvas, card, card_r, task, scheme, dismiss_alpha);
        }

        // Highlight outline if Select mode is active on the centered task
        if recents.select_mode && idx == recents.selected_index {
            canvas.stroke_rounded_rect(card, [card_r; 4], 2.5, scheme.primary);
        } else {
            canvas.stroke_rounded_rect(
                card,
                [card_r; 4],
                0.8,
                Rgba::from_rgba(255, 255, 255, (28.0 * dismiss_alpha) as u8),
            );
        }

        // Floating App Header Chip top-left inside task card (07_recents.xml: 164.2×52.2dp)
        let title_w = measure_text(&task.label, FontFace::PlexSansMedium, 14.5);
        let chip_w =
            (24.0 + 10.0 + title_w + 10.0 + 16.0 + 24.0).clamp(124.0, (card.w - 16.0).max(124.0));
        let chip = Rect::new(card.x + 6.0, card.y + 6.0, chip_w, 42.0);
        canvas.fill_rounded_rect(
            chip,
            [21.0; 4],
            lp.recents_chip_bg.with_alpha_f32(dismiss_alpha),
        );
        draw_adaptive_app_icon(
            canvas,
            Rect::new(chip.x + 10.0, chip.y + 9.0, 24.0, 24.0),
            &app_meta,
            &launcher.app_icon_textures,
            scheme,
        );
        canvas.draw_text(
            Rect::new(chip.x + 42.0, chip.y, chip.w - 72.0, chip.h),
            truncate_to_width(&task.label, FontFace::PlexSansMedium, 14.5, chip.w - 72.0),
            FontFace::PlexSansMedium,
            14.5,
            lp.recents_fg.with_alpha_f32(dismiss_alpha),
            TextAlign::Left,
        );
        draw_icon(
            canvas,
            CarbonIcon::ChevronDown,
            chip.x + chip.w - 28.0,
            chip.y + (chip.h - 14.0) * 0.5,
            14.0,
            lp.recents_fg.with_alpha_f32(dismiss_alpha * 0.9),
        );

        hits.push(HitRegion {
            rect: card,
            action: HitAction::OpenRecentIndex(idx),
        });
    }

    // "Clear all" pill at far-left end of carousel
    let clear_x = center_x - (tasks.len() as f32 * stride - scroll) + (card_w - 116.0) * 0.5;
    if clear_x + 116.0 > vp.x && clear_x < vp.x + vp.w {
        let clear_rect = Rect::new(clear_x, card_y + card_h * 0.5 - 24.0, 116.0, 48.0);
        canvas.fill_rounded_rect(clear_rect, [24.0; 4], lp.recents_action_bg);
        canvas.draw_text(
            clear_rect,
            "Clear all",
            FontFace::PlexSansMedium,
            14.0,
            lp.recents_fg,
            TextAlign::Center,
        );
        hits.push(HitRegion {
            rect: clear_rect,
            action: HitAction::ClearAllRecents,
        });
    }

    // Bottom Overview Action Pills (`Screenshot` 134.5×48, `Select` 101×48, gap 16dp)
    let action_y = (card_y + card_h + 24.0 * sy).min(vp.y + vp.h - 82.0);
    let shot_w = 134.5;
    let sel_w = 101.0;
    let btn_gap = 16.0;
    let row_x = vp.x + (vp.w - (shot_w + btn_gap + sel_w)) * 0.5;

    let shot_r = Rect::new(row_x, action_y, shot_w, 48.0);
    canvas.fill_rounded_rect(shot_r, [24.0; 4], lp.recents_action_bg);
    draw_icon(
        canvas,
        CarbonIcon::Screenshot,
        shot_r.x + 18.0,
        shot_r.y + 15.0,
        18.0,
        lp.recents_fg,
    );
    canvas.draw_text(
        Rect::new(shot_r.x + 42.0, shot_r.y, shot_r.w - 54.0, shot_r.h),
        "Screenshot",
        FontFace::PlexSansMedium,
        14.0,
        lp.recents_fg,
        TextAlign::Left,
    );
    hits.push(HitRegion {
        rect: shot_r,
        action: HitAction::RecentsScreenshot,
    });

    let sel_r = Rect::new(row_x + shot_w + btn_gap, action_y, sel_w, 48.0);
    let sel_bg = if recents.select_mode {
        scheme.primary
    } else {
        lp.recents_action_bg
    };
    let sel_fg = if recents.select_mode {
        scheme.on_primary
    } else {
        lp.recents_fg
    };
    canvas.fill_rounded_rect(sel_r, [24.0; 4], sel_bg);
    draw_icon(
        canvas,
        CarbonIcon::TextSelect,
        sel_r.x + 16.0,
        sel_r.y + 15.0,
        18.0,
        sel_fg,
    );
    canvas.draw_text(
        Rect::new(sel_r.x + 40.0, sel_r.y, sel_r.w - 50.0, sel_r.h),
        "Select",
        FontFace::PlexSansMedium,
        14.0,
        sel_fg,
        TextAlign::Left,
    );
    hits.push(HitRegion {
        rect: sel_r,
        action: HitAction::RecentsSelect,
    });
}

fn draw_mock_task_preview(
    canvas: &mut Canvas,
    card: Rect,
    card_r: f32,
    task: &RecentTaskInfo,
    scheme: &M3ColorScheme,
    alpha: f32,
) {
    let base_bg = if scheme.is_dark {
        Rgba::from_rgb_hex(0x16110B)
    } else {
        Rgba::from_rgb_hex(0xFBF6F0)
    };
    let sheet_bg = if scheme.is_dark {
        Rgba::from_rgb_hex(0x221A12)
    } else {
        Rgba::from_rgb_hex(0xEFE5DA)
    };
    let fg = scheme.on_surface.with_alpha_f32(alpha);
    let fg_muted = scheme.on_surface_variant.with_alpha_f32(alpha);

    canvas.fill_rounded_rect(card, [card_r; 4], base_bg.with_alpha_f32(alpha));

    let lower_label = task.label.to_ascii_lowercase();
    if lower_label.contains("message") {
        // Stylized Google Messages Welcome card matching 07_recents.png
        canvas.draw_text(
            Rect::new(card.x + 16.0, card.y + 52.0, card.w - 32.0, 22.0),
            "Google Messages",
            FontFace::PlexSansMedium,
            13.0,
            fg,
            TextAlign::Center,
        );
        canvas.draw_text(
            Rect::new(card.x + 16.0, card.y + 92.0, card.w - 32.0, 38.0),
            "Welcome!",
            FontFace::PlexSansMedium,
            26.0,
            fg,
            TextAlign::Center,
        );
        canvas.draw_text(
            Rect::new(card.x + 28.0, card.y + 132.0, card.w - 56.0, 20.0),
            "Sign into your Google account",
            FontFace::PlexSansRegular,
            12.0,
            fg_muted,
            TextAlign::Center,
        );
        canvas.draw_text(
            Rect::new(card.x + 28.0, card.y + 148.0, card.w - 56.0, 20.0),
            "to get the very best of Messages",
            FontFace::PlexSansRegular,
            12.0,
            fg_muted,
            TextAlign::Center,
        );
        let feat = Rect::new(card.x + 16.0, card.y + 196.0, card.w - 32.0, 128.0);
        canvas.fill_rounded_rect(
            feat,
            [28.0; 4],
            Rgba::from_rgb_hex(if scheme.is_dark { 0x1D160E } else { 0xF3EAE0 })
                .with_alpha_f32(alpha),
        );
        canvas.fill_circle(
            feat.x + 34.0,
            feat.y + 42.0,
            8.0,
            Rgba::from_rgb_hex(0x4285F4).with_alpha_f32(alpha),
        );
        canvas.draw_text(
            Rect::new(feat.x + 56.0, feat.y + 28.0, feat.w - 70.0, 20.0),
            "Smart replies & RCS chat",
            FontFace::PlexSansRegular,
            11.5,
            fg,
            TextAlign::Left,
        );
        canvas.draw_text(
            Rect::new(feat.x + 56.0, feat.y + 46.0, feat.w - 70.0, 18.0),
            "(Available in select regions)",
            FontFace::PlexSansRegular,
            10.5,
            fg_muted,
            TextAlign::Left,
        );
        canvas.stroke_rounded_rect(
            Rect::new(feat.x + 26.0, feat.y + 78.0, 16.0, 12.0),
            [2.0; 4],
            1.4,
            fg_muted,
        );
        canvas.draw_text(
            Rect::new(feat.x + 56.0, feat.y + 74.0, feat.w - 70.0, 20.0),
            "Sync chats across devices",
            FontFace::PlexSansRegular,
            11.5,
            fg,
            TextAlign::Left,
        );

        let bottom = Rect::new(card.x, card.y + card.h - 118.0, card.w, 118.0);
        canvas.fill_rounded_rect(
            bottom,
            [24.0, 24.0, card_r, card_r],
            sheet_bg.with_alpha_f32(alpha),
        );
        let btn = Rect::new(bottom.x + 68.0, bottom.y + 22.0, bottom.w - 136.0, 32.0);
        canvas.fill_rounded_rect(btn, [16.0; 4], scheme.primary.with_alpha_f32(alpha));
        canvas.draw_text(
            btn,
            "Sign In",
            FontFace::PlexSansMedium,
            12.0,
            scheme.on_primary.with_alpha_f32(alpha),
            TextAlign::Center,
        );
        canvas.draw_text(
            Rect::new(bottom.x + 24.0, bottom.y + 66.0, bottom.w - 48.0, 20.0),
            "Use Messages without an account",
            FontFace::PlexSansMedium,
            10.5,
            scheme.primary.with_alpha_f32(alpha),
            TextAlign::Center,
        );
    } else if lower_label.contains("phone") || lower_label.contains("dialer") {
        // Stylized Phone preview card
        let bar = Rect::new(card.x + 16.0, card.y + 64.0, card.w - 32.0, 34.0);
        canvas.fill_rounded_rect(bar, [17.0; 4], sheet_bg.with_alpha_f32(alpha));
        canvas.draw_text(
            Rect::new(bar.x + 16.0, bar.y, bar.w - 32.0, bar.h),
            "Search contacts",
            FontFace::PlexSansRegular,
            11.5,
            fg_muted,
            TextAlign::Left,
        );
        for i in 0..5 {
            let row = Rect::new(
                card.x + 16.0,
                card.y + 124.0 + i as f32 * 56.0,
                card.w - 32.0,
                44.0,
            );
            canvas.fill_circle(
                row.x + 18.0,
                row.y + 22.0,
                14.0,
                scheme.primary_container.with_alpha_f32(alpha),
            );
            canvas.fill_rounded_rect(
                Rect::new(row.x + 42.0, row.y + 10.0, row.w * 0.52, 9.0),
                [4.5; 4],
                fg.with_alpha_f32(alpha * 0.4),
            );
            canvas.fill_rounded_rect(
                Rect::new(row.x + 42.0, row.y + 25.0, row.w * 0.34, 7.0),
                [3.5; 4],
                fg_muted.with_alpha_f32(alpha * 0.35),
            );
        }
        let fab = Rect::new(card.x + card.w - 58.0, card.y + card.h - 108.0, 42.0, 42.0);
        canvas.fill_rounded_rect(fab, [14.0; 4], scheme.primary.with_alpha_f32(alpha));
    } else {
        // Generic clean M3 app preview card
        let hdr = Rect::new(card.x + 18.0, card.y + 68.0, card.w * 0.55, 22.0);
        canvas.fill_rounded_rect(hdr, [11.0; 4], fg.with_alpha_f32(alpha * 0.28));
        for i in 0..4 {
            let box_y = card.y + 114.0 + i as f32 * 82.0;
            let box_r = Rect::new(card.x + 18.0, box_y, card.w - 36.0, 68.0);
            canvas.fill_rounded_rect(box_r, [18.0; 4], sheet_bg.with_alpha_f32(alpha));
            canvas.fill_rounded_rect(
                Rect::new(box_r.x + 16.0, box_r.y + 18.0, box_r.w * 0.48, 10.0),
                [5.0; 4],
                fg.with_alpha_f32(alpha * 0.38),
            );
            canvas.fill_rounded_rect(
                Rect::new(box_r.x + 16.0, box_r.y + 38.0, box_r.w * 0.72, 8.0),
                [4.0; 4],
                fg_muted.with_alpha_f32(alpha * 0.32),
            );
        }
    }
}
