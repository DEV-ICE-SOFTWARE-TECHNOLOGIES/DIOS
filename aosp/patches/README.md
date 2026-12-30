# DIOS Minimal AOSP Patches (`aosp/patches/`)

This directory holds minimal, self-contained, update-safe unified diffs against Clean AOSP 17 (`android-17.0.0_r2`).

## Rules

1. **Tag every hunk** with `// DIOS-HOOK:` (or `# DIOS:` in make/rc files) explaining the hook purpose.
2. **Name patches by target project prefix**, e.g. `frameworks_base_<slug>.patch` (applied automatically and idempotently by `scripts/DIOS-build.sh`).
3. **Zero invasive forks:** Prefer RROs (`DIOSPixelOverlays`, `DIOSMaterialXOverlays`) and isolated modules (`DIOSHardwareService`, `DIOSExperience`) before adding a patch here, keeping Android 17 QPR and Android 18 rebases fast and conflict-free.
4. **No blobs, no secrets, no third-party ROM imports.**

## Active Patches

- **`frameworks_base_systemui_material_x.patch`** (Phase 3): Adds `DiosQsStyleInteractor` observing `Settings.Secure` (`dios_qs_layout_mode`, `dios_qs_brightness_in_qqs`, `dios_qs_split_one_tap`) and minimal `// DIOS-HOOK:` sites for Material X Compact QS (6-col / circular 1-span tiles), brightness slider in Quick Quick Settings, and 1-tap `wifi` / `cell` split connectivity toggling. Defaults remain 100% Pixel 17 stock when unset.
