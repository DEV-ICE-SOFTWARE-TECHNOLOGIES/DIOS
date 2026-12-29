//! Stock Android 17 Settings Homepage (1:1 Pixel 17 M3E baseline).

use dios_ipc::SystemState;
use dios_tokens::{FontFace, Rect, truncate_to_width};
use dios_widgets::{Canvas, CarbonIcon, TextAlign, draw_icon};

use super::widgets::{GROUP_GAP_DP, RippleTarget, group_corner_radii, push_clipped_hit};
use super::{SettingsCategory, SettingsPalette, SettingsState};
use crate::ShellConfig;
use crate::{HitAction, HitRegion};

#[allow(clippy::too_many_arguments)]
pub fn render_homepage(
    canvas: &mut Canvas,
    area: Rect,
    config: &ShellConfig,
    state: &SystemState,
    settings: &mut SettingsState,
    sp: &SettingsPalette,
    highlight_selected: bool,
    hits: &mut Vec<HitRegion>,
    ripples: &mut Vec<RippleTarget>,
) {
    let pad = 16.0;
    let content_w = (area.w - pad * 2.0).max(200.0);

    canvas.push_clip(area);
    let scroll = if highlight_selected {
        0.0
    } else {
        settings.homepage_scroll_offset
    };
    let start_y = area.y + 8.0 - scroll;
    let mut y = start_y;

    // 1. AOSP 17 Search Pill (`72dp` height, `36dp` full-pill radius, `1dp` outlineVariant border,
    //    `24dp` icon at `x=40dp`, `20sp` Regular text at `x=72.6dp` — verified vs `10_settings_main.png`)
    let search_r = Rect::new(area.x + pad, y, content_w, 72.0);
    canvas.fill_rounded_rect(search_r, [36.0; 4], sp.search_bg);
    canvas.stroke_rounded_rect(search_r, [36.0; 4], 1.0, sp.search_border);
    draw_icon(
        canvas,
        CarbonIcon::Search,
        search_r.x + 24.0,
        search_r.y + 24.0,
        24.0,
        sp.text_secondary,
    );
    canvas.draw_text(
        Rect::new(search_r.x + 56.6, search_r.y, content_w - 80.0, 72.0),
        "Search Settings",
        FontFace::PlexSansRegular,
        20.0,
        sp.text_secondary,
        TextAlign::Left,
    );
    push_clipped_hit(hits, search_r, area, HitAction::SettingsFocusSearch);
    ripples.push(RippleTarget {
        rect: search_r,
        radii: [36.0; 4],
        clip: area,
    });
    y += 72.0 + 16.0;

    // 2. Real system category groups (`20/4/2dp`, `73.5dp` row height, `16dp` inter-group gap,
    //    colorful `40dp` circular badges with tonal fg glyphs sampled from `10_settings_main.png`)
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

    let row_h = 73.43;
    let text_w = (content_w - 84.0).max(80.0);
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

            // AOSP `dashboard_tile_foreground_image_size = 24dp`, `text_padding_start_expressive = 12dp`
            let (icon, circle_bg, icon_fg) = cat.icon_spec();
            let ic_r = Rect::new(r.x + 16.0, r.y + (row_h - 40.0) * 0.5, 40.0, 40.0);
            canvas.fill_rounded_rect(ic_r, [20.0; 4], circle_bg);
            draw_icon(canvas, icon, ic_r.x + 8.0, ic_r.y + 8.0, 24.0, icon_fg);

            let text_x = ic_r.x + ic_r.w + 12.0;
            let text_mid = r.y + row_h * 0.5;
            canvas.draw_text(
                Rect::new(text_x, text_mid - 20.0, text_w, 21.0),
                truncate_to_width(cat.title(), FontFace::PlexSansMedium, 16.0, text_w),
                FontFace::PlexSansMedium,
                16.0,
                sp.text_primary,
                TextAlign::Left,
            );
            let sub = cat.subtitle(state, config);
            canvas.draw_text(
                Rect::new(text_x, text_mid + 1.5, text_w, 19.0),
                truncate_to_width(&sub, FontFace::PlexSansRegular, 14.0, text_w),
                FontFace::PlexSansRegular,
                14.0,
                sp.text_secondary,
                TextAlign::Left,
            );

            push_clipped_hit(hits, r, area, HitAction::SettingsSelectCategory(cat));
            ripples.push(RippleTarget {
                rect: r,
                radii,
                clip: area,
            });
            y += row_h + GROUP_GAP_DP;
        }
        // `GROUP_GAP_DP (2.0) + 14.0 = 16.0dp` exact inter-group spacing
        y += 14.0;
    }

    let total_h = (y - start_y) + 16.0;
    settings.homepage_max_scroll = (total_h - area.h).max(0.0);
    canvas.pop_clip();
}
