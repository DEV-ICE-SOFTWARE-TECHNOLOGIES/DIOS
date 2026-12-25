//! Live system telemetry sampling for DIOS (`diosd`).

use std::path::Path;

use crate::probe::read_to_string_opt;
use crate::zram::is_zram_active;

/// Telemetry payload matching `dios-ipc::TelemetrySnapshot` JSON schema.
#[derive(Debug, Clone, PartialEq)]
pub struct TelemetrySnapshot {
    pub cpu_percent: f32,
    pub ram_used_mb: u32,
    pub ram_total_mb: u32,
    pub refresh_hz: u32,
    pub zram_enabled: bool,
}

impl TelemetrySnapshot {
    pub fn to_json(&self) -> String {
        format!(
            "{{\"cpu_percent\":{:.1},\"ram_used_mb\":{},\"ram_total_mb\":{},\"refresh_hz\":{},\"zram_enabled\":{}}}",
            self.cpu_percent,
            self.ram_used_mb,
            self.ram_total_mb,
            self.refresh_hz,
            self.zram_enabled
        )
    }
}

/// Delta sampler for `/proc/stat` aggregate CPU usage.
#[derive(Debug, Default, Clone)]
pub struct CpuSampler {
    prev_total: u64,
    prev_idle: u64,
}

impl CpuSampler {
    pub fn sample(&mut self, sysroot: &Path) -> f32 {
        let Some(stat) = read_to_string_opt(&sysroot.join("proc/stat")) else {
            return 0.0;
        };
        let Some((total, idle)) = parse_proc_stat_cpu(&stat) else {
            return 0.0;
        };
        if self.prev_total == 0 {
            self.prev_total = total;
            self.prev_idle = idle;
            return 0.0;
        }
        let delta_total = total.saturating_sub(self.prev_total);
        let delta_idle = idle.saturating_sub(self.prev_idle);
        self.prev_total = total;
        self.prev_idle = idle;

        if delta_total == 0 {
            return 0.0;
        }
        let busy = delta_total.saturating_sub(delta_idle);
        ((busy as f64 / delta_total as f64) * 100.0) as f32
    }
}

/// Parses aggregate `cpu ` line from `/proc/stat` into `(total, idle)`.
pub fn parse_proc_stat_cpu(stat: &str) -> Option<(u64, u64)> {
    let line = stat.lines().find(|l| l.starts_with("cpu "))?;
    let mut nums = line
        .split_whitespace()
        .skip(1)
        .filter_map(|tok| tok.parse::<u64>().ok());

    let user = nums.next()?;
    let nice = nums.next()?;
    let system = nums.next()?;
    let idle = nums.next()?;
    let iowait = nums.next().unwrap_or(0);
    let irq = nums.next().unwrap_or(0);
    let softirq = nums.next().unwrap_or(0);
    let steal = nums.next().unwrap_or(0);

    let idle_all = idle.saturating_add(iowait);
    let total = user
        .saturating_add(nice)
        .saturating_add(system)
        .saturating_add(idle_all)
        .saturating_add(irq)
        .saturating_add(softirq)
        .saturating_add(steal);
    Some((total, idle_all))
}

/// Parses `(ram_used_mb, ram_total_mb)` from `/proc/meminfo`.
pub fn parse_mem_usage_mb(meminfo: &str) -> (u32, u32) {
    let mut total_kb = 0u64;
    let mut avail_kb = 0u64;

    for line in meminfo.lines() {
        if let Some(rest) = line.strip_prefix("MemTotal:") {
            if let Some(v) = rest.split_whitespace().next().and_then(|s| s.parse().ok()) {
                total_kb = v;
            }
        } else if let Some(rest) = line.strip_prefix("MemAvailable:") {
            if let Some(v) = rest.split_whitespace().next().and_then(|s| s.parse().ok()) {
                avail_kb = v;
            }
        }
    }

    let used_kb = total_kb.saturating_sub(avail_kb);
    ((used_kb / 1024) as u32, (total_kb / 1024) as u32)
}

/// Collects a complete `TelemetrySnapshot` from `sysroot`.
pub fn collect_telemetry(
    sysroot: &Path,
    sampler: &mut CpuSampler,
    refresh_hz: u32,
) -> TelemetrySnapshot {
    let cpu_percent = sampler.sample(sysroot);
    let (ram_used_mb, ram_total_mb) = read_to_string_opt(&sysroot.join("proc/meminfo"))
        .as_deref()
        .map(parse_mem_usage_mb)
        .unwrap_or((0, 0));
    let zram_enabled = is_zram_active(sysroot);

    TelemetrySnapshot {
        cpu_percent,
        ram_used_mb,
        ram_total_mb,
        refresh_hz,
        zram_enabled,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_stat_and_mem_usage() {
        let stat = "cpu  100 0 50 850 0 0 0 0\n";
        assert_eq!(parse_proc_stat_cpu(stat), Some((1000, 850)));

        let mem = "MemTotal:       8192000 kB\nMemAvailable:   2048000 kB\n";
        assert_eq!(parse_mem_usage_mb(mem), (6000, 8000));
    }
}
