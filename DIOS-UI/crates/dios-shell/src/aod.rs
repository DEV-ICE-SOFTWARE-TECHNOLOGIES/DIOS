//! DIOS Always-On Display (AOD) & OLED Screensaver: pure #000000 OLED canvas,
//! burn-in pixel drift, IBM Plex Mono clock, 3-silo counters & morph-to-lockscreen.

use dios_ipc::{NotificationSilo, SystemState};
use dios_tokens::{FontFace, HAIRLINE_WIDTH, Palette, Rect, TypeScale, ibm};
use dios_widgets::{Canvas, CarbonTag, TagVariant, TextAlign};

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
    let vp = metrics.viewport;
    // Pure #000000 OLED base (except when screensaver shader shines through slightly)
    let bg_alpha = if screensaver { 120 } else { 246 };
    canvas.fill_rect(vp, ibm::TRUE_BLACK.with_alpha(bg_alpha));

    let dx = drift.0;
    let dy = drift.1;

    let clock_w = (vp.w - 48.0).min(360.0);
    let cx = vp.x + (vp.w - clock_w) * 0.5 + dx;
    let cy = vp.y + vp.h * 0.24 + dy;

    canvas.draw_text(
        Rect::new(cx, cy, clock_w, 64.0),
        &state.time_label,
        FontFace::PlexMonoRegular,
        52.0,
        ibm::GRAY_10,
        TextAlign::Center,
    );
    canvas.draw_text(
        Rect::new(cx, cy + 68.0, clock_w, 22.0),
        &state.date_label,
        FontFace::PlexSansMedium,
        TypeScale::BODY,
        ibm::GRAY_40,
        TextAlign::Center,
    );

    // 3-Silo notification counters: D:n  L:n  S:n
    let direct_n = state
        .notifications
        .iter()
        .filter(|n| n.silo == NotificationSilo::Direct)
        .count();
    let live_n = state
        .notifications
        .iter()
        .filter(|n| n.silo == NotificationSilo::Live)
        .count();
    let silent_n = state
        .notifications
        .iter()
        .filter(|n| n.silo == NotificationSilo::Silent)
        .count();

    let silo_y = cy + 108.0;
    let badge_w = 68.0;
    let total_w = badge_w * 3.0 + 16.0;
    let bx = vp.x + (vp.w - total_w) * 0.5 + dx;
    CarbonTag::new(
        Rect::new(bx, silo_y, badge_w, 24.0),
        &format!("D:{direct_n}"),
        if direct_n > 0 {
            TagVariant::Signal
        } else {
            TagVariant::Gray
        },
    )
    .render(canvas, pal);
    CarbonTag::new(
        Rect::new(bx + badge_w + 8.0, silo_y, badge_w, 24.0),
        &format!("L:{live_n}"),
        if live_n > 0 {
            TagVariant::Blue
        } else {
            TagVariant::Gray
        },
    )
    .render(canvas, pal);
    CarbonTag::new(
        Rect::new(bx + (badge_w + 8.0) * 2.0, silo_y, badge_w, 24.0),
        &format!("S:{silent_n}"),
        TagVariant::Gray,
    )
    .render(canvas, pal);

    // Bottom OLED telemetry strip (Charging wattage + LTPO 1 HZ badge)
    let foot_y = vp.y + vp.h - 92.0 + dy;
    let pwr_str = if state.battery.charging {
        format!(
            "+{:.1} W  ·  {}%",
            state.battery.wattage_w, state.battery.percent
        )
    } else {
        format!("BAT {}%", state.battery.percent)
    };
    canvas.draw_text(
        Rect::new(cx, foot_y, clock_w, 20.0),
        pwr_str,
        FontFace::PlexMonoRegular,
        TypeScale::MONO_TELEMETRY,
        if state.battery.charging {
            pal.signal_connected
        } else {
            ibm::GRAY_40
        },
        TextAlign::Center,
    );
    let mode_badge = if screensaver {
        "ARCHITECTURAL AXIS · TIPPEN ZUM WECKEN"
    } else {
        "DIOS AOD · 1 HZ LTPO · TIPPEN ZUM WECKEN"
    };
    canvas.stroke_rect(
        Rect::new(cx, foot_y + 26.0, clock_w, 24.0),
        HAIRLINE_WIDTH,
        ibm::GRAY_80,
    );
    canvas.draw_text(
        Rect::new(cx, foot_y + 26.0, clock_w, 24.0),
        mode_badge,
        FontFace::PlexMonoRegular,
        10.0,
        ibm::GRAY_50,
        TextAlign::Center,
    );

    hits.push(HitRegion {
        rect: vp,
        action: HitAction::WakeFromAod,
    });
}
