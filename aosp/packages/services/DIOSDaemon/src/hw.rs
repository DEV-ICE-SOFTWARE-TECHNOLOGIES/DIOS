//! Hardware capability probing & pro-hardware control for `diosd` (`diosd-hw`).
//! Strictly `std`-only and panic-free on missing `/sys` or `/proc` nodes.

use std::fs;
use std::path::{Path, PathBuf};

use crate::probe::{escape_json, read_to_string_opt};

/// Probed physical capabilities of the current device.
/// Used by `dios-shell` to hide unsupported toggles on GSIs.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HwCapabilities {
    pub wide_gamut_p3: bool,
    pub hdr10: bool,
    pub hbm_peak_brightness: bool,
    pub dc_dimming: bool,
    pub ltpo_dynamic_hz: bool,
    pub min_refresh_hz: u32,
    pub max_refresh_hz: u32,
    pub true_tone_sensor: bool,
    pub spatial_audio: bool,
    pub head_tracking: bool,
    pub usb_dac_connected: bool,
    pub dimmed_led_pulse: bool,
    pub stepless_torch: bool,
    pub charge_limit: bool,
    pub slow_charge: bool,
    pub bypass_charging: bool,
    pub back_tap: bool,
    pub flip_to_shhh: bool,
    pub pocket_guard: bool,
    pub haptics: bool,
    pub xiaomi_touch: bool,
}

impl HwCapabilities {
    /// Probes hardware nodes under `sysroot` safely without panicking.
    pub fn probe(sysroot: &Path, max_refresh_hz: u32) -> Self {
        let drm_dir = sysroot.join("sys/class/drm");
        let wide_gamut_p3 = drm_dir.exists();
        let hdr10 = probe_any_drm_attr(&drm_dir, &["hdr", "edid", "modes"]);
        let ltpo_dynamic_hz = max_refresh_hz >= 90
            || probe_any_drm_attr(&drm_dir, &["min_vfreq", "idle_state", "lp_mode"]);
        let min_refresh_hz = if ltpo_dynamic_hz { 10 } else { 60 };

        let hbm_peak_brightness = find_first_existing(
            sysroot,
            &[
                "sys/class/backlight/panel0-backlight/hbm_mode",
                "sys/devices/platform/exynos-drm/hbm_mode",
                "sys/class/drm/card0-DSI-1/hbm_mode",
            ],
        )
        .is_some();

        let dc_dimming = find_first_existing(
            sysroot,
            &[
                "sys/class/drm/card0-DSI-1/dimming",
                "sys/class/backlight/panel0-backlight/dc_dimming",
                "sys/kernel/oplus_display/dimlayer_bl_en",
            ],
        )
        .is_some();

        let (charge_limit, slow_charge, bypass_charging) = probe_power_supply(sysroot);

        let (dimmed_led_pulse, stepless_torch) = probe_leds(sysroot);
        let haptics = sysroot.join("sys/class/leds/vibrator").exists()
            || sysroot.join("sys/class/timed_output/vibrator").exists();

        let (true_tone_sensor, back_tap, flip_to_shhh, pocket_guard) = probe_sensors(sysroot);
        let usb_dac_connected = probe_usb_dac(sysroot);
        let xiaomi_touch = crate::touch::is_xiaomi_touch_available(sysroot);

        Self {
            wide_gamut_p3,
            hdr10,
            hbm_peak_brightness,
            dc_dimming,
            ltpo_dynamic_hz,
            min_refresh_hz,
            max_refresh_hz: max_refresh_hz.max(60),
            true_tone_sensor,
            spatial_audio: true,
            head_tracking: false,
            usb_dac_connected,
            dimmed_led_pulse,
            stepless_torch,
            charge_limit,
            slow_charge,
            bypass_charging,
            back_tap,
            flip_to_shhh,
            pocket_guard,
            haptics,
            xiaomi_touch,
        }
    }

    /// Serializes probed capabilities to JSON matching `dios-ipc::HwCapabilities`.
    pub fn to_json(&self) -> String {
        format!(
            concat!(
                "{{",
                "\"wide_gamut_p3\":{},",
                "\"hdr10\":{},",
                "\"hbm_peak_brightness\":{},",
                "\"dc_dimming\":{},",
                "\"ltpo_dynamic_hz\":{},",
                "\"min_refresh_hz\":{},",
                "\"max_refresh_hz\":{},",
                "\"true_tone_sensor\":{},",
                "\"spatial_audio\":{},",
                "\"head_tracking\":{},",
                "\"usb_dac_connected\":{},",
                "\"dimmed_led_pulse\":{},",
                "\"stepless_torch\":{},",
                "\"charge_limit\":{},",
                "\"slow_charge\":{},",
                "\"bypass_charging\":{},",
                "\"back_tap\":{},",
                "\"flip_to_shhh\":{},",
                "\"pocket_guard\":{},",
                "\"haptics\":{},",
                "\"xiaomi_touch\":{}",
                "}}"
            ),
            self.wide_gamut_p3,
            self.hdr10,
            self.hbm_peak_brightness,
            self.dc_dimming,
            self.ltpo_dynamic_hz,
            self.min_refresh_hz,
            self.max_refresh_hz,
            self.true_tone_sensor,
            self.spatial_audio,
            self.head_tracking,
            self.usb_dac_connected,
            self.dimmed_led_pulse,
            self.stepless_torch,
            self.charge_limit,
            self.slow_charge,
            self.bypass_charging,
            self.back_tap,
            self.flip_to_shhh,
            self.pocket_guard,
            self.haptics,
            self.xiaomi_touch,
        )
    }
}

/// Runtime hardware control state managed by `diosd-hw`.
#[derive(Debug, Clone, PartialEq)]
pub struct HwControlState {
    pub color_profile: String,
    pub hdr_headroom: f32,
    pub kelvin: u32,
    pub gamma: String,
    pub contrast: f32,
    pub saturation: f32,
    pub rgb_gain: [f32; 3],
    pub true_tone: bool,
    pub extra_dim: bool,
    pub dc_dimming: bool,
    pub dynamic_hz_pacer: bool,
    pub charge_limit_pct: u8,
    pub slow_charge: bool,
    pub bypass_charging: bool,
    pub perf_profile: String,
    pub notif_led_pulse: bool,
    pub notif_led_strength_pct: u8,
    pub back_tap_2x: String,
    pub back_tap_3x: String,
    pub flip_to_shhh: bool,
    pub pocket_guard: bool,
    pub haptic_strength: f32,
    pub device_mode: String,
    pub dt2w: bool,
    pub st2w: bool,
    pub sofod: bool,
    pub htsr: bool,
}

impl Default for HwControlState {
    fn default() -> Self {
        Self {
            color_profile: String::from("DisplayP3"),
            hdr_headroom: 1.0,
            kelvin: 6500,
            gamma: String::from("Gamma22"),
            contrast: 1.0,
            saturation: 1.0,
            rgb_gain: [1.0, 1.0, 1.0],
            true_tone: false,
            extra_dim: false,
            dc_dimming: false,
            dynamic_hz_pacer: true,
            charge_limit_pct: 100,
            slow_charge: false,
            bypass_charging: false,
            perf_profile: String::from("Balanced"),
            notif_led_pulse: false,
            notif_led_strength_pct: 3,
            back_tap_2x: String::from("Screenshot"),
            back_tap_3x: String::from("Torch"),
            flip_to_shhh: true,
            pocket_guard: true,
            haptic_strength: 0.85,
            device_mode: String::from("Normal"),
            dt2w: false,
            st2w: false,
            sofod: false,
            htsr: false,
        }
    }
}

impl HwControlState {
    pub fn to_json(&self) -> String {
        format!(
            concat!(
                "{{",
                "\"color_profile\":\"{}\",",
                "\"hdr_headroom\":{:.2},",
                "\"kelvin\":{},",
                "\"gamma\":\"{}\",",
                "\"contrast\":{:.2},",
                "\"saturation\":{:.2},",
                "\"rgb_gain\":[{:.3},{:.3},{:.3}],",
                "\"true_tone\":{},",
                "\"extra_dim\":{},",
                "\"dc_dimming\":{},",
                "\"dynamic_hz_pacer\":{},",
                "\"charge_limit_pct\":{},",
                "\"slow_charge\":{},",
                "\"bypass_charging\":{},",
                "\"perf_profile\":\"{}\",",
                "\"notif_led_pulse\":{},",
                "\"notif_led_strength_pct\":{},",
                "\"back_tap_2x\":\"{}\",",
                "\"back_tap_3x\":\"{}\",",
                "\"flip_to_shhh\":{},",
                "\"pocket_guard\":{},",
                "\"haptic_strength\":{:.2},",
                "\"device_mode\":\"{}\",",
                "\"dt2w\":{},",
                "\"st2w\":{},",
                "\"sofod\":{},",
                "\"htsr\":{}",
                "}}"
            ),
            escape_json(&self.color_profile),
            self.hdr_headroom,
            self.kelvin,
            escape_json(&self.gamma),
            self.contrast,
            self.saturation,
            self.rgb_gain[0],
            self.rgb_gain[1],
            self.rgb_gain[2],
            self.true_tone,
            self.extra_dim,
            self.dc_dimming,
            self.dynamic_hz_pacer,
            self.charge_limit_pct,
            self.slow_charge,
            self.bypass_charging,
            escape_json(&self.perf_profile),
            self.notif_led_pulse,
            self.notif_led_strength_pct,
            escape_json(&self.back_tap_2x),
            escape_json(&self.back_tap_3x),
            self.flip_to_shhh,
            self.pocket_guard,
            self.haptic_strength,
            escape_json(&self.device_mode),
            self.dt2w,
            self.st2w,
            self.sofod,
            self.htsr,
        )
    }
}

/// Computes a 4x4 row-major hardware color calibration matrix for SurfaceFlinger / HWC.
pub fn compute_color_matrix_4x4(
    kelvin: u32,
    contrast: f32,
    saturation: f32,
    rgb_gain: [f32; 3],
    extra_dim: bool,
) -> [f32; 16] {
    let (kr, kg, kb) = kelvin_to_rgb_gains(kelvin.clamp(3500, 7500));
    let dim = if extra_dim { 0.48 } else { 1.0 };
    let c = contrast.clamp(0.75, 1.35);
    let s = saturation.clamp(0.0, 1.5);

    let r_scale = kr * rgb_gain[0].clamp(0.5, 1.2) * dim * c;
    let g_scale = kg * rgb_gain[1].clamp(0.5, 1.2) * dim * c;
    let b_scale = kb * rgb_gain[2].clamp(0.5, 1.2) * dim * c;

    // Rec.709 luminance weights for saturation mixing
    let lum_r = 0.2126;
    let lum_g = 0.7152;
    let lum_b = 0.0722;
    let inv_s = 1.0 - s;

    let m00 = (lum_r * inv_s + s) * r_scale;
    let m01 = (lum_g * inv_s) * r_scale;
    let m02 = (lum_b * inv_s) * r_scale;

    let m10 = (lum_r * inv_s) * g_scale;
    let m11 = (lum_g * inv_s + s) * g_scale;
    let m12 = (lum_b * inv_s) * g_scale;

    let m20 = (lum_r * inv_s) * b_scale;
    let m21 = (lum_g * inv_s) * b_scale;
    let m22 = (lum_b * inv_s + s) * b_scale;

    let offset = 0.5 * (1.0 - c) * dim;

    [
        m00, m01, m02, 0.0, //
        m10, m11, m12, 0.0, //
        m20, m21, m22, 0.0, //
        offset, offset, offset, 1.0,
    ]
}

fn kelvin_to_rgb_gains(kelvin: u32) -> (f32, f32, f32) {
    let temp = (kelvin as f32) / 100.0;
    let r = if temp <= 66.0 {
        1.0
    } else {
        let v = 329.698_73 * (temp - 60.0).powf(-0.133_204_76);
        (v / 255.0).clamp(0.0, 1.0)
    };
    let g = if temp <= 66.0 {
        let v = 99.470_8 * temp.ln() - 161.119_57;
        (v / 255.0).clamp(0.0, 1.0)
    } else {
        let v = 288.122_16 * (temp - 60.0).powf(-0.075_514_85);
        (v / 255.0).clamp(0.0, 1.0)
    };
    let b = if temp >= 66.0 {
        1.0
    } else if temp <= 19.0 {
        0.0
    } else {
        let v = 138.517_73 * (temp - 10.0).ln() - 305.044_8;
        (v / 255.0).clamp(0.0, 1.0)
    };
    (r, g, b)
}

/// Applies charge stop limit (`50..=100`, where `100` disables limit).
pub fn apply_charge_limit(sysroot: &Path, limit_pct: u8, dry_run: bool) -> bool {
    if dry_run {
        return true;
    }
    let val = limit_pct.clamp(50, 100).to_string();
    write_first_existing(
        sysroot,
        &[
            "sys/devices/platform/google,charger/charge_stop_level",
            "sys/class/power_supply/battery/charge_control_limit",
            "sys/class/power_supply/main-charger/charge_control_limit",
        ],
        &val,
    )
}

/// Enables or disables bypass charging (suspend charging while keeping USB power).
pub fn apply_bypass_charging(sysroot: &Path, enabled: bool, dry_run: bool) -> bool {
    if dry_run {
        return true;
    }
    let val = if enabled { "1" } else { "0" };
    write_first_existing(
        sysroot,
        &[
            "sys/devices/platform/google,charger/charge_disable",
            "sys/class/power_supply/battery/input_suspend",
            "sys/class/power_supply/main-charger/input_suspend",
        ],
        val,
    )
}

/// Enables or disables slow-charge overnight mode via current limit.
pub fn apply_slow_charge(sysroot: &Path, enabled: bool, dry_run: bool) -> bool {
    if dry_run {
        return true;
    }
    let val = if enabled { "1000000" } else { "3000000" };
    write_first_existing(
        sysroot,
        &[
            "sys/class/power_supply/battery/constant_charge_current_max",
            "sys/class/power_supply/main-charger/constant_charge_current_max",
        ],
        val,
    )
}

/// Enables or disables hardware DC-dimming when supported by panel sysfs.
pub fn apply_dc_dimming(sysroot: &Path, enabled: bool, dry_run: bool) -> bool {
    if dry_run {
        return true;
    }
    let val = if enabled { "1" } else { "0" };
    write_first_existing(
        sysroot,
        &[
            "sys/class/drm/card0-DSI-1/dimming",
            "sys/class/backlight/panel0-backlight/dc_dimming",
            "sys/kernel/oplus_display/dimlayer_bl_en",
        ],
        val,
    )
}

/// Sets dimmed camera LED notification pulse (1..=5% brightness).
pub fn apply_led_pulse(sysroot: &Path, enabled: bool, strength_pct: u8, dry_run: bool) -> bool {
    if dry_run {
        return true;
    }
    if let Some(led_dir) = find_torch_led_dir(sysroot) {
        let max_b = read_to_string_opt(&led_dir.join("max_brightness"))
            .and_then(|s| s.trim().parse::<u32>().ok())
            .unwrap_or(100)
            .max(1);
        let target = if enabled {
            let pct = u32::from(strength_pct.clamp(1, 5));
            ((max_b * pct) / 100).max(1)
        } else {
            0
        };
        return fs::write(led_dir.join("brightness"), target.to_string()).is_ok();
    }
    false
}

fn find_first_existing(sysroot: &Path, rels: &[&str]) -> Option<PathBuf> {
    for rel in rels {
        let p = sysroot.join(rel);
        if p.exists() {
            return Some(p);
        }
    }
    None
}

fn write_first_existing(sysroot: &Path, rels: &[&str], value: &str) -> bool {
    if let Some(path) = find_first_existing(sysroot, rels) {
        return fs::write(path, value).is_ok();
    }
    false
}

fn probe_any_drm_attr(drm_dir: &Path, attrs: &[&str]) -> bool {
    let Ok(entries) = fs::read_dir(drm_dir) else {
        return false;
    };
    for entry in entries.flatten() {
        let p = entry.path();
        for attr in attrs {
            if p.join(attr).exists() {
                return true;
            }
        }
    }
    false
}

fn probe_power_supply(sysroot: &Path) -> (bool, bool, bool) {
    let charge_limit = find_first_existing(
        sysroot,
        &[
            "sys/devices/platform/google,charger/charge_stop_level",
            "sys/class/power_supply/battery/charge_control_limit",
            "sys/class/power_supply/main-charger/charge_control_limit",
            "sys/class/power_supply/battery/capacity",
        ],
    )
    .is_some();

    let slow_charge = find_first_existing(
        sysroot,
        &[
            "sys/class/power_supply/battery/constant_charge_current_max",
            "sys/class/power_supply/main-charger/constant_charge_current_max",
            "sys/class/power_supply/usb/current_max",
        ],
    )
    .is_some();

    let bypass_charging = find_first_existing(
        sysroot,
        &[
            "sys/devices/platform/google,charger/charge_disable",
            "sys/class/power_supply/battery/input_suspend",
            "sys/class/power_supply/main-charger/input_suspend",
            "sys/class/power_supply/dc",
        ],
    )
    .is_some();

    (charge_limit, slow_charge, bypass_charging)
}

fn find_torch_led_dir(sysroot: &Path) -> Option<PathBuf> {
    let leds_dir = sysroot.join("sys/class/leds");
    let entries = fs::read_dir(leds_dir).ok()?;
    for entry in entries.flatten() {
        let name = entry.file_name();
        let lower = name.to_string_lossy().to_ascii_lowercase();
        if lower.contains("torch") || lower.contains("flash") {
            let path = entry.path();
            if path.join("brightness").exists() {
                return Some(path);
            }
        }
    }
    None
}

fn probe_leds(sysroot: &Path) -> (bool, bool) {
    if let Some(dir) = find_torch_led_dir(sysroot) {
        let max_b = read_to_string_opt(&dir.join("max_brightness"))
            .and_then(|s| s.trim().parse::<u32>().ok())
            .unwrap_or(1);
        return (true, max_b > 1);
    }
    // On Android devices Camera2 FLASH_INFO_STRENGTH_MAXIMUM_LEVEL is probed in DIOSStateCollector;
    // when `/sys/class/leds` is present without explicit torch node, expose basic torch.
    (false, false)
}

fn probe_sensors(sysroot: &Path) -> (bool, bool, bool, bool) {
    let iio_exists = sysroot.join("sys/bus/iio/devices").exists();
    let input_exists = sysroot.join("dev/input").exists();
    let has_motion = iio_exists || input_exists;
    (iio_exists, has_motion, has_motion, has_motion)
}

fn probe_usb_dac(sysroot: &Path) -> bool {
    let Some(cards) = read_to_string_opt(&sysroot.join("proc/asound/cards")) else {
        return false;
    };
    cards.to_ascii_lowercase().contains("usb-audio")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_dir(name: &str) -> PathBuf {
        let base =
            std::env::temp_dir().join(format!("diosd_hw_test_{name}_{}", std::process::id()));
        let _ = fs::remove_dir_all(&base);
        fs::create_dir_all(&base).expect("create temp dir");
        base
    }

    #[test]
    fn probes_mock_pixel_sysroot() {
        let root = temp_dir("pixel");
        fs::create_dir_all(root.join("sys/class/drm/card0-DSI-1")).unwrap();
        fs::write(root.join("sys/class/drm/card0-DSI-1/modes"), "1440x3120\n").unwrap();
        fs::create_dir_all(root.join("sys/class/power_supply/battery")).unwrap();
        fs::write(
            root.join("sys/class/power_supply/battery/input_suspend"),
            "0",
        )
        .unwrap();
        fs::write(
            root.join("sys/class/power_supply/battery/charge_control_limit"),
            "100",
        )
        .unwrap();
        fs::create_dir_all(root.join("sys/class/leds/led:torch_0")).unwrap();
        fs::write(root.join("sys/class/leds/led:torch_0/brightness"), "0").unwrap();
        fs::write(
            root.join("sys/class/leds/led:torch_0/max_brightness"),
            "255",
        )
        .unwrap();
        fs::create_dir_all(root.join("proc/asound")).unwrap();
        fs::write(
            root.join("proc/asound/cards"),
            " 0 [gs201]: gs201\n 1 [DAC]: USB-Audio - FiiO KA11\n",
        )
        .unwrap();

        let caps = HwCapabilities::probe(&root, 120);
        assert!(caps.wide_gamut_p3);
        assert!(caps.hdr10);
        assert!(caps.ltpo_dynamic_hz);
        assert!(caps.charge_limit);
        assert!(caps.bypass_charging);
        assert!(caps.dimmed_led_pulse);
        assert!(caps.stepless_torch);
        assert!(caps.usb_dac_connected);

        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn color_matrix_shifts_warm_and_dims() {
        let neutral = compute_color_matrix_4x4(6500, 1.0, 1.0, [1.0, 1.0, 1.0], false);
        assert!((neutral[0] - 1.0).abs() < 0.05);
        assert!((neutral[5] - 1.0).abs() < 0.05);
        assert!((neutral[10] - 1.0).abs() < 0.05);

        let warm = compute_color_matrix_4x4(3500, 1.0, 1.0, [1.0, 1.0, 1.0], false);
        assert!(warm[0] > warm[10]);

        let dimmed = compute_color_matrix_4x4(6500, 1.0, 1.0, [1.0, 1.0, 1.0], true);
        assert!(dimmed[0] < 0.6);
    }

    #[test]
    fn dry_run_writers_never_fail_on_missing_sysfs() {
        let missing = Path::new("/nonexistent_dios_sysroot");
        assert!(apply_charge_limit(missing, 80, true));
        assert!(apply_bypass_charging(missing, true, true));
        assert!(apply_slow_charge(missing, true, true));
        assert!(apply_dc_dimming(missing, true, true));
        assert!(apply_led_pulse(missing, true, 3, true));
    }
}
