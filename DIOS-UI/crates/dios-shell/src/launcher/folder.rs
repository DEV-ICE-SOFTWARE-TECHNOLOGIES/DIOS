//! Stock Pixel Android 17 Open Folder popup (`04_folder_open.png` / `04_folder_open.xml`).
//!
//! Centered/anchored M3E rounded popup (`28dp` radius, `34dp` Dual-Kawase blur),
//! adaptive 2×/3×3/4×4 grid (`80×93.7dp` cells), and `56dp` editable title footer.

use dios_ipc::SystemState;
use dios_tokens::{
    BlurTokens, FontFace, LauncherGeometry, M3ColorScheme, M3ERadii, Palette, Rect, Rgba,
    truncate_to_width,
};
use dios_widgets::{Canvas, TextAlign};

use super::icons::draw_adaptive_app_icon;
use super::{LauncherPalette, LauncherState, launcher_scale};
use crate::layouts::LayoutMetrics;
use crate::{HitAction, HitRegion};

#[allow(clippy::too_many_arguments)]
pub fn render_open_folder(
    canvas: &mut Canvas,
    _pal: &Palette,
    metrics: &LayoutMetrics,
    state: &SystemState,
    launcher: &LauncherState,
    scheme: &M3ColorScheme,
    hits: &mut Vec<HitRegion>,
) {
    let t = launcher.folder_open_spring.value.clamp(0.0, 1.0);
    if t <= 0.01 {
        return;
    }
    let Some(folder_id) = launcher.open_folder_id.as_deref() else {
        return;
    };
    let Some(folder) = state.launcher.folders.iter().find(|f| f.id == folder_id) else {
        return;
    };

    let vp = metrics.viewport;
    let (sx, sy) = launcher_scale(vp);
    let lp = LauncherPalette::from_scheme(scheme);

    // Dimmed wallpaper scrim behind open folder (tap outside closes folder)
    canvas.fill_rect(vp, lp.folder_scrim.with_alpha_f32(t));
    hits.push(HitRegion {
        rect: vp,
        action: HitAction::CloseFolder,
    });

    // Adaptive columns matching 04_folder_open.xml (2 cols for <=4 apps -> balanced 2x1/2x2 @ 208dp, 3 cols for <=9, 4 cols otherwise)
    let count = folder.apps.len().max(1);
    let cols = if count <= 4 {
        2
    } else if count <= 9 {
        3
    } else {
        4
    };
    let rows = count.div_ceil(cols);

    let cell_w = 80.0 * sx.min(1.1);
    let cell_h = 93.7 * sy.min(1.1);
    let col_gap = 16.0 * sx.min(1.1);
    let h_pad = 16.0 * sx.min(1.1);
    let top_pad = 24.0;
    let footer_h = LauncherGeometry::FOLDER_FOOTER_HEIGHT_DP;

    let target_w =
        (h_pad * 2.0 + cols as f32 * cell_w + (cols - 1) as f32 * col_gap).min(vp.w - 28.0);
    let target_h = (top_pad + rows as f32 * cell_h + footer_h).min(vp.h - 140.0);

    // Anchor gently toward closed folder origin while keeping inside safe screen margins
    let (target_cx, target_cy) = if let Some(origin) = launcher.folder_origin_rect {
        let ox = origin.x + origin.w * 0.5;
        let oy = origin.y + origin.h * 0.5;
        (
            ox.clamp(target_w * 0.5 + 16.0, vp.w - target_w * 0.5 - 16.0),
            (oy - target_h * 0.25).clamp(target_h * 0.5 + 72.0, vp.h - target_h * 0.5 - 120.0),
        )
    } else {
        (vp.w * 0.5, vp.h * 0.52)
    };

    let scale = 0.45 + 0.55 * t;
    let cur_w = target_w * scale;
    let cur_h = target_h * scale;
    let card_rect = Rect::new(
        target_cx - cur_w * 0.5,
        target_cy - cur_h * 0.5,
        cur_w,
        cur_h,
    );
    let rad = M3ERadii::FOLDER * scale;

    // 34dp Dual-Kawase blur popup card
    canvas.backdrop_blur_layered(
        card_rect,
        [rad; 4],
        BlurTokens::FOLDER_DP * t,
        lp.folder_blur_tint_1.with_alpha_f32(t),
        lp.folder_blur_tint_2.with_alpha_f32(t),
    );
    canvas.stroke_rounded_rect(card_rect, [rad; 4], 0.9, lp.folder_rim.with_alpha_f32(t));

    // Swallow taps inside the folder card so only tapping outside closes it
    hits.push(HitRegion {
        rect: card_rect,
        action: HitAction::NoOp,
    });

    if t > 0.35 {
        let icon_sz = (58.0 * sx.min(1.1) * scale).max(36.0);
        let eff_cell_w =
            (cur_w - h_pad * 2.0 * scale - col_gap * (cols - 1) as f32 * scale) / cols as f32;
        let eff_cell_h = cell_h * scale;
        let content_x = card_rect.x + h_pad * scale;
        let content_y = card_rect.y + top_pad * scale;

        for (i, pkg) in folder.apps.iter().enumerate() {
            let col = i % cols;
            let row = i / cols;
            let cx = content_x + col as f32 * (eff_cell_w + col_gap * scale);
            let cy = content_y + row as f32 * eff_cell_h;
            let cell = Rect::new(cx, cy, eff_cell_w, eff_cell_h);
            let icon_r = Rect::new(
                cx + (eff_cell_w - icon_sz) * 0.5,
                cy + 2.0 * scale,
                icon_sz,
                icon_sz,
            );
            let label_r = Rect::new(
                cx - 4.0,
                cy + icon_sz + 8.0 * scale,
                eff_cell_w + 8.0,
                20.0 * scale,
            );
            if let Some(app) = state.apps.iter().find(|a| &a.package == pkg) {
                draw_adaptive_app_icon(canvas, icon_r, app, &launcher.app_icon_textures, scheme);
                canvas.draw_text(
                    label_r,
                    truncate_to_width(&app.label, FontFace::PlexSansRegular, 13.0, label_r.w),
                    FontFace::PlexSansRegular,
                    (13.0 * scale).max(10.0),
                    lp.drawer_fg.with_alpha_f32(t),
                    TextAlign::Center,
                );
                hits.push(HitRegion {
                    rect: cell,
                    action: HitAction::LaunchFolderAppIndex(i),
                });
            }
        }

        // 56dp editable title footer (04_folder_open.xml)
        let footer_rect = Rect::new(
            card_rect.x + LauncherGeometry::FOLDER_FOOTER_HORIZ_PADDING_DP * scale,
            card_rect.y + card_rect.h - footer_h * scale,
            (card_rect.w - LauncherGeometry::FOLDER_FOOTER_HORIZ_PADDING_DP * 2.0 * scale)
                .max(60.0),
            footer_h * scale,
        );
        let display_title = if launcher.folder_editing_title {
            format!("{}|", launcher.folder_title_draft)
        } else {
            folder.title.clone()
        };
        if launcher.folder_editing_title {
            canvas.fill_rounded_rect(
                Rect::new(
                    footer_rect.x,
                    footer_rect.y + 8.0 * scale,
                    footer_rect.w,
                    footer_rect.h - 16.0 * scale,
                ),
                [12.0; 4],
                Rgba::from_rgba(255, 255, 255, 20),
            );
        }
        canvas.draw_text(
            footer_rect,
            truncate_to_width(
                &display_title,
                FontFace::PlexSansMedium,
                17.5,
                footer_rect.w,
            ),
            FontFace::PlexSansMedium,
            (17.5 * scale).max(13.0),
            lp.drawer_fg.with_alpha_f32(t),
            TextAlign::Center,
        );
        hits.push(HitRegion {
            rect: footer_rect,
            action: HitAction::FocusFolderTitle,
        });
    }
}
