<p align="center">
  <img src="./DIOS.png" alt="DIOS Logo" width="220" />
</p>

# DIOS (AURA OS) — DevIce Operating System

**DIOS (AURA OS)** is a Pixel-grade daily-driver Android OS built on **Clean AOSP 17** (`android-17.0.0_r2`) with **built-in `AURA-GApps` integrated directly at Soong build time** (no separate GApps flashing) and converged with the Rust power-core from [`DEV-ICE-SOFTWARE-TECHNOLOGIES/AURA`](https://github.com/DEV-ICE-SOFTWARE-TECHNOLOGIES/AURA) (`aurad`, native `aura-recovery`, `aura-su`, `aura-pkg`, `aura-wasm` WebFlasher).

## Architecture

1. **Native Clean AOSP 17 Base:** Real AOSP 17 `SystemUI`, `Settings`, and Framework with zero UI overrides.
2. **Built-in `AURA-GApps` (Soong Build-Time, Zero-Blob in Git):** `DIOS_WITH_GAPPS ?= true` hooks `aosp-src/vendor/aura-gapps/aura-gapps.mk` directly into `product.img` / `system_ext.img` with `dexpreopt` (`dios_snapdragon` profile: Pixel Launcher, GMS Core, Play Store, Pixel Themes/Wallpapers/Sounds, Google Sans Flex/Clock, ASI, Recorder, Gboard, and Snapdragon Gemini Nano / AICore via Qualcomm QNN/HTP). Proprietary APKs are never committed to this Git repository.
3. **Minimal Update-Safe Extensions:** `DIOSPixelOverlays` (Pixel M3E defaults & 120 Hz), minimal `// DIOS:` patches in `aosp/patches/`, and the slim `DIOSHardwareService` (`aurad` IPC v2 + `XiaomiTouchHalClient`).
4. **Rust Power-Core (`~/AURA`):** Unified `aurad` daemon (`/dev/socket/aurad`, `SO_PEERCRED` + `SO_PEERSEC`, GID `7500`), native `aura-recovery` (116 FPS DRM/KMS + Touch DLKM), and `BoardConfigAvb.mk` verified-boot contract.
5. **On-Top Roadmap:** `DIOSExperience` settings hub, Material X, 2-Button Navigation, Honeycomb Combined System Bar, Pie Controls, and Android Heritage modules.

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
│   │   ├── overlays/            # DIOSPixelOverlays (static M3E & 120 Hz RRO)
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
