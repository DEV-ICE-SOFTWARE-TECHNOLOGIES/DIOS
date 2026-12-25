//! Clean AURA Living Lockscreen: Clock + Date hero, 1 swipeable Carbon widget card,
//! compact notifications, and bottom Flashlight / Fingerprint / Camera anchors.

use dios_ipc::SystemState;
use dios_motion::TileTransform;
use dios_tokens::{
    ACCENT_RAIL_W, FontFace, GRID_GUTTER, GRID_UNIT, HAIRLINE_WIDTH, Palette, Rect, TypeScale,
    truncate_to_width,
};
use dios_widgets::{ButtonVariant, Canvas, CarbonButton, CarbonIcon, TextAlign, draw_icon};

use crate::layouts::LayoutMetrics;
use crate::{HitAction, HitRegion};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ThumbSide {
    #[default]
    Right,
    Left,
}

#[derive(Debug, Clone)]
pub struct LockscreenState {
    pub widget_page: usize,
    pub pin_open: bool,
    pub pin_buffer: String,
    pub pin_error: bool,
    pub media_playing: bool,
    pub last_thumb_side: ThumbSide,
}

impl Default for LockscreenState {
    fn default() -> Self {
        Self {
            widget_page: 0,
            pin_open: false,
            pin_buffer: String::new(),
            pin_error: false,
            media_playing: false,
            last_thumb_side: ThumbSide::Right,
        }
    }
}

impl LockscreenState {
    pub fn prev_page(&mut self) {
        self.widget_page = (self.widget_page + 2) % 3;
    }

    pub fn next_page(&mut self) {
        self.widget_page = (self.widget_page + 1) % 3;
    }

    pub fn push_pin_digit(&mut self, ch: char) {
        if self.pin_buffer.len() < 8 {
            self.pin_buffer.push(ch);
            self.pin_error = false;
        }
    }

    pub fn clear_pin(&mut self) {
        self.pin_buffer.clear();
        self.pin_error = false;
    }
}

pub fn render_lockscreen(
    canvas: &mut Canvas,
    pal: &Palette,
    metrics: &LayoutMetrics,
    state: &SystemState,
    ls: &LockscreenState,
    tile_xf: [TileTransform; 2],
    hits: &mut Vec<HitRegion>,
) {
    // Lockscreen spans below the top status bar down to the bottom edge (no bottom nav bar).
    let top_y = metrics
        .status_bar
        .map_or(metrics.safe_insets.top.max(44.0), |sb| sb.y + sb.h);
    let area = Rect::new(
        metrics.safe_insets.left,
        top_y,
        (metrics.viewport.w - metrics.safe_insets.left - metrics.safe_insets.right).max(200.0),
        (metrics.viewport.h - top_y).max(200.0),
    );
    let pad = GRID_GUTTER;
    let cw = (area.w - pad * 2.0).max(160.0);

    // 1. Upper Hero: Large Clock + Date
    let hero_y = area.y + GRID_UNIT * 2.5;
    canvas.draw_text(
        Rect::new(area.x + pad, hero_y, cw, 64.0),
        &state.time_label,
        FontFace::PlexSansLight,
        TypeScale::CLOCK_LOCKSCREEN,
        pal.text_primary,
        TextAlign::Left,
    );
    canvas.draw_text(
        Rect::new(area.x + pad, hero_y + 66.0, cw, 22.0),
        &state.date_label,
        FontFace::PlexSansRegular,
        15.0,
        pal.text_secondary,
        TextAlign::Left,
    );

    // Bottom anchor bar geometry (Flashlight left, Fingerprint center, Camera right)
    let foot_h = 56.0;
    let foot_y = area.y + area.h - foot_h - GRID_UNIT * 2.5;

    if metrics.is_master_detail {
        let col_w = (cw - pad) * 0.5;
        let card_y = hero_y + 104.0;
        let card_h = (foot_y - card_y - 16.0).clamp(112.0, 152.0);
        let widget_rect = Rect::new(area.x + pad, card_y, col_w, card_h);
        let notif_rect = Rect::new(
            area.x + pad + col_w + pad,
            card_y,
            col_w,
            (foot_y - card_y - 16.0).max(112.0),
        );
        render_widget_card(canvas, pal, state, ls, widget_rect, tile_xf[0], hits);
        render_compact_notifications(canvas, pal, state, notif_rect);
    } else {
        // 2. Single compact swipeable Carbon widget card with 3px left accent rail
        let card_y = hero_y + 104.0;
        let card_h = 112.0;
        let widget_rect = Rect::new(area.x + pad, card_y, cw, card_h);
        render_widget_card(canvas, pal, state, ls, widget_rect, tile_xf[0], hits);

        // 3. Compact notifications stack
        let notif_y = card_y + card_h + 12.0;
        let notif_h = (foot_y - notif_y - 14.0).max(0.0);
        if notif_h >= 56.0 {
            let notif_rect = Rect::new(area.x + pad, notif_y, cw, notif_h);
            render_compact_notifications(canvas, pal, state, notif_rect);
        }
    }

    // 4. Bottom Corners + Center Fingerprint
    let side_btn = 48.0;
    let torch_r = Rect::new(
        area.x + pad,
        foot_y + (foot_h - side_btn) * 0.5,
        side_btn,
        side_btn,
    );
    canvas.fill_rect(
        torch_r,
        if state.flashlight {
            pal.layer_01
        } else {
            pal.cell_surface
        },
    );
    canvas.stroke_rect(torch_r, HAIRLINE_WIDTH, pal.divider);
    if state.flashlight {
        canvas.fill_rect(
            Rect::new(torch_r.x, torch_r.y, ACCENT_RAIL_W, torch_r.h),
            pal.accent_active,
        );
    }
    draw_icon(
        canvas,
        CarbonIcon::Flashlight,
        torch_r.x + (torch_r.w - 20.0) * 0.5,
        torch_r.y + (torch_r.h - 20.0) * 0.5,
        20.0,
        if state.flashlight {
            pal.accent_active
        } else {
            pal.text_secondary
        },
    );
    hits.push(HitRegion {
        rect: torch_r,
        action: HitAction::ToggleFlashlight,
    });

    let fp_sz = 56.0;
    let fp_r = Rect::new(area.x + (area.w - fp_sz) * 0.5, foot_y, fp_sz, fp_sz);
    canvas.fill_rect(fp_r, pal.cell_surface);
    canvas.stroke_rect(fp_r, HAIRLINE_WIDTH, pal.accent_active);
    draw_icon(
        canvas,
        CarbonIcon::Fingerprint,
        fp_r.x + (fp_r.w - 24.0) * 0.5,
        fp_r.y + (fp_r.h - 24.0) * 0.5,
        24.0,
        pal.accent_active,
    );
    hits.push(HitRegion {
        rect: fp_r,
        action: HitAction::LockscreenOpenPin,
    });

    let cam_r = Rect::new(
        area.x + area.w - pad - side_btn,
        foot_y + (foot_h - side_btn) * 0.5,
        side_btn,
        side_btn,
    );
    canvas.fill_rect(cam_r, pal.cell_surface);
    canvas.stroke_rect(cam_r, HAIRLINE_WIDTH, pal.divider);
    draw_icon(
        canvas,
        CarbonIcon::Camera,
        cam_r.x + (cam_r.w - 20.0) * 0.5,
        cam_r.y + (cam_r.h - 20.0) * 0.5,
        20.0,
        pal.text_secondary,
    );
    hits.push(HitRegion {
        rect: cam_r,
        action: HitAction::LaunchCamera,
    });

    // 5. Opaque PIN / Biometric modal when opened
    if ls.pin_open {
        render_pin_modal(canvas, pal, metrics, ls, tile_xf[1], hits);
    }
}

fn render_widget_card(
    canvas: &mut Canvas,
    pal: &Palette,
    state: &SystemState,
    ls: &LockscreenState,
    rect: Rect,
    xf: TileTransform,
    hits: &mut Vec<HitRegion>,
) {
    canvas.set_tile_transform(rect.center(), xf);
    canvas.fill_rect(rect, pal.cell_surface);
    canvas.stroke_rect(rect, HAIRLINE_WIDTH, pal.divider);
    canvas.fill_rect(
        Rect::new(rect.x, rect.y, ACCENT_RAIL_W, rect.h),
        pal.accent_active,
    );

    let pad_l = 16.0;
    let pad_r = 14.0;
    let eyebrow = match ls.widget_page {
        0 => "SYSTEM · 1/3",
        1 => "KALENDER · 2/3",
        _ => "MEDIEN · 3/3",
    };
    canvas.draw_text(
        Rect::new(rect.x + pad_l, rect.y + 10.0, rect.w - pad_l - 48.0, 14.0),
        eyebrow,
        FontFace::PlexMonoRegular,
        TypeScale::EYEBROW,
        pal.link_primary,
        TextAlign::Left,
    );

    // Minimal 3-tick page indicator top-right (swipe card left/right to switch)
    let tick_w = 10.0;
    let tick_gap = 3.0;
    let ticks_x = rect.x + rect.w - pad_r - (tick_w * 3.0 + tick_gap * 2.0);
    for i in 0..3 {
        let tr = Rect::new(
            ticks_x + i as f32 * (tick_w + tick_gap),
            rect.y + 15.0,
            tick_w,
            2.0,
        );
        canvas.fill_rect(
            tr,
            if i == ls.widget_page {
                pal.accent_active
            } else {
                pal.divider
            },
        );
    }

    let inner_w = (rect.w - pad_l - pad_r).max(80.0);
    match ls.widget_page {
        0 => {
            let status_title = if state.battery.charging {
                format!(
                    "Lädt mit +{:.1} W · {}%",
                    state.battery.wattage_w, state.battery.percent
                )
            } else {
                format!("Akku {}% · Bereit", state.battery.percent)
            };
            canvas.draw_text(
                Rect::new(rect.x + pad_l, rect.y + 32.0, inner_w, 24.0),
                truncate_to_width(&status_title, FontFace::PlexSansMedium, 16.0, inner_w),
                FontFace::PlexSansMedium,
                16.0,
                pal.text_primary,
                TextAlign::Left,
            );
            let net_info = if state.network.wifi_enabled {
                state
                    .network
                    .wifi_ssid
                    .as_deref()
                    .unwrap_or("WLAN verbunden")
            } else {
                state.network.cellular_type.as_str()
            };
            canvas.draw_text(
                Rect::new(rect.x + pad_l, rect.y + 62.0, inner_w, 18.0),
                format!(
                    "{net_info} · {} Hz · Wischen zum Blättern",
                    state.telemetry.refresh_hz
                ),
                FontFace::PlexSansRegular,
                TypeScale::LABEL,
                pal.text_secondary,
                TextAlign::Left,
            );
        }
        1 => {
            canvas.draw_text(
                Rect::new(rect.x + pad_l, rect.y + 32.0, inner_w, 24.0),
                "Nächster Termin geschützt",
                FontFace::PlexSansMedium,
                16.0,
                pal.text_primary,
                TextAlign::Left,
            );
            canvas.draw_text(
                Rect::new(rect.x + pad_l, rect.y + 62.0, inner_w, 18.0),
                "Zum Anzeigen entsperren · FBE Keystore aktiv",
                FontFace::PlexSansRegular,
                TypeScale::LABEL,
                pal.text_secondary,
                TextAlign::Left,
            );
        }
        _ => {
            canvas.draw_text(
                Rect::new(rect.x + pad_l, rect.y + 32.0, inner_w - 88.0, 24.0),
                "IBM Sonic Ambient",
                FontFace::PlexSansMedium,
                16.0,
                pal.text_primary,
                TextAlign::Left,
            );
            canvas.draw_text(
                Rect::new(rect.x + pad_l, rect.y + 62.0, inner_w - 88.0, 18.0),
                if ls.media_playing {
                    "Wiedergabe aktiv"
                } else {
                    "Pausiert"
                },
                FontFace::PlexSansRegular,
                TypeScale::LABEL,
                pal.text_secondary,
                TextAlign::Left,
            );
            let play_r = Rect::new(rect.x + rect.w - pad_r - 80.0, rect.y + 42.0, 80.0, 32.0);
            CarbonButton::new(
                play_r,
                if ls.media_playing { "Pause" } else { "Play" },
                ButtonVariant::Primary,
            )
            .render(canvas, pal);
            hits.push(HitRegion {
                rect: play_r,
                action: HitAction::LockscreenMediaToggle,
            });
        }
    }

    canvas.clear_tile_transform();

    // Swipeable card hit region (horizontal swipe cycles pages; tap advances)
    hits.push(HitRegion {
        rect,
        action: HitAction::LockscreenNextPage,
    });
}

fn render_compact_notifications(
    canvas: &mut Canvas,
    pal: &Palette,
    state: &SystemState,
    rect: Rect,
) {
    if state.notifications.is_empty() {
        let empty_r = Rect::new(rect.x, rect.y, rect.w, 48.0);
        canvas.fill_rect(empty_r, pal.cell_surface);
        canvas.stroke_rect(empty_r, HAIRLINE_WIDTH, pal.divider);
        canvas.draw_text(
            Rect::new(empty_r.x + 14.0, empty_r.y, empty_r.w - 28.0, empty_r.h),
            "Keine neuen Mitteilungen",
            FontFace::PlexSansRegular,
            TypeScale::BODY,
            pal.text_helper,
            TextAlign::Left,
        );
        return;
    }

    let row_h = 56.0;
    let gap = 1.0;
    let mut y = rect.y;
    for (idx, notif) in state.notifications.iter().take(3).enumerate() {
        if y + row_h > rect.y + rect.h {
            break;
        }
        let row = Rect::new(rect.x, y, rect.w, row_h);
        canvas.fill_rect(row, pal.cell_surface);
        canvas.stroke_rect(row, HAIRLINE_WIDTH, pal.divider);
        let rail_col = if idx == 0 {
            pal.accent_active
        } else {
            pal.border_strong
        };
        canvas.fill_rect(Rect::new(row.x, row.y, ACCENT_RAIL_W, row.h), rail_col);

        let tw = (row.w - 28.0).max(60.0);
        canvas.draw_text(
            Rect::new(row.x + 14.0, row.y + 8.0, tw, 14.0),
            format!("{} · {}", notif.app_name, notif.timestamp),
            FontFace::PlexMonoRegular,
            TypeScale::EYEBROW,
            pal.text_helper,
            TextAlign::Left,
        );
        canvas.draw_text(
            Rect::new(row.x + 14.0, row.y + 26.0, tw, 20.0),
            truncate_to_width(&notif.title, FontFace::PlexSansMedium, 14.0, tw),
            FontFace::PlexSansMedium,
            TypeScale::BODY,
            pal.text_primary,
            TextAlign::Left,
        );
        y += row_h + gap;
    }
}

fn render_pin_modal(
    canvas: &mut Canvas,
    pal: &Palette,
    metrics: &LayoutMetrics,
    ls: &LockscreenState,
    xf: TileTransform,
    hits: &mut Vec<HitRegion>,
) {
    let vp = metrics.viewport;
    // 100% opaque-feeling #000000 @ 80% scrim blocking background interactions
    canvas.fill_rect(vp, pal.scrim);
    hits.push(HitRegion {
        rect: vp,
        action: HitAction::NoOp,
    });

    let modal_w = (vp.w - 32.0).min(380.0);
    let modal_h = (vp.h - 120.0).clamp(360.0, 460.0);
    let shift_x = match ls.last_thumb_side {
        ThumbSide::Left => -8.0,
        ThumbSide::Right => 8.0,
    };
    let mx = ((vp.w - modal_w) * 0.5 + shift_x).clamp(16.0, (vp.w - modal_w - 16.0).max(16.0));
    let my = (vp.h - modal_h) * 0.5;
    let modal = Rect::new(mx, my, modal_w, modal_h);

    canvas.set_tile_transform(modal.center(), xf);
    canvas.fill_rect(modal, pal.background);
    canvas.stroke_rect(modal, HAIRLINE_WIDTH, pal.divider);
    canvas.fill_rect(
        Rect::new(modal.x, modal.y, ACCENT_RAIL_W, modal.h),
        pal.accent_active,
    );

    let pad = 16.0;
    canvas.draw_text(
        Rect::new(modal.x + pad, modal.y + 12.0, modal.w - pad * 2.0, 14.0),
        "KEYGUARD · PIN 1234",
        FontFace::PlexMonoRegular,
        TypeScale::EYEBROW,
        pal.link_primary,
        TextAlign::Left,
    );
    canvas.draw_text(
        Rect::new(modal.x + pad, modal.y + 28.0, modal.w - pad * 2.0, 24.0),
        "Entsperren",
        FontFace::PlexSansMedium,
        18.0,
        pal.text_primary,
        TextAlign::Left,
    );

    let display_rect = Rect::new(modal.x + pad, modal.y + 62.0, modal.w - pad * 2.0, 40.0);
    canvas.fill_rect(display_rect, pal.cell_surface);
    canvas.stroke_rect(
        display_rect,
        HAIRLINE_WIDTH,
        if ls.pin_error {
            pal.accent_danger
        } else {
            pal.accent_active
        },
    );
    let masked = if ls.pin_error {
        "Falsche PIN — erneut versuchen".to_string()
    } else if ls.pin_buffer.is_empty() {
        "PIN eingeben".to_string()
    } else {
        "•".repeat(ls.pin_buffer.len())
    };
    canvas.draw_text(
        display_rect.inset(6.0),
        masked,
        FontFace::PlexMonoRegular,
        TypeScale::HEADING_MD,
        if ls.pin_error {
            pal.accent_danger
        } else {
            pal.text_primary
        },
        TextAlign::Center,
    );

    let keys = [
        ['1', '2', '3'],
        ['4', '5', '6'],
        ['7', '8', '9'],
        ['C', '0', 'K'],
    ];
    let grid_y = modal.y + 114.0;
    let avail_h = (modal.y + modal.h - grid_y - 56.0).max(160.0);
    let key_h = ((avail_h - 18.0) / 4.0).clamp(36.0, 56.0);
    let key_w = (modal.w - pad * 2.0 - 12.0) / 3.0;

    for (r, row) in keys.iter().enumerate() {
        for (c, ch) in row.iter().enumerate() {
            let kr = Rect::new(
                modal.x + pad + c as f32 * (key_w + 6.0),
                grid_y + r as f32 * (key_h + 6.0),
                key_w,
                key_h,
            );
            let (label, variant, action) = match ch {
                'C' => ("CLR", ButtonVariant::Secondary, HitAction::PinClear),
                'K' => ("OK", ButtonVariant::Primary, HitAction::PinSubmit),
                d => {
                    let s = match d {
                        '0' => "0",
                        '1' => "1",
                        '2' => "2",
                        '3' => "3",
                        '4' => "4",
                        '5' => "5",
                        '6' => "6",
                        '7' => "7",
                        '8' => "8",
                        _ => "9",
                    };
                    (s, ButtonVariant::Secondary, HitAction::PinDigit(*d))
                }
            };
            CarbonButton::new(kr, label, variant).render(canvas, pal);
            hits.push(HitRegion { rect: kr, action });
        }
    }

    let footer_y = modal.y + modal.h - 46.0;
    let bio_w = (modal.w - pad * 2.0 - 8.0) * 0.60;
    let cancel_w = (modal.w - pad * 2.0 - 8.0) * 0.40;
    let bio_rect = Rect::new(modal.x + pad, footer_y, bio_w, 34.0);
    let cancel_rect = Rect::new(modal.x + pad + bio_w + 8.0, footer_y, cancel_w, 34.0);
    CarbonButton::new(bio_rect, "Fingerabdruck", ButtonVariant::Primary).render(canvas, pal);
    CarbonButton::new(cancel_rect, "Abbrechen", ButtonVariant::Secondary).render(canvas, pal);
    hits.push(HitRegion {
        rect: bio_rect,
        action: HitAction::TriggerBiometric,
    });
    hits.push(HitRegion {
        rect: cancel_rect,
        action: HitAction::LockscreenClosePin,
    });
    canvas.clear_tile_transform();
}
