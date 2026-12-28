//! Defensive Pure-Rust `xiaomi_touch` (`/dev/xiaomi-touch`) bridge for `diosd`.
//!
//! Strictly `std`-only and panic-free. Automatically probes for `/dev/xiaomi-touch`
//! and stays completely inactive on non-Xiaomi devices / GSIs.

use std::path::Path;

/// Verified `xiaomi_touch.ko` IOCTL command: `_IOWR('T', 0, CommonData)`.
/// `size_of::<CommonData>() == 0x408 (1032)`.
pub const XIAOMI_TOUCH_IOCTL_COMMON_DATA: u64 = 0xC408_5400;

/// Set current touch mode value command.
pub const TOUCH_CMD_SET_CUR_VALUE: u8 = 0;

/// Get current touch mode value command.
#[allow(dead_code)]
pub const TOUCH_CMD_GET_CUR_VALUE: u8 = 1;

/// ABI-matched payload for `/dev/xiaomi-touch` common-data ioctl (`0x408` bytes).
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct CommonData {
    pub touch_id: i8,
    pub cmd: u8,
    pub mode: u16,
    pub data_len: u16,
    pub _pad: u16,
    pub data_buf: [i32; 256],
}

const _: () = assert!(core::mem::size_of::<CommonData>() == 0x408);

impl CommonData {
    /// Constructs a `SET_CUR_VALUE` request carrying a single integer parameter.
    pub fn set_value(touch_id: i8, mode: u16, value: i32) -> Self {
        let mut data_buf = [0i32; 256];
        data_buf[0] = value;
        Self {
            touch_id,
            cmd: TOUCH_CMD_SET_CUR_VALUE,
            mode,
            data_len: 1,
            _pad: 0,
            data_buf,
        }
    }
}

/// Supported Xiaomi touch panel features exposed over `dios-ipc`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TouchFeature {
    /// Double-Tap-to-Wake (`Touch_Doubletap_Mode`).
    Dt2w,
    /// Single-Tap-to-Wake / AOD tap (`Touch_Aod_Enable`).
    St2w,
    /// Screen-Off Fingerprint-on-Display (`Touch_Fod_Enable`).
    Sofod,
    /// High Touch Sampling Rate (`Touch_Report_Rate`).
    Htsr,
}

impl TouchFeature {
    /// Verified `xiaomi_touch` mode identifier for this feature.
    pub fn mode_id(self) -> u16 {
        match self {
            TouchFeature::Dt2w => 14,
            TouchFeature::St2w => 11,
            TouchFeature::Sofod => 10,
            TouchFeature::Htsr => 9,
        }
    }

    /// Parses a feature name case-insensitively (`dt2w`, `st2w`, `sofod`, `htsr`).
    pub fn from_name(name: &str) -> Option<Self> {
        match name.trim().to_ascii_lowercase().as_str() {
            "dt2w" => Some(TouchFeature::Dt2w),
            "st2w" => Some(TouchFeature::St2w),
            "sofod" => Some(TouchFeature::Sofod),
            "htsr" => Some(TouchFeature::Htsr),
            _ => None,
        }
    }
}

/// Returns `true` only when `dev/xiaomi-touch` exists under `sysroot`.
/// Never opens the node during probing.
pub fn is_xiaomi_touch_available(sysroot: &Path) -> bool {
    sysroot.join("dev/xiaomi-touch").exists()
}

/// Writes a touch feature toggle via `/dev/xiaomi-touch` ioctl.
/// Returns `false` safely when the device is absent, unsupported, or refuses the ioctl.
pub fn set_touch_feature(
    sysroot: &Path,
    feature: TouchFeature,
    enabled: bool,
    dry_run: bool,
) -> bool {
    if !is_xiaomi_touch_available(sysroot) {
        return false;
    }
    if dry_run {
        return true;
    }
    apply_ioctl(sysroot, feature, enabled)
}

#[cfg(any(target_os = "linux", target_os = "android"))]
fn apply_ioctl(sysroot: &Path, feature: TouchFeature, enabled: bool) -> bool {
    use std::fs::OpenOptions;
    use std::os::unix::io::AsRawFd;

    extern "C" {
        fn ioctl(fd: core::ffi::c_int, request: core::ffi::c_ulong, ...) -> core::ffi::c_int;
    }

    let dev_path = sysroot.join("dev/xiaomi-touch");
    let Ok(file) = OpenOptions::new().read(true).write(true).open(&dev_path) else {
        return false;
    };

    let mut payload = CommonData::set_value(0, feature.mode_id(), i32::from(enabled));
    // SAFETY: `file` is a valid open fd to `/dev/xiaomi-touch` and `payload` is a
    // properly aligned, ABI-matched `CommonData` struct of size `0x408` bytes.
    let rc = unsafe {
        ioctl(
            file.as_raw_fd(),
            XIAOMI_TOUCH_IOCTL_COMMON_DATA as core::ffi::c_ulong,
            &mut payload as *mut CommonData,
        )
    };
    rc == 0
}

#[cfg(not(any(target_os = "linux", target_os = "android")))]
fn apply_ioctl(_sysroot: &Path, _feature: TouchFeature, _enabled: bool) -> bool {
    false
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use std::path::PathBuf;

    fn temp_sysroot(tag: &str) -> PathBuf {
        let dir =
            std::env::temp_dir().join(format!("diosd_touch_test_{tag}_{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).expect("create temp sysroot");
        dir
    }

    #[test]
    fn common_data_abi_layout_and_values() {
        assert_eq!(core::mem::size_of::<CommonData>(), 0x408);
        let d = CommonData::set_value(0, TouchFeature::Dt2w.mode_id(), 1);
        assert_eq!(d.touch_id, 0);
        assert_eq!(d.cmd, TOUCH_CMD_SET_CUR_VALUE);
        assert_eq!(d.mode, 14);
        assert_eq!(d.data_len, 1);
        assert_eq!(d.data_buf[0], 1);
        assert_eq!(d.data_buf[1], 0);
        assert_eq!(TouchFeature::St2w.mode_id(), 11);
        assert_eq!(TouchFeature::Sofod.mode_id(), 10);
        assert_eq!(TouchFeature::Htsr.mode_id(), 9);
        assert_eq!(TouchFeature::from_name("DT2W"), Some(TouchFeature::Dt2w));
        assert_eq!(TouchFeature::from_name("st2w"), Some(TouchFeature::St2w));
        assert_eq!(TouchFeature::from_name("SoFod"), Some(TouchFeature::Sofod));
        assert_eq!(TouchFeature::from_name("htsr"), Some(TouchFeature::Htsr));
        assert_eq!(TouchFeature::from_name("unknown"), None);
    }

    #[test]
    fn auto_probe_and_dry_run_gating() {
        let empty = temp_sysroot("empty");
        assert!(!is_xiaomi_touch_available(&empty));
        assert!(!set_touch_feature(&empty, TouchFeature::Dt2w, true, true));
        assert!(!set_touch_feature(&empty, TouchFeature::Htsr, true, false));
        let _ = fs::remove_dir_all(&empty);

        let present = temp_sysroot("present");
        let dev_dir = present.join("dev");
        fs::create_dir_all(&dev_dir).expect("create dev dir");
        fs::write(dev_dir.join("xiaomi-touch"), "").expect("seed mock node");
        assert!(is_xiaomi_touch_available(&present));
        assert!(set_touch_feature(&present, TouchFeature::Dt2w, true, true));
        assert!(set_touch_feature(&present, TouchFeature::St2w, false, true));
        assert!(set_touch_feature(&present, TouchFeature::Sofod, true, true));
        assert!(set_touch_feature(&present, TouchFeature::Htsr, true, true));
        let _ = fs::remove_dir_all(&present);
    }
}
