//! `evdev` hardware key watcher for DIOS (`diosd`) — Power double-click -> Secure Camera.

use std::fs::{self, File};
use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::thread;
use std::time::Duration;

pub const EV_KEY: u16 = 1;
pub const KEY_POWER: u16 = 116;
pub const KEY_PRESS: i32 = 1;

const DEBOUNCE_MS: u64 = 30;
const DOUBLE_PRESS_WINDOW_MS: u64 = 350;

/// Decoded 64-bit Linux `struct input_event` (24 bytes).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct InputEvent {
    pub timestamp_ms: u64,
    pub event_type: u16,
    pub code: u16,
    pub value: i32,
}

/// Actions emitted by the `evdev` shortcut state machine.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ShortcutAction {
    LaunchSecureCamera,
}

/// Parses a 24-byte little-endian `struct input_event`.
pub fn parse_input_event(buf: &[u8; 24]) -> InputEvent {
    let tv_sec = i64::from_le_bytes([
        buf[0], buf[1], buf[2], buf[3], buf[4], buf[5], buf[6], buf[7],
    ]);
    let tv_usec = i64::from_le_bytes([
        buf[8], buf[9], buf[10], buf[11], buf[12], buf[13], buf[14], buf[15],
    ]);
    let event_type = u16::from_le_bytes([buf[16], buf[17]]);
    let code = u16::from_le_bytes([buf[18], buf[19]]);
    let value = i32::from_le_bytes([buf[20], buf[21], buf[22], buf[23]]);

    let sec_ms = (tv_sec.max(0) as u64).saturating_mul(1000);
    let usec_ms = (tv_usec.max(0) as u64) / 1000;

    InputEvent {
        timestamp_ms: sec_ms.saturating_add(usec_ms),
        event_type,
        code,
        value,
    }
}

/// Pure double-press detector for `KEY_POWER`.
#[derive(Debug, Default)]
pub struct DoublePressDetector {
    last_press_ms: Option<u64>,
}

impl DoublePressDetector {
    pub fn process(&mut self, event: InputEvent) -> Option<ShortcutAction> {
        if event.event_type != EV_KEY || event.code != KEY_POWER || event.value != KEY_PRESS {
            return None;
        }

        if let Some(prev) = self.last_press_ms {
            let delta = event.timestamp_ms.saturating_sub(prev);
            if delta < DEBOUNCE_MS {
                return None;
            }
            if delta <= DOUBLE_PRESS_WINDOW_MS {
                self.last_press_ms = None;
                return Some(ShortcutAction::LaunchSecureCamera);
            }
        }

        self.last_press_ms = Some(event.timestamp_ms);
        None
    }
}

/// Launches `ACTION_STILL_IMAGE_CAMERA_SECURE` via Android `am`.
pub fn trigger_secure_camera(dry_run: bool) {
    if dry_run {
        eprintln!("[diosd] dry-run: launch ACTION_STILL_IMAGE_CAMERA_SECURE");
        return;
    }
    let _ = Command::new("/system/bin/am")
        .args([
            "start",
            "-a",
            "android.media.action.STILL_IMAGE_CAMERA_SECURE",
            "--activity-single-top",
        ])
        .status();
}

/// Discovers readable `/dev/input/event*` devices under `sysroot`.
pub fn discover_input_devices(sysroot: &Path) -> Vec<PathBuf> {
    let input_dir = sysroot.join("dev/input");
    let entries = match fs::read_dir(&input_dir) {
        Ok(e) => e,
        Err(_) => return Vec::new(),
    };

    let mut paths = Vec::new();
    for entry in entries.flatten() {
        let name = entry.file_name();
        if name.to_string_lossy().starts_with("event") {
            let path = entry.path();
            if File::open(&path).is_ok() {
                paths.push(path);
            }
        }
    }
    paths.sort();
    paths
}

/// Spawns watcher threads for readable `/dev/input/event*` nodes.
/// Exits gracefully if no readable input devices are present.
pub fn spawn_evdev_watchers(sysroot: &Path, running: Arc<AtomicBool>, dry_run: bool) {
    let devices = discover_input_devices(sysroot);
    if devices.is_empty() {
        eprintln!("[diosd] no readable /dev/input/event* nodes; evdev watcher inactive");
        return;
    }

    for dev_path in devices {
        let flag = Arc::clone(&running);
        thread::spawn(move || {
            let mut file = match File::open(&dev_path) {
                Ok(f) => f,
                Err(_) => return,
            };
            let mut detector = DoublePressDetector::default();
            let mut buf = [0u8; 24];

            while flag.load(Ordering::Relaxed) {
                match file.read_exact(&mut buf) {
                    Ok(()) => {
                        let ev = parse_input_event(&buf);
                        if detector.process(ev) == Some(ShortcutAction::LaunchSecureCamera) {
                            trigger_secure_camera(dry_run);
                        }
                    }
                    Err(err) if err.kind() == std::io::ErrorKind::Interrupted => continue,
                    Err(_) => {
                        thread::sleep(Duration::from_millis(200));
                        break;
                    }
                }
            }
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn encode_event(sec: i64, usec: i64, ev_type: u16, code: u16, value: i32) -> [u8; 24] {
        let mut buf = [0u8; 24];
        buf[0..8].copy_from_slice(&sec.to_le_bytes());
        buf[8..16].copy_from_slice(&usec.to_le_bytes());
        buf[16..18].copy_from_slice(&ev_type.to_le_bytes());
        buf[18..20].copy_from_slice(&code.to_le_bytes());
        buf[20..24].copy_from_slice(&value.to_le_bytes());
        buf
    }

    #[test]
    fn detects_power_double_press_within_window() {
        let mut detector = DoublePressDetector::default();
        let e1 = parse_input_event(&encode_event(10, 0, EV_KEY, KEY_POWER, KEY_PRESS));
        let e_bounce = parse_input_event(&encode_event(10, 10_000, EV_KEY, KEY_POWER, KEY_PRESS));
        let e2 = parse_input_event(&encode_event(10, 200_000, EV_KEY, KEY_POWER, KEY_PRESS));

        assert_eq!(detector.process(e1), None);
        assert_eq!(detector.process(e_bounce), None);
        assert_eq!(
            detector.process(e2),
            Some(ShortcutAction::LaunchSecureCamera)
        );
    }

    #[test]
    fn ignores_slow_second_press() {
        let mut detector = DoublePressDetector::default();
        let e1 = parse_input_event(&encode_event(10, 0, EV_KEY, KEY_POWER, KEY_PRESS));
        let e2 = parse_input_event(&encode_event(10, 600_000, EV_KEY, KEY_POWER, KEY_PRESS));

        assert_eq!(detector.process(e1), None);
        assert_eq!(detector.process(e2), None);
    }
}
