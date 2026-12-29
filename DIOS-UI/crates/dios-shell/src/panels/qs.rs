//! Stock Pixel Android 17 Quick Settings:
//! - Collapsed `2×2` Quick QS row (`185.9×72dp`)
//! - Expanded M3E mixed grid (`3×2` dual-target `2×1` pills + `4×` `1×1` tiles)
//! - Continuous WGSL corner-radius morphing (`36dp` pill <-> `18dp` active rounded rect)
//! - Thick M3E brightness slider (`52.2dp`), pager dots, build string, Edit button
//! - Compact Media Player card (only when `state.media.active`)
//! - Footer circular Settings & accented Power buttons

use dios_ipc::SystemState;
use dios_tokens::{FontFace, M3ColorScheme, M3TypeScale, QsGeometry, Rect, truncate_to_width};
use dios_widgets::{Canvas, CarbonIcon, TextAlign, draw_icon};

use super::{InlineExpand, PanelRippleTarget, PanelsState, QS_TILE_COUNT, ShadePalette};
use crate::settings::widgets::RippleTarget;
use crate::{HitAction, HitRegion};

#[derive(Clone, Copy)]
struct TileSpec<'a> {
    morph_idx: usize,
    icon: CarbonIcon,
    label: &'a str,
    subtitle: Option<&'a str>,
    active: bool,
    unavailable: bool,
    dual_target: bool,
    action: HitAction,
    expand_action: Option<HitAction>,
}

/// Returns active booleans for all 16 QS morph spring slots (pages 0 & 1).
pub fn tile_active_flags(state: &SystemState) -> [bool; QS_TILE_COUNT] {
    [
        // Page 0
        state.network.wifi_enabled,
        state.network.bluetooth_enabled,
        state.network.mobile_data_enabled,
        state.quick_share_enabled,
        state.dnd_enabled,
        state.dark_theme,
        state.network.airplane_mode,
        state.auto_rotate,
        state.flashlight,
        state.battery_saver,
        // Page 1
        state.dark_theme,
        state.location_enabled,
        state.network.hotspot_enabled,
        state.network.nfc_enabled,
        state.display_pro.extra_dim,
        state.telemetry.refresh_hz >= 120,
    ]
}

/// Renders the `2×2` Quick QS row at the top of the Collapsed Shade (`05_qs_collapsed.png`).
#[allow(clippy::too_many_arguments)]
pub(crate) fn render_collapsed_qqs(
    canvas: &mut Canvas,
    x: f32,
    y: f32,
    w: f32,
    state: &SystemState,
    panels: &PanelsState,
    sp: &ShadePalette,
    hits: &mut Vec<HitRegion>,
    ripples: &mut Vec<PanelRippleTarget>,
) {
    let gap = QsGeometry::TILE_GAP_H_DP;
    let tile_w = (w - gap) * 0.5;
    let tile_h = QsGeometry::TILE_LARGE_HEIGHT_DP;

    let wifi_sub = if state.network.wifi_enabled {
        state.network.wifi_ssid.as_deref()
    } else {
        None
    };

    let tiles = [
        TileSpec {
            morph_idx: 0,
            icon: CarbonIcon::Wifi,
            label: "Wi-Fi",
            subtitle: wifi_sub,
            active: state.network.wifi_enabled,
            unavailable: false,
            dual_target: true,
            action: HitAction::ToggleWifi,
            expand_action: Some(HitAction::ToggleInlineExpand(InlineExpand::Wifi)),
        },
        TileSpec {
            morph_idx: 1,
            icon: if state.network.bluetooth_enabled {
                CarbonIcon::Bluetooth
            } else {
                CarbonIcon::BluetoothOff
            },
            label: "Bluetooth",
            subtitle: if state.network.bluetooth_enabled {
                Some("On")
            } else {
                None
            },
            active: state.network.bluetooth_enabled,
            unavailable: false,
            dual_target: true,
            action: HitAction::ToggleBluetooth,
            expand_action: Some(HitAction::ToggleInlineExpand(InlineExpand::Bluetooth)),
        },
        TileSpec {
            morph_idx: 3,
            icon: CarbonIcon::QuickShare,
            label: "Quick Share",
            subtitle: if state.quick_share_enabled {
                Some("Visible")
            } else {
                None
            },
            active: state.quick_share_enabled,
            unavailable: false,
            dual_target: false,
            action: HitAction::ToggleQuickShare,
            expand_action: None,
        },
        TileSpec {
            morph_idx: 4,
            icon: CarbonIcon::DoNotDisturb,
            label: "Modes",
            subtitle: if state.dnd_enabled {
                Some("Do Not Disturb")
            } else {
                None
            },
            active: state.dnd_enabled,
            unavailable: false,
            dual_target: true,
            action: HitAction::ToggleDnd,
            expand_action: None,
        },
    ];

    for (idx, spec) in tiles.iter().enumerate() {
        let col = idx % 2;
        let row = idx / 2;
        let rect = Rect::new(
            x + col as f32 * (tile_w + gap),
            y + row as f32 * (tile_h + gap),
            tile_w,
            tile_h,
        );
        render_large_tile(canvas, rect, spec, panels, sp, hits, ripples);
    }
}

/// Renders the Expanded Quick Settings view (`06_qs_expanded.png` & `12_light_mode.png`).
#[allow(clippy::too_many_arguments)]
pub(crate) fn render_expanded_qs(
    canvas: &mut Canvas,
    vp: Rect,
    side: f32,
    y_shift: f32,
    w: f32,
    state: &SystemState,
    panels: &PanelsState,
    scheme: &M3ColorScheme,
    sp: &ShadePalette,
    footer_alpha: f32,
    hits: &mut Vec<HitRegion>,
    ripples: &mut Vec<PanelRippleTarget>,
) {
    let x = vp.x + side;

    // 1. M3E Brightness Slider (XML `brightness_slider`: y=150.0dp, h=52.0dp)
    let slider_rect = Rect::new(
        x,
        vp.y + 150.0 + y_shift,
        w,
        QsGeometry::BRIGHTNESS_SLIDER_CONTAINER_HEIGHT_DP,
    );
    render_m3e_brightness_slider(
        canvas,
        slider_rect,
        panels
            .display_brightness_override
            .unwrap_or(state.brightness),
        panels,
        sp,
        hits,
    );

    // 2. QS Tile Grid (XML `qs_pager`: y=232.0dp, h=312.0dp) with spring-driven horizontal pager slide
    let grid_y = vp.y + 232.0 + y_shift;
    let gap = QsGeometry::TILE_GAP_H_DP;
    let large_w = (w - gap) * 0.5;
    let small_w = (w - gap * 3.0) * 0.25;
    let tile_h = QsGeometry::TILE_LARGE_HEIGHT_DP;
    let grid_h = 4.0 * tile_h + 3.0 * gap;
    let page_pos = panels.effective_qs_page_pos();
    let page_stride = w + 16.0;
    let mut ignored_hits = Vec::new();
    let mut ignored_ripples = Vec::new();

    canvas.push_clip(Rect::new(x, grid_y, w, grid_h));
    if page_pos < 0.99 {
        let (p0_hits, p0_ripples) = if page_pos < 0.5 {
            (&mut *hits, &mut *ripples)
        } else {
            (&mut ignored_hits, &mut ignored_ripples)
        };
        render_qs_page_0(
            canvas,
            x - page_pos * page_stride,
            grid_y,
            large_w,
            small_w,
            tile_h,
            gap,
            state,
            panels,
            sp,
            p0_hits,
            p0_ripples,
        );
    }
    if page_pos > 0.01 {
        let (p1_hits, p1_ripples) = if page_pos >= 0.5 {
            (&mut *hits, &mut *ripples)
        } else {
            (&mut ignored_hits, &mut ignored_ripples)
        };
        render_qs_page_1(
            canvas,
            x + (1.0 - page_pos) * page_stride,
            grid_y,
            large_w,
            small_w,
            tile_h,
            gap,
            state,
            panels,
            sp,
            p1_hits,
            p1_ripples,
        );
    }
    canvas.pop_clip();

    // 3. Pager strip: page dots | edit button
    let strip_y = grid_y + grid_h;
    render_pager_strip(canvas, x, strip_y, w, state, page_pos, sp, hits, ripples);

    let mut next_y = strip_y + 56.0;

    // 4. Optional inline torch level drawer (spring-animated height & alpha)
    let exp_t = if panels.inline_expand == Some(InlineExpand::Torch)
        && panels.inline_expand_spring.value <= 0.001
        && panels.inline_expand_spring.target <= 0.001
    {
        1.0
    } else if panels.inline_expand == Some(InlineExpand::Torch)
        || panels.last_inline_expand == Some(InlineExpand::Torch)
    {
        panels.inline_expand_spring.value.clamp(0.0, 1.0)
    } else {
        0.0
    };
    if exp_t > 0.02 {
        let dr = Rect::new(x, next_y, w, 56.0 * exp_t);
        canvas.fill_rounded_rect(dr, [24.0; 4], sp.card_bg.with_alpha_f32(exp_t));
        if exp_t > 0.4 {
            canvas.draw_text(
                Rect::new(dr.x + 18.0, dr.y + 8.0, 120.0, 16.0),
                format!("Torch {}%", (state.torch_level * 100.0).round() as u32),
                FontFace::PlexSansMedium,
                12.0,
                sp.text_primary.with_alpha_f32(exp_t),
                TextAlign::Left,
            );
            let track = Rect::new(dr.x + 18.0, dr.y + 30.0, dr.w - 36.0, 14.0);
            canvas.fill_pill(track, sp.slider_track.with_alpha_f32(exp_t));
            canvas.fill_pill(
                Rect::new(
                    track.x,
                    track.y,
                    (track.w * state.torch_level.clamp(0.05, 1.0)).max(14.0),
                    track.h,
                ),
                sp.slider_fill.with_alpha_f32(exp_t),
            );
            if panels.inline_expand == Some(InlineExpand::Torch) {
                hits.push(HitRegion {
                    rect: Rect::new(dr.x + 12.0, dr.y + 20.0, dr.w - 24.0, 32.0),
                    action: HitAction::SetTorchLevel,
                });
            }
        }
        next_y += 68.0 * exp_t;
    }

    // 5. Compact Media Player slot (only rendered when an active MediaSession exists)
    if state.media.active && next_y + 124.0 < vp.y + vp.h - 92.0 {
        let media_rect = Rect::new(x, next_y, w, 124.0);
        render_media_card(canvas, media_rect, state, scheme, sp, hits);
    }

    // 6. Footer Actions (XML `qs_footer_actions`: y=807.43dp, h=60dp; 48×48dp circular buttons)
    if footer_alpha > 0.01 {
        let sp_f = sp.with_alpha_mul(footer_alpha);
        let footer_y = vp.y + 815.43 + y_shift;
        let btn_sz = 48.0;
        let power_x = vp.x + vp.w - side - btn_sz;
        let settings_x = power_x - btn_sz;

        let settings_rect = Rect::new(settings_x, footer_y, btn_sz, btn_sz);
        let s_inner = settings_rect.inset(4.0);
        canvas.fill_circle(
            settings_rect.x + btn_sz * 0.5,
            settings_rect.y + btn_sz * 0.5,
            20.0,
            sp_f.tile_inactive_bg,
        );
        draw_icon(
            canvas,
            CarbonIcon::Gear,
            settings_rect.x + 14.0,
            settings_rect.y + 14.0,
            20.0,
            sp_f.text_primary,
        );
        hits.push(HitRegion {
            rect: settings_rect,
            action: HitAction::OpenSettings,
        });
        ripples.push(PanelRippleTarget {
            target: RippleTarget {
                rect: s_inner,
                radii: [20.0; 4],
                clip: s_inner,
            },
            tint: sp_f.ripple_on_dark,
        });

        let power_rect = Rect::new(power_x, footer_y, btn_sz, btn_sz);
        let p_inner = power_rect.inset(4.0);
        canvas.fill_circle(
            power_rect.x + btn_sz * 0.5,
            power_rect.y + btn_sz * 0.5,
            20.0,
            sp_f.power_btn_bg,
        );
        draw_icon(
            canvas,
            CarbonIcon::Power,
            power_rect.x + 14.0,
            power_rect.y + 14.0,
            20.0,
            sp_f.power_btn_fg,
        );
        hits.push(HitRegion {
            rect: power_rect,
            action: HitAction::OpenPowerMenu,
        });
        ripples.push(PanelRippleTarget {
            target: RippleTarget {
                rect: p_inner,
                radii: [20.0; 4],
                clip: p_inner,
            },
            tint: sp_f.ripple_on_primary,
        });
    }
}

#[allow(clippy::too_many_arguments)]
fn render_qs_page_0(
    canvas: &mut Canvas,
    x: f32,
    y: f32,
    large_w: f32,
    small_w: f32,
    tile_h: f32,
    gap: f32,
    state: &SystemState,
    panels: &PanelsState,
    sp: &ShadePalette,
    hits: &mut Vec<HitRegion>,
    ripples: &mut Vec<PanelRippleTarget>,
) {
    let mob_unavail = !state.network.mobile_data_enabled
        && (state.network.sim_carrier.is_empty()
            || state.network.sim_carrier.eq_ignore_ascii_case("no service")
            || state.network.sim_carrier.eq_ignore_ascii_case("no sim"));

    // Pixel 17 `06_qs_expanded.png` grid layout:
    // Row 0: Wi-Fi (dual), Bluetooth (dual)
    // Row 1: Quick Share (single), Modes (dual)
    // Row 2: Mobile data (single 2x1), Airplane (1x1), Auto-rotate (1x1)
    // Row 3: Flashlight (1x1), Battery saver (1x1), Alarm (1x1), Dark theme (1x1)
    let row01_tiles = [
        TileSpec {
            morph_idx: 0,
            icon: CarbonIcon::Wifi,
            label: "Wi-Fi",
            subtitle: if state.network.wifi_enabled {
                state.network.wifi_ssid.as_deref()
            } else {
                None
            },
            active: state.network.wifi_enabled,
            unavailable: false,
            dual_target: true,
            action: HitAction::ToggleWifi,
            expand_action: Some(HitAction::ToggleInlineExpand(InlineExpand::Wifi)),
        },
        TileSpec {
            morph_idx: 1,
            icon: if state.network.bluetooth_enabled {
                CarbonIcon::Bluetooth
            } else {
                CarbonIcon::BluetoothOff
            },
            label: "Bluetooth",
            subtitle: if state.network.bluetooth_enabled {
                Some("On")
            } else {
                None
            },
            active: state.network.bluetooth_enabled,
            unavailable: false,
            dual_target: true,
            action: HitAction::ToggleBluetooth,
            expand_action: Some(HitAction::ToggleInlineExpand(InlineExpand::Bluetooth)),
        },
        TileSpec {
            morph_idx: 3,
            icon: CarbonIcon::QuickShare,
            label: "Quick Share",
            subtitle: if state.quick_share_enabled {
                Some("Visible")
            } else {
                None
            },
            active: state.quick_share_enabled,
            unavailable: false,
            dual_target: false,
            action: HitAction::ToggleQuickShare,
            expand_action: None,
        },
        TileSpec {
            morph_idx: 4,
            icon: CarbonIcon::DoNotDisturb,
            label: "Modes",
            subtitle: if state.dnd_enabled {
                Some("Do Not Disturb")
            } else {
                None
            },
            active: state.dnd_enabled,
            unavailable: false,
            dual_target: true,
            action: HitAction::ToggleDnd,
            expand_action: None,
        },
    ];

    for (idx, spec) in row01_tiles.iter().enumerate() {
        let col = idx % 2;
        let row = idx / 2;
        let rect = Rect::new(
            x + col as f32 * (large_w + gap),
            y + row as f32 * (tile_h + gap),
            large_w,
            tile_h,
        );
        render_large_tile(canvas, rect, spec, panels, sp, hits, ripples);
    }

    // Row 2: Mobile data (2x1 left) + Airplane (1x1) + Auto-rotate (1x1)
    let row2_y = y + 2.0 * (tile_h + gap);
    let mob_spec = TileSpec {
        morph_idx: 2,
        icon: CarbonIcon::MobileData,
        label: "Mobile data",
        subtitle: if mob_unavail {
            Some("Unavailable")
        } else if state.network.mobile_data_enabled && !state.network.cellular_type.is_empty() {
            Some(state.network.cellular_type.as_str())
        } else {
            None
        },
        active: state.network.mobile_data_enabled,
        unavailable: mob_unavail,
        dual_target: false,
        action: HitAction::ToggleMobileData,
        expand_action: None,
    };
    render_large_tile(
        canvas,
        Rect::new(x, row2_y, large_w, tile_h),
        &mob_spec,
        panels,
        sp,
        hits,
        ripples,
    );
    let row2_small = [
        (
            6,
            CarbonIcon::Airplane,
            state.network.airplane_mode,
            false,
            HitAction::ToggleAirplane,
        ),
        (
            7,
            CarbonIcon::AutoRotate,
            state.auto_rotate,
            false,
            HitAction::ToggleAutoRotate,
        ),
    ];
    for (idx, &(morph_idx, icon, active, unavail, action)) in row2_small.iter().enumerate() {
        let rect = Rect::new(
            x + large_w + gap + idx as f32 * (small_w + gap),
            row2_y,
            small_w,
            tile_h,
        );
        render_small_tile(
            canvas, rect, morph_idx, icon, active, unavail, action, panels, sp, hits, ripples,
        );
    }

    // Row 3: 4x 1x1 (Flashlight, Battery saver, Dark theme, Location)
    let row3_y = y + 3.0 * (tile_h + gap);
    let small_tiles = [
        (
            8,
            CarbonIcon::TorchLamp,
            state.flashlight,
            false,
            HitAction::ToggleFlashlight,
        ),
        (
            9,
            CarbonIcon::BatterySaver,
            state.battery_saver,
            state.battery.charging,
            HitAction::ToggleBatterySaver,
        ),
        (
            5,
            CarbonIcon::Contrast,
            state.dark_theme,
            false,
            HitAction::ToggleDarkTheme,
        ),
        (
            11,
            CarbonIcon::Location,
            state.location_enabled,
            false,
            HitAction::ToggleLocation,
        ),
    ];

    for (idx, &(morph_idx, icon, active, unavail, action)) in small_tiles.iter().enumerate() {
        let rect = Rect::new(x + idx as f32 * (small_w + gap), row3_y, small_w, tile_h);
        render_small_tile(
            canvas, rect, morph_idx, icon, active, unavail, action, panels, sp, hits, ripples,
        );
    }
}

#[allow(clippy::too_many_arguments)]
fn render_qs_page_1(
    canvas: &mut Canvas,
    x: f32,
    y: f32,
    large_w: f32,
    small_w: f32,
    tile_h: f32,
    gap: f32,
    state: &SystemState,
    panels: &PanelsState,
    sp: &ShadePalette,
    hits: &mut Vec<HitRegion>,
    ripples: &mut Vec<PanelRippleTarget>,
) {
    let large_tiles = [
        TileSpec {
            morph_idx: 10,
            icon: CarbonIcon::Contrast,
            label: "Dark theme",
            subtitle: Some(if state.dark_theme { "On" } else { "Off" }),
            active: state.dark_theme,
            unavailable: false,
            dual_target: false,
            action: HitAction::ToggleDarkTheme,
            expand_action: None,
        },
        TileSpec {
            morph_idx: 11,
            icon: CarbonIcon::Location,
            label: "Location",
            subtitle: Some(if state.location_enabled { "On" } else { "Off" }),
            active: state.location_enabled,
            unavailable: false,
            dual_target: false,
            action: HitAction::ToggleLocation,
            expand_action: None,
        },
        TileSpec {
            morph_idx: 12,
            icon: CarbonIcon::Hotspot,
            label: "Hotspot",
            subtitle: Some(if state.network.hotspot_enabled {
                "Active"
            } else {
                "Off"
            }),
            active: state.network.hotspot_enabled,
            unavailable: false,
            dual_target: false,
            action: HitAction::ToggleHotspot,
            expand_action: None,
        },
        TileSpec {
            morph_idx: 13,
            icon: CarbonIcon::Nfc,
            label: "NFC",
            subtitle: Some(if state.network.nfc_enabled {
                "On"
            } else {
                "Off"
            }),
            active: state.network.nfc_enabled,
            unavailable: false,
            dual_target: false,
            action: HitAction::ToggleNfc,
            expand_action: None,
        },
        TileSpec {
            morph_idx: 14,
            icon: CarbonIcon::Moon,
            label: "Extra dim",
            subtitle: Some(if state.display_pro.extra_dim {
                "On"
            } else {
                "Off"
            }),
            active: state.display_pro.extra_dim,
            unavailable: false,
            dual_target: false,
            action: HitAction::ToggleExtraDim,
            expand_action: None,
        },
        TileSpec {
            morph_idx: 15,
            icon: CarbonIcon::Display,
            label: "Refresh rate",
            subtitle: Some(if state.telemetry.refresh_hz >= 120 {
                "120 Hz"
            } else {
                "60 Hz"
            }),
            active: state.telemetry.refresh_hz >= 120,
            unavailable: false,
            dual_target: false,
            action: HitAction::CycleRefreshRate,
            expand_action: None,
        },
    ];

    for (idx, spec) in large_tiles.iter().enumerate() {
        let col = idx % 2;
        let row = idx / 2;
        let rect = Rect::new(
            x + col as f32 * (large_w + gap),
            y + row as f32 * (tile_h + gap),
            large_w,
            tile_h,
        );
        render_large_tile(canvas, rect, spec, panels, sp, hits, ripples);
    }

    let row3_y = y + 3.0 * (tile_h + gap);
    let small_tiles = [
        (
            4,
            CarbonIcon::Moon,
            state.dnd_enabled,
            false,
            HitAction::ToggleDnd,
        ),
        (
            8,
            CarbonIcon::Flashlight,
            panels.inline_expand == Some(InlineExpand::Torch),
            false,
            HitAction::ToggleInlineExpand(InlineExpand::Torch),
        ),
        (1, CarbonIcon::Lock, false, false, HitAction::LockDevice),
        (
            0,
            CarbonIcon::Settings,
            false,
            false,
            HitAction::OpenSettings,
        ),
    ];

    for (idx, &(morph_idx, icon, active, unavail, action)) in small_tiles.iter().enumerate() {
        let rect = Rect::new(x + idx as f32 * (small_w + gap), row3_y, small_w, tile_h);
        render_small_tile(
            canvas, rect, morph_idx, icon, active, unavail, action, panels, sp, hits, ripples,
        );
    }
}

fn render_large_tile(
    canvas: &mut Canvas,
    rect: Rect,
    spec: &TileSpec<'_>,
    panels: &PanelsState,
    sp: &ShadePalette,
    hits: &mut Vec<HitRegion>,
    ripples: &mut Vec<PanelRippleTarget>,
) {
    let radius = panels.tile_corner_radius(spec.morph_idx);
    let icon_sz = QsGeometry::TILE_LARGE_ICON_DP;

    // AOSP 17 `Tile.kt:544-565`: interpolate colors continuously with `tile_morph_springs`
    // (`animateColorAsState` parity) while keeping `surfaceEffect1` on active dual-target cards.
    let morph = panels
        .tile_morph_springs
        .get(spec.morph_idx)
        .map(|s| s.value.clamp(0.0, 1.0))
        .unwrap_or(if spec.active { 1.0 } else { 0.0 });
    let (bg, icon_fg, label_fg, sub_fg) = if spec.unavailable {
        (
            sp.tile_unavailable_bg,
            sp.tile_unavailable_fg,
            sp.tile_unavailable_fg,
            sp.tile_unavailable_fg,
        )
    } else if spec.dual_target {
        (
            sp.tile_inactive_bg.lerp(sp.dual_target_active_bg, morph),
            sp.text_primary.lerp(sp.tile_active_fg, morph),
            sp.text_primary,
            sp.text_secondary,
        )
    } else {
        (
            sp.tile_inactive_bg.lerp(sp.tile_active_bg, morph),
            sp.text_primary.lerp(sp.tile_active_fg, morph),
            sp.text_primary.lerp(sp.tile_active_fg, morph),
            sp.text_secondary
                .lerp(sp.tile_active_fg.with_alpha(205), morph),
        )
    };

    canvas.fill_rounded_rect(rect, [radius; 4], bg);

    let (icon_cx, text_x, text_w) = if spec.dual_target {
        let box_d = QsGeometry::TILE_TOGGLE_TARGET_DP;
        let box_x = rect.x + 8.0;
        let box_y = rect.y + (rect.h - box_d) * 0.5;
        let box_r = panels.tile_icon_corner_radius(spec.morph_idx);
        let box_rect = Rect::new(box_x, box_y, box_d, box_d);
        let box_bg = if spec.unavailable {
            sp.tile_unavailable_bg
        } else {
            sp.tile_circle_bg.lerp(sp.tile_active_bg, morph)
        };
        canvas.fill_rounded_rect(box_rect, [box_r; 4], box_bg);
        hits.push(HitRegion {
            rect: box_rect,
            action: spec.action,
        });
        let right_rect = Rect::new(box_x + box_d + 2.0, rect.y, rect.w - box_d - 10.0, rect.h);
        let right_action = spec.expand_action.unwrap_or(spec.action);
        hits.push(HitRegion {
            rect: right_rect,
            action: right_action,
        });
        ripples.push(PanelRippleTarget {
            target: RippleTarget {
                rect,
                radii: [radius; 4],
                clip: rect,
            },
            tint: sp.ripple_on_dark,
        });
        ripples.push(PanelRippleTarget {
            target: RippleTarget {
                rect: box_rect,
                radii: [box_r; 4],
                clip: box_rect,
            },
            tint: if morph > 0.5 {
                sp.ripple_on_primary
            } else {
                sp.ripple_on_dark
            },
        });
        (
            box_x + box_d * 0.5,
            box_x + box_d + 6.0, // XML: 86dp - 16dp = 70dp
            (rect.w - 78.0).max(20.0),
        )
    } else {
        hits.push(HitRegion {
            rect,
            action: spec.action,
        });
        ripples.push(PanelRippleTarget {
            target: RippleTarget {
                rect,
                radii: [radius; 4],
                clip: rect,
            },
            tint: if morph > 0.5 {
                sp.ripple_on_primary
            } else {
                sp.ripple_on_dark
            },
        });
        // XML `qs_tile_icon`: x = 38 - 16 = 22dp (+14 center = 36dp), text = 70dp
        (
            rect.x + 22.0 + icon_sz * 0.5,
            rect.x + 70.0,
            (rect.w - 78.0).max(20.0),
        )
    };

    let icon_cy = rect.y + rect.h * 0.5;
    draw_icon(
        canvas,
        spec.icon,
        icon_cx - icon_sz * 0.5,
        icon_cy - icon_sz * 0.5,
        icon_sz,
        icon_fg,
    );

    if let Some(sub) = spec.subtitle {
        // XML: title y=19.71 h=17.43, sub y=37.14 h=15.14
        canvas.draw_text(
            Rect::new(text_x, rect.y + 19.7, text_w, 17.4),
            truncate_to_width(
                spec.label,
                FontFace::PlexSansMedium,
                M3TypeScale::QS_TILE_LABEL_SP,
                text_w,
            ),
            FontFace::PlexSansMedium,
            M3TypeScale::QS_TILE_LABEL_SP,
            label_fg,
            TextAlign::Left,
        );
        canvas.draw_text(
            Rect::new(text_x, rect.y + 37.1, text_w, 15.2),
            truncate_to_width(sub, FontFace::PlexSansMedium, 12.0, text_w),
            FontFace::PlexSansMedium,
            12.0,
            sub_fg,
            TextAlign::Left,
        );
    } else {
        canvas.draw_text(
            Rect::new(text_x, rect.y, text_w, rect.h),
            truncate_to_width(
                spec.label,
                FontFace::PlexSansMedium,
                M3TypeScale::QS_TILE_LABEL_SP,
                text_w,
            ),
            FontFace::PlexSansMedium,
            M3TypeScale::QS_TILE_LABEL_SP,
            label_fg,
            TextAlign::Left,
        );
    }
}

#[allow(clippy::too_many_arguments)]
fn render_small_tile(
    canvas: &mut Canvas,
    rect: Rect,
    morph_idx: usize,
    icon: CarbonIcon,
    active: bool,
    unavailable: bool,
    action: HitAction,
    panels: &PanelsState,
    sp: &ShadePalette,
    hits: &mut Vec<HitRegion>,
    ripples: &mut Vec<PanelRippleTarget>,
) {
    let radius = panels.tile_corner_radius(morph_idx);
    let morph = panels
        .tile_morph_springs
        .get(morph_idx)
        .map(|s| s.value.clamp(0.0, 1.0))
        .unwrap_or(if active { 1.0 } else { 0.0 });
    let (bg, fg) = if unavailable {
        (sp.tile_unavailable_bg, sp.tile_unavailable_fg)
    } else {
        (
            sp.tile_inactive_bg.lerp(sp.tile_active_bg, morph),
            sp.text_primary.lerp(sp.tile_active_fg, morph),
        )
    };
    canvas.fill_rounded_rect(rect, [radius; 4], bg);
    // XML `qs_tile_small` -> `qs_tile_icon`: 32×32dp centered
    let isz = 32.0;
    draw_icon(
        canvas,
        icon,
        rect.x + (rect.w - isz) * 0.5,
        rect.y + (rect.h - isz) * 0.5,
        isz,
        fg,
    );
    hits.push(HitRegion { rect, action });
    ripples.push(PanelRippleTarget {
        target: RippleTarget {
            rect,
            radii: [radius; 4],
            clip: rect,
        },
        tint: if morph > 0.5 {
            sp.ripple_on_primary
        } else {
            sp.ripple_on_dark
        },
    });
}

fn render_m3e_brightness_slider(
    canvas: &mut Canvas,
    rect: Rect,
    value: f32,
    panels: &PanelsState,
    sp: &ShadePalette,
    hits: &mut Vec<HitRegion>,
) {
    let v = value.clamp(0.02, 1.0);
    let track_h = QsGeometry::BRIGHTNESS_SLIDER_HEIGHT_DP;
    let track_y = rect.y + (rect.h - track_h) * 0.5;
    let thumb_w = QsGeometry::BRIGHTNESS_THUMB_WIDTH_DP;
    let thumb_h = QsGeometry::BRIGHTNESS_THUMB_HEIGHT_DP;
    let thumb_y = rect.y + (rect.h - thumb_h) * 0.5;
    let gap = QsGeometry::BRIGHTNESS_GAP_DP;
    let outer_r = QsGeometry::BRIGHTNESS_OUTER_RADIUS_DP;
    let inner_r = QsGeometry::BRIGHTNESS_INNER_RADIUS_DP;

    let total_gap = thumb_w + gap * 2.0;
    let usable = (rect.w - total_gap).max(20.0);
    let fill_w = (usable * v).clamp(0.0, usable);
    let thumb_x = rect.x + fill_w + gap;
    let track_x = thumb_x + thumb_w + gap;
    let track_w = (rect.x + rect.w - track_x).max(0.0);

    // Left active fill track (12dp outer, 2dp inner)
    if fill_w > 0.5 {
        canvas.fill_rounded_rect(
            Rect::new(rect.x, track_y, fill_w, track_h),
            [outer_r, inner_r, inner_r, outer_r],
            sp.slider_fill,
        );
    }
    // Vertical M3E thumb bar (4×52dp)
    canvas.fill_pill(
        Rect::new(thumb_x, thumb_y, thumb_w, thumb_h),
        sp.slider_fill,
    );
    // Right inactive track (2dp inner, 12dp outer)
    if track_w > 0.5 {
        canvas.fill_rounded_rect(
            Rect::new(track_x, track_y, track_w, track_h),
            [inner_r, outer_r, outer_r, inner_r],
            sp.slider_track,
        );
    }

    // 3-tier brightness icon placed at `inactiveTrackEnd` when space permits,
    // otherwise inside `activeTrackEnd`.
    let isz = QsGeometry::BRIGHTNESS_ICON_DP;
    let icon_pad = 6.0;
    let icon_y = track_y + (track_h - isz) * 0.5;
    let icon = if v <= 0.20 {
        CarbonIcon::BrightnessLow
    } else if v >= 0.80 {
        CarbonIcon::BrightnessFull
    } else {
        CarbonIcon::BrightnessAuto
    };
    let prefer_inactive = track_w >= isz + 12.0;
    let want_inside = if prefer_inactive { 0.0 } else { 1.0 };
    let flip_t = if (panels.brightness_icon_flip_spring.target - want_inside).abs() > 0.01 {
        want_inside
    } else {
        panels.brightness_icon_flip_spring.value.clamp(0.0, 1.0)
    };
    if flip_t > 0.02 && fill_w >= isz + icon_pad {
        draw_icon(
            canvas,
            icon,
            rect.x + fill_w - isz - icon_pad,
            icon_y,
            isz,
            sp.tile_active_fg.with_alpha_f32(flip_t),
        );
    }
    if 1.0 - flip_t > 0.02 && track_w >= isz + icon_pad {
        draw_icon(
            canvas,
            icon,
            rect.x + rect.w - isz - icon_pad,
            icon_y,
            isz,
            sp.text_primary.with_alpha_f32(1.0 - flip_t),
        );
    }

    hits.push(HitRegion {
        rect,
        action: HitAction::SetBrightness,
    });
}

#[allow(clippy::too_many_arguments)]
fn render_pager_strip(
    canvas: &mut Canvas,
    x: f32,
    y: f32,
    w: f32,
    _state: &SystemState,
    page_pos: f32,
    sp: &ShadePalette,
    hits: &mut Vec<HitRegion>,
    ripples: &mut Vec<PanelRippleTarget>,
) {
    let strip_h = 48.0;

    // Center page indicator pills (smoothly morphed with `qs_page_spring`; zero debug build label)
    let cx = x + w * 0.5;
    let cy = y + strip_h * 0.5;
    let p_t = page_pos.clamp(0.0, 1.0);
    let dot0_w = 6.0 + 10.0 * (1.0 - p_t);
    let dot1_w = 6.0 + 10.0 * p_t;
    let gap = 6.0;
    let start_x = cx - (dot0_w + gap + dot1_w) * 0.5;
    let inactive_col = sp.text_secondary.with_alpha(120);
    canvas.fill_pill(
        Rect::new(start_x, cy - 3.0, dot0_w, 6.0),
        inactive_col.lerp(sp.text_primary, 1.0 - p_t),
    );
    canvas.fill_pill(
        Rect::new(start_x + dot0_w + gap, cy - 3.0, dot1_w, 6.0),
        inactive_col.lerp(sp.text_primary, p_t),
    );
    hits.push(HitRegion {
        rect: Rect::new(cx - 32.0, y, 64.0, strip_h),
        action: HitAction::ToggleQsPage,
    });

    // Right edit-grid button (XML `qs_edit_mode_button`: 48×48dp)
    let edit_rect = Rect::new(x + w - 48.0, y, 48.0, strip_h);
    draw_icon(
        canvas,
        CarbonIcon::EditGrid,
        edit_rect.x + 13.0,
        edit_rect.y + 13.0,
        22.0,
        sp.text_primary,
    );
    hits.push(HitRegion {
        rect: edit_rect,
        action: HitAction::OpenSettings,
    });
    ripples.push(PanelRippleTarget {
        target: RippleTarget {
            rect: edit_rect,
            radii: [24.0; 4],
            clip: edit_rect,
        },
        tint: sp.ripple_on_dark,
    });
}

fn render_media_card(
    canvas: &mut Canvas,
    rect: Rect,
    state: &SystemState,
    scheme: &M3ColorScheme,
    sp: &ShadePalette,
    hits: &mut Vec<HitRegion>,
) {
    let m = &state.media;
    canvas.fill_rounded_rect(rect, [28.0; 4], sp.card_bg);

    // Album art badge (rounded square)
    let art_sz = 46.0;
    let art_rect = Rect::new(rect.x + 16.0, rect.y + 16.0, art_sz, art_sz);
    canvas.fill_rounded_rect(art_rect, [12.0; 4], scheme.primary_container);
    draw_icon(
        canvas,
        CarbonIcon::Audio,
        art_rect.x + 11.0,
        art_rect.y + 11.0,
        24.0,
        scheme.on_primary_container,
    );

    // Output device pill chip top-right
    let chip_w = 132.0;
    let chip = Rect::new(rect.x + rect.w - chip_w - 14.0, rect.y + 16.0, chip_w, 26.0);
    canvas.fill_pill(chip, sp.tile_circle_bg);
    canvas.draw_text(
        chip.inset(6.0),
        truncate_to_width(
            &m.output_device,
            FontFace::PlexSansMedium,
            10.5,
            chip_w - 18.0,
        ),
        FontFace::PlexSansMedium,
        10.5,
        sp.text_primary,
        TextAlign::Center,
    );

    // Track title & artist
    let tx = rect.x + 74.0;
    let tw = (rect.w - 156.0).max(80.0);
    canvas.draw_text(
        Rect::new(tx, rect.y + 18.0, tw, 22.0),
        truncate_to_width(&m.title, FontFace::PlexSansMedium, 15.0, tw),
        FontFace::PlexSansMedium,
        15.0,
        sp.text_primary,
        TextAlign::Left,
    );
    canvas.draw_text(
        Rect::new(tx, rect.y + 40.0, tw, 18.0),
        truncate_to_width(&m.artist, FontFace::PlexSansRegular, 12.5, tw),
        FontFace::PlexSansRegular,
        12.5,
        sp.text_secondary,
        TextAlign::Left,
    );

    // Play/Pause squircle button
    let pp_sz = 46.0;
    let pp_rect = Rect::new(rect.x + rect.w - pp_sz - 16.0, rect.y + 52.0, pp_sz, pp_sz);
    canvas.fill_squircle(pp_rect, 16.0, 0.85, sp.power_btn_bg);
    draw_icon(
        canvas,
        if m.playing {
            CarbonIcon::Pause
        } else {
            CarbonIcon::Play
        },
        pp_rect.x + 12.0,
        pp_rect.y + 12.0,
        22.0,
        sp.power_btn_fg,
    );
    hits.push(HitRegion {
        rect: pp_rect,
        action: HitAction::MediaTogglePlayPause,
    });

    // Prev / Progress / Next row
    let ctrl_y = rect.y + 82.0;
    let prev_r = Rect::new(rect.x + 16.0, ctrl_y, 32.0, 32.0);
    draw_icon(
        canvas,
        CarbonIcon::SkipPrev,
        prev_r.x + 7.0,
        prev_r.y + 7.0,
        18.0,
        sp.text_primary,
    );
    hits.push(HitRegion {
        rect: prev_r,
        action: HitAction::MediaPrev,
    });

    let bar_x = prev_r.x + 40.0;
    let bar_w = (pp_rect.x - bar_x - 46.0).max(40.0);
    let bar_y = ctrl_y + 14.0;
    canvas.fill_pill(Rect::new(bar_x, bar_y, bar_w, 4.0), sp.slider_track);
    canvas.fill_pill(
        Rect::new(
            bar_x,
            bar_y,
            (bar_w * m.progress.clamp(0.05, 1.0)).max(6.0),
            4.0,
        ),
        sp.slider_fill,
    );

    let next_r = Rect::new(bar_x + bar_w + 8.0, ctrl_y, 32.0, 32.0);
    draw_icon(
        canvas,
        CarbonIcon::SkipNext,
        next_r.x + 7.0,
        next_r.y + 7.0,
        18.0,
        sp.text_primary,
    );
    hits.push(HitRegion {
        rect: next_r,
        action: HitAction::MediaNext,
    });
}
