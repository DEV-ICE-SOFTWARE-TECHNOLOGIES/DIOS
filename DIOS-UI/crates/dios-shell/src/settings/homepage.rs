//! Stock Android 17 Settings Homepage (`10_settings_main.png` 1:1 parity).

use dios_ipc::SystemState;
use dios_tokens::{FontFace, Rect, Rgba};
use dios_widgets::{Canvas, CarbonIcon, TextAlign, draw_icon};

use super::widgets::{GROUP_GAP_DP, group_corner_radii};
use super::{SettingsCategory, SettingsPalette, SettingsState};
use crate::ShellConfig;
use crate::{HitAction, HitRegion};

#[allow(clippy::too_many_arguments)]
pub fn render_homepage(
    canvas: &mut Canvas,
    area: Rect,
    config: &ShellConfig,
    state: &SystemState,
    settings: &SettingsState,
    sp: &SettingsPalette,
    highlight_selected: bool,
    hits: &mut Vec<HitRegion>,
) {
    let pad = 16.0;
    let content_w = (area.w - pad * 2.0).max(200.0);

    canvas.push_clip(area);
    let mut y = area.y + 8.0
        - if highlight_selected {
            0.0
        } else {
            settings.scroll_offset
        };

    // 1. Search pill (`Search Settings`, 56dp height, 28dp radius, #000000 fill in dark mode)
    let search_r = Rect::new(area.x + pad, y, content_w, 56.0);
    canvas.fill_rounded_rect(search_r, [28.0; 4], sp.search_bg);
    canvas.stroke_rounded_rect(search_r, [28.0; 4], 1.0, sp.search_border);
    draw_icon(
        canvas,
        CarbonIcon::Search,
        search_r.x + 18.0,
        search_r.y + 18.0,
        20.0,
        sp.text_primary,
    );
    canvas.draw_text(
        Rect::new(search_r.x + 52.0, search_r.y + 17.0, content_w - 72.0, 24.0),
        "Search Settings",
        FontFace::PlexSansRegular,
        16.5,
        sp.text_secondary,
        TextAlign::Left,
    );
    hits.push(HitRegion {
        rect: search_r,
        action: HitAction::SettingsFocusSearch,
    });
    y += 56.0 + 14.0;

    // 2. Warm-Amber Suggestion Card (`Finish setting up`)
    let sugg_r = Rect::new(area.x + pad, y, content_w, 72.0);
    canvas.fill_rounded_rect(sugg_r, [28.0; 4], sp.accent);
    let sugg_icon_bg = if sp.is_dark {
        Rgba::from_rgb_hex(0x4A3A28)
    } else {
        sp.on_accent.with_alpha(40)
    };
    let sugg_icon_fg = if sp.is_dark {
        sp.text_primary
    } else {
        sp.on_accent
    };
    canvas.fill_rounded_rect(
        Rect::new(sugg_r.x + 16.0, sugg_r.y + 16.0, 40.0, 40.0),
        [20.0; 4],
        sugg_icon_bg,
    );
    draw_icon(
        canvas,
        CarbonIcon::Wrench,
        sugg_r.x + 26.0,
        sugg_r.y + 26.0,
        20.0,
        sugg_icon_fg,
    );
    canvas.draw_text(
        Rect::new(sugg_r.x + 70.0, sugg_r.y + 16.0, content_w - 86.0, 22.0),
        "Finish setting up",
        FontFace::PlexSansMedium,
        16.0,
        sp.on_accent,
        TextAlign::Left,
    );
    canvas.draw_text(
        Rect::new(sugg_r.x + 70.0, sugg_r.y + 39.0, content_w - 86.0, 18.0),
        "Copy data from another device",
        FontFace::PlexSansRegular,
        13.0,
        sp.on_accent.with_alpha(200),
        TextAlign::Left,
    );
    y += 72.0 + 14.0;

    // 3. Google services single card (`10_settings_main.png` Group 0)
    let g_r = Rect::new(area.x + pad, y, content_w, 72.0);
    canvas.fill_rounded_rect(g_r, [24.0; 4], sp.card_bg);
    canvas.fill_rounded_rect(
        Rect::new(g_r.x + 16.0, g_r.y + 16.0, 40.0, 40.0),
        [20.0; 4],
        Rgba::from_rgb_hex(0x9BB6FF),
    );
    canvas.draw_text(
        Rect::new(g_r.x + 16.0, g_r.y + 23.0, 40.0, 26.0),
        "G",
        FontFace::PlexSansMedium,
        21.0,
        Rgba::from_rgb_hex(0x142B6E),
        TextAlign::Center,
    );
    canvas.draw_text(
        Rect::new(g_r.x + 70.0, g_r.y + 16.0, content_w - 86.0, 22.0),
        "Google services",
        FontFace::PlexSansRegular,
        16.0,
        sp.text_primary,
        TextAlign::Left,
    );
    canvas.draw_text(
        Rect::new(g_r.x + 70.0, g_r.y + 39.0, content_w - 86.0, 18.0),
        "Sign in to your Google Account",
        FontFace::PlexSansRegular,
        13.0,
        sp.text_secondary,
        TextAlign::Left,
    );
    y += 72.0 + 14.0;

    // 4. Canonical Android 17 grouped category cards (`24/4/2dp`, colorful 40dp circular badges)
    let groups: &[&[SettingsCategory]] = &[
        &[
            SettingsCategory::NetworkInternet,
            SettingsCategory::ConnectedDevices,
        ],
        &[
            SettingsCategory::Apps,
            SettingsCategory::Notifications,
            SettingsCategory::SoundVibration,
            SettingsCategory::Modes,
            SettingsCategory::DisplayTouch,
            SettingsCategory::WallpaperStyle,
        ],
        &[
            SettingsCategory::Battery,
            SettingsCategory::SecurityPrivacy,
            SettingsCategory::System,
        ],
    ];

    let row_h = 72.0;
    for group in groups {
        let total = group.len();
        for (idx, &cat) in group.iter().enumerate() {
            let r = Rect::new(area.x + pad, y, content_w, row_h);
            let radii = group_corner_radii(idx, total);
            let bg = if highlight_selected && settings.category == cat {
                sp.accent.with_alpha(if sp.is_dark { 58 } else { 42 })
            } else {
                sp.card_bg
            };
            canvas.fill_rounded_rect(r, radii, bg);

            let (icon, circle_bg, icon_fg) = cat.icon_spec();
            let ic_r = Rect::new(r.x + 16.0, r.y + 16.0, 40.0, 40.0);
            canvas.fill_rounded_rect(ic_r, [20.0; 4], circle_bg);
            draw_icon(canvas, icon, ic_r.x + 10.0, ic_r.y + 10.0, 20.0, icon_fg);
            if cat == SettingsCategory::Modes {
                canvas.fill_rounded_rect(
                    Rect::new(ic_r.x + 15.0, ic_r.y + 18.8, 10.0, 2.4),
                    [1.2; 4],
                    circle_bg,
                );
            }

            canvas.draw_text(
                Rect::new(r.x + 70.0, r.y + 16.0, content_w - 86.0, 22.0),
                cat.title(),
                FontFace::PlexSansRegular,
                16.0,
                sp.text_primary,
                TextAlign::Left,
            );
            let sub = cat.subtitle(state, config);
            canvas.draw_text(
                Rect::new(r.x + 70.0, r.y + 39.0, content_w - 86.0, 18.0),
                sub,
                FontFace::PlexSansRegular,
                13.0,
                sp.text_secondary,
                TextAlign::Left,
            );

            hits.push(HitRegion {
                rect: r,
                action: HitAction::SettingsSelectCategory(cat),
            });
            y += row_h + GROUP_GAP_DP;
        }
        y += 12.0;
    }

    canvas.pop_clip();
}
