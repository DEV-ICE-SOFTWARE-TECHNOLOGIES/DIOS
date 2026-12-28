<p align="center">
  <img src="./DIOS.png" alt="DIOS Logo" width="220" />
</p>

# DIOS (AURA OS) — DevIce Operating System

**DIOS (AURA OS)** is a daily-driver Android OS for smartphones and tablets built on **Clean AOSP 17** (`android-17.0.0_r2`) paired with a **100% Pure-Rust system UI** (`wgpu`/Vulkan) — converged directly with [`DEV-ICE-SOFTWARE-TECHNOLOGIES/AURA`](https://github.com/DEV-ICE-SOFTWARE-TECHNOLOGIES/AURA) so Pure-Rust daemons (`aurad`/`diosd-core`), recovery (`aura-recovery`), files/OverlayFS/Cloud Backup (`aura-files`), and AVB Auto-OTA (`aura-avb`) are shared instead of duplicated.

## Parity-First 2-Stage Strategy

1. **Stage 1 — 1:1 Stock Pixel Android 17 in Pure Rust (*Active Focus*, Phases 1–2 / P0–P6):** Uncompromising 1:1 parity (`cheetah`, `1440×3120 @ 560dpi`) in `DIOS-UI` + `DIOSBridge` + `diosd` with WGSL SDFs, 120 Hz Dual-Kawase blur, Pure-Rust text shaping & emojis, and `DIOSFallbackThemeOverlay`.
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
├── manifests/                   # SHA-pinned external repo manifests (per SoC & device)
│   ├── sm8850.xml               # Pinned SM8850 kernel & QCOM SEPolicy repositories
│   └── myron.xml                # Device-exclusive manifest seam for myron
├── kernels/                     # Text-only DIOS kernel configs & patch series (no full trees)
│   └── sm8850/
│       ├── dios.fragment        # DIOS defconfig fragment (ZRAM, MGLRU, TCP BBR)
│       └── patches/             # Optional numbered git format-patch series
├── aosp/                        # 1:1 AOSP tree overlay (staged generically into aosp-src/)
│   ├── packages/                # DIOSBridge, DIOSShell, DIOSDaemon (diosd)
│   ├── vendor/dios/             # DIOS Core, fonts, fallback RRO, Snapdragon AI & AURA-GApps hooks
│   └── device/dios/
│       ├── gsi/                 # Universal ARM64 GSI fallback target
│       ├── sm8850-common/       # Clean AOSP 17 SM8850 platform base
│       └── myron/               # POCO F8 Ultra (overlays + extract-files/ recipe)
├── refs/                        # [gitignored] Local reference dumps & firmware
└── aosp-src/                    # [gitignored] Clean AOSP 17 checkout & incremental out/
```

## Supported Devices

| ID | Device | SoC | Lunch Target | Build Target | Status |
| :--- | :--- | :--- | :--- | :--- | :--- |
| `myron` | POCO F8 Ultra | SM8850-AC | `dios_myron-trunk_staging-userdebug` | `otapackage` | Full build + AOSP Recovery verified |
| `gsi` | DIOS Generic System Image (ARM64) | generic-arm64 | `dios_arm64-trunk_staging-userdebug` | `systemimage` | Pixel 7 Pro DSU verified |

## Add a New Device in 3 Steps

1. Add the device tree under `aosp/device/dios/<device>/` (plus `aosp/device/dios/<soc>-common/` and SHA-pinned `manifests/<soc>.xml` if it is a new SoC).
2. Register `[devices.<device>]` in [`devices.toml`](./devices.toml) (`lunch_target`, `device_dir`, `manifests`, `build_target`, optional `extract_script`).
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
