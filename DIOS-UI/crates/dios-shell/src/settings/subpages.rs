//! All 11 Stock Android 17 Settings subpages (1:1 `11_settings_sub.png` for Display & touch)
//! with live Android API controls and strictly capability-gated `diosd-hw` hardware sections.

use dios_ipc::SystemState;
use dios_tokens::Rect;
use dios_widgets::Canvas;

use super::widgets::{
    GROUP_GAP_DP, RippleTarget, draw_collapsing_subpage_header, draw_section_header,
    draw_setting_row, draw_setting_row_animated, draw_slider_row, group_corner_radii,
};
use super::{SettingsCategory, SettingsPalette, SettingsState};
use crate::ShellConfig;
use crate::layouts::NavMode;
use crate::viewport::AppViewportState;
use crate::{HitAction, HitRegion};

enum RowSpec<'a> {
    Plain {
        title: &'a str,
        summary: Option<String>,
        action: HitAction,
    },
    Switch {
        title: &'a str,
        summary: Option<String>,
        checked: bool,
        action: HitAction,
    },
    TwoTargetSwitch {
        title: &'a str,
        summary: Option<String>,
        checked: bool,
        primary_action: HitAction,
        switch_action: HitAction,
    },
    Slider {
        title: &'a str,
        value_label: String,
        fraction: f32,
        action: HitAction,
    },
}

#[allow(clippy::too_many_arguments)]
fn render_group(
    canvas: &mut Canvas,
    x: f32,
    mut y: f32,
    w: f32,
    clip: Rect,
    settings: &SettingsState,
    rows: &[RowSpec<'_>],
    sp: &SettingsPalette,
    hits: &mut Vec<HitRegion>,
    ripples: &mut Vec<RippleTarget>,
) -> f32 {
    let total = rows.len();
    for (idx, row) in rows.iter().enumerate() {
        let radii = group_corner_radii(idx, total);
        // AOSP 17 M3E: `minHeight = 72dp` for BOTH 1-line & 2-line rows, `96dp` for SliderPreference (fits 44dp thumb).
        let h = match row {
            RowSpec::Slider { .. } => 96.0,
            RowSpec::Plain { .. } | RowSpec::Switch { .. } | RowSpec::TwoTargetSwitch { .. } => {
                72.0
            }
        };
        let rect = Rect::new(x, y, w, h);
        match row {
            RowSpec::Plain {
                title,
                summary,
                action,
            } => {
                draw_setting_row(
                    canvas,
                    rect,
                    clip,
                    radii,
                    title,
                    summary.as_deref(),
                    sp,
                    None,
                    *action,
                    hits,
                    ripples,
                );
            }
            RowSpec::Switch {
                title,
                summary,
                checked,
                action,
            } => {
                draw_setting_row_animated(
                    canvas,
                    rect,
                    clip,
                    radii,
                    title,
                    summary.as_deref(),
                    sp,
                    Some(settings.switch_progress(title, *checked)),
                    None,
                    *action,
                    hits,
                    ripples,
                );
            }
            RowSpec::TwoTargetSwitch {
                title,
                summary,
                checked,
                primary_action,
                switch_action,
            } => {
                draw_setting_row_animated(
                    canvas,
                    rect,
                    clip,
                    radii,
                    title,
                    summary.as_deref(),
                    sp,
                    Some(settings.switch_progress(title, *checked)),
                    Some(*primary_action),
                    *switch_action,
                    hits,
                    ripples,
                );
            }
            RowSpec::Slider {
                title,
                value_label,
                fraction,
                action,
            } => {
                draw_slider_row(
                    canvas,
                    rect,
                    clip,
                    radii,
                    title,
                    value_label,
                    *fraction,
                    sp,
                    *action,
                    hits,
                );
            }
        }
        y += h + GROUP_GAP_DP;
    }
    // Exact Pixel 17 spacing: `2.0 + 2.0 + 20.0 + 10.0` handled cleanly by `draw_section_header` (`y + 50.3`)
    y + 4.0
}

#[allow(clippy::too_many_arguments)]
pub fn render_subpage(
    canvas: &mut Canvas,
    area: Rect,
    config: &ShellConfig,
    state: &SystemState,
    settings: &mut SettingsState,
    viewport: &AppViewportState,
    sp: &SettingsPalette,
    show_back: bool,
    hits: &mut Vec<HitRegion>,
    ripples: &mut Vec<RippleTarget>,
) {
    let pad = 16.0;
    let x = area.x + pad;
    let w = (area.w - pad * 2.0).max(200.0);

    let header_bottom = draw_collapsing_subpage_header(
        canvas,
        area,
        settings.category.title(),
        show_back,
        settings.subpage_scroll_offset,
        sp,
        hits,
        ripples,
    );

    let scroll_area = Rect::new(
        area.x,
        header_bottom,
        area.w,
        (area.y + area.h - header_bottom).max(100.0),
    );
    canvas.push_clip(scroll_area);
    let start_y = header_bottom + 4.0 - settings.subpage_scroll_offset;
    let mut y = start_y;

    match settings.category {
        SettingsCategory::DisplayTouch => {
            y = render_display_touch(
                canvas,
                x,
                y,
                w,
                scroll_area,
                config,
                state,
                settings,
                sp,
                hits,
                ripples,
            );
        }
        SettingsCategory::NetworkInternet => {
            y = render_network(
                canvas,
                x,
                y,
                w,
                scroll_area,
                state,
                settings,
                sp,
                hits,
                ripples,
            );
        }
        SettingsCategory::ConnectedDevices => {
            y = render_connected_devices(
                canvas,
                x,
                y,
                w,
                scroll_area,
                state,
                settings,
                sp,
                hits,
                ripples,
            );
        }
        SettingsCategory::Apps => {
            y = render_apps(
                canvas,
                x,
                y,
                w,
                scroll_area,
                state,
                settings,
                viewport,
                sp,
                hits,
                ripples,
            );
        }
        SettingsCategory::Notifications => {
            y = render_notifications(
                canvas,
                x,
                y,
                w,
                scroll_area,
                state,
                settings,
                sp,
                hits,
                ripples,
            );
        }
        SettingsCategory::SoundVibration => {
            y = render_sound(
                canvas,
                x,
                y,
                w,
                scroll_area,
                config,
                state,
                settings,
                sp,
                hits,
                ripples,
            );
        }
        SettingsCategory::Modes => {
            y = render_modes(
                canvas,
                x,
                y,
                w,
                scroll_area,
                state,
                settings,
                sp,
                hits,
                ripples,
            );
        }
        SettingsCategory::WallpaperStyle => {
            y = render_wallpaper_style(
                canvas,
                x,
                y,
                w,
                scroll_area,
                config,
                settings,
                sp,
                hits,
                ripples,
            );
        }
        SettingsCategory::Battery => {
            y = render_battery(
                canvas,
                x,
                y,
                w,
                scroll_area,
                state,
                settings,
                sp,
                hits,
                ripples,
            );
        }
        SettingsCategory::SecurityPrivacy => {
            y = render_security(
                canvas,
                x,
                y,
                w,
                scroll_area,
                state,
                settings,
                sp,
                hits,
                ripples,
            );
        }
        SettingsCategory::System => {
            y = render_system(
                canvas,
                x,
                y,
                w,
                scroll_area,
                config,
                state,
                settings,
                sp,
                hits,
                ripples,
            );
        }
    }

    let content_h = (y - start_y) + 24.0;
    settings.subpage_max_scroll = (content_h - scroll_area.h).max(0.0);
    canvas.pop_clip();
}

/// 1:1 `11_settings_sub.png` — Display & touch + capability-gated `aurad` & `myron` touch controls.
#[allow(clippy::too_many_arguments)]
fn render_display_touch(
    canvas: &mut Canvas,
    x: f32,
    mut y: f32,
    w: f32,
    clip: Rect,
    config: &ShellConfig,
    state: &SystemState,
    settings: &SettingsState,
    sp: &SettingsPalette,
    hits: &mut Vec<HitRegion>,
    ripples: &mut Vec<RippleTarget>,
) -> f32 {
    // Brightness
    let eff_brightness = settings.brightness_override.unwrap_or(state.brightness);
    y = draw_section_header(canvas, x, y, w, "Brightness", sp);
    let mut br_rows = vec![
        if settings.brightness_slider_expanded {
            RowSpec::Slider {
                title: "Brightness level",
                value_label: format!("{}%", (eff_brightness * 100.0).round() as u32),
                fraction: eff_brightness,
                action: HitAction::SetBrightness,
            }
        } else {
            RowSpec::Plain {
                title: "Brightness level",
                summary: Some(format!("{}%", (eff_brightness * 100.0).round() as u32)),
                action: HitAction::SettingsToggleBrightnessSlider,
            }
        },
        RowSpec::TwoTargetSwitch {
            title: "Adaptive brightness",
            summary: None,
            checked: state.display_pro.adaptive_brightness,
            primary_action: HitAction::ToggleAdaptiveBrightness,
            switch_action: HitAction::ToggleAdaptiveBrightness,
        },
    ];
    if state.hw_caps.hdr10 || state.hw_caps.hbm_peak_brightness {
        br_rows.push(RowSpec::TwoTargetSwitch {
            title: "Enhanced HDR brightness",
            summary: None,
            checked: state.display_pro.enhanced_hdr_brightness,
            primary_action: HitAction::ToggleEnhancedHdrBrightness,
            switch_action: HitAction::ToggleEnhancedHdrBrightness,
        });
    }
    y = render_group(canvas, x, y, w, clip, settings, &br_rows, sp, hits, ripples);

    // Lock display
    y = draw_section_header(canvas, x, y, w, "Lock display", sp);
    let lock_rows = [
        RowSpec::Plain {
            title: "Lock screen",
            summary: Some("Show all notification content".to_string()),
            action: HitAction::OpenSystemSettings("android.settings.DISPLAY_SETTINGS"),
        },
        RowSpec::TwoTargetSwitch {
            title: "Always-on display",
            summary: Some("Show time, date, and more".to_string()),
            checked: state.display_pro.aod_enabled,
            primary_action: HitAction::ToggleAodEnabled,
            switch_action: HitAction::ToggleAodEnabled,
        },
        RowSpec::Plain {
            title: "Screen timeout",
            summary: Some(format!(
                "After {} seconds of inactivity",
                state.display_pro.screen_timeout_sec
            )),
            action: HitAction::CycleScreenTimeout,
        },
    ];
    y = render_group(
        canvas, x, y, w, clip, settings, &lock_rows, sp, hits, ripples,
    );

    // Appearance (ordered directly after Lock display to match `11_settings_sub.png` 1:1)
    y = draw_section_header(canvas, x, y, w, "Appearance", sp);
    let nav_summary = match config.nav_mode {
        NavMode::FullGesture => "Gesture navigation",
        NavMode::TwoButtonHybrid => "2-button navigation",
    };
    let app_rows = [
        RowSpec::TwoTargetSwitch {
            title: "Dark theme",
            summary: Some("Will never turn off automatically".to_string()),
            checked: config.theme.is_dark(),
            primary_action: HitAction::ToggleDarkTheme,
            switch_action: HitAction::ToggleDarkTheme,
        },
        RowSpec::Plain {
            title: "Display size & text",
            summary: Some("Font size, display size, bold text, outline text".to_string()),
            action: HitAction::OpenSystemSettings("android.settings.DISPLAY_SETTINGS"),
        },
        RowSpec::Plain {
            title: "Navigation mode",
            summary: Some(nav_summary.to_string()),
            action: HitAction::ToggleNavMode,
        },
        RowSpec::Plain {
            title: "Refresh rate",
            summary: Some(format!("{} Hz", state.telemetry.refresh_hz)),
            action: HitAction::CycleRefreshRate,
        },
        RowSpec::Switch {
            title: "Expressive motion",
            summary: Some(config.motion_mode.label().to_string()),
            checked: config.motion_mode != dios_tokens::MotionMode::Reduced,
            action: HitAction::ToggleMotion,
        },
    ];
    y = render_group(
        canvas, x, y, w, clip, settings, &app_rows, sp, hits, ripples,
    );

    // `myron` / Xiaomi touch hardware controls (strictly gated on `hw_caps.xiaomi_touch`).
    if state.hw_caps.xiaomi_touch {
        y = draw_section_header(canvas, x, y, w, "Touch hardware (myron)", sp);
        let touch_rows = [
            RowSpec::Switch {
                title: "Double tap to wake (DT2W)",
                summary: Some("Wake screen with a double tap".to_string()),
                checked: state.touch_hw.dt2w,
                action: HitAction::ToggleDt2w,
            },
            RowSpec::Switch {
                title: "Single tap to wake (ST2W)",
                summary: Some("Wake AOD with a single tap".to_string()),
                checked: state.touch_hw.st2w,
                action: HitAction::ToggleSt2w,
            },
            RowSpec::Switch {
                title: "High touch sampling rate (HTSR)",
                summary: Some("Lower touch latency for gaming".to_string()),
                checked: state.touch_hw.htsr,
                action: HitAction::ToggleHtsr,
            },
        ];
        y = render_group(
            canvas,
            x,
            y,
            w,
            clip,
            settings,
            &touch_rows,
            sp,
            hits,
            ripples,
        );
    }

    // Capability-gated `aurad` hardware calibration controls (hidden if unsupported)
    let mut hw_rows = Vec::new();
    hw_rows.push(RowSpec::Switch {
        title: "Extra dim",
        summary: Some("Reduce brightness beyond hardware min".to_string()),
        checked: state.display_pro.extra_dim,
        action: HitAction::ToggleExtraDim,
    });
    if state.hw_caps.true_tone_sensor {
        hw_rows.push(RowSpec::Switch {
            title: "True-Tone adaptive",
            summary: Some("Match white point to ambient light".to_string()),
            checked: state.display_pro.true_tone,
            action: HitAction::ToggleTrueTone,
        });
    }
    if state.hw_caps.dc_dimming {
        hw_rows.push(RowSpec::Switch {
            title: "Hardware DC-Dimming",
            summary: Some("Low-PWM flicker mitigation".to_string()),
            checked: state.display_pro.dc_dimming,
            action: HitAction::ToggleDcDimming,
        });
    }
    if state.hw_caps.ltpo_dynamic_hz {
        hw_rows.push(RowSpec::Switch {
            title: "Dynamic Hz pacer",
            summary: Some(format!(
                "{}–{} Hz adaptive",
                state.hw_caps.min_refresh_hz, state.hw_caps.max_refresh_hz
            )),
            checked: state.display_pro.dynamic_hz_pacer,
            action: HitAction::ToggleDynamicHzPacer,
        });
    }
    if state.hw_caps.wide_gamut_p3 {
        hw_rows.push(RowSpec::Plain {
            title: "Color profile (HWC)",
            summary: Some(state.display_pro.color_profile.label().to_string()),
            action: HitAction::CycleDisplayColorProfile,
        });
    }
    let kelvin_frac =
        ((state.display_pro.kelvin.saturating_sub(2700)) as f32 / 6300.0).clamp(0.0, 1.0);
    hw_rows.push(RowSpec::Slider {
        title: "Whitepoint Kelvin",
        value_label: format!("{} K", state.display_pro.kelvin),
        fraction: kelvin_frac,
        action: HitAction::SetDisplayKelvin,
    });
    y = draw_section_header(canvas, x, y, w, "Display hardware (aurad)", sp);
    render_group(canvas, x, y, w, clip, settings, &hw_rows, sp, hits, ripples)
}

#[allow(clippy::too_many_arguments)]
fn render_network(
    canvas: &mut Canvas,
    x: f32,
    mut y: f32,
    w: f32,
    clip: Rect,
    state: &SystemState,
    settings: &SettingsState,
    sp: &SettingsPalette,
    hits: &mut Vec<HitRegion>,
    ripples: &mut Vec<RippleTarget>,
) -> f32 {
    y = draw_section_header(canvas, x, y, w, "Connectivity", sp);
    let wifi_sub = if state.network.wifi_enabled {
        state
            .network
            .wifi_ssid
            .clone()
            .unwrap_or_else(|| "On".to_string())
    } else {
        "Off".to_string()
    };
    let rows = [
        RowSpec::Switch {
            title: "Internet (Wi-Fi)",
            summary: Some(wifi_sub),
            checked: state.network.wifi_enabled,
            action: HitAction::ToggleWifi,
        },
        RowSpec::Switch {
            title: "Mobile data",
            summary: Some(if state.network.sim_carrier.is_empty() {
                "No SIM".to_string()
            } else {
                state.network.sim_carrier.clone()
            }),
            checked: state.network.mobile_data_enabled,
            action: HitAction::ToggleMobileData,
        },
        RowSpec::Switch {
            title: "Airplane mode",
            summary: None,
            checked: state.network.airplane_mode,
            action: HitAction::ToggleAirplane,
        },
        RowSpec::Switch {
            title: "Hotspot & tethering",
            summary: None,
            checked: state.network.hotspot_enabled,
            action: HitAction::ToggleHotspot,
        },
        RowSpec::Switch {
            title: "VPN",
            summary: Some(if state.network.vpn_active {
                "Connected".to_string()
            } else {
                "None".to_string()
            }),
            checked: state.network.vpn_active,
            action: HitAction::ToggleVpn,
        },
        RowSpec::Plain {
            title: "Private DNS",
            summary: Some(state.network.private_dns.clone()),
            action: HitAction::OpenSystemSettings("android.settings.WIRELESS_SETTINGS"),
        },
    ];
    render_group(canvas, x, y, w, clip, settings, &rows, sp, hits, ripples)
}

#[allow(clippy::too_many_arguments)]
fn render_connected_devices(
    canvas: &mut Canvas,
    x: f32,
    mut y: f32,
    w: f32,
    clip: Rect,
    state: &SystemState,
    settings: &SettingsState,
    sp: &SettingsPalette,
    hits: &mut Vec<HitRegion>,
    ripples: &mut Vec<RippleTarget>,
) -> f32 {
    y = draw_section_header(canvas, x, y, w, "Connection preferences", sp);
    let mut rows = vec![
        RowSpec::Switch {
            title: "Bluetooth",
            summary: state.hw_caps.bt_connected_device.clone(),
            checked: state.network.bluetooth_enabled,
            action: HitAction::ToggleBluetooth,
        },
        RowSpec::Switch {
            title: "NFC",
            summary: Some("Contactless payments".to_string()),
            checked: state.network.nfc_enabled,
            action: HitAction::ToggleNfc,
        },
        RowSpec::Switch {
            title: "Quick Share",
            summary: Some("Share nearby".to_string()),
            checked: state.quick_share_enabled,
            action: HitAction::ToggleQuickShare,
        },
    ];
    for dev in &state.network.bt_devices {
        rows.push(RowSpec::Plain {
            title: dev.name.as_str(),
            summary: Some(if dev.connected {
                "Connected".to_string()
            } else {
                "Saved".to_string()
            }),
            action: HitAction::OpenSystemSettings("android.settings.BLUETOOTH_SETTINGS"),
        });
    }
    render_group(canvas, x, y, w, clip, settings, &rows, sp, hits, ripples)
}

#[allow(clippy::too_many_arguments)]
fn render_apps(
    canvas: &mut Canvas,
    x: f32,
    mut y: f32,
    w: f32,
    clip: Rect,
    state: &SystemState,
    settings: &SettingsState,
    viewport: &AppViewportState,
    sp: &SettingsPalette,
    hits: &mut Vec<HitRegion>,
    ripples: &mut Vec<RippleTarget>,
) -> f32 {
    y = draw_section_header(canvas, x, y, w, "App management", sp);
    let prof = viewport.active_profile();
    let rows = [
        RowSpec::Plain {
            title: "All apps",
            summary: Some(format!("{} installed apps", state.apps.len())),
            action: HitAction::OpenAppDrawer,
        },
        RowSpec::Switch {
            title: "Force dark in apps",
            summary: None,
            checked: prof.force_dark,
            action: HitAction::ViewportToggleForceDark,
        },
        RowSpec::Switch {
            title: "Monochrome focus",
            summary: None,
            checked: prof.mono_focus,
            action: HitAction::ViewportToggleMonoFocus,
        },
    ];
    render_group(canvas, x, y, w, clip, settings, &rows, sp, hits, ripples)
}

#[allow(clippy::too_many_arguments)]
fn render_notifications(
    canvas: &mut Canvas,
    x: f32,
    mut y: f32,
    w: f32,
    clip: Rect,
    state: &SystemState,
    settings: &SettingsState,
    sp: &SettingsPalette,
    hits: &mut Vec<HitRegion>,
    ripples: &mut Vec<RippleTarget>,
) -> f32 {
    y = draw_section_header(canvas, x, y, w, "Notifications", sp);
    let mut rows = vec![
        RowSpec::Plain {
            title: "Notification history",
            summary: Some(format!(
                "{} active notifications",
                state.notifications.len()
            )),
            action: HitAction::OpenNotifHistory,
        },
        RowSpec::Plain {
            title: "Clear all notifications",
            summary: None,
            action: HitAction::ClearNotifications,
        },
    ];
    if state.hw_caps.dimmed_led_pulse {
        rows.push(RowSpec::Switch {
            title: "Dimmed LED pulse (aurad)",
            summary: Some(format!(
                "{}% intensity",
                state.sensors_hw.notif_led_strength_pct
            )),
            checked: state.sensors_hw.notif_led_pulse,
            action: HitAction::ToggleNotifLedPulse,
        });
    }
    render_group(canvas, x, y, w, clip, settings, &rows, sp, hits, ripples)
}

#[allow(clippy::too_many_arguments)]
fn render_sound(
    canvas: &mut Canvas,
    x: f32,
    mut y: f32,
    w: f32,
    clip: Rect,
    config: &ShellConfig,
    state: &SystemState,
    settings: &SettingsState,
    sp: &SettingsPalette,
    hits: &mut Vec<HitRegion>,
    ripples: &mut Vec<RippleTarget>,
) -> f32 {
    y = draw_section_header(canvas, x, y, w, "Volume", sp);
    let media_v = settings.volume_overrides[0].unwrap_or(state.audio.media_volume);
    let call_v = settings.volume_overrides[1].unwrap_or(state.audio.call_volume);
    let ring_v = settings.volume_overrides[2].unwrap_or(state.audio.ring_volume);
    let alarm_v = settings.volume_overrides[3].unwrap_or(state.audio.alarm_volume);
    let vol_rows = [
        RowSpec::Slider {
            title: "Media volume",
            value_label: format!("{}%", (media_v * 100.0).round() as u32),
            fraction: media_v,
            action: HitAction::VolumeMixerDrag(0),
        },
        RowSpec::Slider {
            title: "Call volume",
            value_label: format!("{}%", (call_v * 100.0).round() as u32),
            fraction: call_v,
            action: HitAction::VolumeMixerDrag(1),
        },
        RowSpec::Slider {
            title: "Ring volume",
            value_label: format!("{}%", (ring_v * 100.0).round() as u32),
            fraction: ring_v,
            action: HitAction::VolumeMixerDrag(2),
        },
        RowSpec::Slider {
            title: "Alarm volume",
            value_label: format!("{}%", (alarm_v * 100.0).round() as u32),
            fraction: alarm_v,
            action: HitAction::VolumeMixerDrag(3),
        },
    ];
    y = render_group(
        canvas, x, y, w, clip, settings, &vol_rows, sp, hits, ripples,
    );

    y = draw_section_header(canvas, x, y, w, "Audio & haptics", sp);
    let mut rows = vec![
        RowSpec::Plain {
            title: "Ringer mode",
            summary: Some(state.audio.ringer_mode.label().to_string()),
            action: HitAction::VolumeCycleRinger,
        },
        RowSpec::Switch {
            title: "Live Caption",
            summary: None,
            checked: state.audio.live_caption_enabled,
            action: HitAction::VolumeToggleLiveCaption,
        },
        RowSpec::Plain {
            title: "Sound profile",
            summary: Some(config.sound_profile.label().to_string()),
            action: HitAction::CycleSoundProfile,
        },
    ];
    if state.hw_caps.spatial_audio {
        rows.push(RowSpec::Switch {
            title: "Spatial Audio",
            summary: None,
            checked: state.audio_pro.spatial_audio,
            action: HitAction::ToggleSpatialAudio,
        });
    }
    if state.hw_caps.head_tracking {
        rows.push(RowSpec::Switch {
            title: "Head tracking",
            summary: None,
            checked: state.audio_pro.head_tracking,
            action: HitAction::ToggleHeadTracking,
        });
    }
    if state.hw_caps.usb_dac_connected {
        rows.push(RowSpec::Switch {
            title: "USB-DAC bit-perfect",
            summary: None,
            checked: state.audio_pro.usb_dac_bit_perfect,
            action: HitAction::ToggleUsbDacBitPerfect,
        });
    }
    rows.push(RowSpec::Plain {
        title: "Bluetooth audio codec",
        summary: Some(state.audio_pro.bt_codec.label().to_string()),
        action: HitAction::CycleBtCodec,
    });
    render_group(canvas, x, y, w, clip, settings, &rows, sp, hits, ripples)
}

#[allow(clippy::too_many_arguments)]
fn render_modes(
    canvas: &mut Canvas,
    x: f32,
    mut y: f32,
    w: f32,
    clip: Rect,
    state: &SystemState,
    settings: &SettingsState,
    sp: &SettingsPalette,
    hits: &mut Vec<HitRegion>,
    ripples: &mut Vec<RippleTarget>,
) -> f32 {
    y = draw_section_header(canvas, x, y, w, "Modes", sp);
    let rows = [
        RowSpec::Switch {
            title: "Do Not Disturb",
            summary: Some("Mute interruptions".to_string()),
            checked: state.dnd_enabled,
            action: HitAction::ToggleDnd,
        },
        RowSpec::Plain {
            title: "Active mode",
            summary: Some(state.device_mode.label().to_string()),
            action: HitAction::CycleDeviceMode,
        },
    ];
    render_group(canvas, x, y, w, clip, settings, &rows, sp, hits, ripples)
}

#[allow(clippy::too_many_arguments)]
fn render_wallpaper_style(
    canvas: &mut Canvas,
    x: f32,
    mut y: f32,
    w: f32,
    clip: Rect,
    config: &ShellConfig,
    settings: &SettingsState,
    sp: &SettingsPalette,
    hits: &mut Vec<HitRegion>,
    ripples: &mut Vec<RippleTarget>,
) -> f32 {
    y = draw_section_header(canvas, x, y, w, "Theme", sp);
    let rows = [
        RowSpec::Switch {
            title: "Dark theme",
            summary: None,
            checked: config.theme.is_dark(),
            action: HitAction::ToggleDarkTheme,
        },
        RowSpec::Plain {
            title: "Color palette",
            summary: Some(config.theme.label().to_string()),
            action: HitAction::CycleTheme,
        },
        RowSpec::Plain {
            title: "Wallpaper preset",
            summary: Some("Warm Amber Feather".to_string()),
            action: HitAction::NextChapter,
        },
    ];
    render_group(canvas, x, y, w, clip, settings, &rows, sp, hits, ripples)
}

#[allow(clippy::too_many_arguments)]
fn render_battery(
    canvas: &mut Canvas,
    x: f32,
    mut y: f32,
    w: f32,
    clip: Rect,
    state: &SystemState,
    settings: &SettingsState,
    sp: &SettingsPalette,
    hits: &mut Vec<HitRegion>,
    ripples: &mut Vec<RippleTarget>,
) -> f32 {
    y = draw_section_header(canvas, x, y, w, "Battery status", sp);
    let core_rows = [
        RowSpec::Plain {
            title: "Battery level",
            summary: Some(format!(
                "{}% · {:.1} °C · {:.1} W",
                state.battery.percent, state.battery.temp_c, state.battery.wattage_w
            )),
            action: HitAction::NoOp,
        },
        RowSpec::Switch {
            title: "Battery Saver",
            summary: Some("Limit background activity".to_string()),
            checked: state.battery_saver,
            action: HitAction::ToggleBatterySaver,
        },
    ];
    y = render_group(
        canvas, x, y, w, clip, settings, &core_rows, sp, hits, ripples,
    );

    // Strictly capability-gated `aurad` charging controls
    let mut hw_rows = Vec::new();
    if state.hw_caps.charge_limit {
        hw_rows.push(RowSpec::Plain {
            title: "Charge limit",
            summary: Some(format!(
                "Stop charging at {}%",
                state.power_hw.charge_limit_pct
            )),
            action: HitAction::CycleChargeLimit,
        });
    }
    if state.hw_caps.slow_charge {
        hw_rows.push(RowSpec::Switch {
            title: "Slow charge",
            summary: Some("Cooler overnight charging".to_string()),
            checked: state.power_hw.slow_charge,
            action: HitAction::ToggleSlowCharge,
        });
    }
    if state.hw_caps.bypass_charging {
        hw_rows.push(RowSpec::Switch {
            title: "Bypass charging",
            summary: Some("Power device directly from USB".to_string()),
            checked: state.power_hw.bypass_charging,
            action: HitAction::ToggleBypassCharging,
        });
    }
    if !hw_rows.is_empty() {
        hw_rows.push(RowSpec::Plain {
            title: "Performance profile",
            summary: Some(state.power_hw.perf_profile.label().to_string()),
            action: HitAction::CyclePerfProfile,
        });
        y = draw_section_header(canvas, x, y, w, "Battery hardware (aurad)", sp);
        y = render_group(canvas, x, y, w, clip, settings, &hw_rows, sp, hits, ripples);
    }
    y
}

#[allow(clippy::too_many_arguments)]
fn render_security(
    canvas: &mut Canvas,
    x: f32,
    mut y: f32,
    w: f32,
    clip: Rect,
    state: &SystemState,
    settings: &SettingsState,
    sp: &SettingsPalette,
    hits: &mut Vec<HitRegion>,
    ripples: &mut Vec<RippleTarget>,
) -> f32 {
    y = draw_section_header(canvas, x, y, w, "Device unlock & privacy", sp);
    let mut rows = vec![
        RowSpec::Plain {
            title: "Device unlock",
            summary: Some(format!("Credential: {:?}", state.keyguard.credential_type)),
            action: HitAction::OpenSystemSettings("android.settings.SECURITY_SETTINGS"),
        },
        RowSpec::Switch {
            title: "Location",
            summary: None,
            checked: state.location_enabled,
            action: HitAction::ToggleLocation,
        },
        RowSpec::Switch {
            title: "Camera access kill-switch",
            summary: None,
            checked: !state.telemetry.cam_kill_switch,
            action: HitAction::ToggleCamKillSwitch,
        },
        RowSpec::Switch {
            title: "Microphone access kill-switch",
            summary: None,
            checked: !state.telemetry.mic_kill_switch,
            action: HitAction::ToggleMicKillSwitch,
        },
    ];
    if state.hw_caps.xiaomi_touch {
        rows.push(RowSpec::Switch {
            title: "Screen-off fingerprint unlock (SOFOD)",
            summary: Some("Unlock with fingerprint while screen is off".to_string()),
            checked: state.touch_hw.sofod,
            action: HitAction::ToggleSofod,
        });
    }
    render_group(canvas, x, y, w, clip, settings, &rows, sp, hits, ripples)
}

#[allow(clippy::too_many_arguments)]
fn render_system(
    canvas: &mut Canvas,
    x: f32,
    mut y: f32,
    w: f32,
    clip: Rect,
    config: &ShellConfig,
    state: &SystemState,
    settings: &SettingsState,
    sp: &SettingsPalette,
    hits: &mut Vec<HitRegion>,
    ripples: &mut Vec<RippleTarget>,
) -> f32 {
    y = draw_section_header(canvas, x, y, w, "Gestures & system", sp);
    let mut rows = vec![
        RowSpec::Plain {
            title: "Navigation mode",
            summary: Some(match config.nav_mode {
                NavMode::FullGesture => "Gesture navigation".to_string(),
                NavMode::TwoButtonHybrid => "2-button navigation".to_string(),
            }),
            action: HitAction::ToggleNavMode,
        },
        RowSpec::Plain {
            title: "Storage",
            summary: Some("Internal storage & cleanup".to_string()),
            action: HitAction::OpenSystemSettings("android.settings.INTERNAL_STORAGE_SETTINGS"),
        },
        RowSpec::Plain {
            title: "About phone",
            summary: Some(state.build_label.clone()),
            action: HitAction::OpenSystemSettings("android.settings.DEVICE_INFO_SETTINGS"),
        },
    ];
    if state.hw_caps.back_tap {
        rows.push(RowSpec::Plain {
            title: "Quick Tap (2x)",
            summary: Some(state.sensors_hw.back_tap_2x.label().to_string()),
            action: HitAction::CycleBackTap2x,
        });
    }
    if state.hw_caps.flip_to_shhh {
        rows.push(RowSpec::Switch {
            title: "Flip to Shhh",
            summary: None,
            checked: state.sensors_hw.flip_to_shhh,
            action: HitAction::ToggleFlipToShhh,
        });
    }
    if state.hw_caps.pocket_guard {
        rows.push(RowSpec::Switch {
            title: "Pocket guard",
            summary: None,
            checked: state.sensors_hw.pocket_guard,
            action: HitAction::TogglePocketGuard,
        });
    }
    y = render_group(canvas, x, y, w, clip, settings, &rows, sp, hits, ripples);

    y = draw_section_header(canvas, x, y, w, "Backup (dios-config.toml)", sp);
    let mut toml_rows = vec![
        RowSpec::Plain {
            title: "Export configuration",
            summary: settings.toml_status.clone(),
            action: HitAction::SettingsExportToml,
        },
        RowSpec::Plain {
            title: "Import configuration",
            summary: None,
            action: HitAction::SettingsImportToml,
        },
    ];
    if config.heritage_mode {
        toml_rows.push(RowSpec::Plain {
            title: "Modified settings",
            summary: Some("Review and reset overrides".to_string()),
            action: HitAction::SettingsToggleModified,
        });
    }
    render_group(
        canvas, x, y, w, clip, settings, &toml_rows, sp, hits, ripples,
    )
}
