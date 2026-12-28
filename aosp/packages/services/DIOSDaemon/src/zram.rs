//! ZRAM swap configuration for DIOS (`diosd`).

use std::fs;
use std::path::Path;
use std::process::Command;

use crate::probe::read_to_string_opt;

const ONE_GIB: u64 = 1024 * 1024 * 1024;
const EIGHT_GIB: u64 = 8 * ONE_GIB;

/// Outcome of ZRAM setup.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ZramReport {
    pub active: bool,
    pub size_bytes: u64,
    pub algorithm: String,
    pub detail: String,
}

/// Computes target ZRAM size as 50% of RAM, clamped to `[1 GiB, 8 GiB]`.
pub fn compute_zram_size_bytes(ram_total_mb: u32) -> u64 {
    let half_bytes = (u64::from(ram_total_mb) * 1024 * 1024) / 2;
    half_bytes.clamp(ONE_GIB, EIGHT_GIB)
}

/// Selects `lz4` if advertised in `comp_algorithm`, else `zstd`, otherwise `lzo-rle`.
pub fn select_algorithm(comp_algorithm_contents: Option<&str>) -> String {
    if let Some(content) = comp_algorithm_contents {
        let mut has_zstd = false;
        for tok in content.split_whitespace() {
            let clean = tok.trim_matches(|c| c == '[' || c == ']');
            if clean == "lz4" {
                return String::from("lz4");
            }
            if clean == "zstd" {
                has_zstd = true;
            }
        }
        if has_zstd {
            return String::from("zstd");
        }
    }
    String::from("lzo-rle")
}

/// Returns `true` if `zram0` is already listed in `/proc/swaps`.
pub fn is_zram_active(sysroot: &Path) -> bool {
    read_to_string_opt(&sysroot.join("proc/swaps"))
        .map(|s| s.lines().any(|line| line.contains("zram0")))
        .unwrap_or(false)
}

/// Configures and activates `/dev/block/zram0` unless already active or `--dry-run`.
pub fn configure_zram(sysroot: &Path, ram_total_mb: u32, dry_run: bool) -> ZramReport {
    let size_bytes = compute_zram_size_bytes(ram_total_mb);
    let zram_dir = sysroot.join("sys/block/zram0");

    if is_zram_active(sysroot) {
        return ZramReport {
            active: true,
            size_bytes,
            algorithm: String::from("active"),
            detail: String::from("zram0 already active"),
        };
    }

    if !zram_dir.exists() {
        return ZramReport {
            active: false,
            size_bytes,
            algorithm: String::from("none"),
            detail: String::from("sys/block/zram0 not present"),
        };
    }

    let comp_path = zram_dir.join("comp_algorithm");
    let comp_contents = read_to_string_opt(&comp_path);
    let algorithm = select_algorithm(comp_contents.as_deref());

    if dry_run {
        return ZramReport {
            active: false,
            size_bytes,
            algorithm,
            detail: String::from("dry-run: skipped zram write/mkswap/swapon"),
        };
    }

    if let Err(err) = fs::write(&comp_path, &algorithm) {
        return ZramReport {
            active: false,
            size_bytes,
            algorithm,
            detail: format!("comp_algorithm write failed: {err}"),
        };
    }

    let disksize_path = zram_dir.join("disksize");
    if let Err(err) = fs::write(&disksize_path, size_bytes.to_string()) {
        return ZramReport {
            active: false,
            size_bytes,
            algorithm,
            detail: format!("disksize write failed: {err}"),
        };
    }

    let dev_node = sysroot.join("dev/block/zram0");
    let dev_str = dev_node.to_string_lossy().to_string();

    let mkswap_ok = Command::new("/system/bin/mkswap")
        .arg(&dev_str)
        .status()
        .map(|s| s.success())
        .unwrap_or(false);
    if !mkswap_ok {
        return ZramReport {
            active: false,
            size_bytes,
            algorithm,
            detail: String::from("mkswap failed or unavailable"),
        };
    }

    let swapon_ok = Command::new("/system/bin/swapon")
        .args(["-p", "100", &dev_str])
        .status()
        .map(|s| s.success())
        .unwrap_or(false);

    ZramReport {
        active: swapon_ok,
        size_bytes,
        algorithm,
        detail: if swapon_ok {
            String::from("zram0 enabled")
        } else {
            String::from("swapon failed or unavailable")
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clamps_zram_size() {
        assert_eq!(compute_zram_size_bytes(512), ONE_GIB);
        assert_eq!(compute_zram_size_bytes(4096), 2 * ONE_GIB);
        assert_eq!(compute_zram_size_bytes(32768), EIGHT_GIB);
    }

    #[test]
    fn picks_lz4_then_zstd_then_lzo_rle() {
        assert_eq!(select_algorithm(Some("lzo [lzo-rle] lz4 zstd")), "lz4");
        assert_eq!(select_algorithm(Some("lzo [lzo-rle] zstd")), "zstd");
        assert_eq!(select_algorithm(Some("[lzo-rle] lzo")), "lzo-rle");
        assert_eq!(select_algorithm(None), "lzo-rle");
    }
}
