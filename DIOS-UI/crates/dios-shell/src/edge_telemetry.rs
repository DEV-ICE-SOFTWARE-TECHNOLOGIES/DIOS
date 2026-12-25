//! 2px OLED Edge-Telemetry light lines along viewport edges:
//! Charging (#42BE65), Active Call (#FF6F00), and Camera/Mic Privacy (#FA4D56).

use dios_ipc::{CallPhase, SystemState};
use dios_tokens::{Palette, Rect};
use dios_widgets::Canvas;

pub fn render_edge_telemetry(
    canvas: &mut Canvas,
    pal: &Palette,
    viewport: Rect,
    state: &SystemState,
) {
    let line_t = 2.0;

    // Bottom edge: proportional battery charging bar in emerald green
    if state.battery.charging {
        let pct = (state.battery.percent as f32 / 100.0).clamp(0.05, 1.0);
        canvas.fill_rect(
            Rect::new(
                viewport.x,
                viewport.y + viewport.h - line_t,
                viewport.w * pct,
                line_t,
            ),
            pal.signal_connected,
        );
    }

    // Left edge: active or ringing call indicator in Braun Signal Orange
    if state.call.phase != CallPhase::Idle {
        canvas.fill_rect(
            Rect::new(viewport.x, viewport.y, line_t, viewport.h),
            pal.signal_action,
        );
    }

    // Top edge: active camera or microphone access indicator in Signal Red
    if state.telemetry.cam_active || state.telemetry.mic_active {
        canvas.fill_rect(
            Rect::new(viewport.x, viewport.y, viewport.w, line_t),
            pal.signal_privacy,
        );
    }
}
