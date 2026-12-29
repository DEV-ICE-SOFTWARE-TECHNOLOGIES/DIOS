//! Reusable M3E Settings widgets matching Clean AOSP 17 Expressive (`SettingsLib/Spa`).

use dios_tokens::{FontFace, Rect, truncate_to_width};
use dios_widgets::{Canvas, CarbonIcon, TextAlign, draw_icon};

use super::SettingsPalette;
use crate::{HitAction, HitRegion};

pub const GROUP_OUTER_RADIUS_DP: f32 = 20.0;
pub const GROUP_INNER_RADIUS_DP: f32 = 4.0;
pub const GROUP_GAP_DP: f32 = 2.0;

/// Intersects `rect` with `clip` and pushes a `HitRegion` only when visible inside the clip area.
pub fn push_clipped_hit(hits: &mut Vec<HitRegion>, rect: Rect, clip: Rect, action: HitAction) {
    let x0 = rect.x.max(clip.x);
    let y0 = rect.y.max(clip.y);
    let x1 = (rect.x + rect.w).min(clip.x + clip.w);
    let y1 = (rect.y + rect.h).min(clip.y + clip.h);
    if x1 - x0 >= 1.0 && y1 - y0 >= 1.0 {
        hits.push(HitRegion {
            rect: Rect::new(x0, y0, x1 - x0, y1 - y0),
            action,
        });
    }
}

/// Computes Android 17 M3E grouped card radii (`[tl, tr, br, bl]`: 20dp outer, 4dp inner).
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

/// Renders the circular `40dp` back button (`16dp` arrow) + collapsing TopAppBar (`179dp -> 56dp`).
pub fn draw_collapsing_subpage_header(
    canvas: &mut Canvas,
    area: Rect,
    title: &str,
    show_back: bool,
    scroll_offset: f32,
    sp: &SettingsPalette,
    hits: &mut Vec<HitRegion>,
) -> f32 {
    let collapse_t = (scroll_offset / 123.0).clamp(0.0, 1.0);
    let header_h = 179.0 - 123.0 * collapse_t;
    let header_rect = Rect::new(area.x, area.y, area.w, header_h);
    canvas.fill_rect(header_rect, sp.bg);

    let mut tx = area.x + 16.0;
    if show_back {
        let br = Rect::new(area.x + 16.0, area.y + 8.0, 40.0, 40.0);
        canvas.fill_rounded_rect(br, [20.0; 4], sp.back_btn_bg);
        draw_icon(
            canvas,
            CarbonIcon::ArrowLeft,
            br.x + 12.0,
            br.y + 12.0,
            16.0,
            sp.text_primary,
        );
        hits.push(HitRegion {
            rect: br,
            action: HitAction::SettingsBackToList,
        });
        tx = br.x + br.w + 14.0;
    }

    // Inline collapsed title (`22sp TitleLarge`)
    if collapse_t > 0.05 {
        canvas.draw_text(
            Rect::new(
                tx,
                area.y + 14.0,
                (area.x + area.w - tx - 16.0).max(80.0),
                28.0,
            ),
            truncate_to_width(
                title,
                FontFace::PlexSansMedium,
                22.0,
                (area.x + area.w - tx - 16.0).max(80.0),
            ),
            FontFace::PlexSansMedium,
            22.0,
            sp.text_primary.with_alpha_f32(collapse_t),
            TextAlign::Left,
        );
    }

    // Expanded DisplaySmall title (`36sp`)
    let exp_alpha = (1.0 - collapse_t * 1.4).clamp(0.0, 1.0);
    if exp_alpha > 0.02 {
        let exp_y = area.y + header_h - 62.0;
        let max_w = (area.w - 32.0).max(100.0);
        canvas.draw_text(
            Rect::new(area.x + 16.0, exp_y, max_w, 46.0),
            truncate_to_width(title, FontFace::PlexSansMedium, 36.0, max_w),
            FontFace::PlexSansMedium,
            36.0,
            sp.text_primary.with_alpha_f32(exp_alpha),
            TextAlign::Left,
        );
    }

    area.y + header_h
}

/// Renders a non-collapsing compact `56dp` subpage header (for Modified diff view).
pub fn draw_subpage_header(
    canvas: &mut Canvas,
    area: Rect,
    title: &str,
    show_back: bool,
    sp: &SettingsPalette,
    hits: &mut Vec<HitRegion>,
) -> f32 {
    draw_collapsing_subpage_header(canvas, area, title, show_back, 123.0, sp, hits)
}

/// Renders an Android 17 M3E section header (`14sp LabelLargeEmphasized`, `primary`).
pub fn draw_section_header(
    canvas: &mut Canvas,
    x: f32,
    y: f32,
    w: f32,
    title: &str,
    sp: &SettingsPalette,
) -> f32 {
    canvas.draw_text(
        Rect::new(x + 8.0, y + 10.0, (w - 16.0).max(40.0), 20.0),
        title,
        FontFace::PlexSansMedium,
        14.0,
        sp.accent,
        TextAlign::Left,
    );
    y + 36.0
}

/// Renders an authentic Android 17 M3E Switch (`52×32dp`, `2dp` outline, `✓` ON / `×` OFF).
pub fn draw_m3e_switch(canvas: &mut Canvas, x: f32, y: f32, checked: bool, sp: &SettingsPalette) {
    draw_m3e_switch_animated(canvas, x, y, if checked { 1.0 } else { 0.0 }, sp);
}

/// Renders an animated Android 17 M3E Switch with mid-morph pill (`32×22dp`).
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
            2.0,
            sp.switch_off_outline.with_alpha_f32(1.0 - t),
        );
    }

    let mid = 4.0 * t * (1.0 - t);
    let thumb_w = 24.0 + 8.0 * mid;
    let thumb_h = 24.0 - 2.0 * mid;
    let thumb_r = thumb_h * 0.5;
    let tx = x + 4.0 + (20.0 - (thumb_w - 24.0) * 0.5) * t - (thumb_w - 24.0) * 0.5 * (1.0 - t);
    let ty = y + (h - thumb_h) * 0.5;
    let thumb_col = sp.switch_off_thumb.lerp(sp.switch_on_thumb, t);
    canvas.fill_rounded_rect(
        Rect::new(
            tx.max(x + 2.0).min(x + w - thumb_w - 2.0),
            ty,
            thumb_w,
            thumb_h,
        ),
        [thumb_r; 4],
        thumb_col,
    );

    let isz = 16.0;
    let draw_tx = tx.max(x + 2.0).min(x + w - thumb_w - 2.0);
    if t < 0.98 {
        draw_icon(
            canvas,
            CarbonIcon::Close,
            draw_tx + (thumb_w - isz) * 0.5,
            ty + (thumb_h - isz) * 0.5,
            isz,
            sp.switch_off_icon.with_alpha_f32(1.0 - t),
        );
    }
    if t > 0.02 {
        draw_icon(
            canvas,
            CarbonIcon::Checkmark,
            draw_tx + (thumb_w - isz) * 0.5,
            ty + (thumb_h - isz) * 0.5,
            isz,
            sp.switch_on_icon.with_alpha_f32(t),
        );
    }
}

/// Renders a single M3E grouped row (plain click OR standard `SwitchPreference`).
#[allow(clippy::too_many_arguments)]
pub fn draw_setting_row(
    canvas: &mut Canvas,
    rect: Rect,
    clip: Rect,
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
        clip,
        radii,
        title,
        summary,
        sp,
        switch_checked.map(|c| if c { 1.0 } else { 0.0 }),
        None,
        action,
        hits,
    );
}

/// Renders a single M3E grouped row (`16dp` pad, `TitleMedium 16sp Medium`, `BodyMedium 14sp`).
/// Chevron + `1×40dp` divider are drawn ONLY when `secondary_action` is `Some(...)` (`TwoTarget`).
#[allow(clippy::too_many_arguments)]
pub fn draw_setting_row_animated(
    canvas: &mut Canvas,
    rect: Rect,
    clip: Rect,
    radii: [f32; 4],
    title: &str,
    summary: Option<&str>,
    sp: &SettingsPalette,
    switch_progress: Option<f32>,
    secondary_action: Option<HitAction>,
    action: HitAction,
    hits: &mut Vec<HitRegion>,
) {
    canvas.fill_rounded_rect(rect, radii, sp.card_bg);

    let right_reserve = match (switch_progress.is_some(), secondary_action.is_some()) {
        (true, true) => 116.0,
        (true, false) => 80.0,
        (false, _) => 16.0,
    };
    let text_x = rect.x + 16.0;
    let text_w = (rect.w - 16.0 - right_reserve).max(80.0);

    if let Some(sub) = summary {
        let mid = rect.y + rect.h * 0.5;
        canvas.draw_text(
            Rect::new(text_x, mid - 21.0, text_w, 22.0),
            truncate_to_width(title, FontFace::PlexSansMedium, 16.0, text_w),
            FontFace::PlexSansMedium,
            16.0,
            sp.text_primary,
            TextAlign::Left,
        );
        canvas.draw_text(
            Rect::new(text_x, mid + 2.0, text_w, 20.0),
            truncate_to_width(sub, FontFace::PlexSansRegular, 14.0, text_w),
            FontFace::PlexSansRegular,
            14.0,
            sp.text_secondary,
            TextAlign::Left,
        );
    } else {
        canvas.draw_text(
            Rect::new(text_x, rect.y + rect.h * 0.5 - 11.0, text_w, 22.0),
            truncate_to_width(title, FontFace::PlexSansMedium, 16.0, text_w),
            FontFace::PlexSansMedium,
            16.0,
            sp.text_primary,
            TextAlign::Left,
        );
    }

    if let Some(t) = switch_progress {
        let sw_x = rect.x + rect.w - 16.0 - 52.0;
        let sw_y = rect.y + (rect.h - 32.0) * 0.5;

        if let Some(sec_act) = secondary_action {
            let div_x = sw_x - 14.0;
            draw_icon(
                canvas,
                CarbonIcon::ChevronRight,
                div_x - 24.0,
                rect.y + rect.h * 0.5 - 9.0,
                18.0,
                sp.text_secondary,
            );
            canvas.stroke_line(
                div_x,
                rect.y + rect.h * 0.5 - 20.0,
                div_x,
                rect.y + rect.h * 0.5 + 20.0,
                1.0,
                sp.divider,
            );
            let left_r = Rect::new(rect.x, rect.y, (div_x - rect.x).max(40.0), rect.h);
            let right_r = Rect::new(div_x, rect.y, (rect.x + rect.w - div_x).max(40.0), rect.h);
            push_clipped_hit(hits, left_r, clip, sec_act);
            push_clipped_hit(hits, right_r, clip, action);
        } else {
            push_clipped_hit(hits, rect, clip, action);
        }
        draw_m3e_switch_animated(canvas, sw_x, sw_y, t, sp);
    } else {
        push_clipped_hit(hits, rect, clip, action);
    }
}

/// Renders an AOSP 17 M3E `SliderPreference` row (`16dp` track, `8/2dp` radii, `4×44dp` thumb, `6dp` gap, `4dp` stop-dot).
#[allow(clippy::too_many_arguments)]
pub fn draw_slider_row(
    canvas: &mut Canvas,
    rect: Rect,
    clip: Rect,
    radii: [f32; 4],
    title: &str,
    value_label: &str,
    fraction: f32,
    sp: &SettingsPalette,
    action: HitAction,
    hits: &mut Vec<HitRegion>,
) {
    canvas.fill_rounded_rect(rect, radii, sp.card_bg);
    let title_w = (rect.w - 92.0).max(80.0);
    canvas.draw_text(
        Rect::new(rect.x + 16.0, rect.y + 12.0, title_w, 22.0),
        truncate_to_width(title, FontFace::PlexSansMedium, 16.0, title_w),
        FontFace::PlexSansMedium,
        16.0,
        sp.text_primary,
        TextAlign::Left,
    );
    canvas.draw_text(
        Rect::new(rect.x + rect.w - 72.0, rect.y + 13.0, 56.0, 20.0),
        value_label,
        FontFace::PlexSansMedium,
        14.0,
        sp.text_secondary,
        TextAlign::Right,
    );

    let tr = Rect::new(rect.x + 16.0, rect.y + 52.0, rect.w - 32.0, 16.0);
    let v = fraction.clamp(0.0, 1.0);
    let thumb_w = 4.0;
    let thumb_h = 44.0;
    let gap = 6.0;
    let usable = (tr.w - thumb_w - gap * 2.0).max(16.0);
    let fill_w = usable * v;
    let thumb_x = tr.x + fill_w + gap;
    let unfill_x = thumb_x + thumb_w + gap;
    let unfill_w = (tr.x + tr.w - unfill_x).max(0.0);

    if fill_w >= 2.0 {
        canvas.fill_rounded_rect(
            Rect::new(tr.x, tr.y, fill_w, tr.h),
            [8.0, 2.0, 2.0, 8.0],
            sp.accent,
        );
    }
    canvas.fill_rounded_rect(
        Rect::new(thumb_x, tr.y + (tr.h - thumb_h) * 0.5, thumb_w, thumb_h),
        [2.0; 4],
        sp.accent,
    );
    if unfill_w >= 2.0 {
        canvas.fill_rounded_rect(
            Rect::new(unfill_x, tr.y, unfill_w, tr.h),
            [2.0, 8.0, 8.0, 2.0],
            sp.switch_off_track,
        );
        if v < 0.96 && unfill_w >= 12.0 {
            canvas.fill_circle(
                tr.x + tr.w - 8.0,
                tr.y + tr.h * 0.5,
                2.0,
                sp.accent.with_alpha(150),
            );
        }
    }

    push_clipped_hit(hits, Rect::new(tr.x, tr.y - 14.0, tr.w, 44.0), clip, action);
}
