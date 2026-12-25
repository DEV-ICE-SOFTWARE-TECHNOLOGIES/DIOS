//! Instrumenten-Viewport & App Container Profiles: frames third-party apps
//! inside a forced 1px Carbon chassis with per-app sandbox toggles and
//! AURA-Wireframe-Einklinken launch/close animation.

use std::collections::HashMap;

use dios_motion::WireframeLaunchState;
use dios_tokens::{FontFace, GRID_UNIT, HAIRLINE_WIDTH, Palette, Rect, TypeScale};
use dios_widgets::{ButtonVariant, Canvas, CarbonButton, CarbonTag, TagVariant, TextAlign};

use crate::layouts::LayoutMetrics;
use crate::{HitAction, HitRegion};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AppContainerProfile {
    pub force_dark: bool,
    pub clip_zero_px: bool,
    pub mono_focus: bool,
}

impl Default for AppContainerProfile {
    fn default() -> Self {
        Self {
            force_dark: true,
            clip_zero_px: true,
            mono_focus: false,
        }
    }
}

#[derive(Debug, Clone)]
pub struct AppViewportState {
    pub active_package: String,
    pub active_label: String,
    pub split_secondary_package: Option<String>,
    pub profiles: HashMap<String, AppContainerProfile>,
}

impl Default for AppViewportState {
    fn default() -> Self {
        Self {
            active_package: "org.dios.terminal".to_string(),
            active_label: "TERMINAL".to_string(),
            split_secondary_package: None,
            profiles: HashMap::new(),
        }
    }
}

impl AppViewportState {
    pub fn active_profile(&self) -> AppContainerProfile {
        self.profiles
            .get(&self.active_package)
            .copied()
            .unwrap_or_default()
    }

    pub fn profile_mut(&mut self) -> &mut AppContainerProfile {
        self.profiles
            .entry(self.active_package.clone())
            .or_default()
    }
}

pub fn render_app_viewport(
    canvas: &mut Canvas,
    pal: &Palette,
    metrics: &LayoutMetrics,
    vp_state: &AppViewportState,
    hits: &mut Vec<HitRegion>,
) {
    let area = metrics.content_area;
    let pad = GRID_UNIT;
    let frame = Rect::new(
        area.x + pad,
        area.y + pad,
        area.w - pad * 2.0,
        area.h - pad * 2.0,
    );
    let profile = vp_state.active_profile();

    // Forced Carbon chassis background & 1px hairline border
    let chassis_bg = if profile.force_dark {
        pal.background
    } else {
        pal.layer_01
    };
    canvas.fill_rect(frame, chassis_bg);
    canvas.stroke_rect(
        frame,
        HAIRLINE_WIDTH,
        if profile.mono_focus {
            pal.text_secondary
        } else {
            pal.interactive
        },
    );

    // Instrument header strip
    let header_h = 34.0;
    canvas.fill_rect(
        Rect::new(frame.x, frame.y, frame.w, header_h),
        pal.shell_header,
    );
    canvas.stroke_line(
        frame.x,
        frame.y + header_h,
        frame.x + frame.w,
        frame.y + header_h,
        HAIRLINE_WIDTH,
        pal.border_strong,
    );

    canvas.draw_text(
        Rect::new(frame.x + 10.0, frame.y + 4.0, frame.w * 0.55, 26.0),
        format!("VIEWPORT · {}", vp_state.active_label.to_uppercase()),
        FontFace::PlexMonoRegular,
        TypeScale::LABEL,
        pal.text_on_color,
        TextAlign::Left,
    );

    let close_r = Rect::new(frame.x + frame.w - 78.0, frame.y + 5.0, 70.0, 24.0);
    CarbonButton::new(close_r, "CLOSE", ButtonVariant::Danger).render(canvas, pal);
    hits.push(HitRegion {
        rect: close_r,
        action: HitAction::ViewportClose,
    });

    // Container Sandbox Profile bar
    let bar_y = frame.y + header_h + 6.0;
    let bw = ((frame.w - 28.0) / 3.0).max(74.0);
    let t0 = Rect::new(frame.x + 6.0, bar_y, bw, 26.0);
    let t1 = Rect::new(frame.x + 14.0 + bw, bar_y, bw, 26.0);
    let t2 = Rect::new(frame.x + 22.0 + bw * 2.0, bar_y, bw, 26.0);

    CarbonButton::new(
        t0,
        if profile.force_dark {
            "DARK: ON"
        } else {
            "DARK: OFF"
        },
        if profile.force_dark {
            ButtonVariant::Primary
        } else {
            ButtonVariant::Secondary
        },
    )
    .render(canvas, pal);
    CarbonButton::new(
        t1,
        if profile.clip_zero_px {
            "0PX CLIP: ON"
        } else {
            "0PX CLIP: OFF"
        },
        if profile.clip_zero_px {
            ButtonVariant::Primary
        } else {
            ButtonVariant::Secondary
        },
    )
    .render(canvas, pal);
    CarbonButton::new(
        t2,
        if profile.mono_focus {
            "MONO: ON"
        } else {
            "MONO: OFF"
        },
        if profile.mono_focus {
            ButtonVariant::Signal
        } else {
            ButtonVariant::Secondary
        },
    )
    .render(canvas, pal);

    hits.push(HitRegion {
        rect: t0,
        action: HitAction::ViewportToggleForceDark,
    });
    hits.push(HitRegion {
        rect: t1,
        action: HitAction::ViewportToggleClipZero,
    });
    hits.push(HitRegion {
        rect: t2,
        action: HitAction::ViewportToggleMonoFocus,
    });

    // Hosted app surface area (or 50/50 split-screen preview)
    let surface_y = bar_y + 34.0;
    let surface_h = (frame.y + frame.h - surface_y - 8.0).max(80.0);
    let surface = Rect::new(frame.x + 6.0, surface_y, frame.w - 12.0, surface_h);

    if let Some(sec_pkg) = &vp_state.split_secondary_package {
        let half_w = (surface.w - 6.0) * 0.5;
        let left = Rect::new(surface.x, surface.y, half_w, surface.h);
        let right = Rect::new(surface.x + half_w + 6.0, surface.y, half_w, surface.h);
        render_hosted_pane(canvas, pal, left, &vp_state.active_package, profile);
        render_hosted_pane(canvas, pal, right, sec_pkg, profile);
    } else {
        render_hosted_pane(canvas, pal, surface, &vp_state.active_package, profile);
    }
}

fn render_hosted_pane(
    canvas: &mut Canvas,
    pal: &Palette,
    rect: Rect,
    pkg: &str,
    profile: AppContainerProfile,
) {
    let pane_bg = if profile.mono_focus {
        pal.background
    } else {
        pal.layer_01
    };
    canvas.fill_rect(rect, pane_bg);
    canvas.stroke_rect(rect, HAIRLINE_WIDTH, pal.border_strong);

    let badge = if profile.mono_focus {
        "MONOCHROME FOCUS SHADER"
    } else if profile.clip_zero_px {
        "ASurfaceControl 0PX CLIP"
    } else {
        "NATIVE SURFACE"
    };
    CarbonTag::new(
        Rect::new(
            rect.x + 10.0,
            rect.y + 10.0,
            (rect.w - 20.0).min(210.0),
            22.0,
        ),
        badge,
        if profile.mono_focus {
            TagVariant::Gray
        } else {
            TagVariant::Blue
        },
    )
    .render(canvas, pal);

    canvas.draw_text(
        Rect::new(rect.x + 10.0, rect.y + 42.0, rect.w - 20.0, 24.0),
        pkg,
        FontFace::PlexMonoRegular,
        TypeScale::BODY,
        pal.text_primary,
        TextAlign::Left,
    );
    canvas.draw_text(
        Rect::new(rect.x + 10.0, rect.y + 70.0, rect.w - 20.0, 20.0),
        "CARBON CHASSIS · SYSTEM BARS LOCKED",
        FontFace::PlexMonoRegular,
        10.0,
        pal.text_helper,
        TextAlign::Left,
    );
}

pub fn render_wireframe_overlay(
    canvas: &mut Canvas,
    pal: &Palette,
    viewport: Rect,
    wf: &WireframeLaunchState,
) {
    if !wf.active {
        return;
    }
    let r = wf.current_rect(viewport);
    canvas.stroke_rect(r, 1.5, pal.signal_action);
    canvas.stroke_line(
        r.x,
        r.y + 28.0,
        r.x + r.w,
        r.y + 28.0,
        HAIRLINE_WIDTH,
        pal.interactive,
    );
    canvas.draw_text(
        Rect::new(r.x + 8.0, r.y + 4.0, (r.w - 16.0).max(20.0), 20.0),
        &wf.app_label,
        FontFace::PlexMonoRegular,
        10.0,
        pal.signal_action,
        TextAlign::Left,
    );
}
