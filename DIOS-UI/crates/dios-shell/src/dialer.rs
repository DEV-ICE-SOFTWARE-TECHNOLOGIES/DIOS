//! DIOS Dialer (Keypad, Recents, Contacts) & InCall Overlay (Banner + Fullscreen).

use dios_ipc::{CallPhase, SystemState};
use dios_tokens::{FontFace, GRID_UNIT, HAIRLINE_WIDTH, Palette, Rect, TypeScale};
use dios_widgets::{
    ButtonVariant, Canvas, CarbonButton, CarbonListRow, CarbonTag, CarbonTile, TagVariant,
    TextAlign,
};

use crate::layouts::LayoutMetrics;
use crate::{HitAction, HitRegion};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum DialerTab {
    #[default]
    Keypad,
    Recents,
    Contacts,
}

#[derive(Debug, Clone, Default)]
pub struct DialerState {
    pub tab: DialerTab,
    pub number_buffer: String,
    pub contact_search: String,
    pub incall_minimized: bool,
    pub incall_dtmf_open: bool,
}

pub fn render_dialer(
    canvas: &mut Canvas,
    pal: &Palette,
    metrics: &LayoutMetrics,
    state: &SystemState,
    dialer: &DialerState,
    hits: &mut Vec<HitRegion>,
) {
    let area = metrics.content_area;
    let pad = GRID_UNIT * 1.5;
    let gap = GRID_UNIT * 1.5;

    if metrics.is_master_detail {
        // Expanded (>= 600dp): 2-column split (Keypad left, Recents/Contacts right)
        let col_w = (area.w - pad * 2.0 - gap) * 0.5;
        let h = (area.h - pad * 2.0).max(180.0);
        let left = Rect::new(area.x + pad, area.y + pad, col_w, h);
        let right = Rect::new(area.x + pad + col_w + gap, area.y + pad, col_w, h);
        render_keypad_pane(canvas, pal, left, dialer, hits);
        render_directory_pane(canvas, pal, right, state, dialer, true, hits);
    } else {
        // Compact (< 600dp): Tab bar + active pane
        let tab_h = 34.0;
        let tab_w = (area.w - pad * 2.0 - 16.0) / 3.0;
        let tabs = [
            ("KEYPAD", DialerTab::Keypad),
            ("RECENTS", DialerTab::Recents),
            ("CONTACTS", DialerTab::Contacts),
        ];
        for (i, (label, tab)) in tabs.iter().enumerate() {
            let r = Rect::new(
                area.x + pad + i as f32 * (tab_w + 8.0),
                area.y + pad,
                tab_w,
                tab_h,
            );
            CarbonButton::new(
                r,
                label,
                if dialer.tab == *tab {
                    ButtonVariant::Primary
                } else {
                    ButtonVariant::Secondary
                },
            )
            .render(canvas, pal);
            hits.push(HitRegion {
                rect: r,
                action: HitAction::DialerTab(*tab),
            });
        }
        let body = Rect::new(
            area.x + pad,
            area.y + pad + tab_h + 10.0,
            area.w - pad * 2.0,
            (area.h - pad * 2.0 - tab_h - 10.0).max(160.0),
        );
        match dialer.tab {
            DialerTab::Keypad => render_keypad_pane(canvas, pal, body, dialer, hits),
            DialerTab::Recents | DialerTab::Contacts => {
                render_directory_pane(canvas, pal, body, state, dialer, false, hits)
            }
        }
    }
    canvas.clear_tile_transform();
}

fn render_keypad_pane(
    canvas: &mut Canvas,
    pal: &Palette,
    rect: Rect,
    dialer: &DialerState,
    hits: &mut Vec<HitRegion>,
) {
    let inner = CarbonTile::new(rect, "DIOS DIALER")
        .with_subtitle("TELEPHONY")
        .render(canvas, pal);

    let disp_rect = Rect::new(inner.x, inner.y, inner.w - 64.0, 36.0);
    canvas.fill_rect(disp_rect, pal.background);
    canvas.stroke_rect(disp_rect, HAIRLINE_WIDTH, pal.interactive);
    canvas.draw_text(
        disp_rect.inset(6.0),
        if dialer.number_buffer.is_empty() {
            "ENTER NUMBER"
        } else {
            &dialer.number_buffer
        },
        FontFace::PlexMonoRegular,
        TypeScale::HEADING_MD,
        if dialer.number_buffer.is_empty() {
            pal.text_helper
        } else {
            pal.text_primary
        },
        TextAlign::Left,
    );

    let bksp_rect = Rect::new(disp_rect.x + disp_rect.w + 6.0, inner.y, 58.0, 36.0);
    CarbonButton::new(bksp_rect, "DEL", ButtonVariant::Secondary).render(canvas, pal);
    hits.push(HitRegion {
        rect: bksp_rect,
        action: HitAction::DialerBackspace,
    });

    let keys = [
        ['1', '2', '3'],
        ['4', '5', '6'],
        ['7', '8', '9'],
        ['*', '0', '#'],
    ];
    let grid_y = inner.y + 44.0;
    let avail_h = (rect.y + rect.h - grid_y - 46.0).max(120.0);
    let key_h = ((avail_h - 18.0) / 4.0).clamp(28.0, 52.0);
    let key_w = (inner.w - 16.0) / 3.0;

    for (r, row) in keys.iter().enumerate() {
        for (c, ch) in row.iter().enumerate() {
            let kr = Rect::new(
                inner.x + c as f32 * (key_w + 8.0),
                grid_y + r as f32 * (key_h + 6.0),
                key_w,
                key_h,
            );
            let label = ch.to_string();
            CarbonButton::new(kr, &label, ButtonVariant::Ghost).render(canvas, pal);
            hits.push(HitRegion {
                rect: kr,
                action: HitAction::DialerDigit(*ch),
            });
        }
    }

    let footer_y = rect.y + rect.h - 38.0;
    let call_w = (inner.w - 8.0) * 0.56;
    let sim_w = (inner.w - 8.0) * 0.44;
    let call_rect = Rect::new(inner.x, footer_y, call_w, 30.0);
    let sim_rect = Rect::new(inner.x + call_w + 8.0, footer_y, sim_w, 30.0);
    CarbonButton::new(call_rect, "CALL", ButtonVariant::Primary).render(canvas, pal);
    CarbonButton::new(sim_rect, "SIM INCOMING", ButtonVariant::Secondary).render(canvas, pal);
    hits.push(HitRegion {
        rect: call_rect,
        action: HitAction::DialerCall,
    });
    hits.push(HitRegion {
        rect: sim_rect,
        action: HitAction::SimulateIncomingCall,
    });
}

fn render_directory_pane(
    canvas: &mut Canvas,
    pal: &Palette,
    rect: Rect,
    state: &SystemState,
    dialer: &DialerState,
    show_toggle: bool,
    hits: &mut Vec<HitRegion>,
) {
    let active_tab = if show_toggle && dialer.tab == DialerTab::Keypad {
        DialerTab::Recents
    } else {
        dialer.tab
    };
    let title = if active_tab == DialerTab::Contacts {
        "CONTACTS"
    } else {
        "CALL LOG"
    };
    let inner = CarbonTile::new(rect, title)
        .with_subtitle("TAP TO CALL")
        .render(canvas, pal);

    let mut y = inner.y;
    if show_toggle {
        let bw = (inner.w - 8.0) * 0.5;
        let r_btn = Rect::new(inner.x, y, bw, 28.0);
        let c_btn = Rect::new(inner.x + bw + 8.0, y, bw, 28.0);
        CarbonButton::new(
            r_btn,
            "RECENTS",
            if active_tab == DialerTab::Recents {
                ButtonVariant::Primary
            } else {
                ButtonVariant::Secondary
            },
        )
        .render(canvas, pal);
        CarbonButton::new(
            c_btn,
            "CONTACTS",
            if active_tab == DialerTab::Contacts {
                ButtonVariant::Primary
            } else {
                ButtonVariant::Secondary
            },
        )
        .render(canvas, pal);
        hits.push(HitRegion {
            rect: r_btn,
            action: HitAction::DialerTab(DialerTab::Recents),
        });
        hits.push(HitRegion {
            rect: c_btn,
            action: HitAction::DialerTab(DialerTab::Contacts),
        });
        y += 36.0;
    }

    match active_tab {
        DialerTab::Recents | DialerTab::Keypad => {
            for (idx, entry) in state.call_log.iter().take(6).enumerate() {
                if y + 34.0 > rect.y + rect.h - 6.0 {
                    break;
                }
                let row = Rect::new(inner.x, y, inner.w, 32.0);
                let val = if entry.missed {
                    format!("MISSED · {}", entry.timestamp)
                } else {
                    entry.timestamp.clone()
                };
                CarbonListRow::new(row, &entry.name, &val).render(canvas, pal);
                hits.push(HitRegion {
                    rect: row,
                    action: HitAction::DialRecentIndex(idx),
                });
                y += 36.0;
            }
        }
        DialerTab::Contacts => {
            for (idx, contact) in state.contacts.iter().take(6).enumerate() {
                if y + 34.0 > rect.y + rect.h - 6.0 {
                    break;
                }
                let row = Rect::new(inner.x, y, inner.w, 32.0);
                CarbonListRow::new(row, &contact.name, &contact.number).render(canvas, pal);
                hits.push(HitRegion {
                    rect: row,
                    action: HitAction::DialContactIndex(idx),
                });
                y += 36.0;
            }
        }
    }
}

pub fn render_incall_overlay(
    canvas: &mut Canvas,
    pal: &Palette,
    metrics: &LayoutMetrics,
    state: &SystemState,
    dialer: &DialerState,
    hits: &mut Vec<HitRegion>,
) {
    if state.call.phase == CallPhase::Idle {
        return;
    }

    let area = metrics.content_area;
    if dialer.incall_minimized && state.call.phase == CallPhase::Active {
        let banner = Rect::new(area.x + 12.0, area.y + 8.0, area.w - 24.0, 44.0);
        canvas.fill_rect(banner, pal.interactive);
        canvas.stroke_rect(banner, HAIRLINE_WIDTH, pal.text_on_color);
        let mins = state.call.duration_sec / 60;
        let secs = state.call.duration_sec % 60;
        canvas.draw_text(
            banner.inset(10.0),
            format!(
                "ACTIVE CALL · {} · {:02}:{:02}",
                state.call.peer_label, mins, secs
            ),
            FontFace::PlexMonoRegular,
            TypeScale::BODY,
            pal.text_on_color,
            TextAlign::Left,
        );
        hits.push(HitRegion {
            rect: banner,
            action: HitAction::ToggleInCallMinimize,
        });
        return;
    }

    // Fullscreen Carbon InCall Overlay
    canvas.fill_rect(area, pal.background.with_alpha(244));
    hits.push(HitRegion {
        rect: area,
        action: HitAction::NoOp,
    });

    let card_w = area.w.min(460.0) - 24.0;
    let card_h = (area.h - 32.0).min(420.0);
    let card = Rect::new(
        area.x + (area.w - card_w) * 0.5,
        area.y + (area.h - card_h) * 0.5,
        card_w,
        card_h,
    );
    let subtitle = match state.call.phase {
        CallPhase::Ringing => "INCOMING CALL",
        CallPhase::Active => "CONNECTED",
        CallPhase::Idle => "",
    };
    let inner = CarbonTile::new(card, "DIOS TELECOM")
        .with_subtitle(subtitle)
        .render(canvas, pal);

    canvas.draw_text(
        Rect::new(inner.x, inner.y, inner.w, 30.0),
        &state.call.peer_label,
        FontFace::PlexSansMedium,
        TypeScale::HEADING_LG,
        pal.text_primary,
        TextAlign::Left,
    );

    match state.call.phase {
        CallPhase::Ringing => {
            CarbonTag::new(
                Rect::new(inner.x, inner.y + 38.0, 140.0, 24.0),
                "RINGING...",
                TagVariant::Warning,
            )
            .render(canvas, pal);
            let bw = (inner.w - 8.0) * 0.5;
            let accept = Rect::new(inner.x, card.y + card.h - 50.0, bw, 38.0);
            let decline = Rect::new(inner.x + bw + 8.0, card.y + card.h - 50.0, bw, 38.0);
            CarbonButton::new(accept, "ACCEPT", ButtonVariant::Primary).render(canvas, pal);
            CarbonButton::new(decline, "DECLINE", ButtonVariant::Danger).render(canvas, pal);
            hits.push(HitRegion {
                rect: accept,
                action: HitAction::AcceptCall,
            });
            hits.push(HitRegion {
                rect: decline,
                action: HitAction::EndCall,
            });
        }
        CallPhase::Active => {
            let mins = state.call.duration_sec / 60;
            let secs = state.call.duration_sec % 60;
            canvas.draw_text(
                Rect::new(inner.x, inner.y + 34.0, inner.w, 32.0),
                format!("{:02}:{:02}", mins, secs),
                FontFace::PlexMonoRegular,
                TypeScale::MONO_CLOCK,
                pal.link_primary,
                TextAlign::Left,
            );

            let bw = (inner.w - 8.0) * 0.5;
            let row1_y = inner.y + 78.0;
            let row2_y = row1_y + 40.0;
            let mute_r = Rect::new(inner.x, row1_y, bw, 34.0);
            let spk_r = Rect::new(inner.x + bw + 8.0, row1_y, bw, 34.0);
            let bt_r = Rect::new(inner.x, row2_y, bw, 34.0);
            let min_r = Rect::new(inner.x + bw + 8.0, row2_y, bw, 34.0);

            CarbonButton::new(
                mute_r,
                if state.call.muted { "MUTED" } else { "MUTE" },
                if state.call.muted {
                    ButtonVariant::Primary
                } else {
                    ButtonVariant::Secondary
                },
            )
            .render(canvas, pal);
            CarbonButton::new(
                spk_r,
                if state.call.speaker {
                    "SPEAKER ON"
                } else {
                    "SPEAKER"
                },
                if state.call.speaker {
                    ButtonVariant::Primary
                } else {
                    ButtonVariant::Secondary
                },
            )
            .render(canvas, pal);
            CarbonButton::new(
                bt_r,
                if state.call.bluetooth_audio {
                    "BT ON"
                } else {
                    "BLUETOOTH"
                },
                if state.call.bluetooth_audio {
                    ButtonVariant::Primary
                } else {
                    ButtonVariant::Secondary
                },
            )
            .render(canvas, pal);
            CarbonButton::new(min_r, "BANNER", ButtonVariant::Ghost).render(canvas, pal);

            hits.push(HitRegion {
                rect: mute_r,
                action: HitAction::ToggleCallMute,
            });
            hits.push(HitRegion {
                rect: spk_r,
                action: HitAction::ToggleCallSpeaker,
            });
            hits.push(HitRegion {
                rect: bt_r,
                action: HitAction::ToggleCallBluetooth,
            });
            hits.push(HitRegion {
                rect: min_r,
                action: HitAction::ToggleInCallMinimize,
            });

            let end_r = Rect::new(inner.x, card.y + card.h - 50.0, inner.w, 38.0);
            CarbonButton::new(end_r, "END CALL", ButtonVariant::Danger).render(canvas, pal);
            hits.push(HitRegion {
                rect: end_r,
                action: HitAction::EndCall,
            });
        }
        CallPhase::Idle => {}
    }
    canvas.clear_tile_transform();
}
