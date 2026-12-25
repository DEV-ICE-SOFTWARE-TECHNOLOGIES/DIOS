//! Notification Center & Quick Settings: 100% opaque `#161616` panels over `#000000` @ 80% scrim,
//! IBM Productive Motion, max 6 flush Quick Settings tiles + `Helligkeit` & `Lautstärke` Nonius scales.

use dios_ipc::{NotificationItem, NotificationSilo, SystemState};
use dios_motion::{Spring1D, SpringParams};
use dios_tokens::{
    ACCENT_RAIL_W, FontFace, GRID_CELL_GAP, GRID_GUTTER, HAIRLINE_WIDTH, MotionMode, Palette, Rect,
    TypeScale, truncate_to_width,
};
use dios_widgets::{
    ButtonVariant, Canvas, CarbonButton, CarbonIcon, CarbonTag, InlineQuickTile, NoniusScale,
    TagVariant, TextAlign, draw_icon,
};

use crate::layouts::{LayoutMetrics, PanelAnchor};
use crate::{HitAction, HitRegion};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ActivePanel {
    #[default]
    None,
    NotificationCenter,
    QuickSettings,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InlineExpand {
    Wifi,
    Bluetooth,
    Torch,
}

#[derive(Debug, Clone)]
pub struct PanelsState {
    pub active: ActivePanel,
    pub open_spring: Spring1D,
    pub replying_notif_id: Option<u64>,
    pub reply_buffer: String,
    pub active_silo_filter: Option<NotificationSilo>,
    pub undo_cassette: Vec<NotificationItem>,
    pub snooze_open_id: Option<u64>,
    pub inline_expand: Option<InlineExpand>,
    pub nonius_micro_gear: Option<HitAction>,
}

impl Default for PanelsState {
    fn default() -> Self {
        Self {
            active: ActivePanel::None,
            open_spring: Spring1D::settled(0.0, SpringParams::PRODUCTIVE),
            replying_notif_id: None,
            reply_buffer: String::new(),
            active_silo_filter: None,
            undo_cassette: Vec::new(),
            snooze_open_id: None,
            inline_expand: None,
            nonius_micro_gear: None,
        }
    }
}

impl PanelsState {
    pub fn toggle(&mut self, target: ActivePanel, mode: MotionMode) -> bool {
        if self.active == target {
            self.close(mode);
            false
        } else {
            self.active = target;
            self.open_spring.params = SpringParams::PRODUCTIVE;
            if mode == MotionMode::Reduced {
                self.open_spring.snap(1.0);
            } else {
                self.open_spring.set_target(1.0);
            }
            true
        }
    }

    pub fn close(&mut self, mode: MotionMode) {
        self.active = ActivePanel::None;
        self.replying_notif_id = None;
        self.snooze_open_id = None;
        self.inline_expand = None;
        self.open_spring.params = SpringParams::PRODUCTIVE;
        if mode == MotionMode::Reduced {
            self.open_spring.snap(0.0);
        } else {
            self.open_spring.set_target(0.0);
        }
    }

    pub fn tick(&mut self, dt_sec: f32) {
        self.open_spring.step(dt_sec);
    }

    pub fn is_visible(&self) -> bool {
        self.active != ActivePanel::None || self.open_spring.value > 0.02
    }
}

#[derive(Debug, Clone, Default)]
pub struct HudState {
    pub title: String,
    pub value_label: String,
    pub progress: Option<f32>,
    pub ttl_sec: f32,
}

impl HudState {
    pub fn show(
        &mut self,
        title: impl Into<String>,
        value_label: impl Into<String>,
        progress: Option<f32>,
    ) {
        self.title = title.into();
        self.value_label = value_label.into();
        self.progress = progress;
        self.ttl_sec = 2.2;
    }

    pub fn tick(&mut self, dt_sec: f32) {
        if self.ttl_sec > 0.0 {
            self.ttl_sec = (self.ttl_sec - dt_sec.max(0.0)).max(0.0);
        }
    }

    pub fn is_visible(&self) -> bool {
        self.ttl_sec > 0.0
    }
}

pub fn render_active_panel(
    canvas: &mut Canvas,
    pal: &Palette,
    metrics: &LayoutMetrics,
    state: &SystemState,
    panels: &PanelsState,
    hits: &mut Vec<HitRegion>,
) {
    if !panels.is_visible() {
        return;
    }
    let t = panels.open_spring.value.clamp(0.0, 1.0);
    let content = metrics.content_area;

    // #000000 @ 80% opaque-feeling dim backdrop over lower layers
    canvas.fill_rect(content, pal.scrim.with_alpha_f32(t));
    hits.push(HitRegion {
        rect: content,
        action: HitAction::ClosePanel,
    });

    let wide_silos = panels.active == ActivePanel::NotificationCenter && metrics.is_master_detail;
    let panel_w = if wide_silos {
        (content.w - 24.0).min(860.0)
    } else {
        match metrics.panel_anchor {
            PanelAnchor::Top => (content.w - 16.0).min(460.0),
            PanelAnchor::BottomFloating => (content.w * 0.62).clamp(340.0, 520.0),
        }
    };
    let panel_h = match panels.active {
        ActivePanel::NotificationCenter => (content.h - 24.0).clamp(280.0, 480.0),
        ActivePanel::QuickSettings | ActivePanel::None => {
            let expand_extra: f32 = if panels.inline_expand.is_some() {
                68.0
            } else {
                0.0
            };
            (376.0_f32 + expand_extra).min(content.h - 16.0).max(280.0)
        }
    };

    let (panel_x, target_y) = match metrics.panel_anchor {
        PanelAnchor::Top => (content.x + (content.w - panel_w) * 0.5, content.y + 8.0),
        PanelAnchor::BottomFloating => (
            content.x + content.w - panel_w - 12.0,
            content.y + content.h - panel_h - 12.0,
        ),
    };
    let slide_offset = match metrics.panel_anchor {
        PanelAnchor::Top => (1.0 - t) * -20.0,
        PanelAnchor::BottomFloating => (1.0 - t) * 20.0,
    };
    let panel_rect = Rect::new(panel_x, target_y + slide_offset, panel_w, panel_h);

    // 100% opaque #161616 surface so underlying screen elements NEVER bleed through
    canvas.fill_rect(panel_rect, pal.background);
    canvas.stroke_rect(panel_rect, HAIRLINE_WIDTH, pal.divider);

    hits.push(HitRegion {
        rect: panel_rect,
        action: HitAction::NoOp,
    });

    match panels.active {
        ActivePanel::NotificationCenter => {
            render_notification_center(canvas, pal, metrics, panel_rect, state, panels, hits);
        }
        ActivePanel::QuickSettings => {
            render_quick_settings(canvas, pal, metrics, panel_rect, state, panels, hits);
        }
        ActivePanel::None => {}
    }
}

fn render_notification_center(
    canvas: &mut Canvas,
    pal: &Palette,
    metrics: &LayoutMetrics,
    rect: Rect,
    state: &SystemState,
    panels: &PanelsState,
    hits: &mut Vec<HitRegion>,
) {
    let pad = GRID_GUTTER;
    let header_h = 44.0;
    canvas.draw_text(
        Rect::new(rect.x + pad, rect.y + 6.0, rect.w * 0.55, 14.0),
        format!("MITTEILUNGEN · {}", state.notifications.len()),
        FontFace::PlexMonoRegular,
        TypeScale::EYEBROW,
        pal.link_primary,
        TextAlign::Left,
    );
    canvas.draw_text(
        Rect::new(rect.x + pad, rect.y + 20.0, rect.w * 0.55, 20.0),
        "Benachrichtigungen",
        FontFace::PlexSansMedium,
        15.0,
        pal.text_primary,
        TextAlign::Left,
    );

    let clear_rect = Rect::new(rect.x + rect.w - 104.0 - pad, rect.y + 8.0, 104.0, 28.0);
    CarbonButton::new(clear_rect, "Alle löschen", ButtonVariant::Secondary).render(canvas, pal);
    hits.push(HitRegion {
        rect: clear_rect,
        action: HitAction::ClearNotifications,
    });

    canvas.stroke_line(
        rect.x,
        rect.y + header_h,
        rect.x + rect.w,
        rect.y + header_h,
        HAIRLINE_WIDTH,
        pal.divider,
    );

    let undo_h = if panels.undo_cassette.is_empty() {
        0.0
    } else {
        40.0
    };
    let body_bottom = rect.y + rect.h - undo_h - 8.0;

    if metrics.is_master_detail {
        let col_w = (rect.w - pad * 2.0 - 16.0) / 3.0;
        let col_y = rect.y + header_h + 10.0;
        let col_h = (body_bottom - col_y).max(80.0);
        let silos = [
            ("DIREKT", NotificationSilo::Direct, pal.accent_active),
            ("LIVE", NotificationSilo::Live, pal.accent_pass),
            ("STUMM", NotificationSilo::Silent, pal.text_helper),
        ];

        for (col_idx, (title, silo, accent)) in silos.iter().enumerate() {
            let cx = rect.x + pad + col_idx as f32 * (col_w + 8.0);
            let col_rect = Rect::new(cx, col_y, col_w, col_h);
            canvas.fill_rect(col_rect, pal.cell_surface);
            canvas.stroke_rect(col_rect, HAIRLINE_WIDTH, pal.divider);
            canvas.draw_text(
                Rect::new(cx + 10.0, col_y + 6.0, col_w - 20.0, 18.0),
                *title,
                FontFace::PlexMonoRegular,
                TypeScale::EYEBROW,
                *accent,
                TextAlign::Left,
            );

            let mut cy = col_y + 28.0;
            for notif in state.notifications.iter().filter(|n| n.silo == *silo) {
                let card_h = notification_card_height(panels, notif.id);
                if cy + card_h > col_y + col_h - 4.0 {
                    break;
                }
                let card = Rect::new(cx + 4.0, cy, col_w - 8.0, card_h);
                render_notif_card(canvas, pal, card, notif, panels, hits);
                cy += card_h + 6.0;
            }
        }
    } else {
        let tab_y = rect.y + header_h + 8.0;
        let tab_w = (rect.w - pad * 2.0 - 3.0) / 4.0;
        let tabs: [(&str, Option<NotificationSilo>); 4] = [
            ("Alle", None),
            ("Direkt", Some(NotificationSilo::Direct)),
            ("Live", Some(NotificationSilo::Live)),
            ("Stumm", Some(NotificationSilo::Silent)),
        ];
        for (i, (label, filter)) in tabs.iter().enumerate() {
            let tr = Rect::new(rect.x + pad + i as f32 * (tab_w + 1.0), tab_y, tab_w, 28.0);
            let active = panels.active_silo_filter == *filter;
            CarbonButton::new(
                tr,
                label,
                if active {
                    ButtonVariant::Primary
                } else {
                    ButtonVariant::Secondary
                },
            )
            .render(canvas, pal);
            hits.push(HitRegion {
                rect: tr,
                action: HitAction::SelectNotifSilo(*filter),
            });
        }

        let mut y = tab_y + 36.0;
        let filtered: Vec<_> = state
            .notifications
            .iter()
            .filter(|n| panels.active_silo_filter.is_none_or(|f| n.silo == f))
            .collect();

        if filtered.is_empty() {
            canvas.draw_text(
                Rect::new(rect.x + pad, y + 24.0, rect.w - pad * 2.0, 32.0),
                "Keine aktiven Mitteilungen",
                FontFace::PlexSansRegular,
                TypeScale::BODY,
                pal.text_helper,
                TextAlign::Center,
            );
        } else {
            for notif in filtered.into_iter().take(3) {
                let card_h = notification_card_height(panels, notif.id);
                if y + card_h > body_bottom {
                    break;
                }
                let card = Rect::new(rect.x + pad, y, rect.w - pad * 2.0, card_h);
                render_notif_card(canvas, pal, card, notif, panels, hits);
                y += card_h + 4.0;
            }
        }
    }

    if let Some(last) = panels.undo_cassette.last() {
        let tray = Rect::new(
            rect.x + pad,
            rect.y + rect.h - 38.0,
            rect.w - pad * 2.0,
            30.0,
        );
        canvas.fill_rect(tray, pal.layer_01);
        canvas.stroke_rect(tray, HAIRLINE_WIDTH, pal.divider);
        canvas.fill_rect(
            Rect::new(tray.x, tray.y, ACCENT_RAIL_W, tray.h),
            pal.signal_action,
        );
        canvas.draw_text(
            Rect::new(tray.x + 10.0, tray.y, tray.w - 104.0, tray.h),
            truncate_to_width(
                &format!("Entfernt: {}", last.title),
                FontFace::PlexSansRegular,
                TypeScale::LABEL,
                tray.w - 110.0,
            ),
            FontFace::PlexSansRegular,
            TypeScale::LABEL,
            pal.text_secondary,
            TextAlign::Left,
        );
        let undo_btn = Rect::new(tray.x + tray.w - 90.0, tray.y + 3.0, 86.0, 24.0);
        CarbonButton::new(undo_btn, "Rückgängig", ButtonVariant::Signal)
            .with_icon(CarbonIcon::Undo)
            .render(canvas, pal);
        hits.push(HitRegion {
            rect: undo_btn,
            action: HitAction::UndoDismissNotif,
        });
    }
}

fn notification_card_height(panels: &PanelsState, id: u64) -> f32 {
    if panels.replying_notif_id == Some(id) || panels.snooze_open_id == Some(id) {
        110.0
    } else {
        80.0
    }
}

fn render_notif_card(
    canvas: &mut Canvas,
    pal: &Palette,
    card: Rect,
    notif: &NotificationItem,
    panels: &PanelsState,
    hits: &mut Vec<HitRegion>,
) {
    canvas.fill_rect(card, pal.cell_surface);
    canvas.stroke_rect(card, HAIRLINE_WIDTH, pal.divider);
    let rail_col = match notif.silo {
        NotificationSilo::Direct => pal.accent_active,
        NotificationSilo::Live => pal.accent_pass,
        NotificationSilo::Silent => pal.border_strong,
    };
    canvas.fill_rect(Rect::new(card.x, card.y, ACCENT_RAIL_W, card.h), rail_col);

    canvas.draw_text(
        Rect::new(card.x + 12.0, card.y + 6.0, (card.w - 90.0).max(40.0), 14.0),
        format!("{} · {}", notif.app_name, notif.timestamp),
        FontFace::PlexMonoRegular,
        TypeScale::EYEBROW,
        pal.link_primary,
        TextAlign::Left,
    );

    let snooze_r = Rect::new(card.x + card.w - 64.0, card.y + 4.0, 26.0, 22.0);
    canvas.fill_rect(snooze_r, pal.layer_01);
    draw_icon(
        canvas,
        CarbonIcon::Snooze,
        snooze_r.x + 6.0,
        snooze_r.y + 4.0,
        14.0,
        pal.text_secondary,
    );
    hits.push(HitRegion {
        rect: snooze_r,
        action: HitAction::ToggleSnoozeNotif(notif.id),
    });

    let dismiss_rect = Rect::new(card.x + card.w - 34.0, card.y + 4.0, 26.0, 22.0);
    canvas.fill_rect(dismiss_rect, pal.layer_01);
    draw_icon(
        canvas,
        CarbonIcon::Close,
        dismiss_rect.x + 6.0,
        dismiss_rect.y + 4.0,
        14.0,
        pal.text_secondary,
    );
    hits.push(HitRegion {
        rect: dismiss_rect,
        action: HitAction::DismissNotif(notif.id),
    });

    let title_w = (card.w - 24.0).max(40.0);
    canvas.draw_text(
        Rect::new(card.x + 12.0, card.y + 24.0, title_w, 20.0),
        truncate_to_width(
            &notif.title,
            FontFace::PlexSansMedium,
            TypeScale::BODY,
            title_w,
        ),
        FontFace::PlexSansMedium,
        TypeScale::BODY,
        pal.text_primary,
        TextAlign::Left,
    );
    let body_text = if let Some(reply) = &notif.inline_reply {
        format!("Antwort: {reply}")
    } else {
        notif.body.clone()
    };
    let body_w = (card.w - 98.0).max(40.0);
    canvas.draw_text(
        Rect::new(card.x + 12.0, card.y + 46.0, body_w, 18.0),
        truncate_to_width(
            &body_text,
            FontFace::PlexSansRegular,
            TypeScale::LABEL,
            body_w,
        ),
        FontFace::PlexSansRegular,
        TypeScale::LABEL,
        pal.text_secondary,
        TextAlign::Left,
    );

    let reply_btn = Rect::new(card.x + card.w - 82.0, card.y + 44.0, 74.0, 24.0);
    CarbonButton::new(reply_btn, "Antwort", ButtonVariant::Secondary).render(canvas, pal);
    hits.push(HitRegion {
        rect: reply_btn,
        action: HitAction::StartReplyNotif(notif.id),
    });

    if panels.snooze_open_id == Some(notif.id) {
        let bw = (card.w - 28.0) / 3.0;
        for (idx, (label, mins)) in [("15 Min", 15u32), ("1 Std", 60u32), ("Morgen", 720u32)]
            .iter()
            .enumerate()
        {
            let sr = Rect::new(
                card.x + 10.0 + idx as f32 * (bw + 4.0),
                card.y + 76.0,
                bw,
                26.0,
            );
            CarbonButton::new(sr, label, ButtonVariant::Signal).render(canvas, pal);
            hits.push(HitRegion {
                rect: sr,
                action: HitAction::SnoozeNotif(notif.id, *mins),
            });
        }
    } else if panels.replying_notif_id == Some(notif.id) {
        let input_rect = Rect::new(card.x + 12.0, card.y + 76.0, card.w - 96.0, 26.0);
        canvas.fill_rect(input_rect, pal.background);
        canvas.stroke_rect(input_rect, HAIRLINE_WIDTH, pal.accent_active);
        canvas.draw_text(
            input_rect.inset(4.0),
            if panels.reply_buffer.is_empty() {
                "Antwort eingeben..."
            } else {
                &panels.reply_buffer
            },
            FontFace::PlexSansRegular,
            TypeScale::LABEL,
            pal.text_primary,
            TextAlign::Left,
        );

        let send_rect = Rect::new(card.x + card.w - 78.0, card.y + 76.0, 70.0, 26.0);
        CarbonButton::new(send_rect, "Senden", ButtonVariant::Primary)
            .with_icon(CarbonIcon::Send)
            .render(canvas, pal);
        hits.push(HitRegion {
            rect: send_rect,
            action: HitAction::SendReplyNotif(notif.id),
        });
    }
}

fn render_quick_settings(
    canvas: &mut Canvas,
    pal: &Palette,
    metrics: &LayoutMetrics,
    rect: Rect,
    state: &SystemState,
    panels: &PanelsState,
    hits: &mut Vec<HitRegion>,
) {
    let pad = GRID_GUTTER;
    let header_h = 44.0;
    canvas.draw_text(
        Rect::new(rect.x + pad, rect.y + 6.0, rect.w * 0.45, 14.0),
        "SCHNELLZUGRIFF",
        FontFace::PlexMonoRegular,
        TypeScale::EYEBROW,
        pal.link_primary,
        TextAlign::Left,
    );
    canvas.draw_text(
        Rect::new(rect.x + pad, rect.y + 20.0, rect.w * 0.45, 20.0),
        "Quick Settings",
        FontFace::PlexSansMedium,
        15.0,
        pal.text_primary,
        TextAlign::Left,
    );

    let lock_rect = Rect::new(rect.x + rect.w - 178.0 - pad, rect.y + 8.0, 78.0, 28.0);
    CarbonButton::new(lock_rect, "Sperren", ButtonVariant::Secondary).render(canvas, pal);
    hits.push(HitRegion {
        rect: lock_rect,
        action: HitAction::LockDevice,
    });

    let cfg_rect = Rect::new(rect.x + rect.w - 94.0 - pad, rect.y + 8.0, 94.0, 28.0);
    CarbonButton::new(cfg_rect, "Settings", ButtonVariant::Primary).render(canvas, pal);
    hits.push(HitRegion {
        rect: cfg_rect,
        action: HitAction::OpenSettings,
    });

    canvas.stroke_line(
        rect.x,
        rect.y + header_h,
        rect.x + rect.w,
        rect.y + header_h,
        HAIRLINE_WIDTH,
        pal.divider,
    );

    // Exactly 6 flush IBM 2x Grid tiles (2x3 portrait / 3x2 expanded)
    let mut y = rect.y + header_h + 12.0;
    let cols = if metrics.is_master_detail { 3 } else { 2 };
    let grid_w = rect.w - pad * 2.0;
    let col_w = (grid_w - GRID_CELL_GAP * (cols as f32 - 1.0)) / cols as f32;
    let tile_h = 48.0;

    let cell_rect = |idx: usize, base_y: f32| -> Rect {
        let c = idx % cols;
        let r = idx / cols;
        Rect::new(
            rect.x + pad + c as f32 * (col_w + GRID_CELL_GAP),
            base_y + r as f32 * (tile_h + GRID_CELL_GAP),
            col_w,
            tile_h,
        )
    };

    // 1. Wi-Fi (inline expand, green left accent when connected)
    let wifi_rect = cell_rect(0, y);
    let wifi_tile = InlineQuickTile::new(
        wifi_rect,
        "Wi-Fi",
        state.network.wifi_ssid.as_deref().unwrap_or("Aus"),
        state.network.wifi_enabled,
    )
    .with_icon(CarbonIcon::Wifi)
    .with_accent_color(if state.network.wifi_ssid.is_some() {
        pal.accent_pass
    } else {
        pal.accent_active
    })
    .with_expanded(panels.inline_expand == Some(InlineExpand::Wifi));
    wifi_tile.render(canvas, pal);
    hits.push(HitRegion {
        rect: wifi_tile.toggle_rect(),
        action: HitAction::ToggleWifi,
    });
    hits.push(HitRegion {
        rect: wifi_tile.expand_rect(),
        action: HitAction::ToggleInlineExpand(InlineExpand::Wifi),
    });

    // 2. Bluetooth (inline expand)
    let bt_rect = cell_rect(1, y);
    let bt_tile = InlineQuickTile::new(
        bt_rect,
        "Bluetooth",
        if state.network.bluetooth_enabled {
            state.telemetry.bt_codec.as_str()
        } else {
            "Aus"
        },
        state.network.bluetooth_enabled,
    )
    .with_icon(CarbonIcon::Bluetooth)
    .with_expanded(panels.inline_expand == Some(InlineExpand::Bluetooth));
    bt_tile.render(canvas, pal);
    hits.push(HitRegion {
        rect: bt_tile.toggle_rect(),
        action: HitAction::ToggleBluetooth,
    });
    hits.push(HitRegion {
        rect: bt_tile.expand_rect(),
        action: HitAction::ToggleInlineExpand(InlineExpand::Bluetooth),
    });

    // 3. Mobilfunk
    let mob_rect = cell_rect(2, y);
    render_flush_qs_tile(
        canvas,
        pal,
        mob_rect,
        CarbonIcon::Signal,
        "Mobilfunk",
        if state.network.mobile_data_enabled {
            state.network.cellular_type.as_str()
        } else {
            "Aus"
        },
        state.network.mobile_data_enabled,
        pal.accent_active,
    );
    hits.push(HitRegion {
        rect: mob_rect,
        action: HitAction::ToggleMobileData,
    });

    // 4. Taschenlampe (inline expand)
    let torch_rect = cell_rect(3, y);
    let torch_sub = if state.flashlight {
        format!("{}%", (state.torch_level * 100.0).round() as u32)
    } else {
        "Aus".to_string()
    };
    let torch_tile = InlineQuickTile::new(torch_rect, "Taschenlampe", &torch_sub, state.flashlight)
        .with_icon(CarbonIcon::Flashlight)
        .with_expanded(panels.inline_expand == Some(InlineExpand::Torch));
    torch_tile.render(canvas, pal);
    hits.push(HitRegion {
        rect: torch_tile.toggle_rect(),
        action: HitAction::ToggleFlashlight,
    });
    hits.push(HitRegion {
        rect: torch_tile.expand_rect(),
        action: HitAction::ToggleInlineExpand(InlineExpand::Torch),
    });

    // 5. Flugmodus
    let air_rect = cell_rect(4, y);
    render_flush_qs_tile(
        canvas,
        pal,
        air_rect,
        CarbonIcon::Airplane,
        "Flugmodus",
        if state.network.airplane_mode {
            "Aktiv"
        } else {
            "Aus"
        },
        state.network.airplane_mode,
        pal.signal_action,
    );
    hits.push(HitRegion {
        rect: air_rect,
        action: HitAction::ToggleAirplane,
    });

    // 6. Bitte nicht stören
    let dnd_rect = cell_rect(5, y);
    render_flush_qs_tile(
        canvas,
        pal,
        dnd_rect,
        CarbonIcon::Moon,
        "Nicht stören",
        if state.dnd_enabled { "Aktiv" } else { "Aus" },
        state.dnd_enabled,
        pal.accent_active,
    );
    hits.push(HitRegion {
        rect: dnd_rect,
        action: HitAction::ToggleDnd,
    });

    let rows = 6usize.div_ceil(cols);
    y += rows as f32 * (tile_h + GRID_CELL_GAP) + 10.0;

    // Inline drawer for Wi-Fi / Bluetooth / Taschenlampe
    if let Some(expand) = panels.inline_expand {
        let drawer_h = 62.0;
        let dr = Rect::new(rect.x + pad, y, grid_w, drawer_h);
        canvas.fill_rect(dr, pal.cell_surface);
        canvas.stroke_rect(dr, HAIRLINE_WIDTH, pal.divider);
        canvas.fill_rect(
            Rect::new(dr.x, dr.y, ACCENT_RAIL_W, dr.h),
            pal.accent_active,
        );
        match expand {
            InlineExpand::Wifi => {
                canvas.draw_text(
                    Rect::new(dr.x + 12.0, dr.y + 4.0, dr.w - 20.0, 14.0),
                    "VERFÜGBARE NETZWERKE",
                    FontFace::PlexMonoRegular,
                    TypeScale::EYEBROW,
                    pal.link_primary,
                    TextAlign::Left,
                );
                let bw = (dr.w - 28.0) * 0.5;
                CarbonButton::new(
                    Rect::new(dr.x + 12.0, dr.y + 24.0, bw, 30.0),
                    "DIOS-LAB-6E",
                    ButtonVariant::Primary,
                )
                .render(canvas, pal);
                CarbonButton::new(
                    Rect::new(dr.x + 18.0 + bw, dr.y + 24.0, bw, 30.0),
                    "DEV-ICE-GUEST",
                    ButtonVariant::Secondary,
                )
                .render(canvas, pal);
            }
            InlineExpand::Bluetooth => {
                canvas.draw_text(
                    Rect::new(dr.x + 12.0, dr.y + 4.0, dr.w - 20.0, 14.0),
                    "GEKOPPELTE AUDIO-GERÄTE",
                    FontFace::PlexMonoRegular,
                    TypeScale::EYEBROW,
                    pal.link_primary,
                    TextAlign::Left,
                );
                let bw = (dr.w - 28.0) * 0.5;
                CarbonButton::new(
                    Rect::new(dr.x + 12.0, dr.y + 24.0, bw, 30.0),
                    "DIOS-Studio-Pro",
                    ButtonVariant::Primary,
                )
                .render(canvas, pal);
                CarbonButton::new(
                    Rect::new(dr.x + 18.0 + bw, dr.y + 24.0, bw, 30.0),
                    "USB-C DAC",
                    ButtonVariant::Secondary,
                )
                .render(canvas, pal);
            }
            InlineExpand::Torch => {
                let torch_nonius = Rect::new(dr.x + 12.0, dr.y + 6.0, dr.w - 24.0, 48.0);
                NoniusScale::new(torch_nonius, "Taschenlampe", state.torch_level)
                    .with_micro_gear(panels.nonius_micro_gear == Some(HitAction::SetTorchLevel))
                    .render(canvas, pal);
                hits.push(HitRegion {
                    rect: torch_nonius,
                    action: HitAction::SetTorchLevel,
                });
            }
        }
        y += drawer_h + 10.0;
    }

    // Helligkeit & Lautstärke Nonius Scales (zero debug names)
    let sliders_y = y.min(rect.y + rect.h - 112.0);
    let bright_rect = Rect::new(rect.x + pad, sliders_y, grid_w, 46.0);
    NoniusScale::new(bright_rect, "Helligkeit", state.brightness)
        .with_micro_gear(panels.nonius_micro_gear == Some(HitAction::SetBrightness))
        .render(canvas, pal);
    hits.push(HitRegion {
        rect: bright_rect,
        action: HitAction::SetBrightness,
    });

    let vol_rect = Rect::new(rect.x + pad, sliders_y + 54.0, grid_w, 46.0);
    NoniusScale::new(vol_rect, "Lautstärke", state.audio.media_volume)
        .with_micro_gear(panels.nonius_micro_gear == Some(HitAction::SetVolume))
        .render(canvas, pal);
    hits.push(HitRegion {
        rect: vol_rect,
        action: HitAction::SetVolume,
    });
}

#[allow(clippy::too_many_arguments)]
fn render_flush_qs_tile(
    canvas: &mut Canvas,
    pal: &Palette,
    rect: Rect,
    icon: CarbonIcon,
    label: &str,
    sub: &str,
    active: bool,
    accent: dios_tokens::Rgba,
) {
    canvas.fill_rect(
        rect,
        if active {
            pal.layer_01
        } else {
            pal.cell_surface
        },
    );
    canvas.stroke_rect(rect, HAIRLINE_WIDTH, pal.divider);
    if active {
        canvas.fill_rect(Rect::new(rect.x, rect.y, ACCENT_RAIL_W, rect.h), accent);
    }
    let isz = 18.0;
    draw_icon(
        canvas,
        icon,
        rect.x + 10.0,
        rect.y + (rect.h - isz) * 0.5,
        isz,
        if active { accent } else { pal.text_secondary },
    );
    let text_x = rect.x + 36.0;
    let text_w = (rect.w - 42.0).max(0.0);
    canvas.draw_text(
        Rect::new(text_x, rect.y + 6.0, text_w, 16.0),
        truncate_to_width(label, FontFace::PlexSansMedium, 13.0, text_w),
        FontFace::PlexSansMedium,
        13.0,
        pal.text_primary,
        TextAlign::Left,
    );
    canvas.draw_text(
        Rect::new(text_x, rect.y + 24.0, text_w, 14.0),
        truncate_to_width(sub, FontFace::PlexMonoRegular, TypeScale::EYEBROW, text_w),
        FontFace::PlexMonoRegular,
        TypeScale::EYEBROW,
        if active {
            pal.link_primary
        } else {
            pal.text_helper
        },
        TextAlign::Left,
    );
}

pub fn render_hud(canvas: &mut Canvas, pal: &Palette, metrics: &LayoutMetrics, hud: &HudState) {
    if !hud.is_visible() {
        return;
    }
    let w = 260.0_f32.min(metrics.content_area.w - 32.0);
    let h = 44.0;
    let x = metrics.content_area.x + (metrics.content_area.w - w) * 0.5;
    let y = metrics.content_area.y + 12.0;
    let rect = Rect::new(x, y, w, h);

    canvas.fill_rect(rect, pal.background);
    canvas.stroke_rect(rect, HAIRLINE_WIDTH, pal.divider);
    canvas.fill_rect(
        Rect::new(rect.x, rect.y, ACCENT_RAIL_W, rect.h),
        pal.signal_action,
    );
    CarbonTag::new(
        Rect::new(rect.x + 10.0, rect.y + 10.0, 96.0, 24.0),
        &hud.title,
        TagVariant::Signal,
    )
    .render(canvas, pal);
    canvas.draw_text(
        Rect::new(rect.x + 112.0, rect.y + 10.0, rect.w - 122.0, 24.0),
        &hud.value_label,
        FontFace::PlexMonoRegular,
        TypeScale::MONO_TELEMETRY,
        pal.text_primary,
        TextAlign::Right,
    );
    if let Some(p) = hud.progress {
        canvas.fill_rect(
            Rect::new(
                rect.x,
                rect.y + rect.h - 3.0,
                rect.w * p.clamp(0.0, 1.0),
                3.0,
            ),
            pal.signal_action,
        );
    }
}
