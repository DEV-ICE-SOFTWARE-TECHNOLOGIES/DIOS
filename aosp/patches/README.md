# DIOS Minimal AOSP Patches (`aosp/patches/`)

This directory holds minimal, self-contained, update-safe unified diffs against Clean AOSP 17 (`android-17.0.0_r2`).

## Rules

1. **Tag every hunk** with `// DIOS:` (or `# DIOS:` in make/rc files) explaining the hook purpose.
2. **Organize by AOSP project path**, e.g. `frameworks/base/0001-<slug>.patch`.
3. **Zero invasive forks:** Prefer RROs (`DIOSPixelOverlays`) and isolated modules (`DIOSHardwareService`, `DIOSExperience`) before adding a patch here, keeping Android 17 QPR and Android 18 rebases fast and conflict-free.
4. **No blobs, no secrets, no third-party ROM imports.**

## Current Status

Phase 1 (Clean Native AOSP 17 pivot): **0 patches required**. All base components run directly from Clean AOSP 17.
