#!/usr/bin/env bash
set -euo pipefail

DIOS_ROOT="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/.." && pwd)"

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
DIOS_DEVICE="${DIOS_DEFAULT_DEVICE:-myron}"
DIOS_GAPPS="${DIOS_DEFAULT_GAPPS:-none}"
ORIG_ARGS=("$@")

usage() {
  cat <<'EOF'
Usage: DIOS-build.sh [GLOBAL OPTIONS] <COMMAND> [COMMAND OPTIONS]

Global Options:
  --dry-run                 Print commands without executing them
  --container <name>        Force Distrobox delegation into <name> (optional fallback)
  --device <myron|gsi>      Select target device (default from DIOS.cfg: myron)
  --gapps <profile>         Set WITH_AURA_GAPPS (none|dios_snapdragon|core|microg; default: none)
  --lunch <target>          Override AOSP lunch target
  -j, --jobs <count>        Override parallel build jobs (default: 20 for full image, 32 for components)
  -h, --help                Show this help message

Commands:
  init                      Initialize Clean AOSP checkout in aosp-src/ and link DIOS modules
  sync                      Sync AOSP source tree and refresh DIOS module staging
  clean [--installclean|--rust]
                            Clean AOSP build artifacts (or Rust targets with --rust)
  build [--dev] [target...] Run Soong build (myron default: otapackage; gsi default: systemimage;
                            USE_CCACHE=0, -j20, GOMEMLIMIT=18GiB, -Xmx4g);
                            --dev sets WITH_DEXPREOPT=false for fast dev builds
                            (component fast-build: DIOSBridge DIOSShell diosd DIOSFallbackThemeOverlay with -j32, -Xmx4g)
  package [--input <path>] [--output-dir <dir>]
                            gsi: simg2img -> xz -T0 -9e + SHA-256
                            myron: copy OTA ZIP -> out/releases/DIOS-myron-*.zip + SHA-256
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

resolve_target_defaults() {
  case "$DIOS_DEVICE" in
    myron)
      if [[ "$LUNCH_EXPLICIT" == false ]]; then
        DIOS_LUNCH_TARGET="dios_myron-trunk_staging-userdebug"
      fi
      DIOS_DEFAULT_BUILD_TARGET="${DIOS_DEFAULT_BUILD_TARGET:-otapackage}"
      ;;
    gsi)
      if [[ "$LUNCH_EXPLICIT" == false ]]; then
        DIOS_LUNCH_TARGET="dios_arm64-trunk_staging-userdebug"
      fi
      DIOS_DEFAULT_BUILD_TARGET="${DIOS_DEFAULT_BUILD_TARGET:-systemimage}"
      ;;
    *)
      die "Unsupported --device '$DIOS_DEVICE'. Expected: myron or gsi."
      ;;
  esac

  case "$DIOS_GAPPS" in
    none|dios_snapdragon|core|microg) ;;
    *)
      die "Unsupported --gapps '$DIOS_GAPPS'. Expected: none, dios_snapdragon, core, or microg."
      ;;
  esac
}

stage_local_manifest() {
  local aosp_dir="$DIOS_ROOT/aosp-src"
  local manifest_src="$DIOS_ROOT/aosp/local_manifests/myron.xml"
  local manifest_dst_dir="$aosp_dir/.repo/local_manifests"
  local manifest_dst="$manifest_dst_dir/myron.xml"

  if [[ "$DIOS_DEVICE" == "myron" ]]; then
    [[ -f "$manifest_src" ]] || die "Missing local manifest: $manifest_src"
    if [[ "$DRY_RUN" == true ]]; then
      log "[dry-run] Stage local manifest: $manifest_src -> $manifest_dst"
    else
      mkdir -p "$manifest_dst_dir"
      cp -f "$manifest_src" "$manifest_dst"
    fi
  else
    if [[ "$DRY_RUN" == true ]]; then
      log "[dry-run] Hide local manifest for gsi target: rm -f $manifest_dst"
    else
      rm -f "$manifest_dst"
    fi
  fi
}

link_dios_modules() {
  local aosp_dir="$DIOS_ROOT/aosp-src"
  local rel_paths=(
    "vendor/dios"
    "device/dios/sm8850-common"
    "device/dios/myron"
    "device/dios/gsi"
    "packages/services/DIOSBridge"
    "packages/services/DIOSDaemon"
    "packages/apps/DIOSShell"
  )

  # Remove stale GSI/vendor paths moved or replaced to prevent Soong errors.
  for stale in "device/dios/gsi/fonts" "device/dios/gsi/overlays" "vendor/dios/Android.bp"; do
    if [[ -e "$aosp_dir/$stale" || -L "$aosp_dir/$stale" ]]; then
      if [[ "$DRY_RUN" == true ]]; then
        log "[dry-run] Remove stale staged directory: $aosp_dir/$stale"
      else
        rm -rf "${aosp_dir:?}/$stale"
      fi
    fi
  done

  for rel in "${rel_paths[@]}"; do
    local src="$DIOS_ROOT/aosp/$rel"
    local dst="$aosp_dir/$rel"
    [[ -d "$src" ]] || die "Missing DIOS module source directory: $src"

    if [[ "$DRY_RUN" == true ]]; then
      log "[dry-run] Link $dst -> $src"
      continue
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
  done

  stage_local_manifest

  local shell_so="$DIOS_ROOT/DIOS-UI/target/aarch64-linux-android/release/libdios_android.so"
  local shell_jni_dst="$aosp_dir/packages/apps/DIOSShell/jni/arm64-v8a/libdios_android.so"
  if [[ -f "$shell_so" ]]; then
    if [[ "$DRY_RUN" == true ]]; then
      log "[dry-run] Stage $shell_jni_dst <- $shell_so"
    else
      mkdir -p "$(dirname -- "$shell_jni_dst")"
      [[ -L "$shell_jni_dst" ]] && rm -f "$shell_jni_dst"
      ln -f "$shell_so" "$shell_jni_dst" 2>/dev/null || cp -f "$shell_so" "$shell_jni_dst"
    fi
  fi
}

preflight_checks() {
  local is_full_image="$1"
  local aosp_dir="$DIOS_ROOT/aosp-src"

  if [[ "$DIOS_DEVICE" == "myron" && "$is_full_image" == true ]]; then
    local vendor_mk="$aosp_dir/vendor/xiaomi/myron/myron-vendor.mk"
    if [[ ! -f "$vendor_mk" ]]; then
      if [[ "$DRY_RUN" == true ]]; then
        warn "Extracted vendor tree missing ($vendor_mk). Run: ./aosp/device/dios/myron/extract-files/extract-myron-vendor.sh --firmware <path-to-hyperos-firmware>"
      else
        die "Missing extracted POCO F8 Ultra vendor tree ($vendor_mk). Run: ./aosp/device/dios/myron/extract-files/extract-myron-vendor.sh --firmware <path-to-hyperos-firmware>"
      fi
    fi
  fi

  if [[ "$DIOS_GAPPS" != "none" ]]; then
    local gapps_mk="$aosp_dir/vendor/aura-gapps/profiles/${DIOS_GAPPS}.mk"
    if [[ ! -f "$gapps_mk" ]]; then
      if [[ "$DRY_RUN" == true ]]; then
        warn "AURA-GApps profile missing ($gapps_mk). Link or clone vendor/aura-gapps before building with --gapps $DIOS_GAPPS."
      else
        die "Missing AURA-GApps profile ($gapps_mk). Clone DEV-ICE-SOFTWARE-TECHNOLOGIES/AURA-GApps into $aosp_dir/vendor/aura-gapps."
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
    for crate_dir in "$DIOS_ROOT/DIOS-UI" "$DIOS_ROOT/aosp/packages/services/DIOSDaemon"; do
      if [[ -f "$crate_dir/Cargo.toml" ]]; then
        log "Cleaning Rust targets in $crate_dir..."
        if [[ "$DRY_RUN" == true ]]; then
          log "[dry-run] (cd $crate_dir && cargo clean)"
        else
          (cd "$crate_dir" && cargo clean)
        fi
      fi
    done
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
      systemimage|otapackage|dist|vendorimage|bootimage|superimage)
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

  if [[ "$DRY_RUN" == true ]]; then
    link_dios_modules
    if [[ "$use_ccache_val" == "1" ]]; then
      log "[dry-run] export USE_CCACHE=1 CCACHE_EXEC=$ccache_exec CCACHE_DIR=$ccache_dir CCACHE_SLOPPINESS=$ccache_slop CCACHE_COMPRESS=1 CCACHE_COMPRESSLEVEL=3"
    else
      log "[dry-run] export USE_CCACHE=0 (ccache disabled; using incremental out/)"
    fi
    log "[dry-run] (cd $aosp_dir && source build/envsetup.sh && WITH_AURA_GAPPS=$DIOS_GAPPS lunch $DIOS_LUNCH_TARGET && WITH_AURA_GAPPS=$DIOS_GAPPS USE_CCACHE=$use_ccache_val GOMEMLIMIT=$gomemlimit GOGC=$gogc _JAVA_OPTIONS=\"$java_opts\"$dexpreopt_note m ${make_args[*]} ${targets[*]})"
    return 0
  fi

  [[ -f "$aosp_dir/build/envsetup.sh" ]] || die "AOSP source tree missing in $aosp_dir. Run init/sync first."
  link_dios_modules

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
      *)
        die "Unknown package option: $1"
        ;;
    esac
  done

  local stamp artifact_base raw_img out_xz out_zip
  stamp="$(date +%Y%m%d-%H%M%S)"
  artifact_base="DIOS-${DIOS_DEVICE}-${stamp}"

  if [[ "$DIOS_DEVICE" == "myron" ]]; then
    local ota_zip=""
    if [[ -f "$input_img" && "$input_img" == *.zip ]]; then
      ota_zip="$input_img"
    else
      ota_zip="$(find "$DIOS_ROOT/aosp-src/out/target/product/myron" -maxdepth 1 -name 'dios_myron-ota*.zip' -printf '%T@ %p\n' 2>/dev/null | sort -nr | head -n 1 | cut -d' ' -f2- || true)"
      ota_zip="${ota_zip:-$DIOS_ROOT/aosp-src/out/target/product/myron/dios_myron-ota.zip}"
    fi
    out_zip="$out_dir/${artifact_base}.zip"
    if [[ "$DRY_RUN" == true ]]; then
      log "[dry-run] mkdir -p $out_dir"
      log "[dry-run] cp -f $ota_zip $out_zip"
      log "[dry-run] (cd $out_dir && sha256sum ${artifact_base}.zip > ${artifact_base}.zip.sha256)"
      return 0
    fi
    [[ -f "$ota_zip" ]] || die "OTA ZIP not found: $ota_zip (run 'DIOS-build.sh --device myron build' first)."
    mkdir -p "$out_dir"
    cp -f "$ota_zip" "$out_zip"
    (cd "$out_dir" && sha256sum "${artifact_base}.zip" > "${artifact_base}.zip.sha256")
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
      [[ $# -ge 2 ]] || die "--device requires an argument (myron or gsi)"
      DIOS_DEVICE="$2"
      shift 2
      ;;
    --gapps)
      [[ $# -ge 2 ]] || die "--gapps requires an argument (none, dios_snapdragon, core, microg)"
      DIOS_GAPPS="$2"
      shift 2
      ;;
    --lunch)
      [[ $# -ge 2 ]] || die "--lunch requires an argument"
      DIOS_LUNCH_TARGET="$2"
      LUNCH_EXPLICIT=true
      shift 2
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

resolve_target_defaults

COMMAND="$1"
shift

case "$COMMAND" in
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
