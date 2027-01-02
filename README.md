<p align="center">
  <img src="./DIOS.png" alt="DIOS Logo" width="220" />
</p>

# DIOS (AURA OS) — DevIce Operating System

**DIOS (AURA OS)** is a Pixel-grade daily-driver Android OS built on **Clean AOSP 17** (`android-17.0.0_r2`) with **built-in `AURA-GApps` integrated directly at Soong build time** (no separate GApps flashing) and converged with the Rust power-core from [`DEV-ICE-SOFTWARE-TECHNOLOGIES/AURA`](https://github.com/DEV-ICE-SOFTWARE-TECHNOLOGIES/AURA) (`aurad`, native `aura-recovery`, `aura-su`, `aura-pkg`, `aura-wasm` WebFlasher).

## Architecture

1. **Native Clean AOSP 17 Base:** Real AOSP 17 `SystemUI`, `Settings`, and Framework with zero UI overrides.
2. **Built-in `AURA-GApps` (Soong Build-Time, Zero-Blob in Git):** `DIOS_WITH_GAPPS ?= true` hooks `aosp-src/vendor/aura-gapps/aura-gapps.mk` directly into `product.img` / `system_ext.img` with `dexpreopt` (`dios_snapdragon` profile: Pixel Launcher, GMS Core, Play Store, Pixel Themes/Wallpapers/Sounds, Google Sans Flex/Clock, ASI, Recorder, Gboard, and Snapdragon Gemini Nano / AICore via Qualcomm QNN/HTP). Proprietary APKs are never committed to this Git repository.
3. **Minimal Update-Safe Extensions:** `DIOSOverlay` (Pixel M3E defaults, AoD & 120 Hz), minimal `// DIOS:` patches in `aosp/patches/`, and the slim `DIOSHardwareService` (`aurad` IPC v2 + `XiaomiTouchHalClient`).
4. **Rust Power-Core (`~/AURA`):** Unified `aurad` daemon (`/dev/socket/aurad`, `SO_PEERCRED` + `SO_PEERSEC`, GID `7500`), native `aura-recovery` (116 FPS DRM/KMS + Touch DLKM), and `BoardConfigAvb.mk` verified-boot contract.
5. **On-Top Roadmap:** `DIOSExperience` settings hub, Material X, 2-Button Navigation, Honeycomb Combined System Bar, Pie Controls, and Android Heritage modules.

## Features

### DIOS Global
- Clean AOSP 17 (`android-17.0.0_r2`) base with native SystemUI, Settings & Framework
- Built-in Soong-integrated `AURA-GApps` (`dios_snapdragon` / `core` / `none`, Pixel 11 Pro XL base, zero Tensor blobs)
- Pixel 11 Pro XL software suite (Pixel Launcher, Pixel Search, Pixel Themes & Wallpapers, AI Wallpapers, Pixel Live Wallpapers, Pixel Sounds, Google Sans Flex/Clock, ASI, Recorder, Gboard, Gemini)
- `DIOSOverlay` suite (Pixel M3E defaults, Split Quick Settings, frosted-glass QS & Volume blur, Always-on Display, OLED Black & Material X themes)
- 2-Button Navigation (`DIOSNavigationBarMode2ButtonOverlay`) alongside 3-Button & Gestural navigation
- `DIOSExperience` hub (System Updater with firmware-base verification, Battery Health & 80% Charge Limit / Bypass Charging, Dolby Atmos profiles, Motion & Sonic profiles)
- Unified `aurad` Rust daemon (`/dev/socket/aurad`, `SO_PEERCRED` + `SO_PEERSEC`, strict SELinux Enforcing) & `AURA-SU` integration
- Native `aura-recovery` (120 FPS DRM/KMS Carbon UI, FBE decrypt, Wipe/Format Data, Flash ZIP & signed Seamless OTA Handoff)
- UltraHDR, Vulkan HWUI, ADPF CPU hints, ART speed dexpreopt, `mmd` ZRAM + writeback, MGLRU, TCP BBR, AppSearch AI Seal & Bluetooth LE Audio / Broadcast

### Device-Specific

#### POCO F8 Ultra (`myron` · SM8850-AC)
- Self-contained Android 17 build on prebuilt stock GKI 6.12 kernel, vendor & ODM (`OS4.0.6.0.XPMCN` base)
- Qualcomm Hexagon HTP V81 / QNN 2.33 FastRPC backend for Snapdragon Gemini Nano / AICore
- Adreno 840 Vulkan 1.4, QTI Performance Hints (`HAL 3.0`), Snapdragon Elite Gaming & 120 Hz LTPO tuning
- Screen-off Ultrasonic UDFPS (Goodix US2) & stock AIDL Face Unlock overlay calibration
- Stock Dolby Atmos DAX3 integration & `DIOSExperience` profile switcher
- Xiaomi 17 Ultra Leica Edition Camera extractor (`extract-leica`, zero-blob opt-in)
- Full Classic & LE Audio Bluetooth profiles (aptX Voice, aptX Adaptive Lossless LE, Spatial Audio) & VoLTE/VoWiFi/hVoLTE properties
- NXP SN220x NFC multi-SKU (EEA / Global / CN) & StrongBox/Weaver KeyMint 3
- Native `aura-recovery` with FocalTech touch & wireless charger DLKMs

#### Generic System Image (`gsi` · ARM64)
- Universal Clean AOSP 17 ARM64 `systemimage` with `aurad` & built-in `core` `AURA-GApps`
- `stock-hijack` `aura-recovery` conversion (`hijack-recovery`) & Android DSU sideload support (`dsu`)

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
│   ├── package-release.py       # Zstd chunk packager & Ed25519 manifest signer
│   └── audit-monorepo.sh        # Automated zero-blob, Clean-AOSP, legacy-guard & script hygiene gate
├── manifests/                   # Optional empty hook dir (0 external third-party repos)
├── aosp/                        # 1:1 AOSP tree overlay (staged generically into aosp-src/)
│   ├── packages/
│   │   ├── overlays/            # DIOSOverlay (static DIOS/Pixel M3E & 120 Hz RRO)
│   │   └── services/            # DIOSHardwareService (aurad + XiaomiTouchHalClient), legacy DIOSDaemon
│   ├── patches/                 # Minimal, documented // DIOS: diffs for fast QPR/Android 18 rebases
│   ├── vendor/dios/             # DIOS Core, built-in AURA-GApps hook, aura/, BoardConfigAvb.mk, SEPolicy
│   └── device/dios/
│       ├── gsi/                 # Universal ARM64 GSI target (`stock-hijack`)
│       ├── sm8850-common/       # Clean AOSP 17 SM8850 base + clean-room Enforcing SEPolicy
│       └── myron/               # POCO F8 Ultra (`native` aura-recovery + prebuilt stock GKI extract-files/)
├── refs/                        # [gitignored] Local reference dumps & firmware
└── aosp-src/                    # [gitignored] Clean AOSP 17 checkout & incremental out/
```

## Supported Devices

DIOS builds **100% self-contained** from **Clean AOSP 17** (`android-17.0.0_r2`) + this monorepo + locally extracted stock firmware with **zero third-party ROM/kernel repositories**.

| ID | Device | SoC | Lunch Target | Build Target | External Repos | Status |
| :--- | :--- | :--- | :--- | :--- | :--- | :--- |
| `myron` | POCO F8 Ultra | SM8850-AC | `dios_myron-trunk_staging-userdebug` | `otapackage` | `0` (Self-Contained) | `aurad` + native `aura-recovery` · `Enforcing` |
| `gsi` | DIOS Generic System Image (ARM64) | generic-arm64 | `dios_arm64-trunk_staging-userdebug` | `systemimage` | `0` (Self-Contained) | `aurad` + `stock-hijack` |

## Quick Start

```bash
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
