//! Stock Pixel Android 17 cutout-aware Statusbar (`41.14dp`) and Gestural Nav Bar (`24.0dp`),
//! plus legacy `TwoButtonHybrid` & `CombinedHoneycombBottom` fallbacks for tablet/landscape.

use dios_ipc::SystemState;
use dios_tokens::{
    FontFace, HAIRLINE_WIDTH, M3ColorScheme, M3TypeScale, Palette, Pixel17Display, Rect, Rgba,
    TypeScale, measure_text,
};
use dios_widgets::{Canvas, CarbonIcon, TextAlign, draw_icon};

use crate::layouts::{LayoutMetrics, NavMode, SystemBarKind};
use crate::{HitAction, HitRegion};

/// Android 17 vibrant battery green (`#3DDC84`).
pub const PIXEL17_BATTERY_GREEN: Rgba = Rgba::from_rgb_hex(0x3DDC84);
/// Privacy indicator active green dot.
pub const PIXEL17_PRIVACY_GREEN: Rgba = Rgba::from_rgb_hex(0x3DDC84);

#[derive(Debug, Clone)]
pub struct SystemBarContext {
    pub nav_mode: NavMode,
    pub ime_visible: bool,
    pub notif_open: bool,
    pub qs_open: bool,
    pub xray_open: bool,
    pub pie_open: bool,
    pub pill_hover: bool,
    pub pill_scrub_offset: f32,
    pub m3_scheme: M3ColorScheme,
    pub over_dark_wallpaper: bool,
    pub is_lockscreen: bool,
}

pub fn render_system_bars(
    canvas: &mut Canvas,
    pal: &Palette,
    metrics: &LayoutMetrics,
    state: &SystemState,
    ctx: &SystemBarContext,
    hits: &mut Vec<HitRegion>,
) {
    match metrics.bar_kind {
        SystemBarKind::SplitTopStatusBottomNav => {
            if let Some(status_rect) = metrics.status_bar {
                render_pixel17_status_bar(canvas, status_rect, state, ctx, hits);
            }
            render_bottom_nav_only(canvas, pal, metrics, ctx, hits);
        }
        SystemBarKind::CombinedHoneycombBottom => {
            render_honeycomb_bar(canvas, pal, metrics.nav_bar, state, ctx, hits);
        }
    }
}

/// Renders only the top status bar (used on Lockscreen so no bottom bar is shown).
pub fn render_top_status_bar_only(
    canvas: &mut Canvas,
    _pal: &Palette,
    metrics: &LayoutMetrics,
    state: &SystemState,
    ctx: &SystemBarContext,
    hits: &mut Vec<HitRegion>,
) {
    let rect = metrics.status_bar.unwrap_or_else(|| {
        Rect::new(
            0.0,
            0.0,
            metrics.viewport.w,
            Pixel17Display::STATUS_BAR_INSET_DP,
        )
    });
    render_pixel17_status_bar(canvas, rect, state, ctx, hits);
}

/// Computes the horizontal exclusion range `[left, right]` around the centered punch-hole cutout.
pub fn cutout_exclusion_range(viewport_w: f32) -> (f32, f32) {
    let cx = viewport_w * 0.5;
    (cx - 24.0, cx + 24.0)
}

fn render_pixel17_status_bar(
    canvas: &mut Canvas,
    rect: Rect,
    state: &SystemState,
    ctx: &SystemBarContext,
    hits: &mut Vec<HitRegion>,
) {
    let fg = if ctx.m3_scheme.is_dark || ctx.over_dark_wallpaper {
        Rgba::rgb(255, 255, 255)
    } else {
        ctx.m3_scheme.on_surface
    };
    let white_fg = fg == Rgba::rgb(255, 255, 255);
    if white_fg {
        canvas.fill_rect(rect, Rgba::from_rgba(0, 0, 0, 42));
    }

    let (cutout_left, cutout_right) = cutout_exclusion_range(rect.w);
    let pad = 16.0;
    let cy = rect.y + rect.h * 0.52;
    let band_h = 22.0;
    let band_y = cy - band_h * 0.5;
    let shadow_col = Rgba::from_rgba(0, 0, 0, 120);

    // Left zone: carrier text on Lockscreen (`01_lockscreen.png`), clock + notif icons otherwise
    let max_left_x = cutout_left - 6.0;
    if ctx.is_lockscreen {
        let carrier = if state.network.sim_carrier.trim().is_empty() {
            "No service"
        } else {
            state.network.sim_carrier.trim()
        };
        let carrier_w = (max_left_x - (rect.x + pad)).max(40.0);
        let label =
            dios_tokens::truncate_to_width(carrier, FontFace::PlexSansMedium, 13.5, carrier_w);
        if white_fg {
            canvas.draw_text(
                Rect::new(rect.x + pad, band_y + 1.0, carrier_w, band_h),
                &label,
                FontFace::PlexSansMedium,
                13.5,
                shadow_col,
                TextAlign::Left,
            );
        }
        canvas.draw_text(
            Rect::new(rect.x + pad, band_y, carrier_w, band_h),
            label,
            FontFace::PlexSansMedium,
            13.5,
            fg,
            TextAlign::Left,
        );
    } else {
        let clock_size = M3TypeScale::STATUS_BAR_CLOCK_SP;
        let clock_w = measure_text(&state.time_label, FontFace::PlexSansMedium, clock_size);
        if white_fg {
            canvas.draw_text(
                Rect::new(rect.x + pad, band_y + 1.0, clock_w + 4.0, band_h),
                &state.time_label,
                FontFace::PlexSansMedium,
                clock_size,
                shadow_col,
                TextAlign::Left,
            );
        }
        canvas.draw_text(
            Rect::new(rect.x + pad, band_y, clock_w + 4.0, band_h),
            &state.time_label,
            FontFace::PlexSansMedium,
            clock_size,
            fg,
            TextAlign::Left,
        );

        let mut lx = rect.x + pad + clock_w + 10.0;
        let isz = 13.5;
        let icon_gap = 6.0;
        let mut drawn = 0usize;
        let total_notifs = state.notifications.len();
        for notif in &state.notifications {
            if drawn >= 4 || lx + isz > max_left_x - 10.0 {
                break;
            }
            let icon = notif_status_icon(notif.category.as_deref(), &notif.app_name);
            draw_icon(canvas, icon, lx, cy - isz * 0.5, isz, fg);
            lx += isz + icon_gap;
            drawn += 1;
        }
        if total_notifs > drawn && lx + 4.0 <= max_left_x {
            canvas.fill_circle(lx + 2.0, cy, 2.0, fg.with_alpha(220));
        }
    }

    hits.push(HitRegion {
        rect: Rect::new(rect.x, rect.y, rect.w * 0.5, rect.h),
        action: HitAction::ToggleNotifPanel,
    });

    // Right zone: right-to-left (battery pill -> privacy dot -> cell/5G -> Wi-Fi -> BT/DND/Alarm)
    let mut rx = rect.x + rect.w - pad;
    let min_right_x = cutout_right + 6.0;

    let bat_w = draw_pixel17_battery_pill(
        canvas,
        rx,
        cy,
        state.battery.percent,
        state.battery.charging,
        ctx.is_lockscreen,
        fg,
        ctx.m3_scheme.is_dark || ctx.over_dark_wallpaper,
    );
    rx -= bat_w + 7.0;

    if (state.telemetry.cam_active || state.telemetry.mic_active || state.telemetry.gps_active)
        && rx - 6.0 >= min_right_x
    {
        canvas.fill_circle(rx - 2.75, cy, 2.75, PIXEL17_PRIVACY_GREEN);
        rx -= 10.5;
    }

    let s_isz = 13.5;
    if state.network.airplane_mode {
        if rx - s_isz >= min_right_x {
            rx -= s_isz;
            draw_icon(
                canvas,
                CarbonIcon::Airplane,
                rx,
                cy - s_isz * 0.5,
                s_isz,
                fg,
            );
            rx -= 5.0;
        }
    } else if state.network.signal_bars > 0 || !state.network.cellular_type.is_empty() {
        if rx - 12.0 >= min_right_x {
            rx -= 12.0;
            draw_signal_bars_compact(canvas, rx, cy, 12.0, 10.5, state.network.signal_bars, fg);
            rx -= 4.0;
        }
        if !state.network.cellular_type.is_empty() {
            let cw = measure_text(&state.network.cellular_type, FontFace::PlexSansMedium, 10.5);
            if rx - cw >= min_right_x {
                rx -= cw;
                canvas.draw_text(
                    Rect::new(rx, band_y, cw + 2.0, band_h),
                    &state.network.cellular_type,
                    FontFace::PlexSansMedium,
                    10.5,
                    fg,
                    TextAlign::Right,
                );
                rx -= 5.0;
            }
        }
    }

    if state.network.wifi_enabled && rx - s_isz >= min_right_x {
        rx -= s_isz;
        draw_icon(canvas, CarbonIcon::Wifi, rx, cy - s_isz * 0.5, s_isz, fg);
        rx -= 5.0;
    }

    if state.network.bluetooth_enabled && rx - s_isz >= min_right_x {
        rx -= s_isz;
        draw_icon(
            canvas,
            CarbonIcon::Bluetooth,
            rx,
            cy - s_isz * 0.5,
            s_isz,
            fg.with_alpha(230),
        );
        rx -= 4.0;
    }

    if state.dnd_enabled && rx - s_isz >= min_right_x {
        rx -= s_isz;
        draw_dnd_outline_icon(canvas, rx + s_isz * 0.5, cy, 5.8, fg);
        rx -= 4.0;
    }

    if state.alarm_active && rx - s_isz >= min_right_x {
        rx -= s_isz;
        draw_icon(
            canvas,
            CarbonIcon::Alarm,
            rx,
            cy - s_isz * 0.5,
            s_isz,
            fg.with_alpha(230),
        );
    }

    hits.push(HitRegion {
        rect: Rect::new(rect.x + rect.w * 0.5, rect.y, rect.w * 0.5, rect.h),
        action: HitAction::ToggleQuickSettings,
    });
}

fn notif_status_icon(category: Option<&str>, app_name: &str) -> CarbonIcon {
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
            } else if lower.contains("play") || lower.contains("protect") {
                CarbonIcon::Shield
            } else if lower.contains("system") {
                CarbonIcon::Usb
            } else {
                CarbonIcon::Bell
            }
        }
    }
}

fn draw_signal_bars_compact(
    canvas: &mut Canvas,
    x: f32,
    cy: f32,
    w: f32,
    h: f32,
    bars: u8,
    fg: Rgba,
) {
    let bw = 2.0;
    let gap = (w - bw * 4.0) / 3.0;
    let bottom = cy + h * 0.5;
    for i in 0..4 {
        let bh = h * (0.32 + 0.22 * i as f32);
        let col = if (i as u8) < bars {
            fg
        } else {
            fg.with_alpha(75)
        };
        canvas.fill_rounded_rect(
            Rect::new(x + i as f32 * (bw + gap), bottom - bh, bw, bh),
            [0.8; 4],
            col,
        );
    }
}

fn draw_dnd_outline_icon(canvas: &mut Canvas, cx: f32, cy: f32, r: f32, fg: Rgba) {
    canvas.stroke_circle(cx, cy, r, 1.3, fg);
    canvas.fill_rect(Rect::new(cx - r * 0.55, cy - 0.7, r * 1.1, 1.4), fg);
}

/// Computes legible text color for the centered digits inside the Pixel 17 battery pill.
pub fn battery_pill_text_color(percent: u8, charging: bool, dark_bg: bool) -> Rgba {
    let pct = percent.min(100);
    if pct >= 55 {
        if charging {
            // Bright green charging fill (`#3DDC84`) needs dark text for contrast.
            Rgba::rgb(14, 22, 14)
        } else if dark_bg {
            // White fill on dark statusbar needs dark digits.
            Rgba::rgb(20, 16, 12)
        } else {
            // Dark `on_surface` fill on light statusbar needs light digits.
            Rgba::rgb(255, 255, 255)
        }
    } else if dark_bg {
        Rgba::rgb(255, 255, 255)
    } else {
        Rgba::rgb(20, 16, 12)
    }
}

/// Draws the Pixel 17 horizontal battery pill aligned to `right_x`, returning total occupied width.
#[allow(clippy::too_many_arguments)]
pub fn draw_pixel17_battery_pill(
    canvas: &mut Canvas,
    right_x: f32,
    cy: f32,
    percent: u8,
    charging: bool,
    show_percent_inside: bool,
    fg: Rgba,
    dark_bg: bool,
) -> f32 {
    let pct = percent.min(100);
    let bolt_space = if charging { 8.5 } else { 0.0 };
    let nub_w = if charging { 0.0 } else { 1.8 };
    let nub_gap = if charging { 0.0 } else { 1.2 };
    let (pill_w, pill_h, radius) = if show_percent_inside && pct == 100 {
        (29.0, 14.5, 4.0)
    } else if show_percent_inside {
        (26.0, 14.5, 4.0)
    } else {
        (22.5, 11.5, 3.2)
    };
    let total_w = pill_w + nub_gap + nub_w + bolt_space;
    let pill_x = right_x - total_w;
    let pill_y = cy - pill_h * 0.5;
    let pill_rect = Rect::new(pill_x, pill_y, pill_w, pill_h);

    let track_bg = if dark_bg {
        Rgba::from_rgba(255, 255, 255, 68)
    } else {
        Rgba::from_rgba(30, 24, 18, 52)
    };
    canvas.fill_rounded_rect(pill_rect, [radius; 4], track_bg);

    let fill_col = if charging {
        PIXEL17_BATTERY_GREEN
    } else if pct <= 15 {
        Rgba::from_rgb_hex(0xF28B82)
    } else {
        fg
    };

    let fill_w = if pct == 0 {
        0.0
    } else {
        ((pill_w - 2.0) * (pct as f32 / 100.0)).max(radius)
    };
    if fill_w > 0.5 {
        let fr = radius.min(fill_w * 0.5);
        canvas.fill_rounded_rect(
            Rect::new(pill_x + 1.0, pill_y + 1.0, fill_w, pill_h - 2.0),
            [fr; 4],
            fill_col,
        );
    }

    canvas.stroke_rounded_rect(
        pill_rect,
        [radius; 4],
        0.85,
        if show_percent_inside {
            fg.with_alpha(200)
        } else {
            fg.with_alpha(90)
        },
    );

    // Terminal nub (omitted when charging so lightning bolt sits cleanly flush)
    if !charging {
        let nub_h = pill_h * 0.44;
        canvas.fill_rounded_rect(
            Rect::new(pill_x + pill_w + nub_gap, cy - nub_h * 0.5, nub_w, nub_h),
            [0.9; 4],
            fg.with_alpha(180),
        );
    }

    if show_percent_inside {
        let text_col = battery_pill_text_color(pct, charging, dark_bg);
        let font_sz = if pct == 100 { 9.0 } else { 9.5 };
        canvas.draw_text(
            Rect::new(pill_x, pill_y - 0.5, pill_w, pill_h + 1.0),
            format!("{pct}"),
            FontFace::PlexSansMedium,
            font_sz,
            text_col,
            TextAlign::Center,
        );
    }

    if charging {
        let bx = pill_x + pill_w + 2.5;
        draw_charging_bolt(canvas, bx, cy, 5.8, 10.5, fg);
    }

    total_w
}

fn draw_charging_bolt(canvas: &mut Canvas, x: f32, cy: f32, w: f32, h: f32, color: Rgba) {
    let top = cy - h * 0.5;
    let pts = [
        (x + w * 0.65, top),
        (x, cy + h * 0.06),
        (x + w * 0.48, cy + h * 0.06),
        (x + w * 0.32, top + h),
        (x + w, cy - h * 0.08),
        (x + w * 0.52, cy - h * 0.08),
    ];
    canvas.stroke_polyline(&pts, true, 1.15, color);
}

/// Centered `108×3.2dp` Android 17 gestural navigation home pill.
pub fn draw_gestural_home_pill(
    canvas: &mut Canvas,
    viewport: Rect,
    is_dark: bool,
    scrub_offset: f32,
) {
    let pill_w = Pixel17Display::HOME_HANDLE_WIDTH_DP.min(viewport.w * 0.36);
    let pill_h = Pixel17Display::HOME_HANDLE_THICKNESS_DP;
    let pill_x = viewport.x + (viewport.w - pill_w) * 0.5 + scrub_offset.clamp(-24.0, 24.0);
    let pill_y = viewport.y + viewport.h - 10.0 - pill_h * 0.5;
    let color = if is_dark {
        Rgba::from_rgba(255, 255, 255, 232)
    } else {
        Rgba::from_rgba(59, 52, 45, 220)
    };
    canvas.fill_pill(Rect::new(pill_x, pill_y, pill_w, pill_h), color);
}

fn render_bottom_nav_only(
    canvas: &mut Canvas,
    pal: &Palette,
    metrics: &LayoutMetrics,
    ctx: &SystemBarContext,
    hits: &mut Vec<HitRegion>,
) {
    let rect = metrics.nav_bar;
    match ctx.nav_mode {
        NavMode::FullGesture => {
            draw_gestural_home_pill(
                canvas,
                metrics.viewport,
                ctx.m3_scheme.is_dark || ctx.over_dark_wallpaper,
                ctx.pill_scrub_offset,
            );
            hits.push(HitRegion {
                rect,
                action: HitAction::NavPill,
            });
        }
        NavMode::TwoButtonHybrid => {
            canvas.fill_rect(rect, pal.shell_header);
            canvas.stroke_line(
                rect.x,
                rect.y,
                rect.x + rect.w,
                rect.y,
                HAIRLINE_WIDTH,
                pal.divider,
            );
            render_nav_cluster(canvas, pal, rect, ctx, hits);
        }
    }
}

fn render_honeycomb_bar(
    canvas: &mut Canvas,
    pal: &Palette,
    rect: Rect,
    state: &SystemState,
    ctx: &SystemBarContext,
    hits: &mut Vec<HitRegion>,
) {
    canvas.fill_rect(rect, pal.shell_header);
    canvas.stroke_line(
        rect.x,
        rect.y,
        rect.x + rect.w,
        rect.y,
        HAIRLINE_WIDTH,
        pal.divider,
    );

    let nav_w = (rect.w * 0.48).clamp(210.0, 360.0);
    let nav_rect = Rect::new(rect.x, rect.y, nav_w, rect.h);
    render_nav_cluster(canvas, pal, nav_rect, ctx, hits);

    let div_x = nav_rect.x + nav_rect.w;
    canvas.stroke_line(
        div_x,
        rect.y + 8.0,
        div_x,
        rect.y + rect.h - 8.0,
        HAIRLINE_WIDTH,
        pal.divider,
    );

    let right_x = div_x + 8.0;
    let right_w = (rect.x + rect.w - right_x - 8.0).max(160.0);
    let notif_w = (right_w * 0.28).clamp(56.0, 96.0);
    let xray_w = (right_w * 0.24).clamp(56.0, 96.0);

    let notif_rect = Rect::new(right_x, rect.y + 6.0, notif_w, rect.h - 12.0);
    canvas.fill_rect(
        notif_rect,
        if ctx.notif_open {
            pal.interactive
        } else {
            pal.cell_surface
        },
    );
    canvas.stroke_rect(notif_rect, HAIRLINE_WIDTH, pal.divider);
    draw_icon(
        canvas,
        CarbonIcon::Bell,
        notif_rect.x + 10.0,
        notif_rect.y + (notif_rect.h - 14.0) * 0.5,
        14.0,
        pal.text_on_color,
    );
    canvas.draw_text(
        Rect::new(
            notif_rect.x + 24.0,
            notif_rect.y,
            notif_rect.w - 28.0,
            notif_rect.h,
        ),
        format!("{}", state.notifications.len()),
        FontFace::PlexMonoRegular,
        TypeScale::LABEL,
        pal.text_on_color,
        TextAlign::Center,
    );
    hits.push(HitRegion {
        rect: notif_rect,
        action: HitAction::ToggleNotifPanel,
    });

    let xray_rect = Rect::new(
        notif_rect.x + notif_w + 6.0,
        rect.y + 6.0,
        xray_w,
        rect.h - 12.0,
    );
    canvas.fill_rect(
        xray_rect,
        if ctx.xray_open {
            pal.signal_action
        } else {
            pal.cell_surface
        },
    );
    canvas.stroke_rect(xray_rect, HAIRLINE_WIDTH, pal.divider);
    canvas.draw_text(
        xray_rect,
        if state.battery.charging {
            format!("+{:.0}W", state.battery.wattage_w)
        } else {
            "X-Ray".to_string()
        },
        FontFace::PlexMonoRegular,
        TypeScale::EYEBROW,
        pal.text_on_color,
        TextAlign::Center,
    );
    hits.push(HitRegion {
        rect: xray_rect,
        action: HitAction::ToggleXrayFlap,
    });

    let qs_x = xray_rect.x + xray_w + 6.0;
    let qs_w = (rect.x + rect.w - qs_x).max(80.0);
    let qs_rect = Rect::new(qs_x, rect.y + 6.0, qs_w, rect.h - 12.0);
    canvas.fill_rect(
        qs_rect,
        if ctx.qs_open {
            pal.interactive
        } else {
            pal.cell_surface
        },
    );
    canvas.stroke_rect(qs_rect, HAIRLINE_WIDTH, pal.divider);
    canvas.draw_text(
        qs_rect,
        format!("{}% · {}", state.battery.percent, state.time_label),
        FontFace::PlexMonoRegular,
        TypeScale::EYEBROW,
        pal.text_on_color,
        TextAlign::Center,
    );
    hits.push(HitRegion {
        rect: qs_rect,
        action: HitAction::ToggleQuickSettings,
    });
}

fn render_nav_cluster(
    canvas: &mut Canvas,
    pal: &Palette,
    rect: Rect,
    ctx: &SystemBarContext,
    hits: &mut Vec<HitRegion>,
) {
    match ctx.nav_mode {
        NavMode::TwoButtonHybrid => {
            let col_w = rect.w / 3.0;
            let back_rect = Rect::new(rect.x, rect.y, col_w, rect.h);
            let isz = 15.0;
            let back_label = "Zurück";
            let lbl_w = measure_text(back_label, FontFace::PlexSansRegular, 12.0);
            let group_w = isz + 6.0 + lbl_w;
            let start_x = back_rect.x + (back_rect.w - group_w) * 0.5;
            draw_icon(
                canvas,
                CarbonIcon::ChevronLeft,
                start_x,
                back_rect.y + (back_rect.h - isz) * 0.5,
                isz,
                pal.text_secondary,
            );
            canvas.draw_text(
                Rect::new(start_x + isz + 6.0, back_rect.y, lbl_w + 4.0, back_rect.h),
                back_label,
                FontFace::PlexSansRegular,
                12.0,
                pal.text_secondary,
                TextAlign::Left,
            );
            hits.push(HitRegion {
                rect: back_rect,
                action: HitAction::NavBack,
            });

            let pill_hit = Rect::new(rect.x + col_w, rect.y, col_w, rect.h);
            let pill_w = (col_w * 0.52).clamp(52.0, 88.0);
            let pill_h = 4.0;
            let pill_x =
                pill_hit.x + (pill_hit.w - pill_w) * 0.5 + ctx.pill_scrub_offset.clamp(-16.0, 16.0);
            let pill_y = pill_hit.y + (pill_hit.h - pill_h) * 0.5;
            canvas.fill_pill(
                Rect::new(pill_x, pill_y, pill_w, pill_h),
                if ctx.pill_hover {
                    pal.link_primary
                } else {
                    pal.accent_active
                },
            );
            hits.push(HitRegion {
                rect: pill_hit,
                action: HitAction::NavPill,
            });

            let ctx_rect = Rect::new(rect.x + col_w * 2.0, rect.y, col_w, rect.h);
            if ctx.ime_visible {
                canvas.fill_rect(ctx_rect, pal.layer_selected);
                canvas.fill_rect(
                    Rect::new(ctx_rect.x, ctx_rect.y, ctx_rect.w, 2.0),
                    pal.accent_active,
                );
            }
            let ctx_label = if ctx.ime_visible {
                "Tastatur"
            } else {
                "Recents"
            };
            let ctx_lbl_w = measure_text(ctx_label, FontFace::PlexSansRegular, 12.0);
            let ctx_group_w = isz + 6.0 + ctx_lbl_w;
            let ctx_start_x = ctx_rect.x + (ctx_rect.w - ctx_group_w) * 0.5;
            let ctx_col = if ctx.ime_visible {
                pal.link_primary
            } else {
                pal.text_secondary
            };
            draw_icon(
                canvas,
                CarbonIcon::Recents,
                ctx_start_x,
                ctx_rect.y + (ctx_rect.h - isz) * 0.5,
                isz,
                ctx_col,
            );
            canvas.draw_text(
                Rect::new(
                    ctx_start_x + isz + 6.0,
                    ctx_rect.y,
                    ctx_lbl_w + 4.0,
                    ctx_rect.h,
                ),
                ctx_label,
                FontFace::PlexSansRegular,
                12.0,
                ctx_col,
                TextAlign::Left,
            );
            hits.push(HitRegion {
                rect: ctx_rect,
                action: HitAction::NavContextSlot,
            });
        }
        NavMode::FullGesture => {
            draw_gestural_home_pill(canvas, rect, true, ctx.pill_scrub_offset);
            hits.push(HitRegion {
                rect,
                action: HitAction::NavPill,
            });
        }
    }
}
