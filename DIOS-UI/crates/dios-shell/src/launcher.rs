//! DIOS Launcher: Calm AURA Homescreen Bento Grid, 100% Opaque App-Drawer with Thumb CLI,
//! and Blueprint-Mosaik Recents Switcher.

use dios_ipc::SystemState;
use dios_motion::{Spring1D, SpringParams, TileDeconstructor};
use dios_tokens::{
    ACCENT_RAIL_W, FontFace, GRID_CELL_GAP, GRID_GUTTER, HAIRLINE_WIDTH, MotionMode, Palette, Rect,
    TypeScale, truncate_to_width,
};
use dios_widgets::{
    ButtonVariant, Canvas, CarbonButton, CarbonIcon, CarbonTag, CarbonTile, TagVariant, TextAlign,
    draw_icon,
};

use crate::layouts::LayoutMetrics;
use crate::{HitAction, HitRegion};

#[derive(Debug, Clone)]
pub struct RecentsState {
    pub scroll_spring: Spring1D,
    pub selected_index: usize,
    pub split_primary: Option<String>,
}

impl Default for RecentsState {
    fn default() -> Self {
        Self {
            scroll_spring: Spring1D::settled(0.0, SpringParams::EXPRESSIVE),
            selected_index: 0,
            split_primary: None,
        }
    }
}

impl RecentsState {
    pub fn tick(&mut self, dt_sec: f32) {
        self.scroll_spring.step(dt_sec);
    }

    pub fn focus_index(&mut self, idx: usize, mode: MotionMode) {
        self.selected_index = idx;
        let target = idx as f32 * 180.0;
        if mode == MotionMode::Reduced {
            self.scroll_spring.snap(target);
        } else {
            self.scroll_spring.set_target(target);
        }
    }
}

/// Evaluates simple arithmetic expressions after `=` (supports `+`, `-`, `*`, `/`).
pub fn eval_thumb_calc(expr: &str) -> Option<f64> {
    let s: String = expr.chars().filter(|c| !c.is_whitespace()).collect();
    if s.is_empty() {
        return None;
    }
    for op in ['+', '-'] {
        if let Some(pos) = s.rfind(op)
            && pos > 0
        {
            let lhs = eval_thumb_calc(&s[..pos])?;
            let rhs = eval_thumb_calc(&s[pos + 1..])?;
            return Some(if op == '+' { lhs + rhs } else { lhs - rhs });
        }
    }
    for op in ['*', '/'] {
        if let Some(pos) = s.rfind(op)
            && pos > 0
        {
            let lhs = eval_thumb_calc(&s[..pos])?;
            let rhs = eval_thumb_calc(&s[pos + 1..])?;
            if op == '/' && rhs.abs() < 1e-12 {
                return None;
            }
            return Some(if op == '*' { lhs * rhs } else { lhs / rhs });
        }
    }
    s.parse::<f64>().ok()
}

pub fn render_homescreen(
    canvas: &mut Canvas,
    pal: &Palette,
    metrics: &LayoutMetrics,
    state: &SystemState,
    deconstructor: &TileDeconstructor,
    hits: &mut Vec<HitRegion>,
) {
    let area = metrics.content_area;
    let pad = GRID_GUTTER;
    let dock_h = 64.0;
    let vp = (metrics.viewport.w, metrics.viewport.h);
    let cw = (area.w - pad * 2.0).max(160.0);

    // Calm IBM Editorial Header
    let hero_y = area.y + 16.0;
    canvas.draw_text(
        Rect::new(area.x + pad, hero_y, cw, 14.0),
        format!("DIOS · {}", state.date_label),
        FontFace::PlexMonoRegular,
        TypeScale::EYEBROW,
        pal.link_primary,
        TextAlign::Left,
    );
    canvas.draw_text(
        Rect::new(area.x + pad, hero_y + 18.0, cw, 40.0),
        &state.time_label,
        FontFace::PlexSansLight,
        34.0,
        pal.text_primary,
        TextAlign::Left,
    );
    canvas.draw_text(
        Rect::new(area.x + pad, hero_y + 62.0, cw, 18.0),
        format!(
            "Android 17 · {} Hz · {}",
            state.telemetry.refresh_hz,
            state.device_mode.label()
        ),
        FontFace::PlexSansRegular,
        TypeScale::LABEL,
        pal.text_secondary,
        TextAlign::Left,
    );

    // Flush 2-Column (or 4-Column) IBM 2x Grid Bento Cells with 1px dividers & 3px left accent rails
    let grid_y = hero_y + 96.0;
    let dock_y = area.y + area.h - dock_h - pad;
    let grid_h = (dock_y - pad - grid_y).max(160.0);
    let cols = if metrics.columns >= 3 { 4 } else { 2 };
    let col_w = (cw - GRID_CELL_GAP * (cols as f32 - 1.0)) / cols as f32;
    let rows = if cols == 4 { 1 } else { 2 };
    let card_h = ((grid_h - GRID_CELL_GAP * (rows as f32 - 1.0)) / rows as f32).clamp(96.0, 144.0);

    let card_rect = |idx: usize| -> Rect {
        let c = idx % cols;
        let r = idx / cols;
        Rect::new(
            area.x + pad + c as f32 * (col_w + GRID_CELL_GAP),
            grid_y + r as f32 * (card_h + GRID_CELL_GAP),
            col_w,
            card_h,
        )
    };

    // Card 0: Wi-Fi
    let r0 = card_rect(0);
    let xf0 = deconstructor.transform_for(0, r0, vp);
    let wifi_accent = if state.network.wifi_enabled && state.network.wifi_ssid.is_some() {
        pal.accent_pass
    } else if state.network.wifi_enabled {
        pal.accent_active
    } else {
        pal.divider
    };
    let inner0 = CarbonTile::new(r0, "WI-FI")
        .with_left_accent(wifi_accent)
        .with_icon(
            CarbonIcon::Wifi,
            if state.network.wifi_enabled {
                wifi_accent
            } else {
                pal.text_helper
            },
        )
        .with_transform(xf0)
        .render(canvas, pal);
    let wifi_val = if !state.network.wifi_enabled {
        "Aus".to_string()
    } else {
        state
            .network
            .wifi_ssid
            .clone()
            .unwrap_or_else(|| "Verbunden".to_string())
    };
    canvas.draw_text(
        Rect::new(inner0.x, inner0.y + 4.0, inner0.w, 22.0),
        truncate_to_width(&wifi_val, FontFace::PlexSansMedium, 16.0, inner0.w),
        FontFace::PlexSansMedium,
        16.0,
        pal.text_primary,
        TextAlign::Left,
    );
    canvas.draw_text(
        Rect::new(inner0.x, inner0.y + 30.0, inner0.w, 16.0),
        if state.network.wifi_enabled {
            "Tippen zum Ausschalten"
        } else {
            "Tippen zum Einschalten"
        },
        FontFace::PlexSansRegular,
        TypeScale::LABEL,
        pal.text_helper,
        TextAlign::Left,
    );
    hits.push(HitRegion {
        rect: r0,
        action: HitAction::ToggleWifi,
    });

    // Card 1: Bluetooth
    let r1 = card_rect(1);
    let xf1 = deconstructor.transform_for(1, r1, vp);
    let bt_accent = if state.network.bluetooth_enabled {
        pal.accent_active
    } else {
        pal.divider
    };
    let inner1 = CarbonTile::new(r1, "BLUETOOTH")
        .with_left_accent(bt_accent)
        .with_icon(
            CarbonIcon::Bluetooth,
            if state.network.bluetooth_enabled {
                pal.accent_active
            } else {
                pal.text_helper
            },
        )
        .with_transform(xf1)
        .render(canvas, pal);
    let bt_val = if !state.network.bluetooth_enabled {
        "Aus".to_string()
    } else {
        state
            .hw_caps
            .bt_connected_device
            .clone()
            .unwrap_or_else(|| "Bereit".to_string())
    };
    canvas.draw_text(
        Rect::new(inner1.x, inner1.y + 4.0, inner1.w, 22.0),
        truncate_to_width(&bt_val, FontFace::PlexSansMedium, 16.0, inner1.w),
        FontFace::PlexSansMedium,
        16.0,
        pal.text_primary,
        TextAlign::Left,
    );
    canvas.draw_text(
        Rect::new(inner1.x, inner1.y + 30.0, inner1.w, 16.0),
        state.audio_pro.bt_codec.label(),
        FontFace::PlexMonoRegular,
        TypeScale::EYEBROW,
        pal.text_helper,
        TextAlign::Left,
    );
    hits.push(HitRegion {
        rect: r1,
        action: HitAction::ToggleBluetooth,
    });

    // Card 2: Energie
    let r2 = card_rect(2);
    let xf2 = deconstructor.transform_for(2, r2, vp);
    let pwr_accent = if state.battery.charging {
        pal.accent_pass
    } else if state.battery.percent <= 15 {
        pal.accent_danger
    } else {
        pal.divider
    };
    let inner2 = CarbonTile::new(r2, "ENERGIE")
        .with_left_accent(pwr_accent)
        .with_icon(
            CarbonIcon::Battery,
            if state.battery.charging {
                pal.accent_pass
            } else {
                pal.text_secondary
            },
        )
        .with_transform(xf2)
        .render(canvas, pal);
    canvas.draw_text(
        Rect::new(inner2.x, inner2.y + 4.0, inner2.w, 22.0),
        format!("{}%", state.battery.percent),
        FontFace::PlexSansMedium,
        16.0,
        pal.text_primary,
        TextAlign::Left,
    );
    canvas.draw_text(
        Rect::new(inner2.x, inner2.y + 30.0, inner2.w, 16.0),
        format!(
            "{:.1} °C · {:.1} W",
            state.battery.temp_c, state.battery.wattage_w
        ),
        FontFace::PlexMonoRegular,
        TypeScale::EYEBROW,
        pal.text_helper,
        TextAlign::Left,
    );
    hits.push(HitRegion {
        rect: r2,
        action: HitAction::ToggleXrayFlap,
    });

    // Card 3: Mitteilungen
    let r3 = card_rect(3);
    let xf3 = deconstructor.transform_for(3, r3, vp);
    let notif_accent = if state.notifications.is_empty() {
        pal.divider
    } else {
        pal.accent_active
    };
    let inner3 = CarbonTile::new(r3, "MITTEILUNGEN")
        .with_left_accent(notif_accent)
        .with_icon(
            CarbonIcon::Bell,
            if state.notifications.is_empty() {
                pal.text_helper
            } else {
                pal.accent_active
            },
        )
        .with_transform(xf3)
        .render(canvas, pal);
    let notif_val = if state.notifications.is_empty() {
        "Keine".to_string()
    } else {
        format!("{} aktiv", state.notifications.len())
    };
    canvas.draw_text(
        Rect::new(inner3.x, inner3.y + 4.0, inner3.w, 22.0),
        &notif_val,
        FontFace::PlexSansMedium,
        16.0,
        pal.text_primary,
        TextAlign::Left,
    );
    let notif_sub = state
        .notifications
        .first()
        .map(|n| n.app_name.as_str())
        .unwrap_or("Tippen zum Öffnen");
    canvas.draw_text(
        Rect::new(inner3.x, inner3.y + 30.0, inner3.w, 16.0),
        truncate_to_width(
            notif_sub,
            FontFace::PlexSansRegular,
            TypeScale::LABEL,
            inner3.w,
        ),
        FontFace::PlexSansRegular,
        TypeScale::LABEL,
        pal.text_helper,
        TextAlign::Left,
    );
    hits.push(HitRegion {
        rect: r3,
        action: HitAction::ToggleNotifPanel,
    });

    canvas.clear_tile_transform();

    // Flush 4-tile Bottom Dock (Icon above normal-case label so zero text overflows)
    let dock_items = [
        ("Telefon", CarbonIcon::Phone, HitAction::OpenDialer, false),
        (
            "Settings",
            CarbonIcon::Settings,
            HitAction::OpenSettings,
            false,
        ),
        ("Kamera", CarbonIcon::Camera, HitAction::LaunchCamera, false),
        ("Apps", CarbonIcon::Apps, HitAction::OpenAppDrawer, true),
    ];
    let item_w = (cw - GRID_CELL_GAP * (dock_items.len() as f32 - 1.0)) / dock_items.len() as f32;
    for (i, (label, icon, action, primary)) in dock_items.iter().enumerate() {
        let r = Rect::new(
            area.x + pad + i as f32 * (item_w + GRID_CELL_GAP),
            dock_y,
            item_w,
            dock_h,
        );
        canvas.fill_rect(
            r,
            if *primary {
                pal.accent_active
            } else {
                pal.cell_surface
            },
        );
        canvas.stroke_rect(r, HAIRLINE_WIDTH, pal.divider);
        let isz = 18.0;
        draw_icon(
            canvas,
            *icon,
            r.x + (r.w - isz) * 0.5,
            r.y + 12.0,
            isz,
            if *primary {
                pal.text_on_color
            } else {
                pal.text_primary
            },
        );
        canvas.draw_text(
            Rect::new(r.x + 4.0, r.y + 36.0, (r.w - 8.0).max(0.0), 18.0),
            *label,
            FontFace::PlexSansMedium,
            TypeScale::LABEL,
            if *primary {
                pal.text_on_color
            } else {
                pal.text_secondary
            },
            TextAlign::Center,
        );
        hits.push(HitRegion {
            rect: r,
            action: *action,
        });
    }
}

pub fn render_app_drawer(
    canvas: &mut Canvas,
    pal: &Palette,
    metrics: &LayoutMetrics,
    state: &SystemState,
    search_query: &str,
    hits: &mut Vec<HitRegion>,
) {
    let area = metrics.content_area;
    // 100% opaque surface over scrim so lower layers never bleed through
    canvas.fill_rect(area, pal.scrim);
    canvas.fill_rect(area, pal.background);

    let pad = GRID_GUTTER;
    let cw = (area.w - pad * 2.0).max(160.0);
    let cli_h = 42.0;
    let cli_y = area.y + area.h - pad - cli_h;
    let grid_bottom = cli_y - 10.0;

    canvas.draw_text(
        Rect::new(area.x + pad, area.y + 12.0, cw, 14.0),
        "ANWENDUNGEN",
        FontFace::PlexMonoRegular,
        TypeScale::EYEBROW,
        pal.link_primary,
        TextAlign::Left,
    );
    canvas.draw_text(
        Rect::new(area.x + pad, area.y + 28.0, cw, 26.0),
        "App Drawer",
        FontFace::PlexSansLight,
        22.0,
        pal.text_primary,
        TextAlign::Left,
    );

    let trimmed = search_query.trim();
    let is_calc = trimmed.starts_with('=');
    let is_cmd = trimmed.starts_with('>');

    let mut grid_y = area.y + 64.0;
    if is_calc {
        let banner = Rect::new(area.x + pad, grid_y, cw, 44.0);
        canvas.fill_rect(banner, pal.cell_surface);
        canvas.stroke_rect(banner, HAIRLINE_WIDTH, pal.divider);
        canvas.fill_rect(
            Rect::new(banner.x, banner.y, ACCENT_RAIL_W, banner.h),
            pal.signal_action,
        );
        let res_str = match eval_thumb_calc(&trimmed[1..]) {
            Some(val) => format!("Ergebnis = {val:.4}")
                .trim_end_matches('0')
                .trim_end_matches('.')
                .to_string(),
            None => "Rechner: Ausdruck eingeben (z. B. =128*4)".to_string(),
        };
        canvas.draw_text(
            banner.inset(10.0),
            res_str,
            FontFace::PlexMonoRegular,
            TypeScale::HEADING_MD,
            pal.signal_action,
            TextAlign::Left,
        );
        grid_y += 54.0;
    } else if is_cmd {
        let banner = Rect::new(area.x + pad, grid_y, cw, 44.0);
        canvas.fill_rect(banner, pal.cell_surface);
        canvas.stroke_rect(banner, HAIRLINE_WIDTH, pal.divider);
        canvas.fill_rect(
            Rect::new(banner.x, banner.y, ACCENT_RAIL_W, banner.h),
            pal.accent_active,
        );
        canvas.draw_text(
            banner.inset(10.0),
            format!("Ausführen [Enter]: {trimmed} (>hz 60|90|120 · >bt · >wifi · >torch)"),
            FontFace::PlexMonoRegular,
            TypeScale::EYEBROW,
            pal.link_primary,
            TextAlign::Left,
        );
        grid_y += 54.0;
    }

    let q = if is_calc || is_cmd {
        String::new()
    } else {
        trimmed.to_ascii_lowercase()
    };
    let mut apps: Vec<_> = state
        .apps
        .iter()
        .filter(|a| q.is_empty() || a.label.to_ascii_lowercase().contains(&q))
        .collect();
    apps.sort_by(|a, b| a.label.cmp(&b.label));

    let cols = if metrics.is_master_detail { 4 } else { 2 };
    let cell_w = (cw - GRID_CELL_GAP * (cols as f32 - 1.0)) / cols as f32;
    let cell_h = 68.0;

    for (idx, app) in apps.iter().enumerate() {
        let col = idx % cols;
        let row = idx / cols;
        let r = Rect::new(
            area.x + pad + col as f32 * (cell_w + GRID_CELL_GAP),
            grid_y + row as f32 * (cell_h + GRID_CELL_GAP),
            cell_w,
            cell_h,
        );
        if r.y + r.h > grid_bottom {
            break;
        }
        canvas.fill_rect(r, pal.cell_surface);
        canvas.stroke_rect(r, HAIRLINE_WIDTH, pal.divider);
        canvas.fill_rect(Rect::new(r.x, r.y, ACCENT_RAIL_W, r.h), pal.accent_active);
        let tw = (r.w - 22.0).max(40.0);
        canvas.draw_text(
            Rect::new(r.x + 12.0, r.y + 12.0, tw, 22.0),
            truncate_to_width(&app.label, FontFace::PlexSansMedium, TypeScale::BODY, tw),
            FontFace::PlexSansMedium,
            TypeScale::BODY,
            pal.text_primary,
            TextAlign::Left,
        );
        canvas.draw_text(
            Rect::new(r.x + 12.0, r.y + 38.0, tw, 16.0),
            truncate_to_width(
                &app.package,
                FontFace::PlexMonoRegular,
                TypeScale::EYEBROW,
                tw,
            ),
            FontFace::PlexMonoRegular,
            TypeScale::EYEBROW,
            pal.text_helper,
            TextAlign::Left,
        );
        hits.push(HitRegion {
            rect: r,
            action: HitAction::LaunchAppIndex(idx),
        });
    }

    // Bottom-anchored Thumb CLI
    let search_rect = Rect::new(area.x + pad, cli_y, cw - 128.0, cli_h);
    canvas.fill_rect(search_rect, pal.cell_surface);
    canvas.stroke_rect(
        search_rect,
        HAIRLINE_WIDTH,
        if is_cmd || is_calc {
            pal.signal_action
        } else {
            pal.accent_active
        },
    );
    canvas.draw_text(
        search_rect.inset(8.0),
        if search_query.is_empty() {
            "Apps filtern · =Rechnen · >Befehl"
        } else {
            search_query
        },
        FontFace::PlexSansRegular,
        TypeScale::BODY,
        if search_query.is_empty() {
            pal.text_helper
        } else {
            pal.text_primary
        },
        TextAlign::Left,
    );
    hits.push(HitRegion {
        rect: search_rect,
        action: HitAction::FocusAppSearch,
    });

    let run_rect = Rect::new(search_rect.x + search_rect.w + 4.0, cli_y, 58.0, cli_h);
    CarbonButton::new(run_rect, "Los", ButtonVariant::Primary).render(canvas, pal);
    hits.push(HitRegion {
        rect: run_rect,
        action: HitAction::ExecThumbCli,
    });

    let clear_rect = Rect::new(run_rect.x + 62.0, cli_y, 62.0, cli_h);
    CarbonButton::new(clear_rect, "Leeren", ButtonVariant::Secondary).render(canvas, pal);
    hits.push(HitRegion {
        rect: clear_rect,
        action: HitAction::ClearAppSearch,
    });
}

pub fn render_recents(
    canvas: &mut Canvas,
    pal: &Palette,
    metrics: &LayoutMetrics,
    state: &SystemState,
    recents: &RecentsState,
    hits: &mut Vec<HitRegion>,
) {
    let area = metrics.content_area;
    canvas.fill_rect(area, pal.scrim);
    canvas.fill_rect(area, pal.background);

    let pad = GRID_GUTTER;
    let cw = (area.w - pad * 2.0).max(160.0);

    canvas.draw_text(
        Rect::new(area.x + pad, area.y + 12.0, cw * 0.6, 14.0),
        format!("LAUFENDE TASKS · {}", state.recent_apps.len()),
        FontFace::PlexMonoRegular,
        TypeScale::EYEBROW,
        pal.link_primary,
        TextAlign::Left,
    );
    canvas.draw_text(
        Rect::new(area.x + pad, area.y + 28.0, cw * 0.6, 26.0),
        "Blueprint Mosaik",
        FontFace::PlexSansLight,
        22.0,
        pal.text_primary,
        TextAlign::Left,
    );

    let home_btn = Rect::new(area.x + area.w - 112.0 - pad, area.y + 18.0, 112.0, 32.0);
    CarbonButton::new(home_btn, "Homescreen", ButtonVariant::Secondary).render(canvas, pal);
    hits.push(HitRegion {
        rect: home_btn,
        action: HitAction::GoHomescreen,
    });

    if state.recent_apps.is_empty() {
        canvas.draw_text(
            Rect::new(area.x + pad, area.y + area.h * 0.45, cw, 32.0),
            "Keine offenen Tasks",
            FontFace::PlexSansRegular,
            TypeScale::BODY,
            pal.text_helper,
            TextAlign::Center,
        );
        return;
    }

    let cols = if metrics.is_master_detail { 3 } else { 1 };
    let grid_y = area.y + 66.0;
    let avail_h = (area.h - 82.0).max(160.0);
    let tile_w = (cw - GRID_CELL_GAP * (cols as f32 - 1.0)) / cols as f32;
    let rows = state.recent_apps.len().div_ceil(cols).max(1);
    let tile_h =
        ((avail_h - GRID_CELL_GAP * (rows as f32 - 1.0)) / rows as f32).clamp(112.0, 220.0);

    for (idx, pkg) in state.recent_apps.iter().enumerate() {
        let col = idx % cols;
        let row = idx / cols;
        let x = area.x + pad + col as f32 * (tile_w + GRID_CELL_GAP);
        let y = grid_y + row as f32 * (tile_h + GRID_CELL_GAP);
        if y + tile_h > area.y + area.h - 4.0 {
            break;
        }
        let card = Rect::new(x, y, tile_w, tile_h);
        let is_selected = idx == recents.selected_index;
        let label = state
            .apps
            .iter()
            .find(|a| &a.package == pkg)
            .map(|a| a.label.as_str())
            .unwrap_or(pkg.as_str());

        canvas.fill_rect(
            card,
            if is_selected {
                pal.layer_01
            } else {
                pal.cell_surface
            },
        );
        canvas.stroke_rect(card, HAIRLINE_WIDTH, pal.divider);
        canvas.fill_rect(
            Rect::new(card.x, card.y, ACCENT_RAIL_W, card.h),
            if is_selected {
                pal.accent_active
            } else {
                pal.border_strong
            },
        );

        canvas.draw_text(
            Rect::new(card.x + 14.0, card.y + 10.0, card.w - 28.0, 22.0),
            truncate_to_width(label, FontFace::PlexSansMedium, 16.0, card.w - 28.0),
            FontFace::PlexSansMedium,
            16.0,
            if is_selected {
                pal.text_primary
            } else {
                pal.text_secondary
            },
            TextAlign::Left,
        );
        CarbonTag::new(
            Rect::new(
                card.x + 14.0,
                card.y + 38.0,
                (card.w - 28.0).min(184.0),
                20.0,
            ),
            &format!("{} MB · {} FPS", 140 + idx * 38, state.telemetry.refresh_hz),
            if is_selected {
                TagVariant::Blue
            } else {
                TagVariant::Gray
            },
        )
        .render(canvas, pal);

        let bw = (card.w - 36.0) / 3.0;
        let by = card.y + card.h - 40.0;
        let open_r = Rect::new(card.x + 14.0, by, bw, 30.0);
        let split_r = Rect::new(card.x + 18.0 + bw, by, bw, 30.0);
        let close_r = Rect::new(card.x + 22.0 + bw * 2.0, by, bw, 30.0);

        CarbonButton::new(
            open_r,
            "Öffnen",
            if is_selected {
                ButtonVariant::Primary
            } else {
                ButtonVariant::Secondary
            },
        )
        .render(canvas, pal);
        CarbonButton::new(
            split_r,
            if recents.split_primary.as_deref() == Some(pkg.as_str()) {
                "Gekoppelt"
            } else {
                "Teilen"
            },
            ButtonVariant::Secondary,
        )
        .render(canvas, pal);
        CarbonButton::new(close_r, "Schließen", ButtonVariant::Danger).render(canvas, pal);

        hits.push(HitRegion {
            rect: open_r,
            action: HitAction::OpenRecentIndex(idx),
        });
        hits.push(HitRegion {
            rect: split_r,
            action: HitAction::SplitRecentIndex(idx),
        });
        hits.push(HitRegion {
            rect: close_r,
            action: HitAction::CloseRecentIndex(idx),
        });
    }
    canvas.clear_tile_transform();
}
