//! Stock Pixel Android 17 Lockscreen, Notification Shelf, Media Chip & M3E Bouncer (Stufe 1 parity).
//!
//! Grounded directly in `refs/pixel17-dump/screenshots/01_lockscreen.png` and
//! `ui-xml/01_lockscreen.xml`. Zero Stage-2 Carbon/AURA widgets, accent rails,
//! or orbital radials are rendered in Stufe 1.

use dios_ipc::{CredentialType, NotificationItem, SystemState};
use dios_motion::{M3Spring, Spring1D};
use dios_tokens::{
    BlurTokens, FontFace, M3ColorScheme, M3ERadii, M3TypeScale, MotionMode, NotificationGeometry,
    Palette, Pixel17Display, Rect, Rgba, ScrimTokens, measure_text, truncate_to_width,
};
use dios_widgets::{Canvas, CarbonIcon, TextAlign, draw_icon};

use crate::layouts::LayoutMetrics;
use crate::panels::range_progress;
use crate::systembar::draw_gestural_home_pill;
use crate::{HitAction, HitRegion};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ThumbSide {
    #[default]
    Right,
    Left,
}

#[derive(Debug, Clone)]
pub struct LockscreenState {
    pub widget_page: usize,
    pub pin_open: bool,
    pub pin_buffer: String,
    pub pin_error: bool,
    pub media_playing: bool,
    pub last_thumb_side: ThumbSide,
    pub pattern_nodes: Vec<u8>,
    pub bouncer_mode: CredentialType,
    pub emergency_notice: bool,
    pub auth_pending: bool,
    pub show_password: bool,
    pub bouncer_spring: Spring1D,
    pub doze_spring: Spring1D,
    pub clock_large_spring: Spring1D,
    pub unlock_spring: Spring1D,
    pub unlock_drag_frac: f32,
    pub unlock_dragging: bool,
    pub lock_enter_spring: Spring1D,
    pub pin_error_shake_spring: Spring1D,
    clock_morph_initialized: bool,
    doze_initialized: bool,
}

impl Default for LockscreenState {
    fn default() -> Self {
        Self {
            widget_page: 0,
            pin_open: false,
            pin_buffer: String::new(),
            pin_error: false,
            media_playing: false,
            last_thumb_side: ThumbSide::Right,
            pattern_nodes: Vec::new(),
            bouncer_mode: CredentialType::Pin,
            emergency_notice: false,
            auth_pending: false,
            show_password: false,
            bouncer_spring: Spring1D::settled(0.0, M3Spring::ExpressiveSpatialDefault.params()),
            doze_spring: Spring1D::settled(0.0, M3Spring::StandardSpatialDefault.params()),
            clock_large_spring: Spring1D::settled(0.0, M3Spring::ExpressiveSpatialDefault.params()),
            unlock_spring: Spring1D::settled(0.0, M3Spring::StandardSpatialSlow.params()),
            unlock_drag_frac: 0.0,
            unlock_dragging: false,
            lock_enter_spring: Spring1D::settled(1.0, M3Spring::StandardSpatialDefault.params()),
            pin_error_shake_spring: Spring1D::settled(
                0.0,
                M3Spring::ExpressiveSpatialFast.params(),
            ),
            clock_morph_initialized: false,
            doze_initialized: false,
        }
    }
}

impl LockscreenState {
    pub fn set_pin_open(&mut self, open: bool, mode: MotionMode) {
        self.pin_open = open;
        self.bouncer_spring.params = M3Spring::ExpressiveSpatialDefault.resolve(mode);
        let target = if open { 1.0 } else { 0.0 };
        if mode == MotionMode::Reduced {
            self.bouncer_spring.snap(target);
        } else {
            self.bouncer_spring.set_target(target);
        }
    }

    pub fn trigger_unlock_fade(&mut self, mode: MotionMode) {
        let start = (1.0 - self.unlock_drag_frac).clamp(0.15, 1.0);
        self.unlock_dragging = false;
        self.unlock_drag_frac = 0.0;
        if mode == MotionMode::Reduced {
            self.unlock_spring.snap(0.0);
        } else {
            self.unlock_spring.params = M3Spring::StandardSpatialSlow.resolve(mode);
            self.unlock_spring.snap(start);
            self.unlock_spring.set_target(0.0);
        }
    }

    pub fn is_unlock_fading(&self) -> bool {
        self.unlock_spring.value > 0.02
    }

    /// Direct-mutation guard so tests setting `ls.pin_open = true` still render the bouncer immediately.
    pub fn effective_bouncer_t(&self) -> f32 {
        let expected = if self.pin_open { 1.0 } else { 0.0 };
        if (self.bouncer_spring.target - expected).abs() > 0.01 {
            expected
        } else {
            self.bouncer_spring.value.clamp(0.0, 1.0)
        }
    }

    pub fn doze_progress(&self, is_aod: bool) -> f32 {
        if !self.doze_initialized {
            if is_aod { 1.0 } else { 0.0 }
        } else {
            self.doze_spring.value.clamp(0.0, 1.0)
        }
    }

    pub fn tick(&mut self, dt_sec: f32, mode: MotionMode, has_content_below: bool, is_aod: bool) {
        let b_target = if self.pin_open { 1.0 } else { 0.0 };
        if (self.bouncer_spring.target - b_target).abs() > 0.01 {
            self.bouncer_spring.params = M3Spring::ExpressiveSpatialDefault.resolve(mode);
            if mode == MotionMode::Reduced {
                self.bouncer_spring.snap(b_target);
            } else {
                self.bouncer_spring.set_target(b_target);
            }
        }
        self.bouncer_spring.step_with_mode(dt_sec, mode);

        let clock_target = if has_content_below { 0.0 } else { 1.0 };
        if !self.clock_morph_initialized {
            self.clock_large_spring.snap(clock_target);
            self.clock_morph_initialized = true;
        } else {
            self.clock_large_spring.set_target(clock_target);
            if mode == MotionMode::Reduced {
                self.clock_large_spring.snap(clock_target);
            } else {
                self.clock_large_spring.step_with_mode(dt_sec, mode);
            }
        }

        let doze_target = if is_aod { 1.0 } else { 0.0 };
        if !self.doze_initialized {
            self.doze_spring.snap(doze_target);
            self.doze_initialized = true;
        } else {
            self.doze_spring.set_target(doze_target);
            if mode == MotionMode::Reduced {
                self.doze_spring.snap(doze_target);
            } else {
                self.doze_spring.step_with_mode(dt_sec, mode);
            }
        }

        self.unlock_spring.step_with_mode(dt_sec, mode);
        if !self.unlock_dragging && self.unlock_drag_frac > 0.0 {
            self.unlock_drag_frac = (self.unlock_drag_frac - dt_sec * 4.5).max(0.0);
        }
        self.lock_enter_spring.step_with_mode(dt_sec, mode);
        self.pin_error_shake_spring.step_with_mode(dt_sec, mode);
    }

    pub fn trigger_lock_enter(&mut self, mode: MotionMode) {
        if mode == MotionMode::Reduced {
            self.lock_enter_spring.snap(1.0);
        } else {
            self.lock_enter_spring.params = M3Spring::StandardSpatialDefault.resolve(mode);
            self.lock_enter_spring.snap(0.0);
            self.lock_enter_spring.set_target(1.0);
        }
    }

    pub fn trigger_pin_error_shake(&mut self, mode: MotionMode) {
        if mode == MotionMode::Reduced {
            self.pin_error_shake_spring.snap(0.0);
        } else {
            self.pin_error_shake_spring.params = M3Spring::ExpressiveSpatialFast.resolve(mode);
            self.pin_error_shake_spring.snap(1.0);
            self.pin_error_shake_spring.set_target(0.0);
        }
    }

    pub fn has_active_animations(&self) -> bool {
        self.unlock_dragging
            || self.unlock_drag_frac > 0.005
            || !self.bouncer_spring.is_settled()
            || !self.doze_spring.is_settled()
            || !self.clock_large_spring.is_settled()
            || !self.unlock_spring.is_settled()
            || !self.lock_enter_spring.is_settled()
            || !self.pin_error_shake_spring.is_settled()
    }

    pub fn prev_page(&mut self) {
        self.widget_page = (self.widget_page + 2) % 3;
    }

    pub fn next_page(&mut self) {
        self.widget_page = (self.widget_page + 1) % 3;
    }

    pub fn push_pin_digit(&mut self, ch: char) {
        if self.pin_buffer.len() < 16 {
            self.pin_buffer.push(ch);
            self.pin_error = false;
        }
    }

    pub fn push_pattern_node(&mut self, node: u8) {
        if (1..=9).contains(&node) && !self.pattern_nodes.contains(&node) {
            self.pattern_nodes.push(node);
            self.pin_error = false;
        }
    }

    pub fn clear_pin(&mut self) {
        self.clear_credential();
    }

    pub fn clear_credential(&mut self) {
        self.pin_buffer.clear();
        self.pattern_nodes.clear();
        self.pin_error = false;
    }

    pub fn credential_secret(&self, cred_type: CredentialType) -> String {
        match cred_type {
            CredentialType::Pattern => self
                .pattern_nodes
                .iter()
                .map(|n| char::from(b'0' + *n))
                .collect(),
            CredentialType::None => String::new(),
            CredentialType::Pin | CredentialType::Password => self.pin_buffer.clone(),
        }
    }
}

pub fn has_lockscreen_content_below(state: &SystemState) -> bool {
    let has_notifs = state.keyguard.storage_unlocked && !state.notifications.is_empty();
    let has_media =
        state.keyguard.storage_unlocked && state.keyguard.media_on_lockscreen && state.media.active;
    !state.keyguard.storage_unlocked || has_notifs || has_media
}

/// Renders the fading lockscreen chrome during `Lockscreen -> Homescreen` unlock (`500ms`, `0..0.35` fade).
pub fn render_lockscreen_unlock_exit(
    canvas: &mut Canvas,
    pal: &Palette,
    metrics: &LayoutMetrics,
    state: &SystemState,
    ls: &LockscreenState,
    scheme: &M3ColorScheme,
) {
    let rem = ls.unlock_spring.value.clamp(0.0, 1.0);
    if rem <= 0.01 {
        return;
    }
    let gone_p = 1.0 - rem;
    let fade_p = range_progress(gone_p, 0.0, 0.35);
    let fade = 1.0 - fade_p;
    if fade <= 0.01 {
        return;
    }
    let mut ignored_hits = Vec::new();
    render_lockscreen_inner(
        canvas,
        pal,
        metrics,
        state,
        ls,
        scheme,
        0.0,
        fade,
        -48.0 * fade_p,
        -72.0 * fade_p,
        false,
        &mut ignored_hits,
    );
}

#[allow(clippy::too_many_arguments)]
pub fn render_lockscreen(
    canvas: &mut Canvas,
    pal: &Palette,
    metrics: &LayoutMetrics,
    state: &SystemState,
    ls: &LockscreenState,
    scheme: &M3ColorScheme,
    shade_fraction: f32,
    hits: &mut Vec<HitRegion>,
) {
    let bouncer_t = ls.effective_bouncer_t();
    let ls_exit_p = range_progress(bouncer_t, 0.0, 0.35);
    let ls_fade = 1.0 - ls_exit_p;

    if bouncer_t < 0.99 && ls_fade > 0.01 {
        let mut ignored_hits = Vec::new();
        let ls_hits = if ls.pin_open {
            &mut ignored_hits
        } else {
            &mut *hits
        };
        render_lockscreen_inner(
            canvas,
            pal,
            metrics,
            state,
            ls,
            scheme,
            shade_fraction,
            ls_fade,
            -48.0 * ls_exit_p,
            -72.0 * ls_exit_p,
            true,
            ls_hits,
        );
    }

    if bouncer_t > 0.01 {
        let mut ignored_hits = Vec::new();
        let b_hits = if ls.pin_open {
            &mut *hits
        } else {
            &mut ignored_hits
        };
        render_bouncer(canvas, metrics, state, ls, scheme, bouncer_t, b_hits);
    }
}

#[allow(clippy::too_many_arguments)]
fn render_lockscreen_inner(
    canvas: &mut Canvas,
    _pal: &Palette,
    metrics: &LayoutMetrics,
    state: &SystemState,
    ls: &LockscreenState,
    scheme: &M3ColorScheme,
    shade_fraction: f32,
    fade_mul: f32,
    upper_extra_shift: f32,
    notif_extra_shift: f32,
    draw_home_pill: bool,
    hits: &mut Vec<HitRegion>,
) {
    let vp = metrics.viewport;
    let is_dark = scheme.is_dark;

    // 1. Pixel 17 Lockscreen scrim (`lockscreen_behind_scrim_alpha = 0.20`)
    let scrim = if is_dark {
        Rgba::from_rgba(
            0,
            0,
            0,
            (ScrimTokens::LOCKSCREEN_BEHIND_ALPHA * 255.0 * fade_mul) as u8,
        )
    } else {
        Rgba::from_rgba(255, 248, 243, (52.0 * fade_mul) as u8)
    };
    canvas.fill_rect(vp, scrim);

    // 2. Shade-coupled & unlock-drag-coupled opacity & parallax shift (plus lock-enter glide spring)
    let enter_t = ls.lock_enter_spring.value.clamp(0.0, 1.0);
    let drag_t = ls.unlock_drag_frac.clamp(0.0, 1.0);
    let ls_alpha =
        ((1.0 - shade_fraction * 1.6) * (1.0 - drag_t * 1.45) * fade_mul * enter_t).clamp(0.0, 1.0);
    let y_shift = -shade_fraction.clamp(0.0, 1.0) * 18.0 - drag_t * 56.0
        + upper_extra_shift
        + (1.0 - enter_t) * 20.0;
    let notif_shift = -shade_fraction.clamp(0.0, 1.0) * 18.0 - drag_t * 42.0
        + notif_extra_shift
        + (1.0 - enter_t) * 20.0;

    if ls_alpha <= 0.01 {
        return;
    }

    let side = NotificationGeometry::SIDE_PADDING_DP;
    let card_w = (vp.w - side * 2.0).max(200.0);
    let has_notifs = state.keyguard.storage_unlocked && !state.notifications.is_empty();
    let has_media =
        state.keyguard.storage_unlocked && state.keyguard.media_on_lockscreen && state.media.active;
    let has_content_below = has_lockscreen_content_below(state);

    let clock_color = scheme.primary.with_alpha_f32(ls_alpha);
    let date_color = if is_dark {
        Rgba::rgb(255, 255, 255).with_alpha_f32(ls_alpha)
    } else {
        scheme.on_surface.with_alpha_f32(ls_alpha)
    };
    let clock_shadow = if is_dark {
        Rgba::from_rgba(0, 0, 0, (96.0 * ls_alpha) as u8)
    } else {
        Rgba::from_rgba(255, 250, 244, (120.0 * ls_alpha) as u8)
    };

    // 3. Adaptive Clock + Smartspace Date (`clock_padding_start = 28dp`, `small = 86dp`, `large = 150/170/196dp`)
    let target_large = if has_content_below { 0.0 } else { 1.0 };
    let large_t = if !ls.clock_morph_initialized
        || (ls.clock_large_spring.target - target_large).abs() > 0.01
    {
        target_large
    } else {
        ls.clock_large_spring.value.clamp(0.0, 1.0)
    };
    let small_t = 1.0 - large_t;
    let clock_x = vp.x + 28.0;
    let clock_top = vp.y + Pixel17Display::STATUS_BAR_INSET_DP + 28.0;

    if small_t > 0.01 {
        let clock_size = M3TypeScale::LOCKSCREEN_SMALL_CLOCK_DP;
        let clock_y = clock_top + y_shift - large_t * 16.0;
        let small_h = 114.0;
        let measured_clock_w =
            measure_text(&state.time_label, FontFace::PlexSansLight, clock_size) * 1.12;
        let s_col = clock_color.with_alpha_f32(small_t);
        let s_date = date_color.with_alpha_f32(small_t);
        let s_sh = clock_shadow.with_alpha_f32(small_t);

        canvas.draw_text(
            Rect::new(
                clock_x,
                clock_y + 1.5,
                measured_clock_w.max(150.0) + 12.0,
                small_h,
            ),
            &state.time_label,
            FontFace::PlexSansLight,
            clock_size,
            s_sh,
            TextAlign::Left,
        );
        canvas.draw_text(
            Rect::new(
                clock_x,
                clock_y,
                measured_clock_w.max(150.0) + 12.0,
                small_h,
            ),
            &state.time_label,
            FontFace::PlexSansLight,
            clock_size,
            s_col,
            TextAlign::Left,
        );
        let date_x = (clock_x + measured_clock_w + 16.0).max(vp.x + 210.0);
        let date_y = clock_top + 44.0 + y_shift - large_t * 16.0;
        canvas.draw_text(
            Rect::new(date_x, date_y + 1.0, (vp.w - date_x - side).max(80.0), 26.0),
            &state.date_label,
            FontFace::PlexSansMedium,
            17.0,
            s_sh,
            TextAlign::Left,
        );
        canvas.draw_text(
            Rect::new(date_x, date_y, (vp.w - date_x - side).max(80.0), 26.0),
            &state.date_label,
            FontFace::PlexSansMedium,
            17.0,
            s_date,
            TextAlign::Left,
        );
    }

    if large_t > 0.01 {
        let clock_w = vp.w - 56.0;
        let large_sz = if vp.h >= 800.0 {
            M3TypeScale::LOCKSCREEN_LARGE_CLOCK_DP
        } else if vp.h >= 700.0 {
            170.0
        } else {
            150.0
        };
        let line_step = large_sz * 0.84;
        let box_h = large_sz * 1.1;
        let l_col = clock_color.with_alpha_f32(large_t);
        let l_date = date_color.with_alpha_f32(large_t);
        let l_sh = clock_shadow.with_alpha_f32(large_t);
        // Vertically center the 2-line clock block between top area and UDFPS ring.
        let udfps_top_est = vp.y + vp.h * 0.756 - 48.0;
        let clock_block_h = 48.0 + line_step + large_sz * 0.85;
        let centered_top = (clock_top + (udfps_top_est - clock_top - clock_block_h) * 0.5)
            .clamp(clock_top, clock_top + 110.0);
        let base_y = centered_top + y_shift + (1.0 - large_t) * 18.0;

        canvas.draw_text(
            Rect::new(clock_x, base_y + 1.0, clock_w, 26.0),
            &state.date_label,
            FontFace::PlexSansMedium,
            17.0,
            l_sh,
            TextAlign::Left,
        );
        canvas.draw_text(
            Rect::new(clock_x, base_y, clock_w, 26.0),
            &state.date_label,
            FontFace::PlexSansMedium,
            17.0,
            l_date,
            TextAlign::Left,
        );
        let hh_y = base_y + 48.0;
        if let Some((hh, mm)) = state.time_label.split_once(':') {
            let hh_str = if hh.len() == 1 {
                format!("0{hh}")
            } else {
                hh.to_string()
            };
            canvas.draw_text(
                Rect::new(vp.x, hh_y + 2.0, vp.w, box_h),
                &hh_str,
                FontFace::PlexSansRegular,
                large_sz,
                l_sh,
                TextAlign::Center,
            );
            canvas.draw_text(
                Rect::new(vp.x, hh_y, vp.w, box_h),
                &hh_str,
                FontFace::PlexSansRegular,
                large_sz,
                l_col,
                TextAlign::Center,
            );
            canvas.draw_text(
                Rect::new(vp.x, hh_y + line_step + 2.0, vp.w, box_h),
                mm,
                FontFace::PlexSansRegular,
                large_sz,
                l_sh,
                TextAlign::Center,
            );
            canvas.draw_text(
                Rect::new(vp.x, hh_y + line_step, vp.w, box_h),
                mm,
                FontFace::PlexSansRegular,
                large_sz,
                l_col,
                TextAlign::Center,
            );
        } else {
            canvas.draw_text(
                Rect::new(vp.x, hh_y + 32.0 + 2.0, vp.w, box_h),
                &state.time_label,
                FontFace::PlexSansLight,
                (large_sz * 0.68).round(),
                l_sh,
                TextAlign::Center,
            );
            canvas.draw_text(
                Rect::new(vp.x, hh_y + 32.0, vp.w, box_h),
                &state.time_label,
                FontFace::PlexSansLight,
                (large_sz * 0.68).round(),
                l_col,
                TextAlign::Center,
            );
        }
    }

    // 4. Notification / FBE Area (`y = 183.1dp`, `small_clock_height` + `6dp` offset)
    let mut next_y = clock_top + 114.0 + notif_shift;
    if !state.keyguard.storage_unlocked {
        let fbe_rect = Rect::new(vp.x + side, next_y, card_w, 88.0);
        render_fbe_notice_card(canvas, fbe_rect, state, scheme, ls_alpha, hits);
        next_y += 96.0;
    } else if has_notifs {
        let row_h = NotificationGeometry::ROW_COLLAPSED_HEIGHT_DP;
        let row_gap = 6.1;
        let visible_cards = state.notifications.len().min(2);
        for (idx, notif) in state.notifications.iter().take(visible_cards).enumerate() {
            let rect = Rect::new(vp.x + side, next_y, card_w, row_h);
            render_lockscreen_notif_card(canvas, rect, notif, idx == 0, scheme, ls_alpha, hits);
            next_y += row_h + row_gap;
        }

        // Notification Icon Shelf Pill (`notificationShelf`: `[42,875][226,1001]` @ 420dpi)
        if state.notifications.len() > visible_cards {
            let overflow = &state.notifications[visible_cards..];
            render_notification_shelf(
                canvas,
                vp.x + side,
                next_y,
                overflow,
                scheme,
                ls_alpha,
                hits,
            );
            next_y += 54.0;
        }
    }

    // 5. Compact Lockscreen Media Chip (only when CE unlocked + media_on_lockscreen + fits above UDFPS)
    if has_media && next_y + 96.0 <= vp.y + 616.0 {
        let media_rect = Rect::new(vp.x + side, next_y + 4.0, card_w, 96.0);
        render_lockscreen_media_chip(canvas, media_rect, state, scheme, ls_alpha, hits);
    }

    // 6. Centered UDFPS / Lock Circle (real `SensorLocationInternal` geometry when reported)
    let (udfps_cx, udfps_cy, udfps_r) =
        if let Some((cx_n, cy_n, r_dp)) = state.keyguard.udfps_geometry() {
            let r = r_dp.clamp(22.0, 48.0);
            (
                vp.x + vp.w * cx_n.clamp(0.15, 0.85),
                vp.y + vp.h * cy_n.clamp(0.25, 0.92) + y_shift * 0.25,
                r,
            )
        } else {
            let r = 68.6 * 0.5;
            let max_y = (vp.y + vp.h - 120.0).max(vp.y + 180.0);
            let min_y = (vp.y + 240.0).min(max_y);
            (
                vp.x + vp.w * 0.5,
                vp.y + (vp.h * 0.756).clamp(min_y - vp.y, max_y - vp.y) + y_shift * 0.25,
                r,
            )
        };
    let udfps_d = udfps_r * 2.0;
    let circle_bg = scheme
        .surface_container_high
        .with_alpha(if is_dark { 228 } else { 235 })
        .with_alpha_f32(ls_alpha);
    let icon_fg = if is_dark {
        Rgba::rgb(255, 255, 255).with_alpha_f32(ls_alpha)
    } else {
        scheme.on_surface.with_alpha_f32(ls_alpha)
    };
    canvas.fill_circle(udfps_cx, udfps_cy, udfps_r, circle_bg);
    let can_bio = state.keyguard.can_use_biometric();
    draw_icon(
        canvas,
        if can_bio {
            CarbonIcon::Fingerprint
        } else {
            CarbonIcon::Lock
        },
        udfps_cx - 15.0,
        udfps_cy - 15.0,
        30.0,
        icon_fg,
    );
    hits.push(HitRegion {
        rect: Rect::new(udfps_cx - udfps_r, udfps_cy - udfps_r, udfps_d, udfps_d),
        action: if can_bio {
            HitAction::TriggerBiometric
        } else {
            HitAction::LockscreenOpenPin
        },
    });

    // 7. Bottom Quick Shortcuts (`48dp` circles, flashlight left / camera right)
    let shortcut_sz = 48.0;
    let shortcut_y = vp.y + vp.h - 95.0;
    let torch_bg = if state.flashlight {
        scheme.primary.with_alpha_f32(ls_alpha)
    } else {
        circle_bg
    };
    let torch_fg = if state.flashlight {
        scheme.on_primary.with_alpha_f32(ls_alpha)
    } else {
        icon_fg
    };
    let torch_rect = Rect::new(vp.x + side, shortcut_y, shortcut_sz, shortcut_sz);
    canvas.backdrop_blur_layered(
        torch_rect,
        [shortcut_sz * 0.5; 4],
        BlurTokens::VOLUME_DIALOG_DP * ls_alpha,
        torch_bg,
        Rgba::from_rgba(0, 0, 0, 0),
    );
    draw_icon(
        canvas,
        CarbonIcon::TorchLamp,
        torch_rect.x + 13.0,
        torch_rect.y + 13.0,
        22.0,
        torch_fg,
    );
    hits.push(HitRegion {
        rect: torch_rect,
        action: HitAction::ToggleFlashlight,
    });

    let cam_rect = Rect::new(
        vp.x + vp.w - side - shortcut_sz,
        shortcut_y,
        shortcut_sz,
        shortcut_sz,
    );
    canvas.backdrop_blur_layered(
        cam_rect,
        [shortcut_sz * 0.5; 4],
        BlurTokens::VOLUME_DIALOG_DP * ls_alpha,
        circle_bg,
        Rgba::from_rgba(0, 0, 0, 0),
    );
    draw_icon(
        canvas,
        CarbonIcon::Camera,
        cam_rect.x + 13.0,
        cam_rect.y + 13.0,
        22.0,
        icon_fg,
    );
    hits.push(HitRegion {
        rect: cam_rect,
        action: HitAction::LaunchCamera,
    });

    // 8. Keyguard Indication Text (`[42,2130][1038,2256]` @ 420dpi -> y = 811.4dp..859.4dp)
    let ind_text = if state.keyguard.is_locked_out() {
        format!("Try again in {}s", state.keyguard.lockout_remaining_secs())
    } else if !state.keyguard.storage_unlocked {
        "Unlock after restart".to_string()
    } else if state.battery.charging {
        if state.battery.wattage_w < 7.5 {
            format!("{}% • Charging slowly", state.battery.percent)
        } else if state.battery.wattage_w >= 15.0 {
            format!("{}% • Charging rapidly", state.battery.percent)
        } else {
            format!("{}% • Charging", state.battery.percent)
        }
    } else if state.keyguard.emergency_only {
        "Emergency calls only".to_string()
    } else if state.keyguard.credential_type == CredentialType::None {
        format!("{}% · Swipe up to unlock", state.battery.percent)
    } else {
        format!("{}%", state.battery.percent)
    };
    let ind_color = if state.keyguard.is_locked_out() {
        scheme.error.with_alpha_f32(ls_alpha)
    } else if is_dark {
        Rgba::rgb(255, 255, 255).with_alpha_f32(ls_alpha)
    } else {
        scheme.on_surface.with_alpha_f32(ls_alpha)
    };
    let ind_rect = Rect::new(vp.x + 74.0, vp.y + vp.h - 76.0, vp.w - 148.0, 36.0);
    canvas.draw_text(
        ind_rect,
        ind_text,
        FontFace::PlexSansMedium,
        13.5,
        ind_color,
        TextAlign::Center,
    );
    hits.push(HitRegion {
        rect: ind_rect,
        action: HitAction::LockscreenOpenPin,
    });

    // 9. Bottom gestural home pill
    if draw_home_pill {
        draw_gestural_home_pill(canvas, vp, is_dark, 0.0);
    }
}

fn render_fbe_notice_card(
    canvas: &mut Canvas,
    rect: Rect,
    state: &SystemState,
    scheme: &M3ColorScheme,
    alpha: f32,
    hits: &mut Vec<HitRegion>,
) {
    let card_bg = if scheme.is_dark {
        Rgba::from_rgba(26, 18, 11, 228).with_alpha_f32(alpha)
    } else {
        Rgba::from_rgba(245, 235, 225, 238).with_alpha_f32(alpha)
    };
    let icon_bg = scheme.primary.with_alpha_f32(alpha);
    let icon_fg = scheme.on_primary.with_alpha_f32(alpha);
    canvas.fill_rounded_rect(rect, [M3ERadii::NOTIF_OUTER; 4], card_bg);
    canvas.fill_circle(rect.x + 36.0, rect.y + rect.h * 0.5, 20.0, icon_bg);
    draw_icon(
        canvas,
        CarbonIcon::Lock,
        rect.x + 26.0,
        rect.y + rect.h * 0.5 - 10.0,
        20.0,
        icon_fg,
    );

    let tx = rect.x + 72.0;
    let tw = (rect.w - 88.0).max(80.0);
    canvas.draw_text(
        Rect::new(tx, rect.y + 18.0, tw, 22.0),
        "Device locked after restart",
        FontFace::PlexSansMedium,
        15.0,
        scheme.on_surface.with_alpha_f32(alpha),
        TextAlign::Left,
    );
    let sub = if state.alarm_active {
        "Enter PIN to decrypt · Alarm active"
    } else {
        "Enter PIN to decrypt storage & notifications"
    };
    canvas.draw_text(
        Rect::new(tx, rect.y + 42.0, tw, 28.0),
        truncate_to_width(sub, FontFace::PlexSansRegular, 13.0, tw),
        FontFace::PlexSansRegular,
        13.0,
        scheme.on_surface_variant.with_alpha_f32(alpha),
        TextAlign::Left,
    );

    hits.push(HitRegion {
        rect,
        action: HitAction::LockscreenOpenPin,
    });
}

fn render_lockscreen_notif_card(
    canvas: &mut Canvas,
    rect: Rect,
    notif: &NotificationItem,
    featured: bool,
    scheme: &M3ColorScheme,
    alpha: f32,
    hits: &mut Vec<HitRegion>,
) {
    let (bg, icon_bg, icon_fg, title_col, body_col, chip_bg) = if featured {
        if scheme.is_dark {
            (
                scheme.primary.with_alpha_f32(alpha),
                Rgba::from_rgba(32, 24, 16, 255).with_alpha_f32(alpha),
                scheme.primary.with_alpha_f32(alpha),
                scheme.on_primary.with_alpha_f32(alpha),
                scheme.on_primary.with_alpha_f32(alpha * 0.85),
                Rgba::from_rgba(32, 24, 16, 36).with_alpha_f32(alpha),
            )
        } else {
            (
                scheme.primary_container.with_alpha_f32(alpha),
                scheme.primary.with_alpha_f32(alpha),
                scheme.on_primary.with_alpha_f32(alpha),
                scheme.on_primary_container.with_alpha_f32(alpha),
                scheme.on_primary_container.with_alpha_f32(alpha * 0.82),
                Rgba::from_rgba(130, 86, 33, 30).with_alpha_f32(alpha),
            )
        }
    } else if scheme.is_dark {
        (
            Rgba::from_rgba(26, 18, 11, 226).with_alpha_f32(alpha),
            scheme.primary.with_alpha_f32(alpha),
            scheme.on_primary.with_alpha_f32(alpha),
            scheme.on_surface.with_alpha_f32(alpha),
            scheme.on_surface_variant.with_alpha_f32(alpha),
            Rgba::from_rgba(255, 255, 255, 26).with_alpha_f32(alpha),
        )
    } else {
        (
            Rgba::from_rgba(245, 235, 225, 236).with_alpha_f32(alpha),
            scheme.primary.with_alpha_f32(alpha),
            scheme.on_primary.with_alpha_f32(alpha),
            scheme.on_surface.with_alpha_f32(alpha),
            scheme.on_surface_variant.with_alpha_f32(alpha),
            Rgba::from_rgba(34, 26, 18, 20).with_alpha_f32(alpha),
        )
    };

    canvas.fill_rounded_rect(rect, [M3ERadii::NOTIF_OUTER; 4], bg);

    // 40dp circular icon badge on left
    let icon_cx = rect.x + 16.0 + 20.0;
    let icon_cy = rect.y + rect.h * 0.5;
    canvas.fill_circle(icon_cx, icon_cy, 20.0, icon_bg);
    draw_icon(
        canvas,
        lockscreen_notif_icon(notif.category.as_deref(), &notif.app_name),
        icon_cx - 10.0,
        icon_cy - 10.0,
        20.0,
        icon_fg,
    );

    // Expand chevron pill on right
    let pill_w = 26.0;
    let pill_h = 18.0;
    let pill_rect = Rect::new(
        rect.x + rect.w - 16.0 - pill_w,
        rect.y + 16.0,
        pill_w,
        pill_h,
    );
    canvas.fill_pill(pill_rect, chip_bg);
    draw_icon(
        canvas,
        CarbonIcon::ChevronDown,
        pill_rect.x + 7.0,
        pill_rect.y + 3.0,
        12.0,
        title_col,
    );

    // Title + timestamp + body
    let tx = rect.x + 72.0;
    let tw = (pill_rect.x - tx - 8.0).max(80.0);
    let ts = format!(" • {}", notif.timestamp);
    let ts_w = measure_text(&ts, FontFace::PlexSansRegular, 12.5);
    let title_w = (tw - ts_w).max(40.0);
    let trunc_title = truncate_to_width(&notif.title, FontFace::PlexSansMedium, 14.5, title_w);
    let actual_tw = measure_text(&trunc_title, FontFace::PlexSansMedium, 14.5);

    canvas.draw_text(
        Rect::new(tx, rect.y + 15.0, actual_tw + 2.0, 20.0),
        trunc_title,
        FontFace::PlexSansMedium,
        14.5,
        title_col,
        TextAlign::Left,
    );
    canvas.draw_text(
        Rect::new(tx + actual_tw, rect.y + 16.0, ts_w + 4.0, 18.0),
        ts,
        FontFace::PlexSansRegular,
        12.5,
        body_col,
        TextAlign::Left,
    );
    canvas.draw_text(
        Rect::new(tx, rect.y + 37.0, tw, 20.0),
        truncate_to_width(&notif.body, FontFace::PlexSansRegular, 13.5, tw),
        FontFace::PlexSansRegular,
        13.5,
        body_col,
        TextAlign::Left,
    );

    hits.push(HitRegion {
        rect,
        action: HitAction::ToggleNotifPanel,
    });
}

fn render_notification_shelf(
    canvas: &mut Canvas,
    x: f32,
    y: f32,
    overflow: &[NotificationItem],
    scheme: &M3ColorScheme,
    alpha: f32,
    hits: &mut Vec<HitRegion>,
) {
    let max_icons = 4usize;
    let visible = overflow.len().min(max_icons);
    let has_more = overflow.len() > max_icons;
    let slot_w = 22.0;
    let pill_h = 48.0;
    let extra = if has_more { 10.0 } else { 0.0 };
    let pill_w = (26.0 + visible as f32 * slot_w + extra).max(70.0);
    let shelf = Rect::new(x, y, pill_w, pill_h);

    let bg = if scheme.is_dark {
        Rgba::from_rgba(26, 18, 11, 224).with_alpha_f32(alpha)
    } else {
        Rgba::from_rgba(245, 235, 225, 234).with_alpha_f32(alpha)
    };
    let fg = if scheme.is_dark {
        Rgba::rgb(236, 224, 212).with_alpha_f32(alpha)
    } else {
        scheme.on_surface.with_alpha_f32(alpha)
    };
    canvas.fill_pill(shelf, bg);

    let mut ix = shelf.x + 14.0;
    let iy = shelf.y + (pill_h - 16.0) * 0.5;
    for notif in overflow.iter().take(visible) {
        draw_icon(
            canvas,
            lockscreen_notif_icon(notif.category.as_deref(), &notif.app_name),
            ix,
            iy,
            16.0,
            fg,
        );
        ix += slot_w;
    }
    if has_more {
        canvas.fill_circle(ix + 2.0, shelf.y + pill_h * 0.5, 2.0, fg);
    }

    hits.push(HitRegion {
        rect: shelf,
        action: HitAction::ToggleNotifPanel,
    });
}

fn render_lockscreen_media_chip(
    canvas: &mut Canvas,
    rect: Rect,
    state: &SystemState,
    scheme: &M3ColorScheme,
    alpha: f32,
    hits: &mut Vec<HitRegion>,
) {
    let m = &state.media;
    let bg = if scheme.is_dark {
        Rgba::from_rgba(28, 20, 13, 232).with_alpha_f32(alpha)
    } else {
        Rgba::from_rgba(244, 234, 224, 238).with_alpha_f32(alpha)
    };
    canvas.fill_rounded_rect(rect, [M3ERadii::NOTIF_OUTER; 4], bg);

    // Album icon squircle
    let art = Rect::new(rect.x + 14.0, rect.y + 14.0, 44.0, 44.0);
    canvas.fill_squircle(
        art,
        14.0,
        0.85,
        scheme.primary_container.with_alpha_f32(alpha),
    );
    draw_icon(
        canvas,
        CarbonIcon::Audio,
        art.x + 11.0,
        art.y + 11.0,
        22.0,
        scheme.on_primary_container.with_alpha_f32(alpha),
    );

    let tx = rect.x + 68.0;
    let tw = (rect.w - 138.0).max(80.0);
    canvas.draw_text(
        Rect::new(tx, rect.y + 14.0, tw, 22.0),
        truncate_to_width(&m.title, FontFace::PlexSansMedium, 14.5, tw),
        FontFace::PlexSansMedium,
        14.5,
        scheme.on_surface.with_alpha_f32(alpha),
        TextAlign::Left,
    );
    canvas.draw_text(
        Rect::new(tx, rect.y + 36.0, tw, 18.0),
        truncate_to_width(
            &format!("{} · {}", m.artist, m.output_device),
            FontFace::PlexSansRegular,
            12.0,
            tw,
        ),
        FontFace::PlexSansRegular,
        12.0,
        scheme.on_surface_variant.with_alpha_f32(alpha),
        TextAlign::Left,
    );

    // Play/Pause squircle button
    let pp_sz = 44.0;
    let pp_rect = Rect::new(rect.x + rect.w - pp_sz - 14.0, rect.y + 14.0, pp_sz, pp_sz);
    canvas.fill_squircle(pp_rect, 15.0, 0.85, scheme.primary.with_alpha_f32(alpha));
    draw_icon(
        canvas,
        if m.playing {
            CarbonIcon::Pause
        } else {
            CarbonIcon::Play
        },
        pp_rect.x + 11.0,
        pp_rect.y + 11.0,
        22.0,
        scheme.on_primary.with_alpha_f32(alpha),
    );
    hits.push(HitRegion {
        rect: pp_rect,
        action: HitAction::MediaTogglePlayPause,
    });

    // Prev / Progress / Next bottom row
    let ctrl_y = rect.y + 66.0;
    let prev_r = Rect::new(rect.x + 14.0, ctrl_y - 2.0, 26.0, 26.0);
    draw_icon(
        canvas,
        CarbonIcon::SkipPrev,
        prev_r.x + 5.0,
        prev_r.y + 5.0,
        16.0,
        scheme.on_surface.with_alpha_f32(alpha),
    );
    hits.push(HitRegion {
        rect: prev_r,
        action: HitAction::MediaPrev,
    });

    let bar_x = prev_r.x + 34.0;
    let next_r = Rect::new(rect.x + rect.w - 40.0, ctrl_y - 2.0, 26.0, 26.0);
    let bar_w = (next_r.x - bar_x - 10.0).max(40.0);
    let bar_y = ctrl_y + 9.0;
    let track_col = if scheme.is_dark {
        Rgba::from_rgba(255, 255, 255, 58).with_alpha_f32(alpha)
    } else {
        Rgba::from_rgba(34, 26, 18, 42).with_alpha_f32(alpha)
    };
    canvas.fill_pill(Rect::new(bar_x, bar_y, bar_w, 4.0), track_col);
    canvas.fill_pill(
        Rect::new(
            bar_x,
            bar_y,
            (bar_w * m.progress.clamp(0.05, 1.0)).max(6.0),
            4.0,
        ),
        scheme.primary.with_alpha_f32(alpha),
    );

    draw_icon(
        canvas,
        CarbonIcon::SkipNext,
        next_r.x + 5.0,
        next_r.y + 5.0,
        16.0,
        scheme.on_surface.with_alpha_f32(alpha),
    );
    hits.push(HitRegion {
        rect: next_r,
        action: HitAction::MediaNext,
    });
}

fn render_bouncer(
    canvas: &mut Canvas,
    metrics: &LayoutMetrics,
    state: &SystemState,
    ls: &LockscreenState,
    scheme: &M3ColorScheme,
    bouncer_t: f32,
    hits: &mut Vec<HitRegion>,
) {
    let vp = metrics.viewport;
    let is_dark = scheme.is_dark;
    let locked_out = state.keyguard.is_locked_out();
    let cred_type = state.keyguard.credential_type;
    let bt = bouncer_t.clamp(0.0, 1.0);
    let content_a = range_progress(bt, 0.15, 1.0);
    let slide_y = (1.0 - bt) * 80.0;

    // 1. Real 34dp Dual-Kawase blur backdrop with Android 17 surface effect tint
    let blur_tint = if is_dark {
        Rgba::from_rgba(18, 13, 9, (178.0 * bt) as u8)
    } else {
        Rgba::from_rgba(250, 241, 232, (198.0 * bt) as u8)
    };
    canvas.backdrop_blur(vp, [0.0; 4], BlurTokens::SHADE_MAX_DP * bt, blur_tint);
    hits.push(HitRegion {
        rect: vp,
        action: HitAction::NoOp,
    });

    if content_a <= 0.01 {
        return;
    }

    let side = 24.0;
    let cw = (vp.w - side * 2.0).max(200.0);

    // 2. Top Lock Icon + Prompt Title
    let top_y = vp.y + 84.0 + slide_y;
    draw_icon(
        canvas,
        CarbonIcon::Lock,
        vp.x + vp.w * 0.5 - 14.0,
        top_y,
        28.0,
        if locked_out {
            scheme.error
        } else {
            scheme.on_surface
        }
        .with_alpha_f32(content_a),
    );
    let title = if !state.keyguard.storage_unlocked {
        "PIN required after restart"
    } else {
        match cred_type {
            CredentialType::Pattern => "Draw pattern",
            CredentialType::Password => "Enter password",
            CredentialType::None => "Swipe up to unlock",
            CredentialType::Pin => "Enter PIN",
        }
    };
    canvas.draw_text(
        Rect::new(vp.x + side, top_y + 42.0, cw, 30.0),
        title,
        FontFace::PlexSansMedium,
        21.0,
        scheme.on_surface.with_alpha_f32(content_a),
        TextAlign::Center,
    );

    // 3. Lockout Banner or Error Line
    let status_y = top_y + 82.0;
    if locked_out {
        let banner_w = cw.min(316.0);
        let banner = Rect::new(vp.x + (vp.w - banner_w) * 0.5, status_y, banner_w, 60.0);
        canvas.fill_rounded_rect(
            banner,
            [M3ERadii::LARGE_3; 4],
            scheme.error_container.with_alpha_f32(content_a),
        );
        canvas.draw_text(
            Rect::new(banner.x + 16.0, banner.y + 10.0, banner.w - 32.0, 20.0),
            "Too many attempts",
            FontFace::PlexSansMedium,
            14.5,
            scheme.on_error_container.with_alpha_f32(content_a),
            TextAlign::Center,
        );
        canvas.draw_text(
            Rect::new(banner.x + 16.0, banner.y + 32.0, banner.w - 32.0, 20.0),
            format!("Try again in {}s", state.keyguard.lockout_remaining_secs()),
            FontFace::PlexSansRegular,
            13.5,
            scheme.on_error_container.with_alpha_f32(content_a),
            TextAlign::Center,
        );
    } else if ls.pin_error {
        let err_msg = match cred_type {
            CredentialType::Pattern => {
                format!(
                    "Wrong pattern · {} attempts",
                    state.keyguard.failed_attempts
                )
            }
            CredentialType::Password => {
                format!(
                    "Wrong password · {} attempts",
                    state.keyguard.failed_attempts
                )
            }
            _ => format!("Wrong PIN · {} attempts", state.keyguard.failed_attempts),
        };
        canvas.draw_text(
            Rect::new(vp.x + side, status_y + 12.0, cw, 24.0),
            err_msg,
            FontFace::PlexSansMedium,
            14.0,
            scheme.error.with_alpha_f32(content_a),
            TextAlign::Center,
        );
    } else if ls.emergency_notice {
        canvas.draw_text(
            Rect::new(vp.x + side, status_y + 12.0, cw, 24.0),
            "Emergency calls only · Dialer ready",
            FontFace::PlexSansMedium,
            13.5,
            scheme.primary.with_alpha_f32(content_a),
            TextAlign::Center,
        );
    }

    // 4. Credential Input UI
    let body_top = status_y + 76.0;
    match cred_type {
        CredentialType::Pattern => {
            render_pattern_bouncer(
                canvas, vp, body_top, ls, scheme, locked_out, content_a, hits,
            );
        }
        CredentialType::Password => {
            render_password_bouncer(
                canvas, vp, body_top, ls, scheme, locked_out, content_a, hits,
            );
        }
        CredentialType::Pin | CredentialType::None => {
            render_pin_bouncer(
                canvas, vp, body_top, ls, scheme, locked_out, content_a, hits,
            );
        }
    }

    // 5. Footer Pills: Emergency (always active), optional Biometric, Cancel
    let foot_y = vp.y + vp.h - 94.0 + slide_y * 0.4;
    let can_bio = state.keyguard.can_use_biometric();
    let pill_h = 44.0;
    let pill_bg = if is_dark {
        Rgba::from_rgba(46, 36, 26, 224)
    } else {
        Rgba::from_rgba(226, 211, 198, 245)
    }
    .with_alpha_f32(content_a);
    let fg = scheme.on_surface.with_alpha_f32(content_a);

    if can_bio {
        let em_w = 116.0;
        let bio_w = 48.0;
        let can_w = 104.0;
        let gap = 12.0;
        let total = em_w + bio_w + can_w + gap * 2.0;
        let sx = vp.x + (vp.w - total) * 0.5;

        let em_r = Rect::new(sx, foot_y, em_w, pill_h);
        canvas.fill_pill(em_r, pill_bg);
        canvas.draw_text(
            em_r,
            "Emergency",
            FontFace::PlexSansMedium,
            13.5,
            fg,
            TextAlign::Center,
        );
        hits.push(HitRegion {
            rect: em_r,
            action: HitAction::LockscreenEmergency,
        });

        let bio_r = Rect::new(sx + em_w + gap, foot_y, bio_w, pill_h);
        canvas.fill_pill(bio_r, scheme.primary_container);
        draw_icon(
            canvas,
            CarbonIcon::Fingerprint,
            bio_r.x + (bio_r.w - 22.0) * 0.5,
            bio_r.y + (bio_r.h - 22.0) * 0.5,
            22.0,
            scheme.on_primary_container,
        );
        hits.push(HitRegion {
            rect: bio_r,
            action: HitAction::TriggerBiometric,
        });

        let can_r = Rect::new(sx + em_w + bio_w + gap * 2.0, foot_y, can_w, pill_h);
        canvas.fill_pill(can_r, pill_bg);
        canvas.draw_text(
            can_r,
            "Cancel",
            FontFace::PlexSansMedium,
            13.5,
            fg,
            TextAlign::Center,
        );
        hits.push(HitRegion {
            rect: can_r,
            action: HitAction::LockscreenClosePin,
        });
    } else {
        let em_w = 128.0;
        let can_w = 112.0;
        let gap = 16.0;
        let sx = vp.x + (vp.w - (em_w + can_w + gap)) * 0.5;

        let em_r = Rect::new(sx, foot_y, em_w, pill_h);
        canvas.fill_pill(em_r, pill_bg);
        canvas.draw_text(
            em_r,
            "Emergency",
            FontFace::PlexSansMedium,
            13.5,
            fg,
            TextAlign::Center,
        );
        hits.push(HitRegion {
            rect: em_r,
            action: HitAction::LockscreenEmergency,
        });

        let can_r = Rect::new(sx + em_w + gap, foot_y, can_w, pill_h);
        canvas.fill_pill(can_r, pill_bg);
        canvas.draw_text(
            can_r,
            "Cancel",
            FontFace::PlexSansMedium,
            13.5,
            fg,
            TextAlign::Center,
        );
        hits.push(HitRegion {
            rect: can_r,
            action: HitAction::LockscreenClosePin,
        });
    }

    draw_gestural_home_pill(canvas, vp, is_dark, 0.0);
}

#[allow(clippy::too_many_arguments)]
fn render_pin_bouncer(
    canvas: &mut Canvas,
    vp: Rect,
    body_top: f32,
    ls: &LockscreenState,
    scheme: &M3ColorScheme,
    locked_out: bool,
    content_a: f32,
    hits: &mut Vec<HitRegion>,
) {
    let alpha = (if locked_out { 0.42 } else { 1.0 }) * content_a;

    // PIN dot indicator row (min 4 slots, expands cleanly up to 8 visible)
    let dot_count = ls.pin_buffer.len().clamp(4, 8);
    let dot_r = 6.0;
    let dot_gap = 18.0;
    let dots_w = dot_count as f32 * (dot_r * 2.0) + (dot_count - 1) as f32 * dot_gap;
    let dots_x = vp.x + (vp.w - dots_w) * 0.5;
    let dots_y = body_top + 18.0;
    for i in 0..dot_count {
        let cx = dots_x + i as f32 * (dot_r * 2.0 + dot_gap) + dot_r;
        if i < ls.pin_buffer.len() {
            canvas.fill_circle(
                cx,
                dots_y,
                dot_r + 1.0,
                scheme.primary.with_alpha_f32(alpha),
            );
        } else {
            canvas.stroke_circle(
                cx,
                dots_y,
                dot_r,
                1.5,
                scheme.on_surface_variant.with_alpha_f32(alpha * 0.8),
            );
        }
    }

    // 3×4 circular M3E keypad (AOSP 17 `PinBouncer.kt`: up to `84dp` circles, `32sp` digits)
    let keys = [
        ['1', '2', '3'],
        ['4', '5', '6'],
        ['7', '8', '9'],
        ['B', '0', 'K'],
    ];
    let avail_h = (vp.h - 94.0 - (body_top + 66.0) - 36.0).max(240.0);
    let max_by_h = (avail_h - 48.0) / 4.0;
    let key_sz = 84.0_f32
        .min((vp.w - 64.0) / 3.0)
        .min(max_by_h)
        .clamp(64.0, 84.0);
    let h_gap = ((vp.w - 48.0 - key_sz * 3.0) * 0.5).clamp(12.0, 22.0);
    let v_gap = 14.0;
    let grid_w = key_sz * 3.0 + h_gap * 2.0;
    let grid_x = vp.x + (vp.w - grid_w) * 0.5;
    let grid_y = body_top + 56.0;
    let shake_amp = ls.pin_error_shake_spring.value;

    let key_bg = if scheme.is_dark {
        Rgba::from_rgba(48, 38, 28, 224).with_alpha_f32(alpha)
    } else {
        Rgba::from_rgba(222, 206, 192, 245).with_alpha_f32(alpha)
    };
    let key_fg = scheme.on_surface.with_alpha_f32(alpha);
    let submit_bg = scheme.primary_container.with_alpha_f32(alpha);
    let submit_fg = scheme.on_primary_container.with_alpha_f32(alpha);
    let back_bg = scheme.secondary_container.with_alpha_f32(alpha);
    let back_fg = scheme.on_secondary_container.with_alpha_f32(alpha);

    for (r, row) in keys.iter().enumerate() {
        let row_phase = (shake_amp * std::f32::consts::TAU * 2.0 + r as f32 * 0.55).sin();
        let row_dx = if shake_amp.abs() > 0.01 {
            row_phase * 14.0 * shake_amp
        } else {
            0.0
        };
        for (c, ch) in row.iter().enumerate() {
            let kr = Rect::new(
                grid_x + row_dx + c as f32 * (key_sz + h_gap),
                grid_y + r as f32 * (key_sz + v_gap),
                key_sz,
                key_sz,
            );
            let cx = kr.x + key_sz * 0.5;
            let cy = kr.y + key_sz * 0.5;
            match ch {
                'B' => {
                    canvas.fill_circle(cx, cy, key_sz * 0.5, back_bg);
                    draw_icon(
                        canvas,
                        CarbonIcon::ChevronLeft,
                        cx - 12.0,
                        cy - 12.0,
                        24.0,
                        back_fg,
                    );
                    if !locked_out {
                        hits.push(HitRegion {
                            rect: kr,
                            action: HitAction::PinBackspace,
                        });
                    }
                }
                'K' => {
                    canvas.fill_circle(cx, cy, key_sz * 0.5, submit_bg);
                    draw_icon(
                        canvas,
                        CarbonIcon::Checkmark,
                        cx - 13.0,
                        cy - 13.0,
                        26.0,
                        submit_fg,
                    );
                    if !locked_out {
                        hits.push(HitRegion {
                            rect: kr,
                            action: HitAction::PinSubmit,
                        });
                    }
                }
                d => {
                    canvas.fill_circle(cx, cy, key_sz * 0.5, key_bg);
                    canvas.draw_text(
                        kr,
                        d.to_string(),
                        FontFace::PlexSansRegular,
                        32.0,
                        key_fg,
                        TextAlign::Center,
                    );
                    if !locked_out {
                        hits.push(HitRegion {
                            rect: kr,
                            action: HitAction::PinDigit(*d),
                        });
                    }
                }
            }
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn render_pattern_bouncer(
    canvas: &mut Canvas,
    vp: Rect,
    body_top: f32,
    ls: &LockscreenState,
    scheme: &M3ColorScheme,
    locked_out: bool,
    content_a: f32,
    hits: &mut Vec<HitRegion>,
) {
    let alpha = (if locked_out { 0.42 } else { 1.0 }) * content_a;
    let grid_span = 224.0;
    let cell = grid_span / 2.0;
    let ox = vp.x + (vp.w - grid_span) * 0.5;
    let oy = body_top + 60.0;

    let node_pos = |id: u8| -> (f32, f32) {
        let idx = (id - 1) as usize;
        (ox + (idx % 3) as f32 * cell, oy + (idx / 3) as f32 * cell)
    };

    // Draw AOSP 17 `PatternBouncer.kt` wide translucent 28dp trail + crisp inner stroke
    for pair in ls.pattern_nodes.windows(2) {
        let (x0, y0) = node_pos(pair[0]);
        let (x1, y1) = node_pos(pair[1]);
        canvas.stroke_line(
            x0,
            y0,
            x1,
            y1,
            28.0,
            scheme.primary.with_alpha_f32(alpha * 0.22),
        );
        canvas.stroke_line(
            x0,
            y0,
            x1,
            y1,
            6.0,
            scheme.primary.with_alpha_f32(alpha * 0.90),
        );
    }

    // AOSP `keyguard_pattern_dot_size = 16dp` (active `24dp` -> radii 8dp / 12dp)
    for id in 1u8..=9 {
        let (cx, cy) = node_pos(id);
        let selected = ls.pattern_nodes.contains(&id);
        if selected {
            canvas.fill_circle(cx, cy, 18.0, scheme.primary_container.with_alpha_f32(alpha));
            canvas.fill_circle(cx, cy, 12.0, scheme.primary.with_alpha_f32(alpha));
        } else {
            canvas.fill_circle(cx, cy, 8.0, scheme.on_surface_variant.with_alpha_f32(alpha));
        }
        if !locked_out {
            hits.push(HitRegion {
                rect: Rect::new(cx - 28.0, cy - 28.0, 56.0, 56.0),
                action: HitAction::PatternNode(id),
            });
        }
    }

    let btn_y = oy + grid_span + 64.0;
    let clear_r = Rect::new(vp.x + vp.w * 0.5 - 124.0, btn_y, 112.0, 44.0);
    let ok_r = Rect::new(vp.x + vp.w * 0.5 + 12.0, btn_y, 112.0, 44.0);
    canvas.fill_pill(clear_r, scheme.secondary_container.with_alpha_f32(alpha));
    canvas.draw_text(
        clear_r,
        "Clear",
        FontFace::PlexSansMedium,
        14.0,
        scheme.on_secondary_container.with_alpha_f32(alpha),
        TextAlign::Center,
    );
    canvas.fill_pill(ok_r, scheme.primary_container.with_alpha_f32(alpha));
    canvas.draw_text(
        ok_r,
        "Confirm",
        FontFace::PlexSansMedium,
        14.0,
        scheme.on_primary_container.with_alpha_f32(alpha),
        TextAlign::Center,
    );
    if !locked_out {
        hits.push(HitRegion {
            rect: clear_r,
            action: HitAction::PinClear,
        });
        hits.push(HitRegion {
            rect: ok_r,
            action: HitAction::PinSubmit,
        });
    }
}

#[allow(clippy::too_many_arguments)]
fn render_password_bouncer(
    canvas: &mut Canvas,
    vp: Rect,
    body_top: f32,
    ls: &LockscreenState,
    scheme: &M3ColorScheme,
    locked_out: bool,
    content_a: f32,
    hits: &mut Vec<HitRegion>,
) {
    let alpha = (if locked_out { 0.42 } else { 1.0 }) * content_a;
    // AOSP 17 `PasswordBouncer.kt`: `276dp` width, `28dp` radius, reveal-toggle icon inside field
    let field_w = (vp.w - 64.0).min(276.0);
    let field_r = Rect::new(
        vp.x + (vp.w - field_w) * 0.5,
        body_top + 72.0,
        field_w,
        56.0,
    );
    canvas.fill_rounded_rect(
        field_r,
        [M3ERadii::EXTRA_LARGE_1; 4],
        scheme.surface_container_highest.with_alpha_f32(alpha),
    );
    canvas.stroke_rounded_rect(
        field_r,
        [M3ERadii::EXTRA_LARGE_1; 4],
        1.5,
        if ls.pin_error {
            scheme.error
        } else {
            scheme.primary
        }
        .with_alpha_f32(alpha),
    );
    let display_text = if ls.pin_buffer.is_empty() {
        "Password".to_string()
    } else if ls.show_password {
        ls.pin_buffer.clone()
    } else {
        "•".repeat(ls.pin_buffer.len())
    };
    canvas.draw_text(
        Rect::new(
            field_r.x + 18.0,
            field_r.y + 12.0,
            (field_r.w - 64.0).max(80.0),
            32.0,
        ),
        display_text,
        FontFace::PlexSansMedium,
        18.0,
        scheme.on_surface.with_alpha_f32(alpha),
        TextAlign::Center,
    );
    let eye_r = Rect::new(field_r.x + field_r.w - 44.0, field_r.y + 8.0, 40.0, 40.0);
    draw_icon(
        canvas,
        if ls.show_password {
            CarbonIcon::Shield
        } else {
            CarbonIcon::Lock
        },
        eye_r.x + 10.0,
        eye_r.y + 10.0,
        20.0,
        scheme.on_surface_variant.with_alpha_f32(alpha),
    );
    if !locked_out {
        hits.push(HitRegion {
            rect: eye_r,
            action: HitAction::TogglePasswordReveal,
        });
    }

    let ok_r = Rect::new(vp.x + (vp.w - 168.0) * 0.5, field_r.y + 84.0, 168.0, 48.0);
    canvas.fill_pill(ok_r, scheme.primary_container.with_alpha_f32(alpha));
    canvas.draw_text(
        ok_r,
        "Unlock",
        FontFace::PlexSansMedium,
        15.0,
        scheme.on_primary_container.with_alpha_f32(alpha),
        TextAlign::Center,
    );
    if !locked_out {
        hits.push(HitRegion {
            rect: ok_r,
            action: HitAction::PinSubmit,
        });
    }
}

fn lockscreen_notif_icon(category: Option<&str>, app_name: &str) -> CarbonIcon {
    match category {
        Some("setup") => CarbonIcon::Gear,
        Some("msg") => CarbonIcon::Bell,
        Some("usb") => CarbonIcon::Usb,
        Some("media") => CarbonIcon::Audio,
        Some("security") => CarbonIcon::Shield,
        _ => {
            let lower = app_name.to_ascii_lowercase();
            if lower.contains("setup") || lower.contains("settings") {
                CarbonIcon::Gear
            } else if lower.contains("sim") || lower.contains("system") {
                CarbonIcon::Usb
            } else if lower.contains("play") || lower.contains("music") {
                CarbonIcon::Audio
            } else {
                CarbonIcon::Bell
            }
        }
    }
}
