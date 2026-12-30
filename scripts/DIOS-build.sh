#!/usr/bin/env bash
set -euo pipefail

DIOS_ROOT="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/.." && pwd)"
DEVICES_TOML="$DIOS_ROOT/devices.toml"

# shellcheck source=/dev/null
source "$DIOS_ROOT/DIOS.cfg"
if [[ -r "$DIOS_ROOT/local.cfg" ]]; then
  # shellcheck source=/dev/null
  source "$DIOS_ROOT/local.cfg"
fi

DRY_RUN=false
NO_REEXEC=false
CONTAINER_EXPLICIT=false
JOBS_OVERRIDDEN=false
LUNCH_EXPLICIT=false
GAPPS_EXPLICIT=false
DIOS_DEVICE="${DIOS_DEFAULT_DEVICE:-myron}"
DIOS_WITH_GAPPS="${DIOS_WITH_GAPPS:-true}"
DIOS_GAPPS="${DIOS_DEFAULT_GAPPS:-dios_snapdragon}"
REQUIRE_GAPPS=false
BUILD_AURA=false
ORIG_ARGS=("$@")

# Populated from devices.toml by load_device_config()
AURA_SOURCE="sibling"
AURA_SIBLING_DIR="../AURA"
AURA_RECOVERY_BIN="aura-recovery"
AURA_DAEMON_BIN="aura-arm64"

DEV_NAME=""
DEV_SOC_COMMON=""
DEV_DIR=""
DEV_MANIFESTS=()
DEV_BUILD_TARGET=""
DEV_VENDOR_CHECK_FILE=""
DEV_EXTRACT_SCRIPT=""
DEV_DEFAULT_GAPPS=""
DEV_AURA_ENGINE="true"
DEV_AURA_RECOVERY_MODE="stock-hijack"
DEV_AVB_LOCK_MODE="none"
DEV_SOC_PLATFORM=""
DEV_RECOVERY_PARTITION="recovery"
DEV_ANDROID_API="37"
DEV_DEFAULT_GAPPS_PROFILE="vanilla"
DEV_HAS_NATIVE_BUILD="false"

usage() {
  cat <<'EOF'
Usage: DIOS-build.sh [GLOBAL OPTIONS] <COMMAND> [COMMAND OPTIONS]

Global Options:
  --dry-run                 Print commands without executing them
  --container <name>        Force Distrobox delegation into <name> (optional fallback)
  --device <id>             Select target device from devices.toml (default from DIOS.cfg)
  --gapps <profile>         Set WITH_AURA_GAPPS (dios_snapdragon|core|none)
  --require-gapps           Fail if aosp-src/vendor/aura-gapps/aura-gapps.mk is missing
  --lunch <target>          Override AOSP lunch target from devices.toml
  --build-aura              Build AURA aarch64-musl prebuilts in ../AURA before staging
  -j, --jobs <count>        Override parallel build jobs (default: 20 for full image, 32 for components)
  -h, --help                Show this help message

Commands:
  devices                   List all registered devices from devices.toml with manifest/vendor status
  stage [--require-gapps]   Mirror aosp/ overlay, AURA prebuilts, and optional device manifests
  extract-pixel [--factory-zip <path>] [--extracted-dir <path>] [--download] [--out <dir>]
                            Rootlessly extract curated Pixel-17 Soong tree into aosp-src/vendor/aura-gapps/
                            (defaults to PIXEL_FACTORY_CACHE_DIR/PIXEL_FACTORY_IMAGE from DIOS.cfg)
  hijack-recovery <stock_img> [--out <out_img>]
                            Convert a stock recovery/vendor_boot image via host `aura recovery convert` (gsi)
  init                      Initialize Clean AOSP checkout in aosp-src/ and stage DIOS modules
  sync                      Sync AOSP source tree and refresh DIOS module staging
  clean [--installclean|--rust]
                            Clean AOSP build artifacts (or Rust targets with --rust)
  build [--dev] [target...] Run Soong build (default from devices.toml; USE_CCACHE=0, -j20, GOMEMLIMIT=18GiB, -Xmx4g);
                            --dev sets WITH_DEXPREOPT=false for fast dev builds
                            (component fast-build: DIOSHardwareService DIOSPixelOverlays aurad aura_recovery_bin with -j32, -Xmx4g)
  package [--input <path>] [--output-dir <dir>] [--recovery-img <path>] [--version <ver>] [--release-tag <tag>]
          [--signing-key <path>] [--gapps-pubkey <hex>] [--with-offline-gapps <zip>] [--offline-profile <id>]
          [--aura-bin <path>] [--legacy-package]
                            otapackage devices: Zstd-chunk (<=1.5 GiB), convert aura-recovery, Ed25519-sign manifest
                            (--legacy-package preserves raw OTA copy; systemimage devices: simg2img -> xz -T0 -9e)
  publish [--release-dir <dir>] [--releases-repo <owner/repo>] [--releases-checkout <dir>] [--tag <tag>]
          [--signing-key <path>] [--gapps-pubkey <hex>]
                            Verify packaged release assets, upload to DIOS-Releases via gh, update & sign index
                            (ALWAYS pass --dry-run until Multi-GB upload is approved)
  dsu [--input <img>]       Fast-compress GSI system.img (.img.gz), push via adb & launch Android DSU installer
  deploy [--image <path>] [--slot <a|b|current>] [--reboot-bootloader] [--wipe]
                            Flash built/packaged image via fastboot (manual invocation only)
EOF
}

log() {
  printf '[DIOS-build] %s\n' "$*"
}

warn() {
  printf '[DIOS-build] WARNING: %s\n' "$*" >&2
}

die() {
  printf '[DIOS-build] ERROR: %s\n' "$*" >&2
  exit 1
}

run_cmd() {
  if [[ "$DRY_RUN" == true ]]; then
    printf '[dry-run]'
    printf ' %q' "$@"
    printf '\n'
  else
    "$@"
  fi
}

ccache_enabled() {
  [[ "${DIOS_ENABLE_CCACHE:-false}" == "true" || "${USE_CCACHE:-0}" == "1" ]]
}

needs_container() {
  if [[ -f /run/.containerenv || -f /.dockerenv ]]; then
    return 1
  fi
  if [[ "$CONTAINER_EXPLICIT" == true || "${DIOS_USE_DISTROBOX:-false}" == "true" ]]; then
    return 0
  fi
  if [[ -r /etc/os-release ]]; then
    local os_id="" os_like=""
    # shellcheck source=/dev/null
    source /etc/os-release
    os_id="${ID:-}"
    os_like="${ID_LIKE:-}"
    if [[ "$os_id" == "ubuntu" || "$os_id" == "arch" || "$os_id" == "steamos" || "$os_like" == *"arch"* ]]; then
      return 1
    fi
  fi
  return 0
}

container_exists() {
  local target="$1"
  grep -Fxq "$target" < <(
    distrobox list --no-color 2>/dev/null \
      | awk -F'|' 'NR>1 {gsub(/^[ \t]+|[ \t]+$/, "", $2); if ($2 != "") print $2}'
  )
}

maybe_delegate_container() {
  if [[ "$NO_REEXEC" == true ]] || ! needs_container; then
    return 0
  fi

  if [[ "$DRY_RUN" == true ]]; then
    log "[dry-run] Host requires container delegation: distrobox enter $DIOS_DISTROBOX_NAME -- $DIOS_ROOT/scripts/DIOS-build.sh ${ORIG_ARGS[*]}"
    NO_REEXEC=true
    return 0
  fi

  command -v distrobox >/dev/null 2>&1 || die "distrobox is required on this host. Run ./scripts/setup-env.sh first."
  container_exists "$DIOS_DISTROBOX_NAME" || die "Distrobox container '$DIOS_DISTROBOX_NAME' not found. Run ./scripts/setup-env.sh first."
  exec distrobox enter "$DIOS_DISTROBOX_NAME" -- "$DIOS_ROOT/scripts/DIOS-build.sh" --no-reexec "${ORIG_ARGS[@]}"
}

load_device_config() {
  [[ -r "$DEVICES_TOML" ]] || die "Missing device registry: $DEVICES_TOML"
  command -v python3 >/dev/null 2>&1 || die "python3 (with stdlib tomllib) is required to parse $DEVICES_TOML"

  local parsed=""
  parsed="$(
    python3 - "$DEVICES_TOML" "$DIOS_DEVICE" <<'PY'
import sys, tomllib

toml_path, dev_id = sys.argv[1], sys.argv[2]
with open(toml_path, "rb") as f:
    data = tomllib.load(f)

devices = data.get("devices", {})
if dev_id not in devices:
    known = ", ".join(sorted(devices.keys()))
    sys.stderr.write(f"Unknown device '{dev_id}' in {toml_path}. Registered: {known}\n")
    sys.exit(2)

d = devices[dev_id]
aura = data.get("aura", {})
def out(key, val):
    print(f"{key}={val}")

out("AURA_SOURCE", aura.get("source", "sibling"))
out("AURA_SIBLING_DIR", aura.get("sibling_dir", "../AURA"))
out("AURA_RECOVERY_BIN", aura.get("recovery_bin", "aura-recovery"))
out("AURA_DAEMON_BIN", aura.get("daemon_bin", "aura-arm64"))

out("DEV_NAME", d.get("name", dev_id))
out("DEV_LUNCH", d["lunch_target"])
out("DEV_SOC_COMMON", d.get("soc_common", ""))
out("DEV_DIR", d["device_dir"])
out("DEV_MANIFESTS", " ".join(d.get("manifests", [])))
out("DEV_BUILD_TARGET", d["build_target"])
out("DEV_VENDOR_CHECK_FILE", d.get("vendor_check_file", ""))
out("DEV_EXTRACT_SCRIPT", d.get("extract_script", ""))
out("DEV_DEFAULT_GAPPS", d.get("default_gapps", "none"))
out("DEV_AURA_ENGINE", "true" if d.get("aura_engine", True) else "false")
out("DEV_AURA_RECOVERY_MODE", d.get("aura_recovery_mode", "stock-hijack"))
out("DEV_AVB_LOCK_MODE", d.get("avb_lock_mode", "none"))
out("DEV_SOC_PLATFORM", d.get("soc_platform", d.get("soc", "")))
out("DEV_RECOVERY_PARTITION", d.get("recovery_partition", "recovery"))
out("DEV_ANDROID_API", d.get("android_api", 37))
out("DEV_DEFAULT_GAPPS_PROFILE", d.get("default_gapps_profile", "vanilla"))
out("DEV_HAS_NATIVE_BUILD", "true" if d.get("has_native_build", False) else "false")
PY
  )" || die "Failed to load device '$DIOS_DEVICE' from $DEVICES_TOML"

  local manifests_str="" dev_lunch=""
  while IFS='=' read -r k v; do
    case "$k" in
      AURA_SOURCE) AURA_SOURCE="$v" ;;
      AURA_SIBLING_DIR) AURA_SIBLING_DIR="$v" ;;
      AURA_RECOVERY_BIN) AURA_RECOVERY_BIN="$v" ;;
      AURA_DAEMON_BIN) AURA_DAEMON_BIN="$v" ;;
      DEV_NAME) DEV_NAME="$v" ;;
      DEV_LUNCH) dev_lunch="$v" ;;
      DEV_SOC_COMMON) DEV_SOC_COMMON="$v" ;;
      DEV_DIR) DEV_DIR="$v" ;;
      DEV_MANIFESTS) manifests_str="$v" ;;
      DEV_BUILD_TARGET) DEV_BUILD_TARGET="$v" ;;
      DEV_VENDOR_CHECK_FILE) DEV_VENDOR_CHECK_FILE="$v" ;;
      DEV_EXTRACT_SCRIPT) DEV_EXTRACT_SCRIPT="$v" ;;
      DEV_DEFAULT_GAPPS) DEV_DEFAULT_GAPPS="$v" ;;
      DEV_AURA_ENGINE) DEV_AURA_ENGINE="$v" ;;
      DEV_AURA_RECOVERY_MODE) DEV_AURA_RECOVERY_MODE="$v" ;;
      DEV_AVB_LOCK_MODE) DEV_AVB_LOCK_MODE="$v" ;;
      DEV_SOC_PLATFORM) DEV_SOC_PLATFORM="$v" ;;
      DEV_RECOVERY_PARTITION) DEV_RECOVERY_PARTITION="$v" ;;
      DEV_ANDROID_API) DEV_ANDROID_API="$v" ;;
      DEV_DEFAULT_GAPPS_PROFILE) DEV_DEFAULT_GAPPS_PROFILE="$v" ;;
      DEV_HAS_NATIVE_BUILD) DEV_HAS_NATIVE_BUILD="$v" ;;
    esac
  done <<< "$parsed"

  DEV_MANIFESTS=()
  if [[ -n "$manifests_str" ]]; then
    read -r -a DEV_MANIFESTS <<< "$manifests_str"
  fi

  if [[ "$LUNCH_EXPLICIT" == false ]]; then
    DIOS_LUNCH_TARGET="$dev_lunch"
  fi
  if [[ -z "${DIOS_DEFAULT_BUILD_TARGET:-}" ]]; then
    DIOS_DEFAULT_BUILD_TARGET="$DEV_BUILD_TARGET"
  fi
  if [[ "$GAPPS_EXPLICIT" == false ]]; then
    if [[ "$DIOS_WITH_GAPPS" == "true" ]]; then
      DIOS_GAPPS="${DEV_DEFAULT_GAPPS:-${DIOS_DEFAULT_GAPPS:-dios_snapdragon}}"
    else
      DIOS_GAPPS="none"
    fi
  fi

  case "$DIOS_GAPPS" in
    dios_snapdragon|core)
      DIOS_WITH_GAPPS="true"
      ;;
    none)
      DIOS_WITH_GAPPS="false"
      ;;
    *)
      die "Unsupported --gapps '$DIOS_GAPPS'. Expected: dios_snapdragon, core, or none."
      ;;
  esac
}

cmd_devices() {
  [[ -r "$DEVICES_TOML" ]] || die "Missing device registry: $DEVICES_TOML"
  command -v python3 >/dev/null 2>&1 || die "python3 (with stdlib tomllib) is required."

  python3 - "$DEVICES_TOML" "$DIOS_ROOT" "$DIOS_DEVICE" <<'PY'
import os, sys, tomllib

toml_path, root, default_dev = sys.argv[1], sys.argv[2], sys.argv[3]
aosp_dir = os.path.join(root, "aosp-src")
with open(toml_path, "rb") as f:
    data = tomllib.load(f)

devices = data.get("devices", {})
rows = []
for dev_id, d in devices.items():
    manifests = d.get("manifests", [])
    if not manifests:
        m_status = "Self-Contained (0 external repos)"
    elif all(os.path.isfile(os.path.join(root, m)) for m in manifests):
        m_status = f"OK ({len(manifests)})"
    else:
        missing = sum(1 for m in manifests if not os.path.isfile(os.path.join(root, m)))
        m_status = f"MISSING ({missing})"

    v_file = d.get("vendor_check_file", "")
    if not v_file:
        v_status = "N/A"
    elif os.path.isfile(os.path.join(aosp_dir, v_file)):
        v_status = "READY"
    else:
        v_status = "EXTRACT NEEDED"

    marker = "*" if dev_id == default_dev else " "
    rows.append((
        f"{marker}{dev_id}",
        d.get("name", dev_id),
        d["lunch_target"],
        d["build_target"],
        m_status,
        v_status,
    ))

headers = ("ID", "NAME", "LUNCH TARGET", "BUILD TARGET", "MANIFESTS", "VENDOR")
widths = [len(h) for h in headers]
for r in rows:
    for i, c in enumerate(r):
        widths[i] = max(widths[i], len(c))

fmt = "  ".join(f"{{:{w}}}" for w in widths)
print(fmt.format(*headers))
print(fmt.format(*("-" * w for w in widths)))
for r in rows:
    print(fmt.format(*r))
PY
}

stage_local_manifests() {
  local aosp_dir="$DIOS_ROOT/aosp-src"
  local dst_dir="$aosp_dir/.repo/local_manifests"
  local desired=()
  local m

  for m in "${DEV_MANIFESTS[@]}"; do
    [[ -f "$DIOS_ROOT/$m" ]] || die "Missing manifest referenced by devices.toml: $DIOS_ROOT/$m"
    desired+=("$(basename -- "$m")")
  done

  if [[ "$DRY_RUN" == true ]]; then
    log "[dry-run] Sync local manifests for '$DIOS_DEVICE' -> $dst_dir (${desired[*]:-none})"
    return 0
  fi

  mkdir -p "$dst_dir"
  # Remove manifests not belonging to the currently staged device (or all when empty).
  local existing base keep
  for existing in "$dst_dir"/*.xml; do
    [[ -e "$existing" ]] || continue
    base="$(basename -- "$existing")"
    keep=false
    if (( ${#desired[@]} > 0 )); then
      for d in "${desired[@]}"; do
        if [[ "$base" == "$d" ]]; then
          keep=true
          break
        fi
      done
    fi
    if [[ "$keep" == false ]]; then
      rm -f "$existing"
    fi
  done

  for m in "${DEV_MANIFESTS[@]}"; do
    cp -f "$DIOS_ROOT/$m" "$dst_dir/$(basename -- "$m")"
  done
}

mirror_dir() {
  local src="$1"
  local dst="$2"
  [[ -d "$src" ]] || die "Missing DIOS module source directory: $src"

  if [[ "$DRY_RUN" == true ]]; then
    log "[dry-run] Link $dst -> $src"
    return 0
  fi

  if [[ -L "$dst" ]]; then
    rm -f "$dst"
  fi
  mkdir -p "$dst"
  # AOSP's soong_finder does not traverse directory symlinks, so mirror
  # the directory tree and hardlink/copy individual files (skipping target/).
  (
    cd "$src"
    find . \( -name target -o -name .git \) -prune -o -type d -print | while IFS= read -r d; do
      if [[ -L "$dst/$d" ]]; then
        rm -f "$dst/$d"
      fi
      mkdir -p "$dst/$d"
    done
    find . \( -name target -o -name .git \) -prune -o -type f -print | while IFS= read -r f; do
      [[ -L "$dst/$f" ]] && rm -f "$dst/$f"
      ln -f "$src/$f" "$dst/$f" 2>/dev/null || cp -f "$src/$f" "$dst/$f"
    done
  )
}

stage_aura_prebuilts() {
  local aosp_dir="$DIOS_ROOT/aosp-src"
  local prebuilt_dir="$aosp_dir/vendor/dios/aura/prebuilt"
  local aura_root="$AURA_SIBLING_DIR"
  if [[ "$aura_root" != /* ]]; then
    aura_root="$DIOS_ROOT/$aura_root"
  fi

  local key_dir="$HOME/.config/dios-keys/$DIOS_DEVICE"
  local pub_src="$key_dir/seamless.pub"
  local daemon_src="$aura_root/target/$AURA_DAEMON_BIN"
  if [[ ! -f "$daemon_src" ]]; then
    daemon_src="$aura_root/target/aarch64-unknown-linux-musl/release/aura"
  fi
  local rec_src="$aura_root/target/${AURA_RECOVERY_BIN}-arm64"
  if [[ ! -f "$rec_src" ]]; then
    rec_src="$aura_root/target/aarch64-unknown-linux-musl/release/$AURA_RECOVERY_BIN"
  fi
  local quirks_src="$aura_root/REGISTRY/device-quirks.toml"

  if [[ "$AURA_SOURCE" != "sibling" ]]; then
    warn "AURA source '$AURA_SOURCE' is configured; only local sibling staging is automatic right now."
    return 0
  fi

  if [[ "$DRY_RUN" == true ]]; then
    if [[ "$BUILD_AURA" == true ]]; then
      log "[dry-run] Build AURA musl binaries in $aura_root (full + --features recovery)"
    fi
    log "[dry-run] Stage AURA prebuilts -> $prebuilt_dir ({$AURA_DAEMON_BIN,$AURA_RECOVERY_BIN,seamless.pub,device-quirks.toml})"
    return 0
  fi

  if [[ "$BUILD_AURA" == true ]]; then
    log "Building AURA aarch64-unknown-linux-musl binaries in $aura_root..."
    (
      cd "$aura_root"
      CARGO_TARGET_AARCH64_UNKNOWN_LINUX_MUSL_LINKER="${CARGO_TARGET_AARCH64_UNKNOWN_LINUX_MUSL_LINKER:-rust-lld}" \
        cargo build --release -p aura-cli --target aarch64-unknown-linux-musl
      cp -f target/aarch64-unknown-linux-musl/release/aura "target/$AURA_DAEMON_BIN"
      CARGO_TARGET_AARCH64_UNKNOWN_LINUX_MUSL_LINKER="${CARGO_TARGET_AARCH64_UNKNOWN_LINUX_MUSL_LINKER:-rust-lld}" \
        cargo build --release -p aura-cli --no-default-features --features recovery --target aarch64-unknown-linux-musl
      cp -f target/aarch64-unknown-linux-musl/release/aura "target/${AURA_RECOVERY_BIN}-arm64"
    )
    daemon_src="$aura_root/target/$AURA_DAEMON_BIN"
    rec_src="$aura_root/target/${AURA_RECOVERY_BIN}-arm64"
  fi

  [[ -f "$daemon_src" ]] || die "Missing AURA daemon binary ($daemon_src). Pass --build-aura or build in $aura_root."
  [[ -f "$rec_src" ]] || die "Missing AURA recovery binary ($rec_src). Pass --build-aura or build in $aura_root."
  [[ -f "$quirks_src" ]] || die "Missing AURA device-quirks.toml ($quirks_src)."

  # Keep Seamless dev keys strictly outside the Git repositories.
  if [[ ! -f "$pub_src" ]]; then
    mkdir -p "$key_dir"
    chmod 0700 "$key_dir"
    if command -v openssl >/dev/null 2>&1; then
      openssl genpkey -algorithm ED25519 -out "$key_dir/seamless.pem" >/dev/null 2>&1
      chmod 0600 "$key_dir/seamless.pem"
      openssl pkey -in "$key_dir/seamless.pem" -pubout -outform DER 2>/dev/null \
        | tail -c 32 | od -An -tx1 | tr -d ' \n' > "$pub_src"
      printf '\n' >> "$pub_src"
    else
      python3 - "$pub_src" <<'PY'
import pathlib, secrets, sys
pathlib.Path(sys.argv[1]).write_text(secrets.token_hex(32) + "\n", encoding="utf-8")
PY
    fi
    chmod 0644 "$pub_src"
    log "Generated local Seamless dev keypair outside repo: $key_dir/"
  fi

  mkdir -p "$prebuilt_dir"
  cp -f "$daemon_src" "$prebuilt_dir/$AURA_DAEMON_BIN"
  chmod 0755 "$prebuilt_dir/$AURA_DAEMON_BIN"
  cp -f "$rec_src" "$prebuilt_dir/$AURA_RECOVERY_BIN"
  chmod 0755 "$prebuilt_dir/$AURA_RECOVERY_BIN"
  cp -f "$pub_src" "$prebuilt_dir/seamless.pub"
  chmod 0644 "$prebuilt_dir/seamless.pub"
  cp -f "$quirks_src" "$prebuilt_dir/device-quirks.toml"
  chmod 0644 "$prebuilt_dir/device-quirks.toml"
  log "Staged AURA prebuilts into $prebuilt_dir"
}

stage_aura_gapps() {
  local aosp_dir="$DIOS_ROOT/aosp-src"
  local sibling_gapps="$DIOS_ROOT/../AURA-GApps/soong"
  local dst_gapps="$aosp_dir/vendor/aura-gapps"

  if [[ "$DIOS_WITH_GAPPS" != "true" || "$DIOS_GAPPS" == "none" ]]; then
    return 0
  fi

  if [[ -f "$sibling_gapps/aura-gapps.mk" ]]; then
    log "Staging built-in AURA-GApps Soong tree from $sibling_gapps -> $dst_gapps"
    mirror_dir "$sibling_gapps" "$dst_gapps"
  elif [[ -f "$dst_gapps/aura-gapps.mk" ]]; then
    log "Built-in AURA-GApps Soong tree ready at $dst_gapps"
  else
    warn "Built-in AURA-GApps Soong tree not found at $dst_gapps/aura-gapps.mk (Phase 2 generator not yet run); continuing with clean native AOSP 17 base."
  fi
}

link_dios_modules() {
  local aosp_dir="$DIOS_ROOT/aosp-src"
  local rel_paths=("vendor/dios")

  # Dynamically discover all tracked DIOS packages under aosp/packages/*/*
  local pkg_dir pkg_rel
  for pkg_dir in "$DIOS_ROOT"/aosp/packages/*/*; do
    [[ -d "$pkg_dir" ]] || continue
    pkg_rel="${pkg_dir#"$DIOS_ROOT"/aosp/}"
    rel_paths+=("$pkg_rel")
  done

  if [[ -n "$DEV_SOC_COMMON" ]]; then
    rel_paths+=("device/dios/$DEV_SOC_COMMON")
  fi

  local dev_rel="${DEV_DIR#aosp/}"
  rel_paths+=("$dev_rel")

  # Remove stale/retired paths so Soong never sees ghost modules.
  local stale
  for stale in \
    "device/dios/gsi/fonts" \
    "device/dios/gsi/overlays" \
    "vendor/dios/Android.bp" \
    "vendor/dios/qti-compat" \
    "packages/apps/DIOSShell" \
    "packages/services/DIOSBridge" \
    "vendor/dios/overlays/DIOSFallbackThemeOverlay" \
    "vendor/dios/overlays"; do # allow-stale-cleanup
    if [[ -e "$aosp_dir/$stale" || -L "$aosp_dir/$stale" ]]; then
      if [[ "$DRY_RUN" == true ]]; then
        log "[dry-run] Remove stale staged path: $aosp_dir/$stale"
      else
        rm -rf "${aosp_dir:?}/$stale"
      fi
    fi
  done

  local rel
  for rel in "${rel_paths[@]}"; do
    mirror_dir "$DIOS_ROOT/aosp/$rel" "$aosp_dir/$rel"
  done

  stage_aura_prebuilts
  stage_aura_gapps
  apply_patches
  stage_local_manifests
}

apply_patches() {
  local aosp_dir="$DIOS_ROOT/aosp-src"
  local patch_dir="$DIOS_ROOT/aosp/patches"
  local patch base target_rel target_dir

  [[ -d "$patch_dir" ]] || return 0
  for patch in "$patch_dir"/*.patch; do
    [[ -f "$patch" ]] || continue
    base="$(basename -- "$patch")"
    case "$base" in
      frameworks_base_*.patch)
        target_rel="frameworks/base"
        ;;
      *)
        die "Unknown patch target mapping for $base in $patch_dir"
        ;;
    esac
    target_dir="$aosp_dir/$target_rel"
    [[ -d "$target_dir" ]] || die "Patch target directory missing: $target_dir"

    if [[ "$DRY_RUN" == true ]]; then
      log "[dry-run] Apply patch idempotently: $base -> $target_rel"
      continue
    fi

    if git -C "$target_dir" apply --reverse --check "$patch" >/dev/null 2>&1; then
      log "Patch already applied: $base ($target_rel)"
    elif git -C "$target_dir" apply --check "$patch" >/dev/null 2>&1; then
      git -C "$target_dir" apply "$patch"
      log "Applied patch: $base ($target_rel)"
    else
      die "Patch failed to apply cleanly: $base -> $target_rel"
    fi
  done
}

preflight_checks() {
  local is_full_image="$1"
  local aosp_dir="$DIOS_ROOT/aosp-src"

  if [[ -n "$DEV_VENDOR_CHECK_FILE" && "$is_full_image" == true ]]; then
    local vendor_path="$aosp_dir/$DEV_VENDOR_CHECK_FILE"
    if [[ ! -f "$vendor_path" ]]; then
      local hint="Extract vendor blobs into $vendor_path"
      if [[ -n "$DEV_EXTRACT_SCRIPT" ]]; then
        hint="Run: ./$DEV_EXTRACT_SCRIPT --firmware <path-to-stock-firmware>"
      fi
      if [[ "$DRY_RUN" == true ]]; then
        warn "Extracted vendor tree missing ($vendor_path). $hint"
      else
        die "Missing extracted vendor tree ($vendor_path). $hint"
      fi
    fi
  fi

  if [[ "$DEV_AVB_LOCK_MODE" == "yellow-custom-key" ]]; then
    if [[ -z "${DIOS_AVB_KEY_DIR:-}" || ! -f "${DIOS_AVB_KEY_DIR}/avb_rsa4096.pem" ]]; then
      if [[ "$DRY_RUN" == true ]]; then
        warn "AVB Yellow mode requires DIOS_AVB_KEY_DIR containing avb_rsa4096.pem."
      else
        die "AVB Yellow mode requires DIOS_AVB_KEY_DIR containing avb_rsa4096.pem (fail-closed; refusing AOSP testkeys)."
      fi
    fi
  fi

  if [[ "$DIOS_WITH_GAPPS" == "true" && "$DIOS_GAPPS" != "none" ]]; then
    local gapps_root_mk="$aosp_dir/vendor/aura-gapps/aura-gapps.mk"
    if [[ ! -f "$gapps_root_mk" ]]; then
      if [[ "$REQUIRE_GAPPS" == true && "$DRY_RUN" == false ]]; then
        die "Missing built-in AURA-GApps Soong tree ($gapps_root_mk). Generate or stage vendor/aura-gapps first."
      else
        warn "Built-in AURA-GApps Soong tree not found ($gapps_root_mk); continuing with clean native AOSP 17 base."
      fi
    fi
  fi
}

check_disk_space() {
  local avail_gb
  avail_gb="$(df -BG --output=avail "$DIOS_ROOT" | awk 'NR==2 {gsub(/G/,"",$1); print $1}')"
  if [[ -n "$avail_gb" ]] && (( avail_gb < DIOS_MIN_DISK_GB )); then
    if [[ "$DRY_RUN" == true ]]; then
      warn "Low disk space: ${avail_gb}G free at $DIOS_ROOT (recommended >= ${DIOS_MIN_DISK_GB}G)."
    else
      die "Insufficient disk space: ${avail_gb}G free, need >= ${DIOS_MIN_DISK_GB}G."
    fi
  fi
}

cmd_stage() {
  while [[ $# -gt 0 ]]; do
    case "$1" in
      --require-gapps)
        REQUIRE_GAPPS=true
        shift
        ;;
      *)
        die "Unknown stage option: $1"
        ;;
    esac
  done

  log "Staging DIOS overlay and manifests for '$DIOS_DEVICE' ($DEV_NAME)..."
  link_dios_modules
  if [[ "$REQUIRE_GAPPS" == true && "$DIOS_WITH_GAPPS" == "true" && "$DIOS_GAPPS" != "none" ]]; then
    local gapps_root_mk="$DIOS_ROOT/aosp-src/vendor/aura-gapps/aura-gapps.mk"
    if [[ ! -f "$gapps_root_mk" && "$DRY_RUN" == false ]]; then
      die "Missing built-in AURA-GApps Soong tree ($gapps_root_mk). Run './scripts/DIOS-build.sh extract-pixel' first."
    fi
  fi
  log "Staging complete (aosp-src/out/ untouched)."
}

cmd_extract_pixel() {
  local factory_zip=""
  local extracted_dir=""
  local out_dir="$DIOS_ROOT/aosp-src/vendor/aura-gapps"
  local manifest="$DIOS_ROOT/scripts/pixel-port-manifest.toml"
  local do_download=false

  while [[ $# -gt 0 ]]; do
    case "$1" in
      --factory-zip)
        [[ $# -ge 2 ]] || die "--factory-zip requires a path"
        factory_zip="$2"
        shift 2
        ;;
      --extracted-dir)
        [[ $# -ge 2 ]] || die "--extracted-dir requires a path"
        extracted_dir="$2"
        shift 2
        ;;
      --out)
        [[ $# -ge 2 ]] || die "--out requires a directory"
        out_dir="$2"
        shift 2
        ;;
      --manifest)
        [[ $# -ge 2 ]] || die "--manifest requires a file"
        manifest="$2"
        shift 2
        ;;
      --download)
        do_download=true
        shift
        ;;
      *)
        die "Unknown extract-pixel option: $1"
        ;;
    esac
  done

  if [[ -z "$extracted_dir" && -z "$factory_zip" ]]; then
    local cache_dir="${PIXEL_FACTORY_CACHE_DIR:-$HOME/Downloads}"
    local img_name="${PIXEL_FACTORY_IMAGE:-}"
    [[ -n "$img_name" ]] || die "PIXEL_FACTORY_IMAGE is not set in DIOS.cfg and no --factory-zip/--extracted-dir was provided."
    factory_zip="$cache_dir/$img_name"

    if [[ ! -f "$factory_zip" ]]; then
      local url="${PIXEL_FACTORY_URL_BASE:-https://dl.google.com/dl/android/aosp}/$img_name"
      if [[ "$DRY_RUN" == true ]]; then
        log "[dry-run] Missing $factory_zip; would download from $url (when --download or confirmed)"
      else
        if [[ "$do_download" == false ]]; then
          if [[ -t 0 ]]; then
            local reply=""
            read -r -p "[DIOS-build] Download $img_name from $url into $cache_dir? [y/N] " reply
            if [[ "$reply" =~ ^[Yy]$ ]]; then
              do_download=true
            fi
          fi
        fi
        if [[ "$do_download" == true ]]; then
          mkdir -p "$cache_dir"
          log "Downloading $url -> $factory_zip ..."
          if command -v curl >/dev/null 2>&1; then
            curl -fL --retry 3 -o "$factory_zip.part" "$url" && mv -f "$factory_zip.part" "$factory_zip"
          elif command -v wget >/dev/null 2>&1; then
            wget -O "$factory_zip.part" "$url" && mv -f "$factory_zip.part" "$factory_zip"
          else
            die "Neither curl nor wget found to download $url."
          fi
        else
          die "Pixel factory image not found at $factory_zip. Pass --download or --factory-zip <path>."
        fi
      fi
    fi
  fi

  local py_args=("$DIOS_ROOT/scripts/extract-pixel-vendor.py" "--manifest" "$manifest" "--out" "$out_dir")
  if [[ -n "$extracted_dir" ]]; then
    py_args+=("--extracted-dir" "$extracted_dir")
  else
    py_args+=("--factory-zip" "$factory_zip")
  fi

  if [[ "$DRY_RUN" == true ]]; then
    log "[dry-run] python3 ${py_args[*]}"
    return 0
  fi

  log "Generating built-in AURA-GApps Soong tree -> $out_dir"
  python3 "${py_args[@]}"
}

cmd_init() {
  maybe_delegate_container
  check_disk_space

  local aosp_dir="$DIOS_ROOT/aosp-src"
  local repo_bin
  repo_bin="$(command -v repo || echo "$HOME/.local/bin/repo")"
  if [[ "$DRY_RUN" == false && ! -x "$repo_bin" ]]; then
    die "repo tool not found. Run ./scripts/setup-env.sh first."
  fi

  log "Initializing Clean AOSP ($DIOS_AOSP_BRANCH) in $aosp_dir..."
  run_cmd mkdir -p "$aosp_dir"
  if [[ "$DRY_RUN" == true ]]; then
    log "[dry-run] (cd $aosp_dir && $repo_bin init -u $DIOS_AOSP_MANIFEST_URL -b $DIOS_AOSP_BRANCH --depth=1 --git-lfs)"
  else
    (cd "$aosp_dir" && "$repo_bin" init -u "$DIOS_AOSP_MANIFEST_URL" -b "$DIOS_AOSP_BRANCH" --depth=1 --git-lfs)
  fi
  link_dios_modules
}

cmd_sync() {
  maybe_delegate_container

  local aosp_dir="$DIOS_ROOT/aosp-src"
  local repo_bin
  repo_bin="$(command -v repo || echo "$HOME/.local/bin/repo")"
  if [[ "$DRY_RUN" == false ]]; then
    [[ -d "$aosp_dir/.repo" ]] || die "AOSP tree not initialized in $aosp_dir. Run 'DIOS-build.sh init' first."
    [[ -x "$repo_bin" ]] || die "repo tool not found."
  fi

  stage_aura_prebuilts
  stage_local_manifests
  log "Syncing AOSP tree (-j$DIOS_SYNC_JOBS)..."
  if [[ "$DRY_RUN" == true ]]; then
    log "[dry-run] (cd $aosp_dir && $repo_bin sync -c --no-clone-bundle --no-tags -j$DIOS_SYNC_JOBS)"
  else
    (cd "$aosp_dir" && "$repo_bin" sync -c --no-clone-bundle --no-tags -j"$DIOS_SYNC_JOBS")
  fi
  link_dios_modules
}

cmd_clean() {
  local mode="clean"
  while [[ $# -gt 0 ]]; do
    case "$1" in
      --installclean)
        mode="installclean"
        shift
        ;;
      --rust)
        mode="rust"
        shift
        ;;
      *)
        die "Unknown clean option: $1"
        ;;
    esac
  done

  if [[ "$mode" == "rust" ]]; then
    local crate_dir="$DIOS_ROOT/aosp/packages/services/DIOSDaemon"
    if [[ -f "$crate_dir/Cargo.toml" ]]; then
      log "Cleaning Rust targets in $crate_dir..."
      if [[ "$DRY_RUN" == true ]]; then
        log "[dry-run] (cd $crate_dir && cargo clean)"
      else
        (cd "$crate_dir" && cargo clean)
      fi
    fi
    return 0
  fi

  maybe_delegate_container
  local aosp_dir="$DIOS_ROOT/aosp-src"
  if [[ "$DRY_RUN" == true ]]; then
    log "[dry-run] (cd $aosp_dir && source build/envsetup.sh && lunch $DIOS_LUNCH_TARGET && m $mode)"
    return 0
  fi

  if [[ -f "$aosp_dir/build/envsetup.sh" ]]; then
    (
      cd "$aosp_dir"
      set +u
      # shellcheck source=/dev/null
      source build/envsetup.sh
      lunch "$DIOS_LUNCH_TARGET"
      set -u
      m "$mode"
    )
  else
    warn "build/envsetup.sh not found; removing $aosp_dir/out if present."
    rm -rf "$aosp_dir/out"
  fi
}

cmd_build() {
  maybe_delegate_container

  local dev_mode=false
  local targets=()
  while [[ $# -gt 0 ]]; do
    case "$1" in
      --dev)
        dev_mode=true
        shift
        ;;
      *)
        targets+=("$1")
        shift
        ;;
    esac
  done
  if [[ ${#targets[@]} -eq 0 ]]; then
    targets=("$DIOS_DEFAULT_BUILD_TARGET")
  fi

  local is_full_image=false
  for t in "${targets[@]}"; do
    case "$t" in
      systemimage|systemextimage|productimage|otapackage|dist|vendorimage|bootimage|superimage)
        is_full_image=true
        break
        ;;
    esac
  done

  preflight_checks "$is_full_image"

  local java_opts="$DIOS_COMPONENT_JAVA_OPTS"
  local gomemlimit="${DIOS_COMPONENT_GOMEMLIMIT:-$DIOS_GOMEMLIMIT}"
  local gogc="${DIOS_COMPONENT_GOGC:-$DIOS_GOGC}"
  local jobs="$DIOS_COMPONENT_JOBS"
  if [[ "$is_full_image" == true ]]; then
    jobs="$DIOS_BUILD_JOBS"
    gomemlimit="$DIOS_GOMEMLIMIT"
    gogc="$DIOS_GOGC"
    java_opts="$DIOS_JAVA_OPTS"
  fi
  if [[ "$JOBS_OVERRIDDEN" == true ]]; then
    jobs="$DIOS_BUILD_JOBS"
  fi
  local make_args=("-j$jobs")

  local aosp_dir="$DIOS_ROOT/aosp-src"
  local dexpreopt_note=""
  if [[ "$dev_mode" == true ]]; then
    dexpreopt_note=" WITH_DEXPREOPT=false"
  fi

  local use_ccache_val="0"
  local ccache_exec=""
  local ccache_dir="$DIOS_ROOT/.ccache"
  local ccache_slop="time_macros,include_file_mtime,include_file_ctime,file_stat_matches"
  if ccache_enabled; then
    use_ccache_val="1"
    ccache_exec="$(command -v ccache || echo /usr/bin/ccache)"
  fi

  local with_aura_recovery="false"
  if [[ "$DEV_AURA_RECOVERY_MODE" == "native" ]]; then
    with_aura_recovery="true"
  fi

  if [[ "$DRY_RUN" == true ]]; then
    link_dios_modules
    if [[ "$use_ccache_val" == "1" ]]; then
      log "[dry-run] export USE_CCACHE=1 CCACHE_EXEC=$ccache_exec CCACHE_DIR=$ccache_dir CCACHE_SLOPPINESS=$ccache_slop CCACHE_COMPRESS=1 CCACHE_COMPRESSLEVEL=3"
    else
      log "[dry-run] export USE_CCACHE=0 (ccache disabled; using incremental out/)"
    fi
    log "[dry-run] (cd $aosp_dir && source build/envsetup.sh && WITH_AURA_ENGINE=$DEV_AURA_ENGINE WITH_AURA_RECOVERY=$with_aura_recovery DIOS_AVB_LOCK_MODE=$DEV_AVB_LOCK_MODE DIOS_WITH_GAPPS=$DIOS_WITH_GAPPS WITH_AURA_GAPPS=$DIOS_GAPPS lunch $DIOS_LUNCH_TARGET && WITH_AURA_ENGINE=$DEV_AURA_ENGINE WITH_AURA_RECOVERY=$with_aura_recovery DIOS_AVB_LOCK_MODE=$DEV_AVB_LOCK_MODE DIOS_WITH_GAPPS=$DIOS_WITH_GAPPS WITH_AURA_GAPPS=$DIOS_GAPPS USE_CCACHE=$use_ccache_val GOMEMLIMIT=$gomemlimit GOGC=$gogc _JAVA_OPTIONS=\"$java_opts\"$dexpreopt_note m ${make_args[*]} ${targets[*]})"
    return 0
  fi

  [[ -f "$aosp_dir/build/envsetup.sh" ]] || die "AOSP source tree missing in $aosp_dir. Run init/sync first."
  link_dios_modules

  export WITH_AURA_ENGINE="$DEV_AURA_ENGINE"
  export WITH_AURA_RECOVERY="$with_aura_recovery"
  export DIOS_AVB_LOCK_MODE="$DEV_AVB_LOCK_MODE"
  export DIOS_WITH_GAPPS="$DIOS_WITH_GAPPS"
  export WITH_AURA_GAPPS="$DIOS_GAPPS"
  export USE_CCACHE="$use_ccache_val"
  if [[ "$use_ccache_val" == "1" ]]; then
    export CCACHE_EXEC="$ccache_exec"
    export CCACHE_DIR="$ccache_dir"
    export CCACHE_SLOPPINESS="$ccache_slop"
    export CCACHE_COMPRESS=1
    export CCACHE_COMPRESSLEVEL=3
  else
    unset CCACHE_EXEC CCACHE_DIR CCACHE_SLOPPINESS CCACHE_COMPRESS CCACHE_COMPRESSLEVEL
  fi

  log "Building '${targets[*]}' for '$DIOS_LUNCH_TARGET' (device=$DIOS_DEVICE, gapps=$DIOS_GAPPS, args=${make_args[*]}, USE_CCACHE=$use_ccache_val, GOMEMLIMIT=$gomemlimit, GOGC=$gogc, java=$java_opts, dev=$dev_mode)..."
  (
    cd "$aosp_dir"
    set +u
    # shellcheck source=/dev/null
    source build/envsetup.sh
    WITH_AURA_GAPPS="$DIOS_GAPPS" lunch "$DIOS_LUNCH_TARGET"
    set -u
    if [[ "$dev_mode" == true ]]; then
      WITH_AURA_GAPPS="$DIOS_GAPPS" \
      USE_CCACHE="$use_ccache_val" \
      GOMEMLIMIT="$gomemlimit" \
      GOGC="$gogc" \
      _JAVA_OPTIONS="$java_opts" \
      WITH_DEXPREOPT=false \
        m "${make_args[@]}" "${targets[@]}"
    else
      WITH_AURA_GAPPS="$DIOS_GAPPS" \
      USE_CCACHE="$use_ccache_val" \
      GOMEMLIMIT="$gomemlimit" \
      GOGC="$gogc" \
      _JAVA_OPTIONS="$java_opts" \
        m "${make_args[@]}" "${targets[@]}"
    fi
  )
}

lunch_product_name() {
  local lunch_target="$1"
  printf '%s\n' "${lunch_target%%-*}"
}

resolve_system_img() {
  local product="$1"
  local candidate="$DIOS_ROOT/aosp-src/out/target/product/$product/system.img"
  if [[ -f "$candidate" ]]; then
    printf '%s\n' "$candidate"
    return 0
  fi
  local gsi_candidate="$DIOS_ROOT/aosp-src/out/target/product/gsi/system.img"
  if [[ -f "$gsi_candidate" ]]; then
    printf '%s\n' "$gsi_candidate"
    return 0
  fi
  printf '%s\n' "$candidate"
}

resolve_simg2img() {
  if command -v simg2img >/dev/null 2>&1; then
    command -v simg2img
    return 0
  fi
  local host_simg2img="$DIOS_ROOT/aosp-src/out/host/linux-x86/bin/simg2img"
  if [[ -x "$host_simg2img" ]]; then
    printf '%s\n' "$host_simg2img"
    return 0
  fi
  return 1
}

is_sparse_image() {
  local img="$1"
  local magic
  magic="$(od -An -tx1 -N4 "$img" 2>/dev/null | tr -d ' \n')"
  [[ "$magic" == "3aff26ed" ]]
}

resolve_aura_host_bin() {
  local explicit="${1:-}"
  if [[ -n "$explicit" ]]; then
    printf '%s\n' "$explicit"
    return 0
  fi
  local aura_root="$AURA_SIBLING_DIR"
  [[ "$aura_root" == /* ]] || aura_root="$DIOS_ROOT/$aura_root"
  if [[ -x "$aura_root/target/release/aura" ]]; then
    printf '%s\n' "$aura_root/target/release/aura"
  elif [[ -x "$aura_root/target/debug/aura" ]]; then
    printf '%s\n' "$aura_root/target/debug/aura"
  else
    printf '%s\n' "$aura_root/target/release/aura"
  fi
}

cmd_package() {
  maybe_delegate_container

  local product
  product="$(lunch_product_name "$DIOS_LUNCH_TARGET")"
  local input_img
  input_img="$(resolve_system_img "$product")"
  local out_dir="$DIOS_RELEASE_DIR"
  if [[ "$out_dir" != /* ]]; then
    out_dir="$DIOS_ROOT/$out_dir"
  fi
  local recovery_img="" version="" release_tag="" signing_key="" gapps_pubkey=""
  local with_offline_gapps="" offline_profile="" aura_bin="" legacy_package=false

  while [[ $# -gt 0 ]]; do
    case "$1" in
      --input)
        [[ $# -ge 2 ]] || die "--input requires a path"
        input_img="$2"
        shift 2
        ;;
      --output-dir)
        [[ $# -ge 2 ]] || die "--output-dir requires a path"
        out_dir="$2"
        shift 2
        ;;
      --recovery-img)
        [[ $# -ge 2 ]] || die "--recovery-img requires a path"
        recovery_img="$2"
        shift 2
        ;;
      --version)
        [[ $# -ge 2 ]] || die "--version requires a value"
        version="$2"
        shift 2
        ;;
      --release-tag)
        [[ $# -ge 2 ]] || die "--release-tag requires a value"
        release_tag="$2"
        shift 2
        ;;
      --signing-key)
        [[ $# -ge 2 ]] || die "--signing-key requires a path"
        signing_key="$2"
        shift 2
        ;;
      --gapps-pubkey)
        [[ $# -ge 2 ]] || die "--gapps-pubkey requires 64-hex public key"
        gapps_pubkey="$2"
        shift 2
        ;;
      --with-offline-gapps)
        [[ $# -ge 2 ]] || die "--with-offline-gapps requires a ZIP path"
        with_offline_gapps="$2"
        shift 2
        ;;
      --offline-profile)
        [[ $# -ge 2 ]] || die "--offline-profile requires a profile id"
        offline_profile="$2"
        shift 2
        ;;
      --aura-bin)
        [[ $# -ge 2 ]] || die "--aura-bin requires a binary path"
        aura_bin="$2"
        shift 2
        ;;
      --legacy-package)
        legacy_package=true
        shift
        ;;
      *)
        die "Unknown package option: $1"
        ;;
    esac
  done

  local stamp artifact_base raw_img out_xz out_zip
  stamp="$(date +%Y%m%d-%H%M%S)"
  artifact_base="DIOS-${DIOS_DEVICE}-${stamp}"

  if [[ "$DEV_BUILD_TARGET" == "otapackage" && "$legacy_package" == false ]]; then
    local date_tag packager ota_zip product_out converted_rec src_rec aura_host
    date_tag="$(date -u +%Y%m%d)"
    version="${version:-17.0-${date_tag}-BETA}"
    release_tag="${release_tag:-${DIOS_DEVICE}-${date_tag}}"
    packager="$DIOS_ROOT/scripts/package-release.py"
    [[ -f "$packager" ]] || die "Missing packager script: $packager"
    product_out="$DIOS_ROOT/aosp-src/out/target/product/$DIOS_DEVICE"

    if [[ -f "$input_img" && "$input_img" == *.zip ]]; then
      ota_zip="$input_img"
    else
      ota_zip="$(find "$product_out" -maxdepth 1 -name "${product}-ota*.zip" -printf '%T@ %p\n' 2>/dev/null | sort -nr | head -n 1 | cut -d' ' -f2- || true)"
      ota_zip="${ota_zip:-$product_out/${product}-ota.zip}"
    fi

    converted_rec="$out_dir/aura-recovery-${DIOS_DEVICE}.img"
    src_rec="$recovery_img"
    if [[ -z "$src_rec" ]]; then
      if [[ -f "$product_out/${DEV_RECOVERY_PARTITION}.img" ]]; then
        src_rec="$product_out/${DEV_RECOVERY_PARTITION}.img"
      elif [[ -f "$product_out/recovery.img" ]]; then
        src_rec="$product_out/recovery.img"
      elif [[ -f "$product_out/vendor_boot.img" ]]; then
        src_rec="$product_out/vendor_boot.img"
      fi
    fi

    aura_host="$(resolve_aura_host_bin "$aura_bin")"
    local pkg_args=(
      "$packager" package
      --devices-toml "$DEVICES_TOML"
      --device "$DIOS_DEVICE"
      --input "$ota_zip"
      --recovery-img "${src_rec:-$converted_rec}"
      --output-dir "$out_dir"
      --version "$version"
      --release-tag "$release_tag"
    )
    [[ -n "$signing_key" ]] && pkg_args+=(--signing-key "$signing_key")
    [[ -n "$gapps_pubkey" ]] && pkg_args+=(--gapps-pubkey "$gapps_pubkey")
    [[ -n "$with_offline_gapps" ]] && pkg_args+=(--with-offline-gapps "$with_offline_gapps")
    [[ -n "$offline_profile" ]] && pkg_args+=(--offline-profile "$offline_profile")
    [[ -n "$aura_bin" ]] && pkg_args+=(--aura-bin "$aura_bin")

    if [[ "$DRY_RUN" == true ]]; then
      log "[dry-run] Device profile: $DIOS_DEVICE (soc=$DEV_SOC_PLATFORM api=$DEV_ANDROID_API rec_part=$DEV_RECOVERY_PARTITION gapps=$DEV_DEFAULT_GAPPS_PROFILE native=$DEV_HAS_NATIVE_BUILD)"
      log "[dry-run] Convert recovery image: $aura_host recovery convert ${src_rec:-<missing-stock-recovery.img>} --mode stock --out $converted_rec"
      log "[dry-run] python3 ${pkg_args[*]}"
      python3 "${pkg_args[@]}" --dry-run
      return 0
    fi

    [[ -f "$ota_zip" ]] || die "OTA ZIP not found: $ota_zip (run 'DIOS-build.sh --device $DIOS_DEVICE build' first)."
    mkdir -p "$out_dir"
    if [[ -z "$recovery_img" ]]; then
      [[ -n "$src_rec" && -f "$src_rec" ]] || die "Stock recovery/vendor_boot image not found in $product_out (pass --recovery-img)."
      [[ -x "$aura_host" ]] || die "AURA host binary not found: $aura_host (pass --aura-bin)."
      log "Converting $src_rec -> $converted_rec via $aura_host..."
      "$aura_host" recovery convert "$src_rec" --mode stock --out "$converted_rec"
      pkg_args=(
        "$packager" package
        --devices-toml "$DEVICES_TOML"
        --device "$DIOS_DEVICE"
        --input "$ota_zip"
        --recovery-img "$converted_rec"
        --output-dir "$out_dir"
        --version "$version"
        --release-tag "$release_tag"
      )
      [[ -n "$signing_key" ]] && pkg_args+=(--signing-key "$signing_key")
      [[ -n "$gapps_pubkey" ]] && pkg_args+=(--gapps-pubkey "$gapps_pubkey")
      [[ -n "$with_offline_gapps" ]] && pkg_args+=(--with-offline-gapps "$with_offline_gapps")
      [[ -n "$offline_profile" ]] && pkg_args+=(--offline-profile "$offline_profile")
      [[ -n "$aura_bin" ]] && pkg_args+=(--aura-bin "$aura_bin")
    fi

    python3 "${pkg_args[@]}"
    export_avb_pkmd "$out_dir" "$artifact_base"
    log "Packaged DIOS-Releases bundle in: $out_dir"
    return 0
  fi

  if [[ "$DEV_BUILD_TARGET" == "otapackage" ]]; then
    local ota_zip=""
    if [[ -f "$input_img" && "$input_img" == *.zip ]]; then
      ota_zip="$input_img"
    else
      ota_zip="$(find "$DIOS_ROOT/aosp-src/out/target/product/$DIOS_DEVICE" -maxdepth 1 -name "${product}-ota*.zip" -printf '%T@ %p\n' 2>/dev/null | sort -nr | head -n 1 | cut -d' ' -f2- || true)"
      ota_zip="${ota_zip:-$DIOS_ROOT/aosp-src/out/target/product/$DIOS_DEVICE/${product}-ota.zip}"
    fi
    out_zip="$out_dir/${artifact_base}-ota.zip"
    if [[ "$DRY_RUN" == true ]]; then
      log "[dry-run] mkdir -p $out_dir"
      log "[dry-run] cp -f $ota_zip $out_zip"
      log "[dry-run] (cd $out_dir && sha256sum ${artifact_base}-ota.zip > ${artifact_base}-ota.zip.sha256)"
      return 0
    fi
    [[ -f "$ota_zip" ]] || die "OTA ZIP not found: $ota_zip (run 'DIOS-build.sh --device $DIOS_DEVICE build' first)."
    mkdir -p "$out_dir"
    cp -f "$ota_zip" "$out_zip"
    (cd "$out_dir" && sha256sum "${artifact_base}-ota.zip" > "${artifact_base}-ota.zip.sha256")
    export_avb_pkmd "$out_dir" "$artifact_base"
    log "Packaged release: $out_zip"
    return 0
  fi

  raw_img="$out_dir/${artifact_base}.raw.img"
  out_xz="$out_dir/${artifact_base}.img.xz"

  if [[ "$DRY_RUN" == true ]]; then
    log "[dry-run] mkdir -p $out_dir"
    log "[dry-run] Inspect $input_img (simg2img if sparse) -> $raw_img"
    log "[dry-run] xz -T0 -9e -c $raw_img > $out_xz"
    log "[dry-run] (cd $out_dir && sha256sum ${artifact_base}.img.xz > ${artifact_base}.img.xz.sha256)"
    return 0
  fi

  [[ -f "$input_img" ]] || die "Input image not found: $input_img"
  command -v xz >/dev/null 2>&1 || die "xz is required for packaging."
  mkdir -p "$out_dir"

  if is_sparse_image "$input_img"; then
    local simg2img_bin
    simg2img_bin="$(resolve_simg2img)" || die "simg2img is required to unsparse $input_img."
    log "Converting Android sparse image via $simg2img_bin..."
    "$simg2img_bin" "$input_img" "$raw_img"
  else
    log "Input image is already raw; copying..."
    cp -f "$input_img" "$raw_img"
  fi

  log "Compressing release image (xz -T0 -9e)..."
  xz -T0 -9e -c "$raw_img" > "$out_xz"
  rm -f "$raw_img"

  (cd "$out_dir" && sha256sum "${artifact_base}.img.xz" > "${artifact_base}.img.xz.sha256")
  log "Packaged release: $out_xz"
}

cmd_publish() {
  local release_dir="$DIOS_RELEASE_DIR"
  if [[ "$release_dir" != /* ]]; then
    release_dir="$DIOS_ROOT/$release_dir"
  fi
  local releases_repo="DEV-ICE-SOFTWARE-TECHNOLOGIES/DIOS-Releases"
  local releases_checkout="$HOME/DIOS-Releases"
  local release_tag="" signing_key="" gapps_pubkey=""

  while [[ $# -gt 0 ]]; do
    case "$1" in
      --release-dir)
        [[ $# -ge 2 ]] || die "--release-dir requires a path"
        release_dir="$2"
        shift 2
        ;;
      --releases-repo)
        [[ $# -ge 2 ]] || die "--releases-repo requires owner/repo"
        releases_repo="$2"
        shift 2
        ;;
      --releases-checkout)
        [[ $# -ge 2 ]] || die "--releases-checkout requires a directory"
        releases_checkout="$2"
        shift 2
        ;;
      --tag)
        [[ $# -ge 2 ]] || die "--tag requires a release tag"
        release_tag="$2"
        shift 2
        ;;
      --signing-key)
        [[ $# -ge 2 ]] || die "--signing-key requires a path"
        signing_key="$2"
        shift 2
        ;;
      --gapps-pubkey)
        [[ $# -ge 2 ]] || die "--gapps-pubkey requires 64-hex public key"
        gapps_pubkey="$2"
        shift 2
        ;;
      *)
        die "Unknown publish option: $1"
        ;;
    esac
  done

  local packager="$DIOS_ROOT/scripts/package-release.py"
  [[ -f "$packager" ]] || die "Missing packager script: $packager"
  local summary="$release_dir/release-summary.json"
  local index_path="$releases_checkout/catalog/devices-index.json"
  local index_sig="$releases_checkout/catalog/devices-index.json.sig"
  local schema_path="$releases_checkout/catalog/schema.json"
  local pubkey_file="$releases_checkout/catalog/release-pubkey.hex"

  if [[ "$DRY_RUN" == true ]]; then
    local tag_preview="${release_tag:-${DIOS_DEVICE}-$(date -u +%Y%m%d)}"
    local assets_preview="aura-recovery-${DIOS_DEVICE}.img dios-${DIOS_DEVICE}-manifest.toml dios-${DIOS_DEVICE}-manifest.toml.sig dios-${DIOS_DEVICE}-payload.part*.zst"
    if [[ -f "$summary" ]]; then
      tag_preview="$(python3 -c 'import json,sys; print(json.load(open(sys.argv[1]))["device_entry"]["latest"]["release_tag"])' "$summary")"
      assets_preview="$(python3 -c 'import json,sys; print(" ".join(json.load(open(sys.argv[1]))["publish_assets"]))' "$summary")"
    fi
    log "[dry-run] Verify release-summary.json, Ed25519 manifest signature, chunk sizes < 2 GiB, and exclude *-Offline.aura.zip"
    log "[dry-run] gh release create $tag_preview --repo $releases_repo --title 'DIOS $DIOS_DEVICE ($tag_preview)' --notes 'Signed DIOS release for $DIOS_DEVICE (GApps fetched dynamically from AURA-GApps).' $assets_preview"
    log "[dry-run] python3 $packager update-index --index $index_path --sig $index_sig --schema $schema_path --summary $summary${signing_key:+ --signing-key $signing_key}${gapps_pubkey:+ --gapps-pubkey $gapps_pubkey}"
    log "[dry-run] git -C $releases_checkout add catalog/devices-index.json catalog/devices-index.json.sig"
    log "[dry-run] git -C $releases_checkout commit -m 'chore(catalog): publish $tag_preview' && git -C $releases_checkout push"
    return 0
  fi

  [[ -f "$summary" ]] || die "Missing release-summary.json in $release_dir (run 'DIOS-build.sh --device $DIOS_DEVICE package' first)."
  [[ -d "$releases_checkout/.git" ]] || die "Missing DIOS-Releases checkout at $releases_checkout"
  command -v gh >/dev/null 2>&1 || die "gh CLI is required for publish."

  local asset_list=() tag_resolved="" manifest_asset="" manifest_sig_asset=""
  tag_resolved="$(python3 - "$summary" <<'PY'
import json, sys
s = json.load(open(sys.argv[1], encoding="utf-8"))
assets = s.get("publish_assets", [])
for a in assets:
    if "offline" in a.lower():
        sys.stderr.write(f"Refusing to publish offline GApps bundle: {a}\n")
        sys.exit(2)
print(s["device_entry"]["latest"]["release_tag"])
PY
)"
  release_tag="${release_tag:-$tag_resolved}"
  manifest_asset="$(python3 -c 'import json,sys; print(json.load(open(sys.argv[1]))["device_entry"]["latest"]["manifest_asset"])' "$summary")"
  manifest_sig_asset="$(python3 -c 'import json,sys; print(json.load(open(sys.argv[1]))["device_entry"]["latest"]["manifest_sig_asset"])' "$summary")"

  while IFS= read -r rel_name; do
    [[ -z "$rel_name" ]] && continue
    local abs_asset="$release_dir/$rel_name"
    [[ -f "$abs_asset" ]] || die "Missing release asset: $abs_asset"
    local sz
    sz="$(stat -c%s "$abs_asset")"
    if (( sz <= 0 || sz >= 2147483648 )); then
      die "Asset $rel_name size $sz bytes exceeds GitHub's 2 GiB limit."
    fi
    asset_list+=("$abs_asset")
  done < <(python3 -c 'import json,sys; [print(a) for a in json.load(open(sys.argv[1]))["publish_assets"]]' "$summary")

  python3 "$packager" verify \
    --index "$index_path" \
    --sig "$index_sig" \
    --schema "$schema_path" \
    --pubkey-file "$pubkey_file" \
    --manifest "$release_dir/$manifest_asset" \
    --manifest-sig "$release_dir/$manifest_sig_asset"

  log "Uploading ${#asset_list[@]} asset(s) to $releases_repo ($release_tag)..."
  gh release create "$release_tag" \
    --repo "$releases_repo" \
    --title "DIOS ${DIOS_DEVICE} (${release_tag})" \
    --notes "Signed DIOS release for ${DIOS_DEVICE}. Dynamic AURA-GApps are fetched directly from DEV-ICE-SOFTWARE-TECHNOLOGIES/AURA-GApps." \
    "${asset_list[@]}"

  local idx_args=(
    "$packager" update-index
    --index "$index_path"
    --sig "$index_sig"
    --schema "$schema_path"
    --summary "$summary"
  )
  [[ -n "$signing_key" ]] && idx_args+=(--signing-key "$signing_key")
  [[ -n "$gapps_pubkey" ]] && idx_args+=(--gapps-pubkey "$gapps_pubkey")
  python3 "${idx_args[@]}"

  git -C "$releases_checkout" add catalog/devices-index.json catalog/devices-index.json.sig
  git -C "$releases_checkout" commit -m "chore(catalog): publish ${release_tag}"
  git -C "$releases_checkout" push
  log "Published $release_tag and updated signed devices-index.json."
}

export_avb_pkmd() {
  local out_dir="$1"
  local artifact_base="$2"
  [[ "$DEV_AVB_LOCK_MODE" == "yellow-custom-key" ]] || return 0

  local pkmd_dst="$out_dir/${artifact_base}-pkmd.bin"
  if [[ -n "${DIOS_AVB_KEY_DIR:-}" && -f "${DIOS_AVB_KEY_DIR}/avb_pkmd.bin" ]]; then
    cp -f "${DIOS_AVB_KEY_DIR}/avb_pkmd.bin" "$pkmd_dst"
    log "Exported AVB pkmd.bin: $pkmd_dst"
    return 0
  fi

  local aura_root="$AURA_SIBLING_DIR"
  [[ "$aura_root" == /* ]] || aura_root="$DIOS_ROOT/$aura_root"
  local aura_host="$aura_root/target/release/aura"
  if [[ -x "$aura_host" && -n "${DIOS_AVB_KEY_DIR:-}" && -f "${DIOS_AVB_KEY_DIR}/vault-keys.enc" && -n "${DIOS_AVB_PASSPHRASE:-}" ]]; then
    "$aura_host" avb export-pkmd \
      --vault "${DIOS_AVB_KEY_DIR}/vault-keys.enc" \
      --output "$pkmd_dst" \
      --passphrase "$DIOS_AVB_PASSPHRASE"
    log "Exported AVB pkmd.bin via aura: $pkmd_dst"
  else
    warn "AVB Yellow pkmd.bin export skipped (provide avb_pkmd.bin or vault-keys.enc + DIOS_AVB_PASSPHRASE)."
  fi
}

cmd_hijack_recovery() {
  [[ $# -ge 1 ]] || die "Usage: DIOS-build.sh hijack-recovery <stock_img> [--out <out_img>]"
  local stock_img="$1"
  shift
  local out_img=""
  while [[ $# -gt 0 ]]; do
    case "$1" in
      --out|-o)
        [[ $# -ge 2 ]] || die "--out requires a path"
        out_img="$2"
        shift 2
        ;;
      *)
        die "Unknown hijack-recovery option: $1"
        ;;
    esac
  done
  if [[ -z "$out_img" ]]; then
    out_img="${stock_img%.img}-aura-hijack.img"
  fi

  local aura_root="$AURA_SIBLING_DIR"
  [[ "$aura_root" == /* ]] || aura_root="$DIOS_ROOT/$aura_root"
  local aura_host="$aura_root/target/release/aura"

  if [[ "$DRY_RUN" == true ]]; then
    log "[dry-run] $aura_host recovery convert $stock_img --mode stock --out $out_img"
    return 0
  fi

  [[ -f "$stock_img" ]] || die "Stock image not found: $stock_img"
  if [[ -x "$aura_host" ]]; then
    "$aura_host" recovery convert "$stock_img" --mode stock --out "$out_img"
  else
    (cd "$aura_root" && cargo run --release -p aura-cli -- recovery convert "$stock_img" --mode stock --out "$out_img")
  fi
  log "Hijacked recovery image written to $out_img"
}

cmd_dsu() {
  local product
  product="$(lunch_product_name "$DIOS_LUNCH_TARGET")"
  local input_img
  input_img="$(resolve_system_img "$product")"
  local adb_bin="${ADB_BIN:-}"
  if [[ -z "$adb_bin" ]]; then
    if command -v adb >/dev/null 2>&1; then
      adb_bin="$(command -v adb)"
    else
      adb_bin="$HOME/.android-sdk/platform-tools/adb"
    fi
  fi

  while [[ $# -gt 0 ]]; do
    case "$1" in
      --input)
        [[ $# -ge 2 ]] || die "--input requires a path"
        input_img="$2"
        shift 2
        ;;
      *)
        die "Unknown dsu option: $1"
        ;;
    esac
  done

  local out_dir="$DIOS_ROOT/out"
  local raw_img="$out_dir/dios_system.raw.img"
  local gz_img="$out_dir/dios_system.img.gz"

  if [[ "$DRY_RUN" == true ]]; then
    log "[dry-run] Prepare raw/gz DSU image from $input_img -> $gz_img"
    log "[dry-run] $adb_bin push $gz_img /storage/emulated/0/Download/dios_system.img.gz"
    log "[dry-run] $adb_bin shell am start-activity -n com.android.dynsystem/com.android.dynsystem.VerificationActivity -a android.os.image.action.START_INSTALL ..."
    return 0
  fi

  [[ -f "$input_img" ]] || die "Input image not found: $input_img"
  [[ -x "$adb_bin" ]] || die "adb not found: $adb_bin"
  mkdir -p "$out_dir"

  if is_sparse_image "$input_img"; then
    local simg2img_bin
    simg2img_bin="$(resolve_simg2img)" || die "simg2img is required to unsparse $input_img."
    log "Converting sparse image via $simg2img_bin..."
    "$simg2img_bin" "$input_img" "$raw_img"
  else
    cp -f "$input_img" "$raw_img"
  fi

  local raw_size
  raw_size="$(stat -c%s "$raw_img")"
  log "Fast-compressing DSU image (raw=$raw_size bytes)..."
  if command -v pigz >/dev/null 2>&1; then
    pigz -1 -c "$raw_img" > "$gz_img"
  else
    gzip -1 -c "$raw_img" > "$gz_img"
  fi

  log "Pushing $gz_img to device..."
  "$adb_bin" push "$gz_img" /storage/emulated/0/Download/dios_system.img.gz
  "$adb_bin" shell am start-activity \
    -n com.android.dynsystem/com.android.dynsystem.VerificationActivity \
    -a android.os.image.action.START_INSTALL \
    -d file:///storage/emulated/0/Download/dios_system.img.gz \
    --el KEY_SYSTEM_SIZE "$raw_size" \
    --el KEY_USERDATA_SIZE 2147483648 \
    --ez KEY_ENABLE_WHEN_COMPLETED true
  log "DSU installer launched on device. Confirm and tap Restart when ready."
}

cmd_deploy() {
  local image_path=""
  local slot=""
  local reboot_bootloader=false
  local wipe_data=false

  while [[ $# -gt 0 ]]; do
    case "$1" in
      --image)
        [[ $# -ge 2 ]] || die "--image requires a path"
        image_path="$2"
        shift 2
        ;;
      --slot)
        [[ $# -ge 2 ]] || die "--slot requires a value (a, b, current)"
        slot="$2"
        shift 2
        ;;
      --reboot-bootloader)
        reboot_bootloader=true
        shift
        ;;
      --wipe)
        wipe_data=true
        shift
        ;;
      *)
        die "Unknown deploy option: $1"
        ;;
    esac
  done

  if [[ -z "$image_path" ]]; then
    local product
    product="$(lunch_product_name "$DIOS_LUNCH_TARGET")"
    image_path="$(resolve_system_img "$product")"
  fi

  if [[ -d "$HOME/.android-sdk/platform-tools" ]]; then
    PATH="$HOME/.android-sdk/platform-tools:$PATH"
    export PATH
  fi

  if [[ "$DRY_RUN" == true ]]; then
    if [[ "$reboot_bootloader" == true ]]; then
      log "[dry-run] adb reboot fastboot"
    fi
    log "[dry-run] fastboot devices"
    if [[ "$image_path" == *.xz ]]; then
      log "[dry-run] xz -dc $image_path > $DIOS_ROOT/out/tmp/deploy-system.img"
    fi
    if [[ -n "$slot" ]]; then
      log "[dry-run] fastboot --slot=$slot flash system <image>"
    else
      log "[dry-run] fastboot flash system <image>"
    fi
    if [[ "$wipe_data" == true ]]; then
      log "[dry-run] fastboot -w"
    fi
    return 0
  fi

  command -v fastboot >/dev/null 2>&1 || die "fastboot not found."
  [[ -f "$image_path" ]] || die "Image not found: $image_path"

  if [[ "$reboot_bootloader" == true ]]; then
    command -v adb >/dev/null 2>&1 || die "adb not found for --reboot-bootloader."
    adb reboot fastboot
    sleep 3
  fi

  local flash_img="$image_path"
  local tmp_img=""
  if [[ "$image_path" == *.xz ]]; then
    command -v xz >/dev/null 2>&1 || die "xz required to decompress $image_path."
    mkdir -p "$DIOS_ROOT/out/tmp"
    tmp_img="$DIOS_ROOT/out/tmp/deploy-system.img"
    log "Decompressing $image_path..."
    xz -dc "$image_path" > "$tmp_img"
    flash_img="$tmp_img"
  fi

  local fb_devices
  fb_devices="$(fastboot devices)"
  [[ -n "$fb_devices" ]] || die "No fastboot device detected."

  if [[ -n "$slot" ]]; then
    fastboot "--slot=$slot" flash system "$flash_img"
  else
    fastboot flash system "$flash_img"
  fi

  if [[ "$wipe_data" == true ]]; then
    fastboot -w
  fi

  if [[ -n "$tmp_img" ]]; then
    rm -f "$tmp_img"
  fi
  log "Deploy complete."
}

while [[ $# -gt 0 ]]; do
  case "$1" in
    --dry-run)
      DRY_RUN=true
      shift
      ;;
    --no-reexec)
      NO_REEXEC=true
      shift
      ;;
    --container)
      [[ $# -ge 2 ]] || die "--container requires an argument"
      DIOS_DISTROBOX_NAME="$2"
      CONTAINER_EXPLICIT=true
      shift 2
      ;;
    --device)
      [[ $# -ge 2 ]] || die "--device requires an argument"
      DIOS_DEVICE="$2"
      shift 2
      ;;
    --gapps)
      [[ $# -ge 2 ]] || die "--gapps requires an argument (dios_snapdragon, core, none)"
      DIOS_GAPPS="$2"
      GAPPS_EXPLICIT=true
      shift 2
      ;;
    --require-gapps)
      REQUIRE_GAPPS=true
      shift
      ;;
    --lunch)
      [[ $# -ge 2 ]] || die "--lunch requires an argument"
      DIOS_LUNCH_TARGET="$2"
      LUNCH_EXPLICIT=true
      shift 2
      ;;
    --build-aura)
      BUILD_AURA=true
      shift
      ;;
    -j|--jobs)
      [[ $# -ge 2 ]] || die "--jobs requires an argument"
      DIOS_BUILD_JOBS="$2"
      JOBS_OVERRIDDEN=true
      shift 2
      ;;
    -h|--help)
      usage
      exit 0
      ;;
    -*)
      die "Unknown global option: $1"
      ;;
    *)
      break
      ;;
  esac
done

[[ $# -ge 1 ]] || {
  usage
  exit 1
}

COMMAND="$1"
shift

if [[ "$COMMAND" == "devices" ]]; then
  cmd_devices "$@"
  exit 0
fi

load_device_config

case "$COMMAND" in
  stage)
    cmd_stage "$@"
    ;;
  extract-pixel)
    cmd_extract_pixel "$@"
    ;;
  hijack-recovery)
    cmd_hijack_recovery "$@"
    ;;
  init)
    cmd_init "$@"
    ;;
  sync)
    cmd_sync "$@"
    ;;
  clean)
    cmd_clean "$@"
    ;;
  build)
    cmd_build "$@"
    ;;
  package)
    cmd_package "$@"
    ;;
  publish)
    cmd_publish "$@"
    ;;
  dsu)
    cmd_dsu "$@"
    ;;
  deploy)
    cmd_deploy "$@"
    ;;
  *)
    die "Unknown command: $COMMAND"
    ;;
esac
