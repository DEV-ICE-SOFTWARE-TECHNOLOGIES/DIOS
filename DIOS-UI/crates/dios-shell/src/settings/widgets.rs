//! Reusable M3E Settings widgets matching Clean AOSP 17 Expressive (`SettingsLib/Spa`).

use dios_tokens::{FontFace, MotionMode, Rect, Rgba, truncate_to_width};
use dios_widgets::{Canvas, CarbonIcon, TextAlign, draw_icon};

use super::SettingsPalette;
use crate::{HitAction, HitRegion};

pub const GROUP_OUTER_RADIUS_DP: f32 = 20.0;
pub const GROUP_INNER_RADIUS_DP: f32 = 4.0;
pub const GROUP_GAP_DP: f32 = 2.0;

/// Clickable surface registered during render so `PointerDown` spawns a clipped M3 ripple.
#[derive(Debug, Clone, Copy)]
pub struct RippleTarget {
    pub rect: Rect,
    pub radii: [f32; 4],
    pub clip: Rect,
}

/// Active M3 touch ripple + pressed state layer animation.
#[derive(Debug, Clone, Copy)]
pub struct TouchRipple {
    pub rect: Rect,
    pub radii: [f32; 4],
    pub clip: Rect,
    /// Origin relative to `rect` center in logical dp.
    pub origin_local: [f32; 2],
    pub max_radius: f32,
    pub age_sec: f32,
    pub released: bool,
    pub release_age_sec: f32,
    pub reduced: bool,
}

impl TouchRipple {
    pub const EXPAND_DURATION_SEC: f32 = 0.28;
    pub const FADE_DURATION_SEC: f32 = 0.22;

    pub fn spawn(target: RippleTarget, touch_x: f32, touch_y: f32, mode: MotionMode) -> Self {
        let cx = target.rect.x + target.rect.w * 0.5;
        let cy = target.rect.y + target.rect.h * 0.5;
        let ox = (touch_x - cx).clamp(-target.rect.w * 0.5, target.rect.w * 0.5);
        let oy = (touch_y - cy).clamp(-target.rect.h * 0.5, target.rect.h * 0.5);
        let dx = target.rect.w * 0.5 + ox.abs();
        let dy = target.rect.h * 0.5 + oy.abs();
        let max_radius = (dx * dx + dy * dy).sqrt() + 8.0;
        Self {
            rect: target.rect,
            radii: target.radii,
            clip: target.clip,
            origin_local: [ox, oy],
            max_radius,
            age_sec: 0.0,
            released: false,
            release_age_sec: 0.0,
            reduced: mode == MotionMode::Reduced,
        }
    }

    pub fn tick(&mut self, dt_sec: f32) {
        let dt = dt_sec.max(0.0);
        self.age_sec += dt;
        if self.released {
            self.release_age_sec += dt;
        }
    }

    pub fn is_finished(&self) -> bool {
        self.released && self.release_age_sec >= Self::FADE_DURATION_SEC
    }

    pub fn current_radius(&self) -> f32 {
        if self.reduced {
            return 0.0;
        }
        let t = (self.age_sec / Self::EXPAND_DURATION_SEC).clamp(0.0, 1.0);
        let eased = 1.0 - (1.0 - t).powi(3);
        self.max_radius * eased
    }

    pub fn fade_factor(&self) -> f32 {
        if !self.released {
            1.0
        } else {
            (1.0 - self.release_age_sec / Self::FADE_DURATION_SEC).clamp(0.0, 1.0)
        }
    }

    pub fn draw(&self, canvas: &mut Canvas, color: Rgba) {
        let fade = self.fade_factor();
        if fade <= 0.005 {
            return;
        }
        // Frame-0 M3 pressed state layer (8–10% tint) + expanding radial wave.
        let state_alpha = 0.09 * fade;
        let wave_alpha = if self.reduced { 0.0 } else { 0.14 * fade };
        canvas.push_clip(self.clip);
        canvas.fill_ripple(
            self.rect,
            self.radii,
            self.origin_local,
            self.current_radius(),
            state_alpha,
            color.with_alpha_f32(wave_alpha.max(state_alpha)),
        );
        canvas.pop_clip();
    }
}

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

/// Renders the exact Stock Pixel 17 Settings subpage header (`56dp` inline TopAppBar,
/// circular `40dp` back button at `x=24dp`, `22sp` title at `x=84dp`).
#[allow(clippy::too_many_arguments)]
pub fn draw_collapsing_subpage_header(
    canvas: &mut Canvas,
    area: Rect,
    title: &str,
    show_back: bool,
    _scroll_offset: f32,
    sp: &SettingsPalette,
    hits: &mut Vec<HitRegion>,
    ripples: &mut Vec<RippleTarget>,
) -> f32 {
    let header_h = 56.0;
    let header_rect = Rect::new(area.x, area.y, area.w, header_h);
    canvas.fill_rect(header_rect, sp.bg);

    let mut tx = area.x + 24.0;
    if show_back {
        // Measured verbatim from `11_settings_sub.png`: circle x=24..64dp, y=area.y+8..48dp
        let br = Rect::new(area.x + 24.0, area.y + 8.0, 40.0, 40.0);
        canvas.fill_rounded_rect(br, [20.0; 4], sp.back_btn_bg);
        draw_icon(
            canvas,
            CarbonIcon::ArrowLeft,
            br.x + 10.0,
            br.y + 10.0,
            20.0,
            sp.text_secondary,
        );
        // Generous 56×56dp touch target matching `11_settings_sub.xml` (`[16,41.1 -> 72,97.1]`)
        let hit_r = Rect::new(area.x + 16.0, area.y, 56.0, 56.0);
        hits.push(HitRegion {
            rect: hit_r,
            action: HitAction::SettingsBackToList,
        });
        ripples.push(RippleTarget {
            rect: br,
            radii: [20.0; 4],
            clip: header_rect,
        });
        tx = area.x + 84.0;
    }

    let max_w = (area.x + area.w - tx - 16.0).max(80.0);
    canvas.draw_text(
        Rect::new(tx, area.y, max_w, header_h),
        truncate_to_width(title, FontFace::PlexSansRegular, 22.0, max_w),
        FontFace::PlexSansRegular,
        22.0,
        sp.text_primary,
        TextAlign::Left,
    );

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
    ripples: &mut Vec<RippleTarget>,
) -> f32 {
    draw_collapsing_subpage_header(canvas, area, title, show_back, 0.0, sp, hits, ripples)
}

/// Renders an Android 17 M3E section header (`14sp LabelLargeEmphasized`, `primary`).
/// Exact Pixel 17 spacing: text baseline area `24dp` below header / `26dp` below previous card,
/// `10dp` gap below text before first card.
pub fn draw_section_header(
    canvas: &mut Canvas,
    x: f32,
    y: f32,
    w: f32,
    title: &str,
    sp: &SettingsPalette,
) -> f32 {
    canvas.draw_text(
        Rect::new(x + 8.0, y + 20.0, (w - 16.0).max(40.0), 20.0),
        title,
        FontFace::PlexSansMedium,
        14.0,
        sp.accent,
        TextAlign::Left,
    );
    y + 50.3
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
    let draw_tx = tx.max(x + 2.0).min(x + w - thumb_w - 2.0);
    canvas.fill_rounded_rect(
        Rect::new(draw_tx, ty, thumb_w, thumb_h),
        [thumb_r; 4],
        thumb_col,
    );

    let isz = 16.0;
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
    ripples: &mut Vec<RippleTarget>,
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
        ripples,
    );
}

/// Renders a single M3E grouped row (`16dp` pad, `TitleMedium 16sp Medium`, `BodyMedium 14sp`).
/// Chevron + `1×40dp` divider (`outline`) are drawn when `secondary_action` is `Some(...)` (`TwoTarget`).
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
    ripples: &mut Vec<RippleTarget>,
) {
    canvas.fill_rounded_rect(rect, radii, sp.card_bg);

    let right_reserve = match (switch_progress.is_some(), secondary_action.is_some()) {
        (true, true) => 114.0,
        (true, false) => 80.0,
        (false, _) => 16.0,
    };
    let text_x = rect.x + 16.0;
    let text_w = (rect.w - 16.0 - right_reserve).max(80.0);

    if let Some(sub) = summary {
        let mid = rect.y + rect.h * 0.5;
        canvas.draw_text(
            Rect::new(text_x, mid - 20.0, text_w, 21.0),
            truncate_to_width(title, FontFace::PlexSansMedium, 16.0, text_w),
            FontFace::PlexSansMedium,
            16.0,
            sp.text_primary,
            TextAlign::Left,
        );
        canvas.draw_text(
            Rect::new(text_x, mid + 1.5, text_w, 19.0),
            truncate_to_width(sub, FontFace::PlexSansRegular, 14.0, text_w),
            FontFace::PlexSansRegular,
            14.0,
            sp.text_secondary,
            TextAlign::Left,
        );
    } else {
        canvas.draw_text(
            Rect::new(text_x, rect.y, text_w, rect.h),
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
            // Exact Pixel 17 TwoTarget geometry: divider at x=314.8dp (`sw_x - 12.6`), height 40dp, `outline`.
            let div_x = sw_x - 12.6;
            draw_icon(
                canvas,
                CarbonIcon::ChevronRight,
                div_x - 27.0,
                rect.y + rect.h * 0.5 - 10.0,
                20.0,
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
            ripples.push(RippleTarget {
                rect: left_r,
                radii: [radii[0], 0.0, 0.0, radii[3]],
                clip,
            });
            ripples.push(RippleTarget {
                rect: right_r,
                radii: [0.0, radii[1], radii[2], 0.0],
                clip,
            });
        } else {
            push_clipped_hit(hits, rect, clip, action);
            ripples.push(RippleTarget { rect, radii, clip });
        }
        draw_m3e_switch_animated(canvas, sw_x, sw_y, t, sp);
    } else {
        push_clipped_hit(hits, rect, clip, action);
        ripples.push(RippleTarget { rect, radii, clip });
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
