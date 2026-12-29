//! Stock Pixel Android 17 Always-On Display (AOD) — Stufe 1 parity.
//!
//! Pure `#000000` OLED canvas with clamped burn-in pixel drift, slim clock +
//! Smartspace date, monochrome notification icon row (suppressed when FBE is
//! locked), centered UDFPS fingerprint ring, and muted bottom battery line.
//! Zero Stage-2 Carbon tags, telemetry strips, or AURA overlays.

use dios_ipc::SystemState;
use dios_tokens::{FontFace, Palette, Rect, Rgba};
use dios_widgets::{Canvas, CarbonIcon, TextAlign, draw_icon};

use crate::layouts::LayoutMetrics;
use crate::{HitAction, HitRegion};

#[derive(Debug, Clone, Default)]
pub struct AodState {
    pub screensaver_mode: bool,
    pub ltpo_hz: u32,
}

impl AodState {
    pub fn new() -> Self {
        Self {
            screensaver_mode: false,
            ltpo_hz: 1,
        }
    }
}

pub fn render_aod(
    canvas: &mut Canvas,
    pal: &Palette,
    metrics: &LayoutMetrics,
    state: &SystemState,
    drift: (f32, f32),
    screensaver: bool,
    hits: &mut Vec<HitRegion>,
) {
    render_aod_with_alpha(canvas, pal, metrics, state, drift, screensaver, 1.0, hits);
}

#[allow(clippy::too_many_arguments)]
pub fn render_aod_with_alpha(
    canvas: &mut Canvas,
    _pal: &Palette,
    metrics: &LayoutMetrics,
    state: &SystemState,
    drift: (f32, f32),
    _screensaver: bool,
    alpha: f32,
    hits: &mut Vec<HitRegion>,
) {
    let a = alpha.clamp(0.0, 1.0);
    if a <= 0.01 {
        return;
    }
    let vp = metrics.viewport;
    // Pure #000000 OLED canvas (no Stage-2 scrim/tags/telemetry).
    canvas.fill_rect(vp, Rgba::rgb(0, 0, 0).with_alpha_f32(a));

    let dx = drift.0.clamp(-6.0, 6.0);
    let dy = drift.1.clamp(-6.0, 6.0);

    let fg_clock = Rgba::rgb(236, 224, 212).with_alpha_f32(a);
    let fg_muted = Rgba::rgb(176, 168, 160).with_alpha_f32(a);
    let fg_icon = Rgba::rgb(208, 200, 192).with_alpha_f32(a);
    let fg_foot = Rgba::rgb(172, 166, 160).with_alpha_f32(a);

    // Upper-center slim stacked or single-line Pixel 17 AOD clock
    let clock_w = (vp.w - 48.0).min(360.0);
    let cx = vp.x + (vp.w - clock_w) * 0.5 + dx;
    let cy = vp.y + (vp.h * 0.19).clamp(112.0, 196.0) + dy;

    if let Some((hh, mm)) = state.time_label.split_once(':') {
        let hh_str = if hh.len() == 1 {
            format!("0{hh}")
        } else {
            hh.to_string()
        };
        canvas.draw_text(
            Rect::new(cx, cy, clock_w, 86.0),
            &hh_str,
            FontFace::PlexSansLight,
            92.0,
            fg_clock,
            TextAlign::Center,
        );
        canvas.draw_text(
            Rect::new(cx, cy + 78.0, clock_w, 86.0),
            mm,
            FontFace::PlexSansLight,
            92.0,
            fg_clock,
            TextAlign::Center,
        );
    } else {
        canvas.draw_text(
            Rect::new(cx, cy + 28.0, clock_w, 96.0),
            &state.time_label,
            FontFace::PlexSansLight,
            88.0,
            fg_clock,
            TextAlign::Center,
        );
    }

    // Smartspace date beneath clock
    let date_y = cy + 174.0;
    canvas.draw_text(
        Rect::new(cx, date_y, clock_w, 26.0),
        &state.date_label,
        FontFace::PlexSansMedium,
        16.0,
        fg_muted,
        TextAlign::Center,
    );

    // Monochrome notification icons row (or lock icon when FBE CE storage is still locked)
    let row_y = date_y + 42.0;
    if !state.keyguard.storage_unlocked {
        let lock_sz = 18.0;
        let lx = vp.x + vp.w * 0.5 - lock_sz * 0.5 + dx;
        draw_icon(canvas, CarbonIcon::Lock, lx, row_y, lock_sz, fg_muted);
        canvas.draw_text(
            Rect::new(cx, row_y + 24.0, clock_w, 20.0),
            "Restarted · PIN required",
            FontFace::PlexSansRegular,
            13.0,
            fg_muted,
            TextAlign::Center,
        );
    } else if !state.notifications.is_empty() {
        let max_icons = 4usize;
        let visible = state.notifications.len().min(max_icons);
        let has_overflow = state.notifications.len() > max_icons;
        let isz = 18.0;
        let gap = 14.0;
        let overflow_w = if has_overflow { 12.0 } else { 0.0 };
        let total_w = visible as f32 * isz + (visible.saturating_sub(1) as f32) * gap + overflow_w;
        let mut ix = vp.x + (vp.w - total_w) * 0.5 + dx;
        for notif in state.notifications.iter().take(visible) {
            let icon = aod_notif_icon(notif.category.as_deref(), &notif.app_name);
            draw_icon(canvas, icon, ix, row_y, isz, fg_icon);
            ix += isz + gap;
        }
        if has_overflow {
            canvas.fill_circle(ix + 2.0, row_y + isz * 0.5, 2.5, fg_muted);
        }
    }

    // Wake-from-AOD full-screen tap hit region (placed below UDFPS ring so ring takes precedence).
    if a >= 0.5 {
        hits.push(HitRegion {
            rect: vp,
            action: HitAction::WakeFromAod,
        });
    }

    // Centered UDFPS fingerprint ring (only when biometric is allowed: unlocked CE + no lockout)
    if state.keyguard.can_use_biometric() {
        let (udfps_cx, udfps_cy, udfps_r) =
            if let Some((cx_n, cy_n, r_dp)) = state.keyguard.udfps_geometry() {
                (
                    vp.x + vp.w * cx_n.clamp(0.15, 0.85) + dx,
                    vp.y + vp.h * cy_n.clamp(0.25, 0.92) + dy,
                    r_dp.clamp(22.0, 48.0),
                )
            } else {
                let r = 68.6 * 0.5;
                let max_y = (vp.y + vp.h - 108.0).max(vp.y + 180.0);
                let min_y = (vp.y + 240.0).min(max_y);
                (
                    vp.x + vp.w * 0.5 + dx,
                    vp.y + (vp.h * 0.756).clamp(min_y - vp.y, max_y - vp.y) + dy,
                    r,
                )
            };
        let udfps_d = udfps_r * 2.0;
        canvas.stroke_circle(
            udfps_cx,
            udfps_cy,
            udfps_r,
            1.5,
            Rgba::rgb(176, 176, 176).with_alpha_f32(a),
        );
        draw_icon(
            canvas,
            CarbonIcon::Fingerprint,
            udfps_cx - 17.0,
            udfps_cy - 17.0,
            34.0,
            Rgba::rgb(212, 212, 212).with_alpha_f32(a),
        );
        if a >= 0.5 {
            hits.push(HitRegion {
                rect: Rect::new(udfps_cx - udfps_r, udfps_cy - udfps_r, udfps_d, udfps_d),
                action: HitAction::TriggerBiometric,
            });
        }
    }

    // Bottom muted battery / charging indication
    let foot_y = vp.y + vp.h - 68.0 + dy;
    let bat_text = if state.keyguard.is_locked_out() {
        format!("Try again in {}s", state.keyguard.lockout_remaining_secs())
    } else if state.battery.charging {
        if state.battery.wattage_w < 7.5 {
            format!("{}% • Charging slowly", state.battery.percent)
        } else if state.battery.wattage_w >= 15.0 {
            format!("{}% • Charging rapidly", state.battery.percent)
        } else {
            format!("{}% • Charging", state.battery.percent)
        }
    } else {
        format!("{}%", state.battery.percent)
    };
    canvas.draw_text(
        Rect::new(cx, foot_y, clock_w, 22.0),
        bat_text,
        FontFace::PlexSansRegular,
        13.5,
        fg_foot,
        TextAlign::Center,
    );
}

fn aod_notif_icon(category: Option<&str>, app_name: &str) -> CarbonIcon {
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
