<p align="center">
  <img src="./DIOS.png" alt="DIOS Logo" width="220" />
</p>

# DIOS (AURA OS) — DevIce Operating System

**DIOS (AURA OS)** is a daily-driver Android OS for smartphones and tablets built on **Clean AOSP 17** (`android-17.0.0_r2`) paired with a **100% Pure-Rust system UI** (`wgpu`/Vulkan) — converged directly with [`DEV-ICE-SOFTWARE-TECHNOLOGIES/AURA`](https://github.com/DEV-ICE-SOFTWARE-TECHNOLOGIES/AURA) under the **Engine-unter-OS** architecture: unified Pure-Rust daemon (`aurad`, IPC v2 with `SO_PEERCRED` + `SO_PEERSEC` role enforcement, replacing deprecated `diosd`), native recovery (`aura-recovery` via `overrides: ["recovery"]` for full ROM targets, `stock-hijack` via `DIOS-build.sh hijack-recovery` for GSIs), `/metadata/aura/theme.toml` sync, and unified `avb_custom_key` / AVB-Yellow contract (`BoardConfigAvb.mk`).

## Parity-First 2-Stage Strategy

1. **Stage 1 — 1:1 Stock Pixel Android 17 in Pure Rust (*Active Focus*, Phases 1–2 / P0–P6):** Uncompromising 1:1 parity (`cheetah`, `1440×3120 @ 560dpi`) in `DIOS-UI` + `DIOSBridge` + `aurad` (legacy `diosd` deprecated fallback) with WGSL SDFs, 120 Hz Dual-Kawase blur, Pure-Rust text shaping & emojis, and `DIOSFallbackThemeOverlay`.
2. **Stage 2 — Material X & Modular Android Heritage Engine (Phases 3–4):** Vibrant Android-11 & IBM Design palettes, 120 Hz AURA spring physics, IBM Sonic Brand audio/haptics, Android-11-Plus Settings, plus modular trait-based Android classics (Honeycomb bar, 2-Button Hybrid, Jelly Bean `GlowPad`, 3D Rolodex, WGSL Nexus live wallpapers).
3. **Phase 5 — AURA Subsystem Merge & `AVB Yellow` Lock:** Unified Pure-Rust OS with verified boot (`dm-verity`, `SELinux Enforcing`, `avb_custom_key`).

## Monorepo Structure

```text
DIOS/
├── DIOS.cfg                     # Central host/build configuration & default device
├── devices.toml                 # Declarative multi-device registry (single source of truth)
├── README.md                    # Overview, architecture tree & supported devices
├── .gitignore                   # Strict exclusions: aosp-src/, out/, refs/, blobs, keys
├── scripts/
│   ├── setup-env.sh             # Multi-host environment setup (MOTHERBASE default)
│   ├── DIOS-build.sh            # Data-driven multi-device build orchestrator (reads devices.toml)
│   ├── DIOS-build-apk.sh        # ~10s DIOSShell platform APK live-test loop
│   └── audit-monorepo.sh        # Automated zero-blob, Clean-AOSP, manifest & script hygiene gate
├── DIOS-UI/                     # Device-independent Pure-Rust UI workspace (wgpu/WGSL)
├── manifests/                   # Optional empty hook dir (0 external third-party repos)
├── aosp/                        # 1:1 AOSP tree overlay (staged generically into aosp-src/)
│   ├── packages/                # DIOSBridge (aurad IPC v2), DIOSShell, deprecated DIOSDaemon fallback
│   ├── vendor/dios/             # DIOS Core, aura/ Soong integration, BoardConfigAvb.mk, SEPolicy, fonts, RRO
│   └── device/dios/
│       ├── gsi/                 # Universal ARM64 GSI fallback target (`stock-hijack`)
│       ├── sm8850-common/       # Clean AOSP 17 SM8850 base + clean-room Enforcing SEPolicy
│       └── myron/               # POCO F8 Ultra (`native` aura-recovery + prebuilt stock GKI extract-files/)
├── refs/                        # [gitignored] Local reference dumps & firmware
└── aosp-src/                    # [gitignored] Clean AOSP 17 checkout & incremental out/
```

## Supported Devices

DIOS builds **100% self-contained** from **Clean AOSP 17** (`android-17.0.0_r2`) + this monorepo + locally extracted stock firmware (prebuilt stock GKI kernel, `dtb`, `dtbo.img`, `vendor_boot.img`, `vendor.img`, `odm.img`, `vendor_dlkm.img`, `system_dlkm.img`) with **zero third-party ROM/kernel repositories**.

| ID | Device | SoC | Lunch Target | Build Target | External Repos | Status |
| :--- | :--- | :--- | :--- | :--- | :--- | :--- |
| `myron` | POCO F8 Ultra | SM8850-AC | `dios_myron-trunk_staging-userdebug` | `otapackage` | `0` (Self-Contained) | `aurad` + native `aura-recovery` |
| `gsi` | DIOS Generic System Image (ARM64) | generic-arm64 | `dios_arm64-trunk_staging-userdebug` | `systemimage` | `0` (Self-Contained) | `aurad` + `stock-hijack` · DSU verified |

## Add a New Device in 3 Steps

1. Add the device tree under `aosp/device/dios/<device>/` (plus `aosp/device/dios/<soc>-common/` with clean-room Apache-2.0 SEPolicy and `extract-files/` for local stock GKI/vendor prebuilts — no third-party kernel/ROM repos).
2. Register `[devices.<device>]` in [`devices.toml`](./devices.toml) (`lunch_target`, `device_dir`, `manifests = []`, `build_target`, optional `extract_script`).
3. Verify and stage: `./scripts/audit-monorepo.sh && ./scripts/DIOS-build.sh --device <device> stage`

## Quick Start

```bash
# Desktop-first Pure-Rust UI simulator
cd DIOS-UI && cargo run -p dios-desktop

# Inspect registered devices & run hygiene audit
./scripts/DIOS-build.sh devices
./scripts/audit-monorepo.sh

# Stage & build a target (no auto-flashing)
./scripts/DIOS-build.sh --device myron stage
./scripts/DIOS-build.sh --device myron build
./scripts/DIOS-build.sh --device myron package
```

## License

Licensed under the [MIT License](./LICENSE).
