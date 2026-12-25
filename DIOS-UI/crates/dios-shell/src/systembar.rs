//! Adaptive Honeycomb-Systembar & 3-Element Bottom Bar (`Zurück`, `Home-Pill`, `Recents`)
//! with punch-hole-safe top status bar and 100% opaque `#161616` Carbon chrome.

use dios_ipc::SystemState;
use dios_tokens::{FontFace, HAIRLINE_WIDTH, Palette, Rect, TypeScale, measure_text};
use dios_widgets::{Canvas, CarbonIcon, TextAlign, draw_icon};

use crate::layouts::{LayoutMetrics, NavMode, SystemBarKind};
use crate::{HitAction, HitRegion};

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
                render_top_status_bar(canvas, pal, status_rect, state, ctx, hits);
            }
            render_bottom_nav_only(canvas, pal, metrics.nav_bar, ctx, hits);
        }
        SystemBarKind::CombinedHoneycombBottom => {
            render_honeycomb_bar(canvas, pal, metrics.nav_bar, state, ctx, hits);
        }
    }
}

/// Renders only the top status bar (used on Lockscreen so no bottom 3-button bar is shown).
pub fn render_top_status_bar_only(
    canvas: &mut Canvas,
    pal: &Palette,
    metrics: &LayoutMetrics,
    state: &SystemState,
    ctx: &SystemBarContext,
    hits: &mut Vec<HitRegion>,
) {
    let rect = metrics
        .status_bar
        .unwrap_or_else(|| Rect::new(0.0, 0.0, metrics.viewport.w, 44.0));
    render_top_status_bar(canvas, pal, rect, state, ctx, hits);
}

fn render_top_status_bar(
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
        rect.y + rect.h,
        rect.x + rect.w,
        rect.y + rect.h,
        HAIRLINE_WIDTH,
        pal.divider,
    );

    // Keep text cleanly aligned near the bottom of the >= 44dp safe-area band so
    // the Pixel 7 Pro center punch-hole camera cutout remains unobstructed.
    let band_h = 26.0;
    let band_y = rect.y + (rect.h - band_h - 4.0).max(0.0);
    let pad = 16.0;

    // Left zone (0% .. 38%): Clock + Notification bell + count
    let left_w = rect.w * 0.36;
    let left_rect = Rect::new(rect.x + pad, band_y, left_w, band_h);
    let clock_w = measure_text(
        &state.time_label,
        FontFace::PlexMonoRegular,
        TypeScale::MONO_TELEMETRY,
    );
    canvas.draw_text(
        Rect::new(left_rect.x, band_y, clock_w + 4.0, band_h),
        &state.time_label,
        FontFace::PlexMonoRegular,
        TypeScale::MONO_TELEMETRY,
        if ctx.notif_open {
            pal.link_primary
        } else {
            pal.text_on_color
        },
        TextAlign::Left,
    );

    let notif_count = state.notifications.len();
    if notif_count > 0 {
        let bx = left_rect.x + clock_w + 10.0;
        let isz = 13.0;
        draw_icon(
            canvas,
            CarbonIcon::Bell,
            bx,
            band_y + (band_h - isz) * 0.5,
            isz,
            if ctx.notif_open {
                pal.link_primary
            } else {
                pal.text_secondary
            },
        );
        canvas.draw_text(
            Rect::new(bx + isz + 4.0, band_y, 28.0, band_h),
            format!("{notif_count}"),
            FontFace::PlexMonoRegular,
            TypeScale::EYEBROW,
            pal.link_primary,
            TextAlign::Left,
        );
    }
    hits.push(HitRegion {
        rect: Rect::new(rect.x, rect.y, rect.w * 0.38, rect.h),
        action: HitAction::ToggleNotifPanel,
    });

    // Center zone (38% .. 62%): intentionally empty for camera punch-hole clearance.
    // Right zone (62% .. 100%): flush right-to-left measured status badges (Battery, Net, Wi-Fi, BT).
    let right_hit = Rect::new(rect.x + rect.w * 0.62, rect.y, rect.w * 0.38, rect.h);
    let mut cursor_x = rect.x + rect.w - pad;

    let bat_str = format!(
        "{}%{}",
        state.battery.percent,
        if state.battery.charging { "+" } else { "" }
    );
    let bat_w = measure_text(
        &bat_str,
        FontFace::PlexMonoRegular,
        TypeScale::MONO_TELEMETRY,
    );
    cursor_x -= bat_w;
    canvas.draw_text(
        Rect::new(cursor_x, band_y, bat_w, band_h),
        &bat_str,
        FontFace::PlexMonoRegular,
        TypeScale::MONO_TELEMETRY,
        if state.battery.charging {
            pal.accent_pass
        } else {
            pal.text_on_color
        },
        TextAlign::Right,
    );

    let isz = 13.0;
    cursor_x -= isz + 4.0;
    draw_icon(
        canvas,
        CarbonIcon::Battery,
        cursor_x,
        band_y + (band_h - isz) * 0.5,
        isz,
        if state.battery.charging {
            pal.accent_pass
        } else {
            pal.text_secondary
        },
    );

    let net_tag = if state.network.airplane_mode {
        "AIR"
    } else if !state.network.cellular_type.is_empty() {
        state.network.cellular_type.as_str()
    } else {
        "5G"
    };
    let net_w = measure_text(net_tag, FontFace::PlexMonoRegular, TypeScale::EYEBROW);
    cursor_x -= net_w + 8.0;
    canvas.draw_text(
        Rect::new(cursor_x, band_y, net_w, band_h),
        net_tag,
        FontFace::PlexMonoRegular,
        TypeScale::EYEBROW,
        pal.text_secondary,
        TextAlign::Right,
    );

    if state.network.wifi_enabled {
        cursor_x -= isz + 6.0;
        draw_icon(
            canvas,
            CarbonIcon::Wifi,
            cursor_x,
            band_y + (band_h - isz) * 0.5,
            isz,
            if ctx.qs_open {
                pal.link_primary
            } else {
                pal.text_on_color
            },
        );
    }

    if state.network.bluetooth_enabled {
        cursor_x -= isz + 6.0;
        draw_icon(
            canvas,
            CarbonIcon::Bluetooth,
            cursor_x,
            band_y + (band_h - isz) * 0.5,
            isz,
            pal.link_primary,
        );
    }

    hits.push(HitRegion {
        rect: right_hit,
        action: HitAction::ToggleQuickSettings,
    });
}

fn render_bottom_nav_only(
    canvas: &mut Canvas,
    pal: &Palette,
    rect: Rect,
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
    render_nav_cluster(canvas, pal, rect, ctx, hits);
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

/// Exactly 3 clean architectural elements in the bottom bar:
/// 1. `Zurück` (Back)  2. `Home-Pill`  3. `Recents` (or `Tastatur` when IME is visible).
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

            // 1. Zurück (Back)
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

            // 2. Center Home-Pill
            let pill_hit = Rect::new(rect.x + col_w, rect.y, col_w, rect.h);
            let pill_w = (col_w * 0.52).clamp(52.0, 88.0);
            let pill_h = 4.0;
            let pill_x =
                pill_hit.x + (pill_hit.w - pill_w) * 0.5 + ctx.pill_scrub_offset.clamp(-16.0, 16.0);
            let pill_y = pill_hit.y + (pill_hit.h - pill_h) * 0.5;
            canvas.fill_rect(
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

            // 3. Recents (or Tastatur when IME active)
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
            let pill_w = (rect.w * 0.34).clamp(72.0, 140.0);
            let pill_h = 4.0;
            let pill_x =
                rect.x + (rect.w - pill_w) * 0.5 + ctx.pill_scrub_offset.clamp(-24.0, 24.0);
            let pill_y = rect.y + (rect.h - pill_h) * 0.5;
            canvas.fill_rect(Rect::new(pill_x, pill_y, pill_w, pill_h), pal.text_on_color);
            hits.push(HitRegion {
                rect,
                action: HitAction::NavPill,
            });
        }
    }
}
