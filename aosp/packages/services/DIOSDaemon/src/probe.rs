//! Hardware probing for DIOS (`diosd`) using `/proc` and `/sys`.

use std::fs;
use std::path::Path;

/// Snapshot of probed hardware capabilities.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HardwareProfile {
    pub cpu_cores: usize,
    pub ram_total_mb: u32,
    pub hardware_name: String,
    pub zram_supported: bool,
    pub max_refresh_hz: u32,
}

impl HardwareProfile {
    /// Probes hardware capabilities from the given sysroot (normally `/`).
    pub fn probe(sysroot: &Path) -> Self {
        let meminfo = read_to_string_opt(&sysroot.join("proc/meminfo"));
        let cpuinfo = read_to_string_opt(&sysroot.join("proc/cpuinfo"));

        let ram_total_mb = meminfo.as_deref().and_then(parse_mem_total_mb).unwrap_or(0);
        let (cpu_cores, hardware_name) = cpuinfo
            .as_deref()
            .map(parse_cpuinfo)
            .unwrap_or_else(|| (1, String::from("Unknown")));
        let zram_supported = sysroot.join("sys/block/zram0").exists();
        let max_refresh_hz = crate::display::probe_max_refresh_hz(sysroot);

        Self {
            cpu_cores,
            ram_total_mb,
            hardware_name,
            zram_supported,
            max_refresh_hz,
        }
    }

    /// Serializes the hardware profile to a compact JSON object.
    pub fn to_json(&self) -> String {
        format!(
            "{{\"cpu_cores\":{},\"ram_total_mb\":{},\"hardware_name\":\"{}\",\"zram_supported\":{},\"max_refresh_hz\":{}}}",
            self.cpu_cores,
            self.ram_total_mb,
            escape_json(&self.hardware_name),
            self.zram_supported,
            self.max_refresh_hz
        )
    }
}

/// Reads a UTF-8 file, returning `None` on any I/O error.
pub fn read_to_string_opt(path: &Path) -> Option<String> {
    fs::read_to_string(path).ok()
}

/// Parses `MemTotal` from `/proc/meminfo` and returns MiB.
pub fn parse_mem_total_mb(meminfo: &str) -> Option<u32> {
    for line in meminfo.lines() {
        if let Some(rest) = line.strip_prefix("MemTotal:") {
            let kb: u64 = rest
                .split_whitespace()
                .next()
                .and_then(|v| v.parse().ok())?;
            return Some((kb / 1024) as u32);
        }
    }
    None
}

/// Parses CPU core count and hardware/model name from `/proc/cpuinfo`.
pub fn parse_cpuinfo(cpuinfo: &str) -> (usize, String) {
    let mut cores: usize = 0;
    let mut hw_name: Option<String> = None;

    for line in cpuinfo.lines() {
        if let Some((key, val)) = line.split_once(':') {
            let key = key.trim();
            let val = val.trim();
            if key == "processor" {
                cores += 1;
            } else if hw_name.is_none()
                && (key == "Hardware" || key == "model name" || key == "Model")
                && !val.is_empty()
            {
                hw_name = Some(val.to_string());
            }
        }
    }

    (
        cores.max(1),
        hw_name.unwrap_or_else(|| String::from("DIOS Generic ARM64")),
    )
}

/// Escapes a string for safe JSON embedding.
pub fn escape_json(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    for ch in input.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => {
                use std::fmt::Write as _;
                let _ = write!(out, "\\u{:04x}", c as u32);
            }
            c => out.push(c),
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_meminfo_and_cpuinfo() {
        let mem = "MemTotal:       12288000 kB\nMemFree:         2048000 kB\n";
        assert_eq!(parse_mem_total_mb(mem), Some(12000));

        let cpu = "processor\t: 0\nprocessor\t: 1\nHardware\t: Tensor G2\n";
        let (cores, name) = parse_cpuinfo(cpu);
        assert_eq!(cores, 2);
        assert_eq!(name, "Tensor G2");
    }

    #[test]
    fn escapes_json_strings() {
        assert_eq!(escape_json("a\"b\\c\n"), "a\\\"b\\\\c\\n");
    }
}
