//! Hardware-Röntgen-Klappe (Hardware X-Ray Flap): live wattage, thermal, BT codec,
//! display gamut/Hz, RAM/ZRAM, and hard CAM/MIC/GPS privacy kill-switches.

use dios_ipc::SystemState;
use dios_motion::{M3Spring, Spring1D};
use dios_tokens::{FontFace, GRID_UNIT, HAIRLINE_WIDTH, MotionMode, Palette, Rect, TypeScale};
use dios_widgets::{
    ButtonVariant, Canvas, CarbonButton, CarbonListRow, CarbonTag, TagVariant, TextAlign,
};

use crate::layouts::LayoutMetrics;
use crate::{HitAction, HitRegion};

#[derive(Debug, Clone)]
pub struct XrayState {
    pub open: bool,
    pub spring: Spring1D,
}

impl Default for XrayState {
    fn default() -> Self {
        Self {
            open: false,
            spring: Spring1D::settled(0.0, M3Spring::ExpressiveSpatialDefault.params()),
        }
    }
}

impl XrayState {
    pub fn toggle(&mut self, mode: MotionMode) -> bool {
        self.open = !self.open;
        let target = if self.open { 1.0 } else { 0.0 };
        if mode == MotionMode::Reduced {
            self.spring.snap(target);
        } else {
            self.spring.set_target(target);
        }
        self.open
    }

    pub fn close(&mut self, mode: MotionMode) {
        self.open = false;
        if mode == MotionMode::Reduced {
            self.spring.snap(0.0);
        } else {
            self.spring.set_target(0.0);
        }
    }

    pub fn tick(&mut self, dt_sec: f32) {
        self.spring.step(dt_sec);
    }

    pub fn is_visible(&self) -> bool {
        self.open || self.spring.value > 0.02
    }

    pub fn has_active_animations(&self) -> bool {
        !self.spring.is_settled()
    }
}

pub fn render_xray_flap(
    canvas: &mut Canvas,
    pal: &Palette,
    metrics: &LayoutMetrics,
    state: &SystemState,
    xray: &XrayState,
    hits: &mut Vec<HitRegion>,
) {
    if !xray.is_visible() {
        return;
    }
    let t = xray.spring.value.clamp(0.0, 1.0);
    let content = metrics.content_area;

    canvas.fill_rect(content, pal.scrim.with_alpha_f32(t));
    hits.push(HitRegion {
        rect: content,
        action: HitAction::ToggleXrayFlap,
    });

    let w = (content.w - 24.0).min(460.0);
    let h = 296.0_f32.min(content.h - 24.0);
    let x = content.x + (content.w - w) * 0.5;
    let y = content.y + 8.0 - (1.0 - t) * 24.0;
    let rect = Rect::new(x, y, w, h);

    canvas.fill_rect(rect, pal.background);
    canvas.stroke_rect(rect, HAIRLINE_WIDTH, pal.divider);
    hits.push(HitRegion {
        rect,
        action: HitAction::NoOp,
    });

    let pad = GRID_UNIT * 1.5;
    canvas.draw_text(
        Rect::new(rect.x + pad, rect.y + 6.0, rect.w * 0.65, 24.0),
        "Hardware X-Ray Telemetrie",
        FontFace::PlexSansMedium,
        TypeScale::BODY,
        pal.signal_action,
        TextAlign::Left,
    );
    let close_rect = Rect::new(rect.x + rect.w - 86.0 - pad, rect.y + 6.0, 86.0, 24.0);
    CarbonButton::new(close_rect, "Schließen", ButtonVariant::Secondary).render(canvas, pal);
    hits.push(HitRegion {
        rect: close_rect,
        action: HitAction::ToggleXrayFlap,
    });

    canvas.stroke_line(
        rect.x,
        rect.y + 34.0,
        rect.x + rect.w,
        rect.y + 34.0,
        HAIRLINE_WIDTH,
        pal.border_subtle,
    );

    let mut ry = rect.y + 42.0;
    let pwr = if state.battery.charging {
        format!(
            "+{:.1} W ({:.1} C)",
            state.battery.wattage_w, state.battery.temp_c
        )
    } else {
        format!("DISCHARGE ({:.1} C)", state.battery.temp_c)
    };
    let rows = [
        ("POWER / THERMAL", pwr),
        (
            "BT AUDIO CODEC",
            if state.telemetry.bt_codec.is_empty() {
                "NONE".to_string()
            } else {
                state.telemetry.bt_codec.clone()
            },
        ),
        (
            "DISPLAY ENGINE",
            format!(
                "{} HZ · {}",
                state.telemetry.refresh_hz, state.telemetry.display_gamut
            ),
        ),
        (
            "MEMORY / ZRAM",
            format!(
                "{}/{} MB (ZRAM {})",
                state.telemetry.ram_used_mb,
                state.telemetry.ram_total_mb,
                if state.telemetry.zram_enabled {
                    "ON"
                } else {
                    "OFF"
                }
            ),
        ),
        ("CPU LOAD", format!("{:.1}%", state.telemetry.cpu_percent)),
    ];

    for (label, val) in &rows {
        if ry + 26.0 > rect.y + rect.h - 74.0 {
            break;
        }
        CarbonListRow::new(
            Rect::new(rect.x + pad, ry, rect.w - pad * 2.0, 26.0),
            label,
            val,
        )
        .render(canvas, pal);
        ry += 28.0;
    }

    // Hard Sensor Privacy Kill-Switches
    let ks_y = rect.y + rect.h - 68.0;
    canvas.draw_text(
        Rect::new(rect.x + pad, ks_y, rect.w - pad * 2.0, 16.0),
        "HARDWARE PRIVACY KILL-SWITCHES",
        FontFace::PlexMonoRegular,
        10.0,
        pal.text_secondary,
        TextAlign::Left,
    );

    let sw_w = (rect.w - pad * 2.0 - 16.0) / 3.0;
    let switches = [
        (
            "CAM",
            state.telemetry.cam_kill_switch,
            state.telemetry.cam_active,
            HitAction::ToggleCamKillSwitch,
        ),
        (
            "MIC",
            state.telemetry.mic_kill_switch,
            state.telemetry.mic_active,
            HitAction::ToggleMicKillSwitch,
        ),
        (
            "GPS",
            state.telemetry.gps_kill_switch,
            state.telemetry.gps_active,
            HitAction::ToggleGpsKillSwitch,
        ),
    ];

    for (i, (name, killed, active, action)) in switches.iter().enumerate() {
        let sr = Rect::new(
            rect.x + pad + i as f32 * (sw_w + 8.0),
            ks_y + 20.0,
            sw_w,
            34.0,
        );
        let label = if *killed {
            format!("{name}: KILLED")
        } else if *active {
            format!("{name}: LIVE")
        } else {
            format!("{name}: ARMED")
        };
        let variant = if *killed {
            ButtonVariant::Danger
        } else if *active {
            ButtonVariant::Signal
        } else {
            ButtonVariant::Secondary
        };
        CarbonButton::new(sr, &label, variant).render(canvas, pal);
        hits.push(HitRegion {
            rect: sr,
            action: *action,
        });
    }

    // Sensor live status pill
    let _ = CarbonTag::new(Rect::new(0.0, 0.0, 0.0, 0.0), "", TagVariant::Gray);
}
