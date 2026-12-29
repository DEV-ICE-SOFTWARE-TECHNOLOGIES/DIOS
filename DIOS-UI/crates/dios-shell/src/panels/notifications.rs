//! Stock Pixel Android 17 Notification Shade:
//! - Segmented M3E card stacks (`28dp` outer / `4dp` inner / `2dp` gap)
//! - Featured expanded top card (primary container warm accent)
//! - `Silent` section with `×` clear-silent button
//! - App icon slot (`TextureStore` `DrawImage` + clean vector circle fallback)
//! - Expandable action pills, inline reply, swipe-to-dismiss + undo cassette
//! - Footer pills (`History`, `Clear all`, `Notification settings`) & empty state

use dios_ipc::{NotificationItem, NotificationSilo, SystemState};
use dios_tokens::{
    CornerRadii, FontFace, M3ColorScheme, M3ERadii, NotificationGeometry, Rect, Rgba, measure_text,
    truncate_to_width,
};
use dios_widgets::{Canvas, CarbonIcon, TextAlign, draw_icon};

use super::{PanelRippleTarget, PanelsState, ShadePalette};
use crate::settings::widgets::RippleTarget;
use crate::{HitAction, HitRegion};

#[allow(clippy::too_many_arguments)]
pub(crate) fn render_shade_notifications(
    canvas: &mut Canvas,
    bounds: Rect,
    side: f32,
    state: &SystemState,
    panels: &PanelsState,
    scheme: &M3ColorScheme,
    sp: &ShadePalette,
    hits: &mut Vec<HitRegion>,
    ripples: &mut Vec<PanelRippleTarget>,
) {
    // Exact AOSP 17 `ShadeColors.notificationScrimStandard` (`accent1_800` @ 50%) with 32dp top radius
    canvas.fill_rounded_rect(
        bounds,
        [M3ERadii::NOTIF_SCRIM, M3ERadii::NOTIF_SCRIM, 0.0, 0.0],
        sp.notif_scrim,
    );

    let card_x = bounds.x + side;
    let card_w = (bounds.w - side * 2.0).max(200.0);
    let footer_h = NotificationGeometry::FOOTER_CLEAR_ALL_HEIGHT_DP;
    // Exact XML `dismiss_text` / `history_button` / `settings_button`: y=790.29, h=48.0 (bottom=838.29, margin=53.14)
    let footer_y = bounds.y + bounds.h - footer_h - 53.14;
    let undo_h = if panels.undo_cassette.is_empty() {
        0.0
    } else {
        44.0
    };
    let scroll_bottom = footer_y - undo_h - 12.0;
    let scroll_area = Rect::new(
        bounds.x,
        bounds.y + 8.0,
        bounds.w,
        (scroll_bottom - (bounds.y + 8.0)).max(60.0),
    );

    let hist_t = if panels.show_history
        && panels.notif_history_spring.value <= 0.001
        && panels.notif_history_spring.target <= 0.001
    {
        1.0
    } else {
        panels.notif_history_spring.value.clamp(0.0, 1.0)
    };
    if state.notifications.is_empty() {
        render_empty_shade(canvas, scroll_area, sp);
    } else if panels.show_history || hist_t > 0.02 {
        let hist_y = scroll_area.y + 18.0 + (1.0 - hist_t) * 24.0;
        let sp_h = sp.with_alpha_mul(hist_t);
        render_history_notice(canvas, card_x, hist_y, card_w, &sp_h, hits);
    } else {
        canvas.push_clip(scroll_area);
        // XML `expandableNotificationRow` #0 starts at y = 225.14dp (`209.14 + 16.0`)
        let mut y = scroll_area.y + 8.0 - panels.notif_scroll_y + panels.notif_overscroll.value;

        let alerting: Vec<&NotificationItem> = state
            .notifications
            .iter()
            .filter(|n| n.silo != NotificationSilo::Silent)
            .collect();
        let silent: Vec<&NotificationItem> = state
            .notifications
            .iter()
            .filter(|n| n.silo == NotificationSilo::Silent)
            .collect();

        // Check if the very first alerting notification is featured (expanded).
        let (featured_opt, rest_alerting) = if let Some((first, tail)) = alerting.split_first() {
            if panels.expanded_notif_ids.contains(&first.id) {
                (Some(*first), tail)
            } else {
                (None, alerting.as_slice())
            }
        } else {
            (None, &[][..])
        };

        if let Some(featured) = featured_opt {
            let expand_t = panels.notif_expand_progress(featured.id);
            let h = calc_card_height(featured, panels, expand_t, card_w, true);
            let rect = Rect::new(card_x, y, card_w, h);
            render_notif_card(
                canvas,
                rect,
                scroll_area,
                featured,
                [M3ERadii::NOTIF_OUTER; 4],
                true,
                expand_t,
                panels,
                scheme,
                sp,
                hits,
                ripples,
            );
            // XML gap from featured card bottom (324.29dp) to row #1 top (342.29dp) = 18.0dp
            y += h + 18.0;
        }

        // Stacked alerting group with 28dp outer / 4dp inner / 2dp gap
        let alert_count = rest_alerting.len();
        for (idx, notif) in rest_alerting.iter().enumerate() {
            let expand_t = panels.notif_expand_progress(notif.id);
            let h = calc_card_height(notif, panels, expand_t, card_w, false);
            let radii = CornerRadii::segmented(
                idx,
                alert_count,
                M3ERadii::NOTIF_OUTER,
                M3ERadii::NOTIF_INNER,
            )
            .to_array();
            let rect = Rect::new(card_x, y, card_w, h);
            render_notif_card(
                canvas,
                rect,
                scroll_area,
                notif,
                radii,
                false,
                expand_t,
                panels,
                scheme,
                sp,
                hits,
                ripples,
            );
            y += h + NotificationGeometry::DIVIDER_HEIGHT_DP;
        }

        // Silent section (XML `header_label`: y=580.29, h=48.0)
        if !silent.is_empty() {
            if !alerting.is_empty() {
                y += 16.0;
            }
            let header_h = 48.0;
            canvas.draw_text(
                Rect::new(card_x + 4.0, y, 120.0, header_h),
                "Silent",
                FontFace::PlexSansMedium,
                14.0,
                sp.text_primary,
                TextAlign::Left,
            );
            let clear_silent_rect = Rect::new(card_x + card_w - 44.0, y, 44.0, header_h);
            draw_icon(
                canvas,
                CarbonIcon::Close,
                clear_silent_rect.x + 14.0,
                clear_silent_rect.y + 14.0,
                16.0,
                sp.text_primary,
            );
            hits.push(HitRegion {
                rect: clear_silent_rect,
                action: HitAction::ClearSilentNotifications,
            });
            y += header_h + 2.0;

            let silent_count = silent.len();
            for (idx, notif) in silent.iter().enumerate() {
                let expand_t = panels.notif_expand_progress(notif.id);
                let h = calc_card_height(notif, panels, expand_t, card_w, false);
                let radii = CornerRadii::segmented(
                    idx,
                    silent_count,
                    M3ERadii::NOTIF_OUTER,
                    M3ERadii::NOTIF_INNER,
                )
                .to_array();
                let rect = Rect::new(card_x, y, card_w, h);
                render_notif_card(
                    canvas,
                    rect,
                    scroll_area,
                    notif,
                    radii,
                    false,
                    expand_t,
                    panels,
                    scheme,
                    sp,
                    hits,
                    ripples,
                );
                y += h + NotificationGeometry::DIVIDER_HEIGHT_DP;
            }
        }

        canvas.pop_clip();
    }

    // Undo cassette pill (shown when a notification was just dismissed)
    if let Some(last) = panels.undo_cassette.last() {
        let tray = Rect::new(card_x, footer_y - 44.0, card_w, 36.0);
        canvas.fill_pill(tray, sp.card_bg);
        canvas.draw_text(
            Rect::new(tray.x + 16.0, tray.y, tray.w - 116.0, tray.h),
            truncate_to_width(
                &format!("Entfernt: {}", last.title),
                FontFace::PlexSansRegular,
                12.0,
                tray.w - 122.0,
            ),
            FontFace::PlexSansRegular,
            12.0,
            sp.text_secondary,
            TextAlign::Left,
        );
        let undo_btn = Rect::new(tray.x + tray.w - 98.0, tray.y + 4.0, 92.0, 28.0);
        canvas.fill_pill(undo_btn, sp.power_btn_bg);
        canvas.draw_text(
            undo_btn,
            "Rückgängig",
            FontFace::PlexSansMedium,
            11.5,
            sp.power_btn_fg,
            TextAlign::Center,
        );
        hits.push(HitRegion {
            rect: undo_btn,
            action: HitAction::UndoDismissNotif,
        });
    }

    // Footer pills: History | Clear all | Notification settings
    let icon_btn_w = 59.8_f32.min(card_w * 0.18);
    let clear_w = (card_w - icon_btn_w * 2.0 - 16.0).max(120.0);

    let history_rect = Rect::new(card_x, footer_y, icon_btn_w, footer_h);
    canvas.fill_pill(history_rect, sp.pill_bg);
    draw_icon(
        canvas,
        CarbonIcon::History,
        history_rect.x + (icon_btn_w - 20.0) * 0.5,
        history_rect.y + (footer_h - 20.0) * 0.5,
        20.0,
        sp.pill_fg,
    );
    hits.push(HitRegion {
        rect: history_rect,
        action: HitAction::OpenNotifHistory,
    });
    ripples.push(PanelRippleTarget {
        target: RippleTarget {
            rect: history_rect,
            radii: [footer_h * 0.5; 4],
            clip: history_rect,
        },
        tint: sp.ripple_on_dark,
    });

    let clear_rect = Rect::new(card_x + icon_btn_w + 8.0, footer_y, clear_w, footer_h);
    canvas.fill_pill(clear_rect, sp.pill_bg);
    canvas.draw_text(
        clear_rect,
        "Clear all",
        FontFace::PlexSansMedium,
        14.0,
        sp.pill_fg,
        TextAlign::Center,
    );
    hits.push(HitRegion {
        rect: clear_rect,
        action: HitAction::ClearNotifications,
    });
    ripples.push(PanelRippleTarget {
        target: RippleTarget {
            rect: clear_rect,
            radii: [footer_h * 0.5; 4],
            clip: clear_rect,
        },
        tint: sp.ripple_on_dark,
    });

    let settings_rect = Rect::new(
        card_x + icon_btn_w + 8.0 + clear_w + 8.0,
        footer_y,
        icon_btn_w,
        footer_h,
    );
    canvas.fill_pill(settings_rect, sp.pill_bg);
    draw_icon(
        canvas,
        CarbonIcon::NotifSettings,
        settings_rect.x + (icon_btn_w - 20.0) * 0.5,
        settings_rect.y + (footer_h - 20.0) * 0.5,
        20.0,
        sp.pill_fg,
    );
    hits.push(HitRegion {
        rect: settings_rect,
        action: HitAction::OpenSettings,
    });
    ripples.push(PanelRippleTarget {
        target: RippleTarget {
            rect: settings_rect,
            radii: [footer_h * 0.5; 4],
            clip: settings_rect,
        },
        tint: sp.ripple_on_dark,
    });
}

fn calc_card_height(
    notif: &NotificationItem,
    panels: &PanelsState,
    expand_t: f32,
    card_w: f32,
    featured: bool,
) -> f32 {
    let collapsed_h = NotificationGeometry::ROW_COLLAPSED_HEIGHT_DP;
    let mut expanded_h = if featured {
        // Exact XML `expandableNotificationRow` #0 height (`99.14dp`)
        99.14
    } else {
        NotificationGeometry::ROW_EXPANDED_HEIGHT_DP
    };
    let body_w = (card_w - 92.0).max(80.0);
    let lines = wrap_lines(&notif.body, FontFace::PlexSansRegular, 13.0, body_w, 3);
    if lines.len() > 1 {
        expanded_h += (lines.len() - 1) as f32 * 16.0;
    }
    if !notif.actions.is_empty() {
        expanded_h += 42.0;
    }
    let mut h = collapsed_h + (expanded_h - collapsed_h) * expand_t.clamp(0.0, 1.0);
    if panels.replying_notif_id == Some(notif.id) {
        h += 42.0;
    }
    h
}

#[allow(clippy::too_many_arguments)]
fn render_notif_card(
    canvas: &mut Canvas,
    base_rect: Rect,
    scroll_clip: Rect,
    notif: &NotificationItem,
    radii: [f32; 4],
    featured: bool,
    expand_t: f32,
    panels: &PanelsState,
    scheme: &M3ColorScheme,
    sp: &ShadePalette,
    hits: &mut Vec<HitRegion>,
    ripples: &mut Vec<PanelRippleTarget>,
) {
    let dx = panels
        .swipe_offsets
        .get(&notif.id)
        .map(|s| s.value)
        .unwrap_or(0.0);
    let fade = (1.0 - (dx.abs() / (base_rect.w * 0.85))).clamp(0.15, 1.0);
    let rect = Rect::new(base_rect.x + dx, base_rect.y, base_rect.w, base_rect.h);
    let expanded = expand_t > 0.25 || panels.replying_notif_id == Some(notif.id);
    let animating_expand = expand_t > 0.01 && expand_t < 0.99;

    let bg = if featured {
        sp.card_featured_bg
    } else {
        sp.card_bg
    }
    .with_alpha_f32(fade);
    let fg = if featured {
        sp.card_featured_fg
    } else {
        sp.text_primary
    }
    .with_alpha_f32(fade);
    let sub_fg = if featured {
        sp.card_featured_sub
    } else {
        sp.text_secondary
    }
    .with_alpha_f32(fade);

    canvas.fill_rounded_rect(rect, radii, bg);
    ripples.push(PanelRippleTarget {
        target: RippleTarget {
            rect,
            radii,
            clip: scroll_clip,
        },
        tint: if featured {
            sp.ripple_on_primary
        } else {
            sp.ripple_on_dark
        },
    });
    if animating_expand {
        canvas.push_clip(rect);
    }

    // 40×40dp circular app icon slot (TextureStore RGBA icon or clean colored circle fallback)
    let icon_sz = NotificationGeometry::ICON_SIZE_DP;
    let ix = rect.x + 16.0;
    let iy = rect.y + 16.0;
    if let Some(&tex_id) = panels.notif_icon_textures.get(&notif.app_name) {
        canvas.draw_image(
            Rect::new(ix, iy, icon_sz, icon_sz),
            tex_id,
            [icon_sz * 0.5; 4],
            Rgba::rgb(255, 255, 255).with_alpha_f32(fade),
        );
    } else {
        let (circle_col, glyph, glyph_col) = fallback_icon_style(notif, featured, scheme);
        canvas.fill_circle(
            ix + icon_sz * 0.5,
            iy + icon_sz * 0.5,
            icon_sz * 0.5,
            circle_col.with_alpha_f32(fade),
        );
        draw_icon(
            canvas,
            glyph,
            ix + 10.0,
            iy + 10.0,
            20.0,
            glyph_col.with_alpha_f32(fade),
        );
    }

    // Expand / collapse chevron pill
    let chev_w = 26.0;
    let chev_h = 18.0;
    let chev_x = rect.x + rect.w - chev_w - 14.0;
    let chev_y = rect.y + 16.0;
    let chev_bg = if featured {
        scheme.outline_variant.with_alpha(36)
    } else {
        sp.chevron_pill_bg
    }
    .with_alpha_f32(fade);
    canvas.fill_pill(Rect::new(chev_x, chev_y, chev_w, chev_h), chev_bg);
    draw_icon(
        canvas,
        if expanded {
            CarbonIcon::ChevronUp
        } else {
            CarbonIcon::ChevronDown
        },
        chev_x + 6.0,
        chev_y + 2.0,
        14.0,
        fg,
    );
    hits.push(HitRegion {
        rect: Rect::new(chev_x - 10.0, rect.y, chev_w + 24.0, 44.0),
        action: HitAction::ToggleNotifExpand(notif.id),
    });

    // Small dismiss affordance tucked cleanly when not expanded? Swipe-to-dismiss handles normal removal;
    // keep a minimal hit region on the card body for expand/swipe.
    hits.push(HitRegion {
        rect: Rect::new(rect.x, rect.y, rect.w - 48.0, base_rect.h),
        action: HitAction::ToggleNotifExpand(notif.id),
    });

    let tx = rect.x + 72.0;
    let tw = (rect.w - 120.0).max(80.0);

    if featured {
        // Featured layout (matches 05_qs_collapsed.png Pixel Setup card)
        let meta = format!("{}  •  {}", notif.app_name, notif.timestamp);
        canvas.draw_text(
            Rect::new(tx, rect.y + 16.0, tw, 16.0),
            meta,
            FontFace::PlexSansRegular,
            12.0,
            sub_fg,
            TextAlign::Left,
        );
        canvas.draw_text(
            Rect::new(tx, rect.y + 36.0, tw, 22.0),
            truncate_to_width(&notif.title, FontFace::PlexSansMedium, 15.0, tw),
            FontFace::PlexSansMedium,
            15.0,
            fg,
            TextAlign::Left,
        );
        let body_lines = wrap_lines(&notif.body, FontFace::PlexSansRegular, 13.0, tw + 24.0, 3);
        let mut by = rect.y + 62.0;
        for line in body_lines {
            canvas.draw_text(
                Rect::new(tx, by, tw + 24.0, 17.0),
                line,
                FontFace::PlexSansRegular,
                13.0,
                sub_fg,
                TextAlign::Left,
            );
            by += 16.0;
        }
    } else {
        // Standard headerless M3E row (matches USB debugging / SIM / Now Playing / Silent rows)
        let time_suffix = format!("  •  {}", notif.timestamp);
        let time_w = measure_text(&time_suffix, FontFace::PlexSansRegular, 12.0);
        let title_budget = (tw - time_w).max(48.0);
        let title_str =
            truncate_to_width(&notif.title, FontFace::PlexSansMedium, 14.0, title_budget);
        let title_w = measure_text(&title_str, FontFace::PlexSansMedium, 14.0);
        canvas.draw_text(
            Rect::new(tx, rect.y + 15.0, title_w + 4.0, 20.0),
            &title_str,
            FontFace::PlexSansMedium,
            14.0,
            fg,
            TextAlign::Left,
        );
        canvas.draw_text(
            Rect::new(tx + title_w + 2.0, rect.y + 16.0, time_w + 4.0, 18.0),
            &time_suffix,
            FontFace::PlexSansRegular,
            12.0,
            sub_fg,
            TextAlign::Left,
        );

        let body_text = if let Some(reply) = &notif.inline_reply {
            format!("You: {reply}")
        } else {
            notif.body.clone()
        };
        let body_max_lines = if expanded { 3 } else { 1 };
        let body_w = (rect.w - 92.0).max(80.0);
        let body_lines = wrap_lines(
            &body_text,
            FontFace::PlexSansRegular,
            13.0,
            body_w,
            body_max_lines,
        );
        let mut by = rect.y + 37.0;
        for line in body_lines {
            canvas.draw_text(
                Rect::new(tx, by, body_w, 18.0),
                line,
                FontFace::PlexSansRegular,
                13.0,
                sub_fg,
                TextAlign::Left,
            );
            by += 16.0;
        }
    }

    // Expanded action pills (e.g. Reply / Mark as read / Settings) + Dismiss button.
    // On featured cards with no actions and no inline reply, keep the exact 101.3dp Pixel 17 height.
    let show_action_row = expanded
        && (!featured || !notif.actions.is_empty() || panels.replying_notif_id == Some(notif.id));
    if show_action_row {
        let mut ax = tx;
        let ay = rect.y + rect.h
            - if panels.replying_notif_id == Some(notif.id) {
                80.0
            } else {
                42.0
            };
        for act in notif.actions.iter().take(2) {
            let bw = (measure_text(act, FontFace::PlexSansMedium, 12.0) + 28.0).clamp(68.0, 124.0);
            let br = Rect::new(ax, ay, bw, 32.0);
            let act_bg = if featured {
                Rgba::from_rgba(26, 20, 14, 24)
            } else {
                sp.tile_circle_bg
            };
            canvas.fill_pill(br, act_bg);
            canvas.draw_text(
                br,
                act,
                FontFace::PlexSansMedium,
                12.0,
                fg,
                TextAlign::Center,
            );
            let action = if act.eq_ignore_ascii_case("reply") {
                HitAction::StartReplyNotif(notif.id)
            } else if act.eq_ignore_ascii_case("settings") {
                HitAction::OpenSettings
            } else {
                HitAction::DismissNotif(notif.id)
            };
            hits.push(HitRegion { rect: br, action });
            ax += bw + 8.0;
        }

        // Explicit dismiss pill on expanded card for pointer accessibility
        let dismiss_r = Rect::new(rect.x + rect.w - 44.0, ay, 30.0, 32.0);
        canvas.fill_pill(dismiss_r, sp.chevron_pill_bg);
        draw_icon(
            canvas,
            CarbonIcon::Close,
            dismiss_r.x + 8.0,
            dismiss_r.y + 9.0,
            14.0,
            fg,
        );
        hits.push(HitRegion {
            rect: dismiss_r,
            action: HitAction::DismissNotif(notif.id),
        });
    }

    if panels.replying_notif_id == Some(notif.id) {
        let iy = rect.y + rect.h - 40.0;
        let input_rect = Rect::new(tx, iy, (rect.w - 156.0).max(80.0), 30.0);
        canvas.fill_pill(input_rect, sp.slider_track);
        canvas.draw_text(
            input_rect.inset(8.0),
            if panels.reply_buffer.is_empty() {
                "Type a reply..."
            } else {
                &panels.reply_buffer
            },
            FontFace::PlexSansRegular,
            12.0,
            fg,
            TextAlign::Left,
        );
        let send_rect = Rect::new(input_rect.x + input_rect.w + 8.0, iy, 62.0, 30.0);
        canvas.fill_pill(send_rect, sp.power_btn_bg);
        canvas.draw_text(
            send_rect,
            "Send",
            FontFace::PlexSansMedium,
            12.0,
            sp.power_btn_fg,
            TextAlign::Center,
        );
        hits.push(HitRegion {
            rect: send_rect,
            action: HitAction::SendReplyNotif(notif.id),
        });
    }
    if animating_expand {
        canvas.pop_clip();
    }
}

fn fallback_icon_style(
    notif: &NotificationItem,
    featured: bool,
    scheme: &M3ColorScheme,
) -> (Rgba, CarbonIcon, Rgba) {
    if featured {
        return (scheme.on_primary, CarbonIcon::Gear, scheme.primary);
    }
    match notif.category.as_deref() {
        Some("setup") => (
            scheme.primary_container,
            CarbonIcon::Gear,
            scheme.on_primary_container,
        ),
        Some("msg") => (scheme.primary, CarbonIcon::Bell, scheme.on_primary),
        Some("usb") => (scheme.primary, CarbonIcon::Usb, scheme.on_primary),
        Some("media") => (
            Rgba::from_rgb_hex(0x6D9AB0),
            CarbonIcon::Audio,
            Rgba::rgb(16, 24, 30),
        ),
        Some("security") => (
            Rgba::from_rgb_hex(0x00A86B),
            CarbonIcon::Shield,
            Rgba::rgb(12, 32, 22),
        ),
        _ => (
            scheme.secondary_container,
            CarbonIcon::Bell,
            scheme.on_secondary_container,
        ),
    }
}

fn render_empty_shade(canvas: &mut Canvas, area: Rect, sp: &ShadePalette) {
    let cx = area.x + area.w * 0.5;
    let cy = area.y + area.h * 0.42;
    canvas.fill_circle(cx, cy - 18.0, 26.0, sp.tile_inactive_bg);
    draw_icon(
        canvas,
        CarbonIcon::Bell,
        cx - 12.0,
        cy - 30.0,
        24.0,
        sp.text_secondary,
    );
    canvas.draw_text(
        Rect::new(area.x + 24.0, cy + 20.0, area.w - 48.0, 24.0),
        "No notifications",
        FontFace::PlexSansMedium,
        15.0,
        sp.text_primary,
        TextAlign::Center,
    );
}

fn render_history_notice(
    canvas: &mut Canvas,
    x: f32,
    y: f32,
    w: f32,
    sp: &ShadePalette,
    hits: &mut Vec<HitRegion>,
) {
    let card = Rect::new(x, y, w, 92.0);
    canvas.fill_rounded_rect(card, [28.0; 4], sp.card_bg);
    canvas.draw_text(
        Rect::new(card.x + 20.0, card.y + 16.0, card.w - 40.0, 22.0),
        "Notification history",
        FontFace::PlexSansMedium,
        15.0,
        sp.text_primary,
        TextAlign::Left,
    );
    canvas.draw_text(
        Rect::new(card.x + 20.0, card.y + 42.0, card.w - 110.0, 24.0),
        "Recently dismissed items appear here.",
        FontFace::PlexSansRegular,
        12.5,
        sp.text_secondary,
        TextAlign::Left,
    );
    let back_btn = Rect::new(card.x + card.w - 86.0, card.y + 32.0, 68.0, 30.0);
    canvas.fill_pill(back_btn, sp.power_btn_bg);
    canvas.draw_text(
        back_btn,
        "Done",
        FontFace::PlexSansMedium,
        12.0,
        sp.power_btn_fg,
        TextAlign::Center,
    );
    hits.push(HitRegion {
        rect: back_btn,
        action: HitAction::OpenNotifHistory,
    });
}

fn wrap_lines(text: &str, face: FontFace, size: f32, max_w: f32, max_lines: usize) -> Vec<String> {
    if text.is_empty() || max_lines == 0 {
        return Vec::new();
    }
    if max_lines == 1 {
        return vec![truncate_to_width(text, face, size, max_w)];
    }
    let mut lines: Vec<String> = Vec::new();
    let mut cur = String::new();
    for word in text.split_whitespace() {
        let candidate = if cur.is_empty() {
            word.to_string()
        } else {
            format!("{cur} {word}")
        };
        if measure_text(&candidate, face, size) <= max_w {
            cur = candidate;
        } else {
            if !cur.is_empty() {
                lines.push(cur);
                if lines.len() + 1 == max_lines {
                    cur = word.to_string();
                    continue;
                }
            }
            cur = word.to_string();
        }
    }
    if !cur.is_empty() {
        lines.push(cur);
    }
    if lines.len() > max_lines {
        lines.truncate(max_lines);
    }
    if let Some(last) = lines.last_mut() {
        *last = truncate_to_width(last, face, size, max_w);
    }
    lines
}
