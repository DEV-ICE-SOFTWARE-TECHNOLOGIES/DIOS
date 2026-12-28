//! Reusable M3E Settings widgets matching `10_settings_main.png` & `11_settings_sub.png`.

use dios_tokens::{FontFace, Rect, truncate_to_width};
use dios_widgets::{Canvas, CarbonIcon, TextAlign, draw_icon};

use super::SettingsPalette;
use crate::{HitAction, HitRegion};

pub const GROUP_OUTER_RADIUS_DP: f32 = 24.0;
pub const GROUP_INNER_RADIUS_DP: f32 = 4.0;
pub const GROUP_GAP_DP: f32 = 2.0;

/// Computes Android 17 M3E grouped card radii (`[tl, tr, br, bl]`).
pub fn group_corner_radii(idx: usize, total: usize) -> [f32; 4] {
    if total <= 1 {
        return [GROUP_OUTER_RADIUS_DP; 4];
    }
    if idx == 0 {
        [
            GROUP_OUTER_RADIUS_DP,
            GROUP_OUTER_RADIUS_DP,
            GROUP_INNER_RADIUS_DP,
            GROUP_INNER_RADIUS_DP,
        ]
    } else if idx + 1 == total {
        [
            GROUP_INNER_RADIUS_DP,
            GROUP_INNER_RADIUS_DP,
            GROUP_OUTER_RADIUS_DP,
            GROUP_OUTER_RADIUS_DP,
        ]
    } else {
        [GROUP_INNER_RADIUS_DP; 4]
    }
}

/// Renders the circular `40dp` back button + `22sp` subpage title (`11_settings_sub.png`).
pub fn draw_subpage_header(
    canvas: &mut Canvas,
    area: Rect,
    title: &str,
    show_back: bool,
    sp: &SettingsPalette,
    hits: &mut Vec<HitRegion>,
) -> f32 {
    let hy = area.y + 8.0;
    let mut tx = area.x + 20.0;
    if show_back {
        let br = Rect::new(area.x + 16.0, hy + 4.0, 40.0, 40.0);
        canvas.fill_rounded_rect(br, [20.0; 4], sp.back_btn_bg);
        draw_icon(
            canvas,
            CarbonIcon::ArrowLeft,
            br.x + 10.0,
            br.y + 10.0,
            20.0,
            sp.text_primary,
        );
        hits.push(HitRegion {
            rect: br,
            action: HitAction::SettingsBackToList,
        });
        tx = br.x + br.w + 14.0;
    }

    canvas.draw_text(
        Rect::new(tx, hy + 10.0, (area.x + area.w - tx - 16.0).max(80.0), 30.0),
        title,
        FontFace::PlexSansMedium,
        22.0,
        sp.text_primary,
        TextAlign::Left,
    );
    hy + 58.0
}

/// Renders an Android 17 M3E section header (`Brightness`, `Lock display`, `Appearance`).
pub fn draw_section_header(
    canvas: &mut Canvas,
    x: f32,
    y: f32,
    w: f32,
    title: &str,
    sp: &SettingsPalette,
) -> f32 {
    canvas.draw_text(
        Rect::new(x + 6.0, y, (w - 12.0).max(40.0), 20.0),
        title,
        FontFace::PlexSansMedium,
        13.5,
        sp.accent,
        TextAlign::Left,
    );
    y + 26.0
}

/// Renders an authentic Android 17 M3E Switch (`52×32dp`, `✓` when ON, `×` when OFF).
pub fn draw_m3e_switch(canvas: &mut Canvas, x: f32, y: f32, checked: bool, sp: &SettingsPalette) {
    draw_m3e_switch_animated(canvas, x, y, if checked { 1.0 } else { 0.0 }, sp);
}

/// Renders an animated Android 17 M3E Switch (`t` in `0.0` OFF .. `1.0` ON).
pub fn draw_m3e_switch_animated(canvas: &mut Canvas, x: f32, y: f32, t: f32, sp: &SettingsPalette) {
    let t = t.clamp(0.0, 1.0);
    let w = 52.0;
    let h = 32.0;
    let r = Rect::new(x, y, w, h);

    let track_bg = sp.switch_off_track.lerp(sp.switch_on_track, t);
    canvas.fill_rounded_rect(r, [16.0; 4], track_bg);
    if t < 0.99 {
        canvas.stroke_rounded_rect(
            r,
            [16.0; 4],
            1.8,
            sp.switch_off_outline.with_alpha_f32(1.0 - t),
        );
    }

    let thumb_sz = 24.0;
    let tx = x + 4.0 + 20.0 * t;
    let ty = y + 4.0;
    let thumb_col = sp.switch_off_thumb.lerp(sp.switch_on_thumb, t);
    canvas.fill_rounded_rect(Rect::new(tx, ty, thumb_sz, thumb_sz), [12.0; 4], thumb_col);

    // Cross-fade × -> ✓ glyph inside gliding thumb
    if t < 0.98 {
        let off_icon = sp.switch_off_icon.with_alpha_f32(1.0 - t);
        canvas.stroke_line(tx + 8.2, ty + 8.2, tx + 15.8, ty + 15.8, 1.8, off_icon);
        canvas.stroke_line(tx + 15.8, ty + 8.2, tx + 8.2, ty + 15.8, 1.8, off_icon);
    }
    if t > 0.02 {
        let on_icon = sp.switch_on_icon.with_alpha_f32(t);
        canvas.stroke_polyline(
            &[
                (tx + 6.5, ty + 12.2),
                (tx + 10.4, ty + 16.0),
                (tx + 17.6, ty + 8.5),
            ],
            false,
            2.0,
            on_icon,
        );
    }
}

/// Renders a single M3E grouped row (plain click OR 2-target switch with chevron + divider).
#[allow(clippy::too_many_arguments)]
pub fn draw_setting_row(
    canvas: &mut Canvas,
    rect: Rect,
    radii: [f32; 4],
    title: &str,
    summary: Option<&str>,
    sp: &SettingsPalette,
    switch_checked: Option<bool>,
    action: HitAction,
    hits: &mut Vec<HitRegion>,
) {
    draw_setting_row_animated(
        canvas,
        rect,
        radii,
        title,
        summary,
        sp,
        switch_checked.map(|c| if c { 1.0 } else { 0.0 }),
        action,
        hits,
    );
}

/// Renders a single M3E grouped row with an animated switch progress (`0.0..=1.0`).
#[allow(clippy::too_many_arguments)]
pub fn draw_setting_row_animated(
    canvas: &mut Canvas,
    rect: Rect,
    radii: [f32; 4],
    title: &str,
    summary: Option<&str>,
    sp: &SettingsPalette,
    switch_progress: Option<f32>,
    action: HitAction,
    hits: &mut Vec<HitRegion>,
) {
    canvas.fill_rounded_rect(rect, radii, sp.card_bg);

    let right_reserve = if switch_progress.is_some() {
        116.0
    } else {
        20.0
    };
    let text_x = rect.x + 20.0;
    let text_w = (rect.w - 20.0 - right_reserve).max(80.0);

    if let Some(sub) = summary {
        let mid = rect.y + rect.h * 0.5;
        canvas.draw_text(
            Rect::new(text_x, mid - 19.0, text_w, 22.0),
            truncate_to_width(title, FontFace::PlexSansRegular, 16.0, text_w),
            FontFace::PlexSansRegular,
            16.0,
            sp.text_primary,
            TextAlign::Left,
        );
        canvas.draw_text(
            Rect::new(text_x, mid + 2.0, text_w, 18.0),
            truncate_to_width(sub, FontFace::PlexSansRegular, 13.0, text_w),
            FontFace::PlexSansRegular,
            13.0,
            sp.text_secondary,
            TextAlign::Left,
        );
    } else {
        canvas.draw_text(
            Rect::new(text_x, rect.y + rect.h * 0.5 - 11.0, text_w, 22.0),
            truncate_to_width(title, FontFace::PlexSansRegular, 16.0, text_w),
            FontFace::PlexSansRegular,
            16.0,
            sp.text_primary,
            TextAlign::Left,
        );
    }

    if let Some(t) = switch_progress {
        let sw_x = rect.x + rect.w - 18.0 - 52.0;
        let sw_y = rect.y + (rect.h - 32.0) * 0.5;
        let div_x = sw_x - 14.0;

        draw_icon(
            canvas,
            CarbonIcon::ChevronRight,
            div_x - 24.0,
            rect.y + rect.h * 0.5 - 8.0,
            16.0,
            sp.text_secondary,
        );
        canvas.stroke_line(
            div_x,
            rect.y + rect.h * 0.5 - 15.0,
            div_x,
            rect.y + rect.h * 0.5 + 15.0,
            1.0,
            sp.divider,
        );
        draw_m3e_switch_animated(canvas, sw_x, sw_y, t, sp);
    }

    hits.push(HitRegion { rect, action });
}

/// Renders an inline M3E horizontal slider row (used for Brightness & Audio streams).
#[allow(clippy::too_many_arguments)]
pub fn draw_slider_row(
    canvas: &mut Canvas,
    rect: Rect,
    radii: [f32; 4],
    title: &str,
    value_label: &str,
    fraction: f32,
    sp: &SettingsPalette,
    action: HitAction,
    hits: &mut Vec<HitRegion>,
) {
    canvas.fill_rounded_rect(rect, radii, sp.card_bg);
    canvas.draw_text(
        Rect::new(rect.x + 20.0, rect.y + 12.0, rect.w - 92.0, 22.0),
        title,
        FontFace::PlexSansRegular,
        16.0,
        sp.text_primary,
        TextAlign::Left,
    );
    canvas.draw_text(
        Rect::new(rect.x + rect.w - 72.0, rect.y + 14.0, 52.0, 18.0),
        value_label,
        FontFace::PlexSansMedium,
        13.0,
        sp.text_secondary,
        TextAlign::Right,
    );

    let tr = Rect::new(rect.x + 20.0, rect.y + 42.0, rect.w - 40.0, 16.0);
    let v = fraction.clamp(0.0, 1.0);
    let thumb_w = 4.0;
    let gap = 4.0;
    let usable = (tr.w - thumb_w - gap * 2.0).max(16.0);
    let fill_w = usable * v;
    let unfill_x = tr.x + fill_w + gap + thumb_w + gap;
    let unfill_w = (tr.x + tr.w - unfill_x).max(0.0);

    if fill_w >= 2.0 {
        canvas.fill_rounded_rect(
            Rect::new(tr.x, tr.y, fill_w, tr.h),
            [8.0, 3.0, 3.0, 8.0],
            sp.accent,
        );
    }
    canvas.fill_rounded_rect(
        Rect::new(tr.x + fill_w + gap, tr.y - 4.0, thumb_w, tr.h + 8.0),
        [2.0; 4],
        sp.accent,
    );
    if unfill_w >= 2.0 {
        canvas.fill_rounded_rect(
            Rect::new(unfill_x, tr.y, unfill_w, tr.h),
            [3.0, 8.0, 8.0, 3.0],
            sp.switch_off_track,
        );
    }

    hits.push(HitRegion {
        rect: Rect::new(tr.x, rect.y + 34.0, tr.w, 34.0),
        action,
    });
}
