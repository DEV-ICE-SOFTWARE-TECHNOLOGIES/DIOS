//! DEPRECATED (fallback only when `WITH_AURA_ENGINE=false`; replaced by unified `aurad`).
//! DIOS System Daemon (`diosd`) — two-stage hardware probing, tuning, and IPC.

mod display;
mod evdev;
mod hw;
mod ipc;
mod probe;
mod sysctl;
mod telemetry;
mod touch;
mod zram;

use std::path::PathBuf;
use std::process::ExitCode;
use std::sync::atomic::{AtomicBool, AtomicU32};
use std::sync::{Arc, Mutex};

use crate::display::apply_refresh_rate;
use crate::evdev::spawn_evdev_watchers;
use crate::hw::{HwCapabilities, HwControlState};
use crate::ipc::{run_ipc_server, DaemonContext};
use crate::probe::HardwareProfile;
use crate::sysctl::apply_sysctls;
use crate::telemetry::CpuSampler;
use crate::zram::configure_zram;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Stage {
    Early,
    Daemon,
}

struct CliArgs {
    stage: Stage,
    dry_run: bool,
    probe_hw: bool,
    sysroot: PathBuf,
    socket_path: PathBuf,
    show_help: bool,
}

fn parse_args() -> Result<CliArgs, String> {
    let mut stage = Stage::Early;
    let mut dry_run = false;
    let mut probe_hw = false;
    let mut sysroot = PathBuf::from("/");
    let mut socket_path = PathBuf::from("/dev/socket/diosd");
    let mut show_help = false;

    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--stage=early" => stage = Stage::Early,
            "--stage=daemon" => stage = Stage::Daemon,
            "--dry-run" => dry_run = true,
            "--probe-hw" => probe_hw = true,
            "--help" | "-h" => show_help = true,
            "--sysroot" => {
                let val = args
                    .next()
                    .ok_or_else(|| String::from("--sysroot requires a path"))?;
                sysroot = PathBuf::from(val);
            }
            "--socket" => {
                let val = args
                    .next()
                    .ok_or_else(|| String::from("--socket requires a path"))?;
                socket_path = PathBuf::from(val);
            }
            other => return Err(format!("unknown argument: {other}")),
        }
    }

    Ok(CliArgs {
        stage,
        dry_run,
        probe_hw,
        sysroot,
        socket_path,
        show_help,
    })
}

fn print_usage() {
    println!(
        "diosd 0.1.0 (DIOS System Daemon)\n\
         Usage: diosd [--stage=early|--stage=daemon] [--probe-hw] [--dry-run] [--sysroot <path>] [--socket <path>]"
    );
}

fn main() -> ExitCode {
    let cli = match parse_args() {
        Ok(c) => c,
        Err(err) => {
            eprintln!("[diosd] error: {err}");
            print_usage();
            return ExitCode::from(2);
        }
    };

    if cli.show_help {
        print_usage();
        return ExitCode::SUCCESS;
    }

    let profile = HardwareProfile::probe(&cli.sysroot);
    let hw_caps = HwCapabilities::probe(&cli.sysroot, profile.max_refresh_hz);
    if cli.probe_hw {
        println!("{}", hw_caps.to_json());
        return ExitCode::SUCCESS;
    }
    eprintln!("[diosd] probed hardware: {}", profile.to_json());
    eprintln!("[diosd] probed capabilities: {}", hw_caps.to_json());

    match cli.stage {
        Stage::Early => {
            let zram_rep = configure_zram(&cli.sysroot, profile.ram_total_mb, cli.dry_run);
            let sysctl_rep = apply_sysctls(&cli.sysroot, cli.dry_run);
            let hz_ok = apply_refresh_rate(profile.max_refresh_hz, cli.dry_run);
            eprintln!(
                "[diosd] early stage complete: zram_active={} ({}) sysctl_applied={} sysctl_skipped={} refresh_hz={} (applied={})",
                zram_rep.active,
                zram_rep.detail,
                sysctl_rep.applied,
                sysctl_rep.skipped,
                profile.max_refresh_hz,
                hz_ok
            );
            ExitCode::SUCCESS
        }
        Stage::Daemon => {
            let running = Arc::new(AtomicBool::new(true));
            spawn_evdev_watchers(&cli.sysroot, Arc::clone(&running), cli.dry_run);

            let ctx = Arc::new(DaemonContext {
                sysroot: cli.sysroot,
                refresh_hz: AtomicU32::new(profile.max_refresh_hz),
                profile,
                hw_caps,
                hw_state: Mutex::new(HwControlState::default()),
                sampler: Mutex::new(CpuSampler::default()),
                dry_run: cli.dry_run,
            });
            run_ipc_server(&cli.socket_path, ctx, running);
            ExitCode::SUCCESS
        }
    }
}
