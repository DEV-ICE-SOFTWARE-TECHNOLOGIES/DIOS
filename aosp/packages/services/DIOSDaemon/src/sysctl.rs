//! Kernel sysctl tuning for DIOS (`diosd`).

use std::fs;
use std::path::Path;

use crate::probe::read_to_string_opt;

/// Summary of applied and skipped sysctl entries.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SysctlReport {
    pub applied: usize,
    pub skipped: usize,
}

const STATIC_SYSCTLS: &[(&str, &str)] = &[
    ("proc/sys/vm/swappiness", "100"),
    ("proc/sys/vm/page-cluster", "0"),
    ("proc/sys/vm/vfs_cache_pressure", "60"),
    ("proc/sys/vm/dirty_ratio", "15"),
    ("proc/sys/vm/dirty_background_ratio", "5"),
    ("proc/sys/net/core/default_qdisc", "fq_codel"),
];

/// Applies DIOS VM and network sysctl parameters safely.
pub fn apply_sysctls(sysroot: &Path, dry_run: bool) -> SysctlReport {
    let mut applied = 0usize;
    let mut skipped = 0usize;

    for (rel_path, value) in STATIC_SYSCTLS {
        let full = sysroot.join(rel_path);
        if write_sysctl(&full, value, dry_run) {
            applied += 1;
        } else {
            skipped += 1;
        }
    }

    let mglru_path = sysroot.join("sys/kernel/mm/lru_gen/enabled");
    if write_sysctl(&mglru_path, "7", dry_run) {
        applied += 1;
    } else {
        skipped += 1;
    }

    let avail_path = sysroot.join("proc/sys/net/ipv4/tcp_available_congestion_control");
    let bbr_supported = read_to_string_opt(&avail_path)
        .map(|s| s.split_whitespace().any(|tok| tok == "bbr"))
        .unwrap_or(false);

    if bbr_supported {
        let cc_path = sysroot.join("proc/sys/net/ipv4/tcp_congestion_control");
        if write_sysctl(&cc_path, "bbr", dry_run) {
            applied += 1;
        } else {
            skipped += 1;
        }
    } else {
        skipped += 1;
    }

    SysctlReport { applied, skipped }
}

fn write_sysctl(path: &Path, value: &str, dry_run: bool) -> bool {
    if !path.exists() {
        return false;
    }
    if dry_run {
        return true;
    }
    fs::write(path, value).is_ok()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{SystemTime, UNIX_EPOCH};

    #[test]
    fn applies_available_sysctls_in_mock_sysroot() {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0);
        let root = std::env::temp_dir().join(format!("diosd_sysctl_test_{nanos}"));
        let vm_dir = root.join("proc/sys/vm");
        let net_ipv4 = root.join("proc/sys/net/ipv4");
        let mglru_dir = root.join("sys/kernel/mm/lru_gen");
        fs::create_dir_all(&vm_dir).expect("create vm dir");
        fs::create_dir_all(&net_ipv4).expect("create net dir");
        fs::create_dir_all(&mglru_dir).expect("create mglru dir");
        fs::write(vm_dir.join("swappiness"), "60").expect("seed swappiness");
        fs::write(mglru_dir.join("enabled"), "0").expect("seed mglru");
        fs::write(
            net_ipv4.join("tcp_available_congestion_control"),
            "cubic bbr",
        )
        .expect("seed tcp avail");
        fs::write(net_ipv4.join("tcp_congestion_control"), "cubic").expect("seed tcp cc");

        let report = apply_sysctls(&root, false);
        assert_eq!(report.applied, 3);
        assert_eq!(
            fs::read_to_string(vm_dir.join("swappiness")).expect("read swappiness"),
            "100"
        );
        assert_eq!(
            fs::read_to_string(mglru_dir.join("enabled")).expect("read mglru"),
            "7"
        );
        assert_eq!(
            fs::read_to_string(net_ipv4.join("tcp_congestion_control")).expect("read cc"),
            "bbr"
        );

        let _ = fs::remove_dir_all(&root);
    }
}
