//! Declarative `dios-config.toml` export & import (zero external dependencies).

use dios_ipc::{
    BackTapAction, BridgeCommand, BtAudioCodec, DeviceMode, DisplayColorProfile, GammaCurve,
    PerfProfile, SystemState,
};
use dios_tokens::{MotionMode, ThemeId};

use crate::ShellConfig;
use crate::layouts::NavMode;
use crate::sonic::SoundProfile;
use crate::viewport::AppViewportState;

/// Exports the complete DIOS UI, Display, Audio, Power, Sensor, Mode & Viewport
/// configuration into a human-readable `dios-config.toml` document.
pub fn export_dios_config_toml(
    config: &ShellConfig,
    state: &SystemState,
    viewport: &AppViewportState,
) -> String {
    let vp = viewport.active_profile();
    format!(
        concat!(
            "# DIOS Declarative Configuration (dios-config.toml)\n",
            "[ui]\n",
            "theme = \"{}\"\n",
            "motion_mode = \"{}\"\n",
            "nav_mode = \"{}\"\n",
            "honeycomb_portrait_bottom = {}\n",
            "sound_profile = \"{}\"\n",
            "touch_pointer_enabled = {}\n",
            "\n[display]\n",
            "color_profile = \"{}\"\n",
            "hdr_headroom = {:.2}\n",
            "kelvin = {}\n",
            "gamma = \"{}\"\n",
            "contrast = {:.2}\n",
            "saturation = {:.2}\n",
            "true_tone = {}\n",
            "extra_dim = {}\n",
            "dc_dimming = {}\n",
            "dynamic_hz_pacer = {}\n",
            "aod_enabled = {}\n",
            "screen_timeout_sec = {}\n",
            "refresh_hz = {}\n",
            "\n[audio]\n",
            "spatial_audio = {}\n",
            "head_tracking = {}\n",
            "bt_codec = \"{}\"\n",
            "usb_dac_bit_perfect = {}\n",
            "multi_audio_routing = {}\n",
            "\n[power]\n",
            "charge_limit_pct = {}\n",
            "slow_charge = {}\n",
            "bypass_charging = {}\n",
            "perf_profile = \"{}\"\n",
            "\n[sensors]\n",
            "notif_led_pulse = {}\n",
            "notif_led_strength_pct = {}\n",
            "back_tap_2x = \"{}\"\n",
            "back_tap_3x = \"{}\"\n",
            "flip_to_shhh = {}\n",
            "pocket_guard = {}\n",
            "haptic_strength = {:.2}\n",
            "\n[modes]\n",
            "device_mode = \"{}\"\n",
            "\n[viewport]\n",
            "active_force_dark = {}\n",
            "active_clip_zero_px = {}\n",
            "active_mono_focus = {}\n",
        ),
        theme_key(config.theme),
        match config.motion_mode {
            MotionMode::Expressive => "expressive",
            MotionMode::Reduced => "reduced",
        },
        match config.nav_mode {
            NavMode::TwoButtonHybrid => "two_button_hybrid",
            NavMode::FullGesture => "full_gestures",
        },
        config.honeycomb_portrait_bottom,
        match config.sound_profile {
            SoundProfile::IbmSonic => "ibm_sonic",
            SoundProfile::Minimal => "minimal",
            SoundProfile::Silent => "silent",
        },
        config.touch_pointer_enabled,
        state.display_pro.color_profile.label(),
        state.display_pro.hdr_headroom,
        state.display_pro.kelvin,
        state.display_pro.gamma.label(),
        state.display_pro.contrast,
        state.display_pro.saturation,
        state.display_pro.true_tone,
        state.display_pro.extra_dim,
        state.display_pro.dc_dimming,
        state.display_pro.dynamic_hz_pacer,
        state.display_pro.aod_enabled,
        state.display_pro.screen_timeout_sec,
        state.telemetry.refresh_hz,
        state.audio_pro.spatial_audio,
        state.audio_pro.head_tracking,
        state.audio_pro.bt_codec.label(),
        state.audio_pro.usb_dac_bit_perfect,
        state.audio_pro.multi_audio_routing,
        state.power_hw.charge_limit_pct,
        state.power_hw.slow_charge,
        state.power_hw.bypass_charging,
        state.power_hw.perf_profile.label(),
        state.sensors_hw.notif_led_pulse,
        state.sensors_hw.notif_led_strength_pct,
        state.sensors_hw.back_tap_2x.label(),
        state.sensors_hw.back_tap_3x.label(),
        state.sensors_hw.flip_to_shhh,
        state.sensors_hw.pocket_guard,
        state.sensors_hw.haptic_strength,
        state.device_mode.label(),
        vp.force_dark,
        vp.clip_zero_px,
        vp.mono_focus,
    )
}

/// Imports `dios-config.toml`, updating `ShellConfig` and `AppViewportState`
/// and returning `BridgeCommand`s to synchronize `DIOSBridge` / `diosd-hw`.
pub fn import_dios_config_toml(
    toml: &str,
    config: &mut ShellConfig,
    viewport: &mut AppViewportState,
) -> Result<Vec<BridgeCommand>, String> {
    let mut section = String::new();
    let mut cmds = Vec::new();
    let mut parsed_keys = 0usize;

    for (line_idx, raw_line) in toml.lines().enumerate() {
        let line = raw_line.split('#').next().unwrap_or("").trim();
        if line.is_empty() {
            continue;
        }
        if line.starts_with('[') && line.ends_with(']') {
            section = line[1..line.len() - 1].trim().to_ascii_lowercase();
            continue;
        }
        let Some((k, v)) = line.split_once('=') else {
            return Err(format!("invalid TOML syntax at line {}", line_idx + 1));
        };
        let key = k.trim();
        let val = trim_quotes(v.trim());
        parsed_keys += 1;

        match (section.as_str(), key) {
            ("ui", "theme") => {
                if let Some(t) = parse_theme(val) {
                    config.theme = t;
                }
            }
            ("ui", "motion_mode") => {
                config.motion_mode = if val.eq_ignore_ascii_case("reduced") {
                    MotionMode::Reduced
                } else {
                    MotionMode::Expressive
                };
            }
            ("ui", "nav_mode") => {
                config.nav_mode = if val.eq_ignore_ascii_case("full_gestures") {
                    NavMode::FullGesture
                } else {
                    NavMode::TwoButtonHybrid
                };
            }
            ("ui", "honeycomb_portrait_bottom") => {
                config.honeycomb_portrait_bottom = parse_bool(val)?;
            }
            ("ui", "sound_profile") => {
                config.sound_profile = match val.to_ascii_lowercase().as_str() {
                    "minimal" => SoundProfile::Minimal,
                    "silent" => SoundProfile::Silent,
                    _ => SoundProfile::IbmSonic,
                };
            }
            ("ui", "touch_pointer_enabled") => {
                config.touch_pointer_enabled = parse_bool(val)?;
            }
            ("display", "color_profile") => {
                if let Some(p) = parse_color_profile(val) {
                    cmds.push(BridgeCommand::SetDisplayColorProfile(p));
                }
            }
            ("display", "hdr_headroom") => {
                cmds.push(BridgeCommand::SetHdrHeadroom(parse_f32(val)?));
            }
            ("display", "kelvin") => {
                cmds.push(BridgeCommand::SetDisplayKelvin(parse_u32(val)?));
            }
            ("display", "gamma") => {
                if let Some(g) = parse_gamma(val) {
                    cmds.push(BridgeCommand::SetDisplayGamma(g));
                }
            }
            ("display", "contrast") => {
                cmds.push(BridgeCommand::SetDisplayContrast(parse_f32(val)?));
            }
            ("display", "saturation") => {
                cmds.push(BridgeCommand::SetDisplaySaturation(parse_f32(val)?));
            }
            ("display", "true_tone") => {
                cmds.push(BridgeCommand::SetTrueTone(parse_bool(val)?));
            }
            ("display", "extra_dim") => {
                cmds.push(BridgeCommand::SetExtraDim(parse_bool(val)?));
            }
            ("display", "dc_dimming") => {
                cmds.push(BridgeCommand::SetDcDimming(parse_bool(val)?));
            }
            ("display", "dynamic_hz_pacer") => {
                cmds.push(BridgeCommand::SetDynamicHzPacer(parse_bool(val)?));
            }
            ("display", "aod_enabled") => {
                cmds.push(BridgeCommand::SetAodEnabled(parse_bool(val)?));
            }
            ("display", "screen_timeout_sec") => {
                cmds.push(BridgeCommand::SetScreenTimeout(parse_u32(val)?));
            }
            ("display", "refresh_hz") => {
                cmds.push(BridgeCommand::SetRefreshRate(parse_u32(val)?));
            }
            ("audio", "spatial_audio") => {
                cmds.push(BridgeCommand::SetSpatialAudio(parse_bool(val)?));
            }
            ("audio", "head_tracking") => {
                cmds.push(BridgeCommand::SetHeadTracking(parse_bool(val)?));
            }
            ("audio", "bt_codec") => {
                if let Some(c) = parse_bt_codec(val) {
                    cmds.push(BridgeCommand::SetBtCodec(c));
                }
            }
            ("audio", "usb_dac_bit_perfect") => {
                cmds.push(BridgeCommand::SetUsbDacBitPerfect(parse_bool(val)?));
            }
            ("audio", "multi_audio_routing") => {
                cmds.push(BridgeCommand::SetMultiAudioRouting(parse_bool(val)?));
            }
            ("power", "charge_limit_pct") => {
                cmds.push(BridgeCommand::SetChargeLimit(parse_u32(val)? as u8));
            }
            ("power", "slow_charge") => {
                cmds.push(BridgeCommand::SetSlowCharge(parse_bool(val)?));
            }
            ("power", "bypass_charging") => {
                cmds.push(BridgeCommand::SetBypassCharging(parse_bool(val)?));
            }
            ("power", "perf_profile") => {
                if let Some(p) = parse_perf_profile(val) {
                    cmds.push(BridgeCommand::SetPerfProfile(p));
                }
            }
            ("sensors", "notif_led_pulse") => {
                cmds.push(BridgeCommand::SetNotifLedPulse(parse_bool(val)?));
            }
            ("sensors", "notif_led_strength_pct") => {
                cmds.push(BridgeCommand::SetNotifLedStrength(parse_u32(val)? as u8));
            }
            ("sensors", "back_tap_2x") => {
                if let Some(a) = parse_back_tap(val) {
                    cmds.push(BridgeCommand::SetBackTap2x(a));
                }
            }
            ("sensors", "back_tap_3x") => {
                if let Some(a) = parse_back_tap(val) {
                    cmds.push(BridgeCommand::SetBackTap3x(a));
                }
            }
            ("sensors", "flip_to_shhh") => {
                cmds.push(BridgeCommand::SetFlipToShhh(parse_bool(val)?));
            }
            ("sensors", "pocket_guard") => {
                cmds.push(BridgeCommand::SetPocketGuard(parse_bool(val)?));
            }
            ("sensors", "haptic_strength") => {
                cmds.push(BridgeCommand::SetHapticStrength(parse_f32(val)?));
            }
            ("modes", "device_mode") => {
                if let Some(m) = parse_device_mode(val) {
                    cmds.push(BridgeCommand::SetDeviceMode(m));
                }
            }
            ("viewport", "active_force_dark") => {
                viewport.profile_mut().force_dark = parse_bool(val)?;
            }
            ("viewport", "active_clip_zero_px") => {
                viewport.profile_mut().clip_zero_px = parse_bool(val)?;
            }
            ("viewport", "active_mono_focus") => {
                viewport.profile_mut().mono_focus = parse_bool(val)?;
            }
            _ => {}
        }
    }

    if parsed_keys == 0 {
        return Err(String::from("no configuration keys found in TOML"));
    }
    Ok(cmds)
}

fn trim_quotes(s: &str) -> &str {
    s.strip_prefix('"')
        .and_then(|rest| rest.strip_suffix('"'))
        .unwrap_or(s)
}

fn parse_bool(s: &str) -> Result<bool, String> {
    match s.to_ascii_lowercase().as_str() {
        "true" => Ok(true),
        "false" => Ok(false),
        _ => Err(format!("invalid bool: {s}")),
    }
}

fn parse_u32(s: &str) -> Result<u32, String> {
    s.parse::<u32>()
        .map_err(|_| format!("invalid integer: {s}"))
}

fn parse_f32(s: &str) -> Result<f32, String> {
    s.parse::<f32>().map_err(|_| format!("invalid float: {s}"))
}

fn theme_key(t: ThemeId) -> &'static str {
    match t {
        ThemeId::Gray100 => "gray_100",
        ThemeId::Gray90 => "gray_90",
        ThemeId::Gray10 => "gray_10",
        ThemeId::White => "white",
    }
}

fn parse_theme(s: &str) -> Option<ThemeId> {
    ThemeId::from_slug(s)
}

fn parse_color_profile(s: &str) -> Option<DisplayColorProfile> {
    match s.to_ascii_uppercase().as_str() {
        "SRGB REF" => Some(DisplayColorProfile::SrgbReference),
        "DISPLAY P3" => Some(DisplayColorProfile::DisplayP3),
        "SCRGB" => Some(DisplayColorProfile::ScRgb),
        "BT.2020" => Some(DisplayColorProfile::Bt2020),
        "HDR10" => Some(DisplayColorProfile::Hdr10),
        "HDR10+" => Some(DisplayColorProfile::Hdr10Plus),
        "HLG" => Some(DisplayColorProfile::Hlg),
        _ => None,
    }
}

fn parse_gamma(s: &str) -> Option<GammaCurve> {
    match s.to_ascii_uppercase().as_str() {
        "2.0" => Some(GammaCurve::Gamma20),
        "2.2" => Some(GammaCurve::Gamma22),
        "2.4" => Some(GammaCurve::Gamma24),
        "PQ" => Some(GammaCurve::Pq),
        _ => None,
    }
}

fn parse_bt_codec(s: &str) -> Option<BtAudioCodec> {
    match s.to_ascii_uppercase().as_str() {
        "AUTO" => Some(BtAudioCodec::Auto),
        "LDAC" => Some(BtAudioCodec::Ldac),
        "APTX ADAPTIVE" => Some(BtAudioCodec::AptxAdaptive),
        "APTX LOSSLESS" => Some(BtAudioCodec::AptxLossless),
        "LHDC" => Some(BtAudioCodec::Lhdc),
        "LC3 (LE)" => Some(BtAudioCodec::Lc3),
        _ => None,
    }
}

fn parse_perf_profile(s: &str) -> Option<PerfProfile> {
    match s.to_ascii_uppercase().as_str() {
        "EFFICIENCY" => Some(PerfProfile::Efficiency),
        "BALANCED" => Some(PerfProfile::Balanced),
        "PERFORMANCE" => Some(PerfProfile::Performance),
        _ => None,
    }
}

fn parse_back_tap(s: &str) -> Option<BackTapAction> {
    match s.to_ascii_uppercase().as_str() {
        "OFF" => Some(BackTapAction::None),
        "SCREENSHOT" => Some(BackTapAction::Screenshot),
        "TORCH" => Some(BackTapAction::Torch),
        "CARBON PIE" => Some(BackTapAction::CarbonPie),
        "CAMERA" => Some(BackTapAction::Camera),
        _ => None,
    }
}

fn parse_device_mode(s: &str) -> Option<DeviceMode> {
    match s.to_ascii_uppercase().as_str() {
        "NORMAL" => Some(DeviceMode::Normal),
        "DND" => Some(DeviceMode::Dnd),
        "BEDTIME" => Some(DeviceMode::Bedtime),
        "FOCUS" => Some(DeviceMode::Focus),
        "GAMING" => Some(DeviceMode::Gaming),
        "CINEMA" => Some(DeviceMode::Cinema),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use dios_ipc::{MockBackend, SystemBackend};

    #[test]
    fn toml_export_and_import_round_trip() {
        let cfg = ShellConfig {
            theme: ThemeId::Gray90,
            motion_mode: MotionMode::Reduced,
            ..ShellConfig::default()
        };
        let mut backend = MockBackend::new();
        backend.send(BridgeCommand::SetChargeLimit(80));
        backend.send(BridgeCommand::SetDisplayKelvin(4800));
        backend.send(BridgeCommand::SetDeviceMode(DeviceMode::Gaming));

        let mut vp = AppViewportState::default();
        vp.profile_mut().mono_focus = true;

        let toml = export_dios_config_toml(&cfg, backend.state(), &vp);
        assert!(toml.contains("theme = \"gray_90\""));
        assert!(toml.contains("charge_limit_pct = 80"));
        assert!(toml.contains("kelvin = 4800"));
        assert!(toml.contains("device_mode = \"GAMING\""));

        let mut cfg2 = ShellConfig::default();
        let mut vp2 = AppViewportState::default();
        let cmds = import_dios_config_toml(&toml, &mut cfg2, &mut vp2).expect("import toml");
        assert_eq!(cfg2.theme, ThemeId::Gray90);
        assert_eq!(cfg2.motion_mode, MotionMode::Reduced);
        assert!(vp2.active_profile().mono_focus);
        assert!(cmds.contains(&BridgeCommand::SetChargeLimit(80)));
        assert!(cmds.contains(&BridgeCommand::SetDisplayKelvin(4800)));
        assert!(cmds.contains(&BridgeCommand::SetDeviceMode(DeviceMode::Gaming)));
    }

    #[test]
    fn toml_import_rejects_invalid_lines() {
        let mut cfg = ShellConfig::default();
        let mut vp = AppViewportState::default();
        assert!(import_dios_config_toml("not_a_key_value_pair", &mut cfg, &mut vp).is_err());
        assert!(import_dios_config_toml("# comment only", &mut cfg, &mut vp).is_err());
    }
}
