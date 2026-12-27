#!/usr/bin/env bash
#
# SPDX-FileCopyrightText: DEV-ICE-SOFTWARE-TECHNOLOGIES / DIOS Project
# SPDX-License-Identifier: Apache-2.0
#
# Standalone Stock HyperOS vendor extractor for POCO F8 Ultra (myron / SM8850).
# Generates gitignored vendor/xiaomi/{myron,sm8850-common} trees including
# Qualcomm Hexagon HTP V81 / QNN libraries and optional prebuilt kernel fallback.
#

set -euo pipefail

SCRIPT_DIR="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd)"
DIOS_ROOT="$(cd -- "$SCRIPT_DIR/../../../../.." && pwd)"
MANIFEST="$SCRIPT_DIR/proprietary-files-myron.txt"
AOSP_ROOT="$DIOS_ROOT/aosp-src"
FIRMWARE_PATH=""
DRY_RUN=false
WORK_DIR=""

usage() {
  cat <<'EOF'
Usage: extract-myron-vendor.sh --firmware <path> [OPTIONS]

Options:
  --firmware <path>     Path to Stock HyperOS payload.bin, OTA .zip, or extracted directory
                        containing vendor/, odm/, vendor_dlkm/, boot.img, dtbo.img
  --aosp-root <path>    Target AOSP source tree (default: <DIOS_ROOT>/aosp-src)
  --manifest <path>     Override proprietary file list (default: proprietary-files-myron.txt)
  --dry-run             Show planned actions without writing vendor files
  -h, --help            Show this help message
EOF
}

log() {
  printf '[extract-myron-vendor] %s\n' "$*"
}

warn() {
  printf '[extract-myron-vendor] WARNING: %s\n' "$*" >&2
}

die() {
  printf '[extract-myron-vendor] ERROR: %s\n' "$*" >&2
  exit 1
}

cleanup() {
  if [[ -n "$WORK_DIR" && -d "$WORK_DIR" ]]; then
    rm -rf "$WORK_DIR"
  fi
}
trap cleanup EXIT

while [[ $# -gt 0 ]]; do
  case "$1" in
    --firmware)
      [[ $# -ge 2 ]] || die "--firmware requires a path"
      FIRMWARE_PATH="$2"
      shift 2
      ;;
    --aosp-root)
      [[ $# -ge 2 ]] || die "--aosp-root requires a path"
      AOSP_ROOT="$2"
      shift 2
      ;;
    --manifest)
      [[ $# -ge 2 ]] || die "--manifest requires a path"
      MANIFEST="$2"
      shift 2
      ;;
    --dry-run)
      DRY_RUN=true
      shift
      ;;
    -h|--help)
      usage
      exit 0
      ;;
    *)
      die "Unknown option: $1"
      ;;
  esac
done

[[ -n "$FIRMWARE_PATH" ]] || {
  usage
  die "--firmware is required"
}
[[ -r "$MANIFEST" ]] || die "Manifest not readable: $MANIFEST"

MYRON_VENDOR_DIR="$AOSP_ROOT/vendor/xiaomi/myron"
COMMON_VENDOR_DIR="$AOSP_ROOT/vendor/xiaomi/sm8850-common"
SRC_DIR=""

prepare_source_dir() {
  if [[ "$DRY_RUN" == true ]]; then
    log "[dry-run] Inspect firmware source: $FIRMWARE_PATH"
    SRC_DIR="$FIRMWARE_PATH"
    return 0
  fi

  [[ -e "$FIRMWARE_PATH" ]] || die "Firmware path does not exist: $FIRMWARE_PATH"

  if [[ -d "$FIRMWARE_PATH" ]]; then
    SRC_DIR="$FIRMWARE_PATH"
    return 0
  fi

  WORK_DIR="$(mktemp -d -t dios-myron-extract-XXXXXX)"
  local payload_file="$FIRMWARE_PATH"

  if [[ "$FIRMWARE_PATH" == *.zip ]]; then
    command -v unzip >/dev/null 2>&1 || die "unzip is required to extract payload.bin from $FIRMWARE_PATH"
    log "Extracting payload.bin from OTA archive..."
    unzip -o -j "$FIRMWARE_PATH" payload.bin -d "$WORK_DIR" >/dev/null
    payload_file="$WORK_DIR/payload.bin"
  fi

  [[ -f "$payload_file" ]] || die "payload.bin not found at $payload_file"

  local img_dir="$WORK_DIR/images"
  mkdir -p "$img_dir"
  if command -v payload-dumper-go >/dev/null 2>&1; then
    log "Extracting partitions via payload-dumper-go..."
    payload-dumper-go -p "boot,dtbo,odm,vendor,vendor_dlkm" -o "$img_dir" "$payload_file"
  elif command -v ota_extractor >/dev/null 2>&1; then
    log "Extracting partitions via ota_extractor..."
    ota_extractor -payload "$payload_file" -output_dir "$img_dir" -partitions "boot,dtbo,odm,vendor,vendor_dlkm"
  else
    die "Install payload-dumper-go or ota_extractor to unpack $payload_file (or pass an already-extracted directory)."
  fi

  SRC_DIR="$WORK_DIR/fs"
  mkdir -p "$SRC_DIR"
  for part in boot dtbo; do
    if [[ -f "$img_dir/${part}.img" ]]; then
      cp -f "$img_dir/${part}.img" "$SRC_DIR/${part}.img"
    fi
  done

  for part in odm vendor vendor_dlkm; do
    local pimg="$img_dir/${part}.img"
    [[ -f "$pimg" ]] || continue
    local pdst="$SRC_DIR/$part"
    mkdir -p "$pdst"
    if command -v fsck.erofs >/dev/null 2>&1 && fsck.erofs --extract="$pdst" "$pimg" >/dev/null 2>&1; then
      log "Unpacked $part.img (EROFS)"
    elif command -v 7z >/dev/null 2>&1 && 7z x -y "-o$pdst" "$pimg" >/dev/null 2>&1; then
      log "Unpacked $part.img (7z)"
    elif command -v debugfs >/dev/null 2>&1; then
      log "Unpacking $part.img via debugfs..."
      debugfs -R "rdump / $pdst" "$pimg" >/dev/null 2>&1 || warn "Partial debugfs unpack for $part.img"
    else
      warn "No mountless extractor (fsck.erofs / 7z / debugfs) found for $part.img"
    fi
  done
}

extract_blobs() {
  local found_count=0
  local missing_count=0
  local myron_files=()
  local common_files=()
  local has_prebuilt_dtbo=false

  if [[ "$DRY_RUN" == false ]]; then
    mkdir -p "$MYRON_VENDOR_DIR/proprietary" "$MYRON_VENDOR_DIR/prebuilt" "$COMMON_VENDOR_DIR/proprietary"
  fi

  while IFS= read -r raw_line || [[ -n "$raw_line" ]]; do
    local line="${raw_line%%#*}"
    line="$(printf '%s' "$line" | sed 's/^[[:space:]]*//;s/[[:space:]]*$//')"
    [[ -n "$line" ]] || continue

    local scope="${line%%:*}"
    local rel="${line#*:}"
    if [[ "$scope" == "$line" ]]; then
      scope="myron"
      rel="$line"
    fi

    local src_file="$SRC_DIR/$rel"
    if [[ "$DRY_RUN" == true ]]; then
      log "[dry-run] [$scope] $rel"
      continue
    fi

    if [[ ! -f "$src_file" ]]; then
      warn "Missing in firmware source: $rel"
      missing_count=$((missing_count + 1))
      continue
    fi

    local dst_file=""
    case "$scope" in
      prebuilt)
        dst_file="$MYRON_VENDOR_DIR/prebuilt/$(basename -- "$rel")"
        cp -f "$src_file" "$dst_file"
        if [[ "$(basename -- "$rel")" == "dtbo.img" ]]; then
          has_prebuilt_dtbo=true
        fi
        ;;
      common)
        dst_file="$COMMON_VENDOR_DIR/proprietary/$rel"
        mkdir -p "$(dirname -- "$dst_file")"
        cp -f "$src_file" "$dst_file"
        common_files+=("$rel")
        ;;
      myron)
        dst_file="$MYRON_VENDOR_DIR/proprietary/$rel"
        mkdir -p "$(dirname -- "$dst_file")"
        cp -f "$src_file" "$dst_file"
        myron_files+=("$rel")
        ;;
      *)
        warn "Unknown scope '$scope' for entry: $line"
        missing_count=$((missing_count + 1))
        continue
        ;;
    esac
    found_count=$((found_count + 1))
  done < "$MANIFEST"

  if [[ "$DRY_RUN" == true ]]; then
    log "[dry-run] Would generate vendor makefiles under:"
    log "[dry-run]   $COMMON_VENDOR_DIR"
    log "[dry-run]   $MYRON_VENDOR_DIR"
    return 0
  fi

  write_vendor_makefiles "$COMMON_VENDOR_DIR" "sm8850-common-vendor.mk" "${common_files[@]}"
  write_vendor_makefiles "$MYRON_VENDOR_DIR" "myron-vendor.mk" "${myron_files[@]}"

  cat > "$COMMON_VENDOR_DIR/BoardConfigVendor.mk" <<'EOF'
# Generated by extract-myron-vendor.sh (local, gitignored)
# SPDX-License-Identifier: Apache-2.0
EOF

  cat > "$MYRON_VENDOR_DIR/BoardConfigVendor.mk" <<EOF
# Generated by extract-myron-vendor.sh (local, gitignored)
# SPDX-License-Identifier: Apache-2.0
EOF
  if [[ "$has_prebuilt_dtbo" == true ]]; then
    printf 'BOARD_PREBUILT_DTBOIMAGE := vendor/xiaomi/myron/prebuilt/dtbo.img\n' >> "$MYRON_VENDOR_DIR/BoardConfigVendor.mk"
  fi

  log "Extraction complete: $found_count extracted, $missing_count missing."
  log "Generated: $COMMON_VENDOR_DIR/sm8850-common-vendor.mk"
  log "Generated: $MYRON_VENDOR_DIR/myron-vendor.mk"
}

write_vendor_makefiles() {
  local out_dir="$1"
  local mk_name="$2"
  shift 2
  local mk_path="$out_dir/$mk_name"

  {
    printf '# Generated by extract-myron-vendor.sh (local, gitignored)\n'
    printf '# SPDX-License-Identifier: Apache-2.0\n\n'
    printf 'PRODUCT_COPY_FILES += \\\n'
    local count="$#"
    local idx=0
    local f
    for f in "$@"; do
      idx=$((idx + 1))
      local dst=""
      case "$f" in
        vendor/*) dst="\$(TARGET_COPY_OUT_VENDOR)/${f#vendor/}" ;;
        odm/*) dst="\$(TARGET_COPY_OUT_ODM)/${f#odm/}" ;;
        product/*) dst="\$(TARGET_COPY_OUT_PRODUCT)/${f#product/}" ;;
        system_ext/*) dst="\$(TARGET_COPY_OUT_SYSTEM_EXT)/${f#system_ext/}" ;;
        *) dst="$f" ;;
      esac
      local suffix=" \\"
      if (( idx == count )); then
        suffix=""
      fi
      printf '    %s/proprietary/%s:%s%s\n' "${out_dir#"$AOSP_ROOT"/}" "$f" "$dst" "$suffix"
    done
    if (( count == 0 )); then
      printf '    \n'
    fi
  } > "$mk_path"

  cat > "$out_dir/Android.bp" <<'EOF'
// Generated by extract-myron-vendor.sh (local, gitignored)
// SPDX-License-Identifier: Apache-2.0

soong_namespace {
}
EOF
}

prepare_source_dir
extract_blobs
