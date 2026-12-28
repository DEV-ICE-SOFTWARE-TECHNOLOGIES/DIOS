//! Length-prefixed JSON IPC server for DIOS (`diosd`), compatible with `dios-ipc`.

use std::fs;
use std::io::{Read, Write};
use std::os::unix::io::FromRawFd;
use std::os::unix::net::{UnixListener, UnixStream};
use std::path::Path;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::{Arc, Mutex};
use std::thread;

use crate::display::apply_refresh_rate;
use crate::hw::{
    apply_bypass_charging, apply_charge_limit, apply_dc_dimming, apply_led_pulse,
    apply_slow_charge, compute_color_matrix_4x4, HwCapabilities, HwControlState,
};
use crate::probe::{escape_json, HardwareProfile};
use crate::telemetry::{collect_telemetry, CpuSampler};
use crate::touch::{set_touch_feature, TouchFeature};

pub const MAX_FRAME_BYTES: usize = 1024 * 1024;

/// Shared daemon state for IPC handlers.
pub struct DaemonContext {
    pub sysroot: std::path::PathBuf,
    pub profile: HardwareProfile,
    pub hw_caps: HwCapabilities,
    pub hw_state: Mutex<HwControlState>,
    pub refresh_hz: AtomicU32,
    pub sampler: Mutex<CpuSampler>,
    pub dry_run: bool,
}

/// Encodes a payload with a 4-byte big-endian length prefix.
pub fn encode_frame(payload: &[u8]) -> Option<Vec<u8>> {
    if payload.len() > MAX_FRAME_BYTES {
        return None;
    }
    let len = payload.len() as u32;
    let mut out = Vec::with_capacity(4 + payload.len());
    out.extend_from_slice(&len.to_be_bytes());
    out.extend_from_slice(payload);
    Some(out)
}

/// Reads a single length-prefixed frame from `stream`.
pub fn read_frame(stream: &mut UnixStream) -> Option<String> {
    let mut len_buf = [0u8; 4];
    stream.read_exact(&mut len_buf).ok()?;
    let len = u32::from_be_bytes(len_buf) as usize;
    if len == 0 || len > MAX_FRAME_BYTES {
        return None;
    }
    let mut body = vec![0u8; len];
    stream.read_exact(&mut body).ok()?;
    String::from_utf8(body).ok()
}

/// Handles a single JSON command string and returns a JSON response string.
pub fn handle_request(raw: &str, ctx: &DaemonContext) -> String {
    let trimmed = raw.trim();
    if trimmed.contains("GetTelemetry") {
        let hz = ctx.refresh_hz.load(Ordering::Relaxed);
        let mut guard = match ctx.sampler.lock() {
            Ok(g) => g,
            Err(poisoned) => poisoned.into_inner(),
        };
        let snap = collect_telemetry(&ctx.sysroot, &mut guard, hz);
        return format!("{{\"type\":\"Telemetry\",\"data\":{}}}", snap.to_json());
    }

    if trimmed.contains("GetProfile") {
        return format!(
            "{{\"type\":\"Profile\",\"data\":{}}}",
            ctx.profile.to_json()
        );
    }

    if trimmed.contains("SetRefreshHz") {
        if let Some(hz) = extract_u32_field(trimmed, "hz") {
            let clamped = hz.clamp(60, 240);
            ctx.refresh_hz.store(clamped, Ordering::Relaxed);
            let applied = apply_refresh_rate(clamped, ctx.dry_run);
            return format!("{{\"type\":\"RefreshHzSet\",\"hz\":{clamped},\"applied\":{applied}}}");
        }
        return String::from("{\"type\":\"Error\",\"message\":\"missing or invalid hz\"}");
    }

    if trimmed.contains("GetHwCapabilities") {
        return format!(
            "{{\"type\":\"HwCapabilities\",\"data\":{}}}",
            ctx.hw_caps.to_json()
        );
    }

    if trimmed.contains("GetHwState") {
        let guard = match ctx.hw_state.lock() {
            Ok(g) => g,
            Err(p) => p.into_inner(),
        };
        return format!("{{\"type\":\"HwState\",\"data\":{}}}", guard.to_json());
    }

    if trimmed.contains("SetChargeLimit") {
        let pct = extract_u32_field(trimmed, "percent")
            .unwrap_or(80)
            .clamp(50, 100) as u8;
        let mut guard = match ctx.hw_state.lock() {
            Ok(g) => g,
            Err(p) => p.into_inner(),
        };
        guard.charge_limit_pct = pct;
        let applied = apply_charge_limit(&ctx.sysroot, pct, ctx.dry_run);
        return format!("{{\"type\":\"ChargeLimitSet\",\"percent\":{pct},\"applied\":{applied}}}");
    }

    if trimmed.contains("SetBypassCharging") {
        let enabled = extract_bool_field(trimmed, "enabled").unwrap_or(false);
        let mut guard = match ctx.hw_state.lock() {
            Ok(g) => g,
            Err(p) => p.into_inner(),
        };
        guard.bypass_charging = enabled;
        let applied = apply_bypass_charging(&ctx.sysroot, enabled, ctx.dry_run);
        return format!(
            "{{\"type\":\"BypassChargingSet\",\"enabled\":{enabled},\"applied\":{applied}}}"
        );
    }

    if trimmed.contains("SetSlowCharge") {
        let enabled = extract_bool_field(trimmed, "enabled").unwrap_or(false);
        let mut guard = match ctx.hw_state.lock() {
            Ok(g) => g,
            Err(p) => p.into_inner(),
        };
        guard.slow_charge = enabled;
        let applied = apply_slow_charge(&ctx.sysroot, enabled, ctx.dry_run);
        return format!(
            "{{\"type\":\"SlowChargeSet\",\"enabled\":{enabled},\"applied\":{applied}}}"
        );
    }

    if trimmed.contains("SetDcDimming") {
        let enabled = extract_bool_field(trimmed, "enabled").unwrap_or(false);
        let mut guard = match ctx.hw_state.lock() {
            Ok(g) => g,
            Err(p) => p.into_inner(),
        };
        guard.dc_dimming = enabled;
        let applied = apply_dc_dimming(&ctx.sysroot, enabled, ctx.dry_run);
        return format!(
            "{{\"type\":\"DcDimmingSet\",\"enabled\":{enabled},\"applied\":{applied}}}"
        );
    }

    if trimmed.contains("SetDisplayProfile") {
        let profile = extract_str_field(trimmed, "profile").unwrap_or("DisplayP3");
        let mut guard = match ctx.hw_state.lock() {
            Ok(g) => g,
            Err(p) => p.into_inner(),
        };
        guard.color_profile = profile.to_string();
        return format!(
            "{{\"type\":\"DisplayProfileSet\",\"profile\":\"{}\",\"applied\":true}}",
            escape_json(&guard.color_profile)
        );
    }

    if trimmed.contains("SetColorCalibration") {
        let mut guard = match ctx.hw_state.lock() {
            Ok(g) => g,
            Err(p) => p.into_inner(),
        };
        if let Some(k) = extract_u32_field(trimmed, "kelvin") {
            guard.kelvin = k.clamp(3500, 7500);
        }
        if let Some(dim) = extract_bool_field(trimmed, "extra_dim") {
            guard.extra_dim = dim;
        }
        let mat = compute_color_matrix_4x4(
            guard.kelvin,
            guard.contrast,
            guard.saturation,
            guard.rgb_gain,
            guard.extra_dim,
        );
        return format!(
            "{{\"type\":\"ColorCalibrationSet\",\"kelvin\":{},\"extra_dim\":{},\"matrix_00\":{:.4}}}",
            guard.kelvin, guard.extra_dim, mat[0]
        );
    }

    if trimmed.contains("SetDeviceMode") {
        let mode = extract_str_field(trimmed, "mode").unwrap_or("Normal");
        let mut guard = match ctx.hw_state.lock() {
            Ok(g) => g,
            Err(p) => p.into_inner(),
        };
        guard.device_mode = mode.to_string();
        return format!(
            "{{\"type\":\"DeviceModeSet\",\"mode\":\"{}\"}}",
            escape_json(&guard.device_mode)
        );
    }

    if trimmed.contains("SetNotifLedPulse") {
        let enabled = extract_bool_field(trimmed, "enabled").unwrap_or(false);
        let strength = extract_u32_field(trimmed, "strength")
            .unwrap_or(3)
            .clamp(1, 5) as u8;
        let mut guard = match ctx.hw_state.lock() {
            Ok(g) => g,
            Err(p) => p.into_inner(),
        };
        guard.notif_led_pulse = enabled;
        guard.notif_led_strength_pct = strength;
        let applied = apply_led_pulse(&ctx.sysroot, enabled, strength, ctx.dry_run);
        return format!(
            "{{\"type\":\"NotifLedPulseSet\",\"enabled\":{enabled},\"strength\":{strength},\"applied\":{applied}}}"
        );
    }

    if trimmed.contains("SetPerfProfile") {
        let profile = extract_str_field(trimmed, "profile").unwrap_or("Balanced");
        let mut guard = match ctx.hw_state.lock() {
            Ok(g) => g,
            Err(p) => p.into_inner(),
        };
        guard.perf_profile = profile.to_string();
        return format!(
            "{{\"type\":\"PerfProfileSet\",\"profile\":\"{}\"}}",
            escape_json(&guard.perf_profile)
        );
    }

    if let Some((feature, resp_type)) = if trimmed.contains("SetDt2w") {
        Some((TouchFeature::Dt2w, "Dt2wSet"))
    } else if trimmed.contains("SetSt2w") {
        Some((TouchFeature::St2w, "St2wSet"))
    } else if trimmed.contains("SetSofod") {
        Some((TouchFeature::Sofod, "SofodSet"))
    } else if trimmed.contains("SetHtsr") {
        Some((TouchFeature::Htsr, "HtsrSet"))
    } else {
        None
    } {
        let enabled = extract_bool_field(trimmed, "enabled").unwrap_or(false);
        return apply_touch_cmd(ctx, feature, enabled, resp_type);
    }

    if trimmed.contains("SetTouchFeature") {
        let name = extract_str_field(trimmed, "feature").unwrap_or("");
        let Some(feature) = TouchFeature::from_name(name) else {
            return format!(
                "{{\"type\":\"Error\",\"message\":\"unknown touch feature: {}\"}}",
                escape_json(name)
            );
        };
        let enabled = extract_bool_field(trimmed, "enabled").unwrap_or(false);
        return apply_touch_cmd(ctx, feature, enabled, "TouchFeatureSet");
    }

    format!(
        "{{\"type\":\"Error\",\"message\":\"unknown command: {}\"}}",
        escape_json(trimmed)
    )
}

fn apply_touch_cmd(
    ctx: &DaemonContext,
    feature: TouchFeature,
    enabled: bool,
    resp_type: &str,
) -> String {
    let supported = ctx.hw_caps.xiaomi_touch;
    let applied = set_touch_feature(&ctx.sysroot, feature, enabled, ctx.dry_run);
    let mut guard = match ctx.hw_state.lock() {
        Ok(g) => g,
        Err(p) => p.into_inner(),
    };
    if supported {
        match feature {
            TouchFeature::Dt2w => guard.dt2w = enabled,
            TouchFeature::St2w => guard.st2w = enabled,
            TouchFeature::Sofod => guard.sofod = enabled,
            TouchFeature::Htsr => guard.htsr = enabled,
        }
    }
    format!(
        "{{\"type\":\"{resp_type}\",\"enabled\":{enabled},\"applied\":{applied},\"supported\":{supported}}}"
    )
}

fn extract_u32_field(json: &str, field: &str) -> Option<u32> {
    let needle = format!("\"{field}\"");
    let pos = json.find(&needle)?;
    let after_key = &json[pos + needle.len()..];
    let colon = after_key.find(':')?;
    let after_colon = after_key[colon + 1..].trim_start();
    let digits: String = after_colon
        .chars()
        .take_while(|c| c.is_ascii_digit())
        .collect();
    digits.parse().ok()
}

fn extract_bool_field(json: &str, field: &str) -> Option<bool> {
    let needle = format!("\"{field}\"");
    let pos = json.find(&needle)?;
    let after_key = &json[pos + needle.len()..];
    let colon = after_key.find(':')?;
    let after_colon = after_key[colon + 1..].trim_start();
    if after_colon.starts_with("true") {
        Some(true)
    } else if after_colon.starts_with("false") {
        Some(false)
    } else {
        None
    }
}

fn extract_str_field<'a>(json: &'a str, field: &str) -> Option<&'a str> {
    let needle = format!("\"{field}\"");
    let pos = json.find(&needle)?;
    let after_key = &json[pos + needle.len()..];
    let colon = after_key.find(':')?;
    let after_colon = after_key[colon + 1..].trim_start();
    let rest = after_colon.strip_prefix('"')?;
    let end = rest.find('"')?;
    Some(&rest[..end])
}

fn bind_listener(socket_path: &Path) -> Result<UnixListener, String> {
    if let Ok(fd_str) = std::env::var("ANDROID_SOCKET_diosd") {
        if let Ok(fd) = fd_str.trim().parse::<i32>() {
            if fd >= 0 {
                // SAFETY: `ANDROID_SOCKET_diosd` is an open listening socket fd inherited from Android `init`.
                let listener = unsafe { UnixListener::from_raw_fd(fd) };
                return Ok(listener);
            }
        }
    }

    if let Some(parent) = socket_path.parent() {
        let _ = fs::create_dir_all(parent);
    }
    if socket_path.exists() {
        let _ = fs::remove_file(socket_path);
    }
    UnixListener::bind(socket_path).map_err(|e| format!("bind {}: {e}", socket_path.display()))
}

/// Runs the blocking IPC accept loop until `running` becomes `false`.
pub fn run_ipc_server(socket_path: &Path, ctx: Arc<DaemonContext>, running: Arc<AtomicBool>) {
    let listener = match bind_listener(socket_path) {
        Ok(l) => l,
        Err(err) => {
            eprintln!("[diosd] IPC server unavailable: {err}");
            return;
        }
    };

    for stream_res in listener.incoming() {
        if !running.load(Ordering::Relaxed) {
            break;
        }
        if let Ok(mut stream) = stream_res {
            let ctx_ref = Arc::clone(&ctx);
            thread::spawn(move || {
                while let Some(req) = read_frame(&mut stream) {
                    let resp = handle_request(&req, &ctx_ref);
                    if let Some(frame) = encode_frame(resp.as_bytes()) {
                        if stream.write_all(&frame).is_err() {
                            break;
                        }
                    }
                }
            });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    fn mock_ctx() -> DaemonContext {
        let profile = HardwareProfile {
            cpu_cores: 8,
            ram_total_mb: 12000,
            hardware_name: String::from("Tensor"),
            zram_supported: true,
            max_refresh_hz: 120,
        };
        DaemonContext {
            sysroot: PathBuf::from("/nonexistent"),
            hw_caps: HwCapabilities::probe(Path::new("/nonexistent"), profile.max_refresh_hz),
            hw_state: Mutex::new(HwControlState::default()),
            profile,
            refresh_hz: AtomicU32::new(120),
            sampler: Mutex::new(CpuSampler::default()),
            dry_run: true,
        }
    }

    #[test]
    fn handles_ipc_commands_and_framing() {
        let ctx = mock_ctx();
        let prof = handle_request("{\"cmd\":\"GetProfile\"}", &ctx);
        assert!(prof.contains("\"cpu_cores\":8"));

        let tel = handle_request("{\"cmd\":\"GetTelemetry\"}", &ctx);
        assert!(tel.contains("\"refresh_hz\":120"));

        let set_hz = handle_request("{\"cmd\":\"SetRefreshHz\",\"hz\":90}", &ctx);
        assert!(set_hz.contains("\"hz\":90"));

        let caps = handle_request("{\"cmd\":\"GetHwCapabilities\"}", &ctx);
        assert!(caps.contains("\"max_refresh_hz\":120"));

        let limit = handle_request("{\"cmd\":\"SetChargeLimit\",\"percent\":80}", &ctx);
        assert!(limit.contains("\"percent\":80"));

        let bypass = handle_request("{\"cmd\":\"SetBypassCharging\",\"enabled\":true}", &ctx);
        assert!(bypass.contains("\"enabled\":true"));

        let cal = handle_request(
            "{\"cmd\":\"SetColorCalibration\",\"kelvin\":4500,\"extra_dim\":true}",
            &ctx,
        );
        assert!(cal.contains("\"kelvin\":4500"));

        let mode = handle_request("{\"cmd\":\"SetDeviceMode\",\"mode\":\"Gaming\"}", &ctx);
        assert!(mode.contains("\"mode\":\"Gaming\""));

        let dt2w = handle_request("{\"cmd\":\"SetDt2w\",\"enabled\":true}", &ctx);
        assert!(dt2w.contains("\"supported\":false") && dt2w.contains("\"applied\":false"));
        let st2w = handle_request("{\"cmd\":\"SetSt2w\",\"enabled\":true}", &ctx);
        assert!(st2w.contains("\"supported\":false") && st2w.contains("\"applied\":false"));
        let sofod = handle_request("{\"cmd\":\"SetSofod\",\"enabled\":true}", &ctx);
        assert!(sofod.contains("\"supported\":false") && sofod.contains("\"applied\":false"));
        let htsr = handle_request("{\"cmd\":\"SetHtsr\",\"enabled\":true}", &ctx);
        assert!(htsr.contains("\"supported\":false") && htsr.contains("\"applied\":false"));
        let generic = handle_request(
            "{\"cmd\":\"SetTouchFeature\",\"feature\":\"dt2w\",\"enabled\":true}",
            &ctx,
        );
        assert!(
            generic.contains("\"type\":\"TouchFeatureSet\"")
                && generic.contains("\"supported\":false")
        );

        let frame = encode_frame(prof.as_bytes()).expect("encode frame");
        assert_eq!(frame.len(), 4 + prof.len());
    }
}
