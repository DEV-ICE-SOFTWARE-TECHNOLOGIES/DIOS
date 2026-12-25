<p align="center">
  <img src="./DIOS.png" alt="DIOS Logo" width="220" />
</p>

# DIOS (AURA OS) — DevIce Operating System

**DIOS (AURA OS)** is a daily-driver Android OS for smartphones and tablets built on **Clean AOSP 17** (`android-17.0.0_r2`) paired with a **100% Pure-Rust system UI** (`wgpu`/Vulkan) — converged directly with [`DEV-ICE-SOFTWARE-TECHNOLOGIES/AURA`](https://github.com/DEV-ICE-SOFTWARE-TECHNOLOGIES/AURA) so Pure-Rust daemons (`aurad`/`diosd-core`), recovery (`aura-recovery`), files/OverlayFS/Cloud Backup (`aura-files`), and AVB Auto-OTA (`aura-avb`) are shared instead of duplicated.

## Parity-First 2-Stage Strategy

1. **Stage 1 — 1:1 Stock Pixel Android 17 in Pure Rust (*Active Focus*, Phases 1–2 / P0–P6):** Uncompromising 1:1 parity (`cheetah`, `1440×3120 @ 560dpi`) in `DIOS-UI` + `DIOSBridge` + `diosd` with WGSL SDFs, 120 Hz Dual-Kawase blur, Pure-Rust text shaping & emojis, and `DIOSFallbackThemeOverlay`.
2. **Stage 2 — Material X & Modular Android Heritage Engine (Phases 3–4):** Vibrant Android-11 & IBM Design palettes, 120 Hz AURA spring physics, IBM Sonic Brand audio/haptics, Android-11-Plus Settings, plus modular trait-based Android classics (Honeycomb bar, 2-Button Hybrid, Jelly Bean `GlowPad`, 3D Rolodex, WGSL Nexus live wallpapers).
3. **Phase 5 — AURA Subsystem Merge & `AVB Yellow` Lock:** Unified Pure-Rust OS with verified boot (`dm-verity`, `SELinux Enforcing`, `avb_custom_key`).

## Monofolder Structure

```text
DIOS/
├── DIOS.cfg                   # Default build config (override via gitignored local.cfg)
├── scripts/
│   ├── setup-env.sh           # Multi-host setup (Phase 0 target: --mode steamos-native)
│   ├── DIOS-build.sh          # CLI wrapper (init, sync, clean, build, package, deploy, dsu)
│   └── DIOS-build-apk.sh      # ~10s DIOSShell platform APK live-test loop
├── DIOS-UI/                   # Desktop-first Rust workspace (wgpu/WGSL, shell, widgets, IPC)
├── aosp/                      # Tracked DIOS AOSP modules (symlinked into aosp-src/)
│   ├── device/dios/gsi/       # Barebone AOSP product & overlays
│   ├── packages/services/     # DIOSBridge & DIOSDaemon (diosd)
│   └── packages/apps/         # DIOSShell
├── refs/                      # [gitignored] Local Pixel-17 firmware & ADB snapshot dumps
├── aosp-src/                  # [gitignored] Clean AOSP 17 checkout
└── .ccache/                   # [gitignored] Optional legacy cache (Phase 0 target: USE_CCACHE=0)
```

## Quick Start

### 1. Desktop-First Rust UI Simulator

```bash
cd DIOS-UI
cargo run -p dios-desktop
```

### 2. Build Environment Setup

Preview the detected host setup (`ubuntu-native` on Ubuntu 26.04 or `distrobox-host` on Arch/SteamOS):

```bash
./scripts/setup-env.sh --dry-run
./scripts/setup-env.sh
```

### 3. AOSP GSI Build & Packaging

```bash
./scripts/DIOS-build.sh init
./scripts/DIOS-build.sh sync
./scripts/DIOS-build.sh build
./scripts/DIOS-build.sh package
./scripts/DIOS-build.sh deploy
```

## License

Licensed under the [MIT License](./LICENSE).
