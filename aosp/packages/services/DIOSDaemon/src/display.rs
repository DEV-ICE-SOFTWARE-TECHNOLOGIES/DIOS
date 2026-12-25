//! Display refresh-rate probing and configuration for DIOS (`diosd`).

use std::fs;
use std::path::Path;
use std::process::Command;

use crate::probe::read_to_string_opt;

/// Probes the highest refresh rate (Hz) advertised under `sys/class/drm/*/modes`.
/// Falls back to `60` when DRM modes are unavailable.
pub fn probe_max_refresh_hz(sysroot: &Path) -> u32 {
    let drm_dir = sysroot.join("sys/class/drm");
    let entries = match fs::read_dir(&drm_dir) {
        Ok(e) => e,
        Err(_) => return 60,
    };

    let mut max_hz = 60u32;
    for entry in entries.flatten() {
        let modes_path = entry.path().join("modes");
        if let Some(contents) = read_to_string_opt(&modes_path) {
            for line in contents.lines() {
                if let Some(hz) = parse_mode_hz(line) {
                    if hz > max_hz {
                        max_hz = hz;
                    }
                }
            }
        }
    }
    max_hz
}

/// Parses `<W>x<H>@<Hz>` or `<W>x<H>p<Hz>` mode strings.
pub fn parse_mode_hz(line: &str) -> Option<u32> {
    let trimmed = line.trim();
    let hz_part = trimmed
        .split_once('@')
        .map(|(_, rhs)| rhs)
        .or_else(|| trimmed.split_once('p').map(|(_, rhs)| rhs))?;
    let digits: String = hz_part.chars().take_while(|c| c.is_ascii_digit()).collect();
    let hz: u32 = digits.parse().ok()?;
    if (30..=240).contains(&hz) {
        Some(hz)
    } else {
        None
    }
}

/// Applies peak/min refresh rate via Android's `settings` CLI (best-effort).
pub fn apply_refresh_rate(hz: u32, dry_run: bool) -> bool {
    let clamped = hz.clamp(60, 240);
    if dry_run {
        return true;
    }
    let val = format!("{clamped}.0");
    let peak_ok = Command::new("/system/bin/settings")
        .args(["put", "system", "peak_refresh_rate", &val])
        .status()
        .map(|s| s.success())
        .unwrap_or(false);
    let min_ok = Command::new("/system/bin/settings")
        .args(["put", "system", "min_refresh_rate", &val])
        .status()
        .map(|s| s.success())
        .unwrap_or(false);
    peak_ok && min_ok
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_drm_mode_frequencies() {
        assert_eq!(parse_mode_hz("1440x3120@120"), Some(120));
        assert_eq!(parse_mode_hz("1080x2400p90"), Some(90));
        assert_eq!(parse_mode_hz("1920x1080"), None);
    }
}
