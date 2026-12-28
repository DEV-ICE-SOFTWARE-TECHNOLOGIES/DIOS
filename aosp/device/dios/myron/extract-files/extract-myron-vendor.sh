#!/usr/bin/env bash
#
# SPDX-FileCopyrightText: DEV-ICE-SOFTWARE-TECHNOLOGIES / DIOS Project
# SPDX-License-Identifier: Apache-2.0
#
# Standalone Stock HyperOS vendor extractor for POCO F8 Ultra (myron / SM8850).
# Generates gitignored vendor/xiaomi/{myron,sm8850-common} trees including:
#   - Extracted reference blobs (Qualcomm Hexagon HTP V81 / QNN, FastRPC, UDFPS, DLKMs)
#   - Complete prebuilt Android 17 hardware partition images under vendor/xiaomi/myron/prebuilt/
#     (Image, dtb, boot.img, dtbo.img, vendor_boot.img, vendor.img, odm.img, vendor_dlkm.img, system_dlkm.img)
#

set -euo pipefail

SCRIPT_DIR="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd)"
DIOS_ROOT="$(cd -- "$SCRIPT_DIR/../../../../.." && pwd)"
MANIFEST="$SCRIPT_DIR/proprietary-files-myron.txt"
AOSP_ROOT="$DIOS_ROOT/aosp-src"
FIRMWARE_PATH=""
DRY_RUN=false
KEEP_WORKDIR=false
WORK_DIR=""

usage() {
  cat <<'EOF'
Usage: extract-myron-vendor.sh --firmware <path> [OPTIONS]

Options:
  --firmware <path>     Path to Stock HyperOS Fastboot .tgz/.tar.gz, payload.bin, OTA .zip,
                        or extracted directory containing vendor/, odm/, vendor_dlkm/, Image, dtb, dtbo.img
  --aosp-root <path>    Target AOSP source tree (default: <DIOS_ROOT>/aosp-src)
  --manifest <path>     Override proprietary file list (default: proprietary-files-myron.txt)
  --keep-workdir        Keep temporary NVMe extraction directory under out/tmp/ after run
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
  if [[ "$KEEP_WORKDIR" == false && -n "$WORK_DIR" && -d "$WORK_DIR" ]]; then
    rm -rf "$WORK_DIR"
  elif [[ "$KEEP_WORKDIR" == true && -n "$WORK_DIR" && -d "$WORK_DIR" ]]; then
    log "Keeping workdir: $WORK_DIR"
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
    --keep-workdir)
      KEEP_WORKDIR=true
      shift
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

# Prepend AOSP host tools so simg2img, lpunpack, fsck.erofs, debugfs, unpack_bootimg are found.
HOST_BIN_DIR="$AOSP_ROOT/out/host/linux-x86/bin"
if [[ -d "$HOST_BIN_DIR" ]]; then
  PATH="$HOST_BIN_DIR:$PATH"
  export PATH
fi

MYRON_VENDOR_DIR="$AOSP_ROOT/vendor/xiaomi/myron"
COMMON_VENDOR_DIR="$AOSP_ROOT/vendor/xiaomi/sm8850-common"
SRC_DIR=""

is_sparse_image() {
  local img="$1"
  local magic
  magic="$(od -An -tx1 -N4 "$img" 2>/dev/null | tr -d ' \n')"
  [[ "$magic" == "3aff26ed" ]]
}

unpack_fs_image() {
  local pimg="$1"
  local pdst="$2"
  local part_name="$3"

  mkdir -p "$pdst"
  if command -v fsck.erofs >/dev/null 2>&1 && fsck.erofs --extract="$pdst" "$pimg" >/dev/null 2>&1; then
    log "Unpacked $part_name (EROFS)"
  elif command -v 7z >/dev/null 2>&1 && 7z x -y "-o$pdst" "$pimg" >/dev/null 2>&1; then
    log "Unpacked $part_name (7z)"
  elif command -v debugfs >/dev/null 2>&1; then
    log "Unpacking $part_name via debugfs..."
    debugfs -R "rdump / $pdst" "$pimg" >/dev/null 2>&1 || warn "Partial debugfs unpack for $part_name"
  else
    warn "No mountless extractor (fsck.erofs / 7z / debugfs) found for $part_name"
  fi
}

extract_boot_artifacts() {
  local img_dir="$1"
  local prebuilt_stage="$2"
  local boot_img="$img_dir/boot.img"
  local vboot_img="$img_dir/vendor_boot.img"

  if [[ -f "$boot_img" ]]; then
    local boot_out="$WORK_DIR/boot"
    mkdir -p "$boot_out"
    if command -v unpack_bootimg >/dev/null 2>&1; then
      log "Extracting kernel Image from boot.img via unpack_bootimg..."
      unpack_bootimg --boot_img "$boot_img" --out "$boot_out" >/dev/null
    else
      log "Extracting kernel Image from boot.img via Python header v3/v4 parser..."
      python3 - "$boot_img" "$boot_out/kernel" <<'PY'
import struct, sys

src, dst = sys.argv[1], sys.argv[2]
with open(src, "rb") as f:
    hdr = f.read(64)
    if len(hdr) < 44 or hdr[:8] != b"ANDROID!":
        sys.stderr.write("Unsupported boot.img magic\n")
        sys.exit(1)
    kernel_size = struct.unpack_from("<I", hdr, 8)[0]
    header_version = struct.unpack_from("<I", hdr, 40)[0]
    if header_version < 3:
        sys.stderr.write(f"Unsupported boot header version {header_version} (expected >= 3)\n")
        sys.exit(1)
    if kernel_size == 0:
        sys.stderr.write("boot.img contains empty kernel\n")
        sys.exit(1)
    f.seek(4096)
    data = f.read(kernel_size)
if len(data) != kernel_size:
    sys.stderr.write("Truncated kernel payload in boot.img\n")
    sys.exit(1)
with open(dst, "wb") as out:
    out.write(data)
PY
    fi
    if [[ -f "$boot_out/kernel" ]]; then
      cp -f "$boot_out/kernel" "$prebuilt_stage/Image"
      cp -f "$boot_out/kernel" "$SRC_DIR/Image"
    fi
  fi

  if [[ -f "$vboot_img" ]]; then
    local vboot_out="$WORK_DIR/vendor_boot"
    mkdir -p "$vboot_out"
    if command -v unpack_bootimg >/dev/null 2>&1; then
      log "Extracting dtb from vendor_boot.img via unpack_bootimg..."
      unpack_bootimg --boot_img "$vboot_img" --out "$vboot_out" >/dev/null
    else
      log "Extracting dtb from vendor_boot.img via Python header v3/v4 parser..."
      python3 - "$vboot_img" "$vboot_out/dtb" <<'PY'
import struct, sys

src, dst = sys.argv[1], sys.argv[2]
with open(src, "rb") as f:
    hdr = f.read(2128)
    if len(hdr) < 2112 or hdr[:8] != b"VNDRBOOT":
        sys.stderr.write("Unsupported vendor_boot.img magic\n")
        sys.exit(1)
    header_version = struct.unpack_from("<I", hdr, 8)[0]
    page_size = struct.unpack_from("<I", hdr, 12)[0]
    vendor_ramdisk_size = struct.unpack_from("<I", hdr, 24)[0]
    header_size = struct.unpack_from("<I", hdr, 2096)[0]
    dtb_size = struct.unpack_from("<I", hdr, 2100)[0]
    if header_version < 3 or page_size == 0:
        sys.stderr.write(f"Unsupported vendor_boot header v{header_version}\n")
        sys.exit(1)
    if dtb_size == 0:
        sys.exit(0)
    def align(val, ps):
        return ((val + ps - 1) // ps) * ps
    dtb_offset = align(header_size, page_size) + align(vendor_ramdisk_size, page_size)
    f.seek(dtb_offset)
    data = f.read(dtb_size)
if len(data) != dtb_size:
    sys.stderr.write("Truncated dtb payload in vendor_boot.img\n")
    sys.exit(1)
with open(dst, "wb") as out:
    out.write(data)
PY
    fi
    if [[ -f "$vboot_out/dtb" ]]; then
      cp -f "$vboot_out/dtb" "$prebuilt_stage/dtb"
      cp -f "$vboot_out/dtb" "$SRC_DIR/dtb"
    fi
  fi
}

unpack_super_and_images() {
  local img_dir="$1"
  SRC_DIR="$WORK_DIR/fs"
  local prebuilt_stage="$SRC_DIR/prebuilt_images"
  mkdir -p "$SRC_DIR" "$prebuilt_stage"

  if [[ -f "$img_dir/super.img" ]]; then
    local super_raw="$img_dir/super.raw.img"
    if is_sparse_image "$img_dir/super.img"; then
      command -v simg2img >/dev/null 2>&1 || die "simg2img is required to unsparse super.img"
      log "Converting sparse super.img -> super.raw.img..."
      simg2img "$img_dir/super.img" "$super_raw"
      rm -f "$img_dir/super.img"
    else
      mv -f "$img_dir/super.img" "$super_raw"
    fi

    command -v lpunpack >/dev/null 2>&1 || die "lpunpack is required to unpack super.raw.img"
    local lp_dir="$WORK_DIR/lp"
    mkdir -p "$lp_dir"
    log "Unpacking logical partitions via lpunpack..."
    lpunpack "$super_raw" "$lp_dir"
    rm -f "$super_raw"

    for part in odm vendor vendor_dlkm system_dlkm; do
      local pimg=""
      if [[ -f "$lp_dir/${part}_a.img" ]]; then
        pimg="$lp_dir/${part}_a.img"
      elif [[ -f "$lp_dir/${part}.img" ]]; then
        pimg="$lp_dir/${part}.img"
      fi
      if [[ -n "$pimg" ]]; then
        unpack_fs_image "$pimg" "$SRC_DIR/$part" "$part"
        mv -f "$pimg" "$prebuilt_stage/${part}.img"
        log "Staged prebuilt logical partition: ${part}.img"
      else
        warn "Logical partition not found in super: $part"
      fi
    done
    rm -rf "$lp_dir"
  else
    for part in odm vendor vendor_dlkm system_dlkm; do
      if [[ -f "$img_dir/${part}.img" ]]; then
        unpack_fs_image "$img_dir/${part}.img" "$SRC_DIR/$part" "$part"
        cp -f "$img_dir/${part}.img" "$prebuilt_stage/${part}.img"
      fi
    done
  fi

  for part in boot dtbo vendor_boot; do
    if [[ -f "$img_dir/${part}.img" ]]; then
      cp -f "$img_dir/${part}.img" "$prebuilt_stage/${part}.img"
      cp -f "$img_dir/${part}.img" "$SRC_DIR/${part}.img"
    fi
  done

  extract_boot_artifacts "$img_dir" "$prebuilt_stage"
}

prepare_source_dir() {
  if [[ "$DRY_RUN" == true ]]; then
    log "[dry-run] Inspect firmware source: $FIRMWARE_PATH"
    SRC_DIR="$FIRMWARE_PATH"
    return 0
  fi

  [[ -e "$FIRMWARE_PATH" ]] || die "Firmware path does not exist: $FIRMWARE_PATH"

  mkdir -p "$DIOS_ROOT/out/tmp"

  if [[ -d "$FIRMWARE_PATH" ]]; then
    if [[ -f "$FIRMWARE_PATH/super.img" || -f "$FIRMWARE_PATH/images/super.img" ]]; then
      WORK_DIR="$(mktemp -d "$DIOS_ROOT/out/tmp/myron-extract-XXXXXX")"
      local local_img_dir="$FIRMWARE_PATH"
      [[ -f "$FIRMWARE_PATH/images/super.img" ]] && local_img_dir="$FIRMWARE_PATH/images"
      unpack_super_and_images "$local_img_dir"
      return 0
    fi
    SRC_DIR="$FIRMWARE_PATH"
    return 0
  fi

  WORK_DIR="$(mktemp -d "$DIOS_ROOT/out/tmp/myron-extract-XXXXXX")"
  local img_dir="$WORK_DIR/images"
  mkdir -p "$img_dir"

  if [[ "$FIRMWARE_PATH" == *.tgz || "$FIRMWARE_PATH" == *.tar.gz ]]; then
    log "Extracting Fastboot images from $FIRMWARE_PATH into NVMe workdir..."
    tar -xzf "$FIRMWARE_PATH" --wildcards --transform='s|.*/||' -C "$img_dir" \
      '*/images/super.img' \
      '*/images/boot.img' \
      '*/images/dtbo.img' \
      '*/images/vendor_boot.img' \
      '*/images/init_boot.img' \
      || warn "Some optional images were not matched in tar archive"
    [[ -f "$img_dir/super.img" ]] || die "super.img was not extracted from $FIRMWARE_PATH"
    unpack_super_and_images "$img_dir"
    return 0
  fi

  local payload_file="$FIRMWARE_PATH"
  if [[ "$FIRMWARE_PATH" == *.zip ]]; then
    command -v unzip >/dev/null 2>&1 || die "unzip is required to extract payload.bin from $FIRMWARE_PATH"
    log "Extracting payload.bin from OTA archive..."
    unzip -o -j "$FIRMWARE_PATH" payload.bin -d "$WORK_DIR" >/dev/null
    payload_file="$WORK_DIR/payload.bin"
  fi

  [[ -f "$payload_file" ]] || die "payload.bin not found at $payload_file"

  if command -v payload-dumper-go >/dev/null 2>&1; then
    log "Extracting partitions via payload-dumper-go..."
    payload-dumper-go -p "boot,dtbo,vendor_boot,odm,vendor,vendor_dlkm,system_dlkm" -o "$img_dir" "$payload_file"
  elif command -v ota_extractor >/dev/null 2>&1; then
    log "Extracting partitions via ota_extractor..."
    ota_extractor -payload "$payload_file" -output_dir "$img_dir" -partitions "boot,dtbo,vendor_boot,odm,vendor,vendor_dlkm,system_dlkm"
  else
    die "Install payload-dumper-go or ota_extractor to unpack $payload_file (or pass a Fastboot .tgz or extracted directory)."
  fi

  unpack_super_and_images "$img_dir"
}

stage_nfc_sku_configs() {
  local src_base sub f rel base mapped_rel dst_file already existing
  local nfc_staged=0
  local has_rf_conf=false

  for existing in "${myron_files[@]}"; do
    if [[ "$existing" == "odm/etc/libnfc-nxp_RF.conf" ]]; then
      has_rf_conf=true
      break
    fi
  done

  for src_base in "$SRC_DIR/odm/etc" "$SRC_DIR/vendor/etc"; do
    [[ -d "$src_base" ]] || continue
    for sub in "" "nfc" "nfc/eea" "nfc/gl" "nfc/global" "nfc/cn"; do
      local scan_dir="$src_base"
      [[ -n "$sub" ]] && scan_dir="$src_base/$sub"
      [[ -d "$scan_dir" ]] || continue
      for f in "$scan_dir"/libnfc-nxp_RF*.conf "$scan_dir"/libnfc-nxp*.conf "$scan_dir"/libnfc-nci*.conf; do
        [[ -f "$f" ]] || continue
        base="$(basename -- "$f")"
        rel="${f#"$src_base"/}"
        mapped_rel="odm/etc/$rel"
        dst_file="$MYRON_VENDOR_DIR/proprietary/$mapped_rel"

        already=false
        for existing in "${myron_files[@]}"; do
          if [[ "$existing" == "$mapped_rel" ]]; then
            already=true
            break
          fi
        done

        if [[ "$already" == false ]]; then
          mkdir -p "$(dirname -- "$dst_file")"
          cp -f "$f" "$dst_file"
          myron_files+=("$mapped_rel")
          nfc_staged=$((nfc_staged + 1))
        fi

        if [[ "$base" == "libnfc-nxp_RF.conf" || "$base" == *"libnfc-nxp_RF"*eea*.conf || "$base" == *"libnfc-nxp_RF"*EEA*.conf ]]; then
          if [[ "$has_rf_conf" == false && "$mapped_rel" != "odm/etc/libnfc-nxp_RF.conf" ]]; then
            mkdir -p "$MYRON_VENDOR_DIR/proprietary/odm/etc"
            cp -f "$f" "$MYRON_VENDOR_DIR/proprietary/odm/etc/libnfc-nxp_RF.conf"
            myron_files+=("odm/etc/libnfc-nxp_RF.conf")
            has_rf_conf=true
            nfc_staged=$((nfc_staged + 1))
            log "Mapped fallback NFC RF config: $mapped_rel -> odm/etc/libnfc-nxp_RF.conf"
          fi
        fi
      done
    done
  done

  log "NFC RF/SKU configs staged (EEA/GL/CN scan): ${nfc_staged} extra file(s), libnfc-nxp_RF.conf present=${has_rf_conf}"
}

extract_blobs() {
  local found_count=0
  local missing_count=0
  local myron_files=()
  local common_files=()
  local has_prebuilt_kernel=false
  local has_prebuilt_dtb=false
  local has_prebuilt_dtbo=false
  local has_prebuilt_vendor_boot=false
  local has_prebuilt_vendor=false
  local has_prebuilt_odm=false
  local has_prebuilt_vendor_dlkm=false
  local has_prebuilt_system_dlkm=false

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
        case "$(basename -- "$rel")" in
          Image) has_prebuilt_kernel=true ;;
          dtbo.img) has_prebuilt_dtbo=true ;;
        esac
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
    log "[dry-run] Would stage prebuilt images (Image, dtb, boot.img, dtbo.img, vendor_boot.img, vendor.img, odm.img, vendor_dlkm.img, system_dlkm.img)"
    log "[dry-run] Would generate vendor makefiles under:"
    log "[dry-run]   $COMMON_VENDOR_DIR"
    log "[dry-run]   $MYRON_VENDOR_DIR"
    return 0
  fi

  # Stage complete Android 17 prebuilt hardware partition images when available.
  local prebuilt_stage="$SRC_DIR/prebuilt_images"
  if [[ -d "$prebuilt_stage" ]]; then
    for img in Image dtb boot.img dtbo.img vendor_boot.img vendor.img odm.img vendor_dlkm.img system_dlkm.img; do
      if [[ -f "$prebuilt_stage/$img" ]]; then
        mv -f "$prebuilt_stage/$img" "$MYRON_VENDOR_DIR/prebuilt/$img"
        case "$img" in
          Image) has_prebuilt_kernel=true ;;
          dtb) has_prebuilt_dtb=true ;;
          dtbo.img) has_prebuilt_dtbo=true ;;
          vendor_boot.img) has_prebuilt_vendor_boot=true ;;
          vendor.img) has_prebuilt_vendor=true ;;
          odm.img) has_prebuilt_odm=true ;;
          vendor_dlkm.img) has_prebuilt_vendor_dlkm=true ;;
          system_dlkm.img) has_prebuilt_system_dlkm=true ;;
        esac
      fi
    done
  fi

  local use_prebuilt_images=false
  if [[ "$has_prebuilt_vendor" == true ]]; then
    use_prebuilt_images=true
  fi

  stage_nfc_sku_configs

  write_vendor_makefiles "$COMMON_VENDOR_DIR" "sm8850-common-vendor.mk" "$use_prebuilt_images" "${common_files[@]}"
  write_vendor_makefiles "$MYRON_VENDOR_DIR" "myron-vendor.mk" "$use_prebuilt_images" "${myron_files[@]}"

  cat > "$COMMON_VENDOR_DIR/BoardConfigVendor.mk" <<'EOF'
# Generated by extract-myron-vendor.sh (local, gitignored)
# SPDX-License-Identifier: Apache-2.0
EOF

  cat > "$MYRON_VENDOR_DIR/BoardConfigVendor.mk" <<'EOF'
# Generated by extract-myron-vendor.sh (local, gitignored)
# SPDX-License-Identifier: Apache-2.0
EOF
  if [[ "$has_prebuilt_kernel" == true ]]; then
    printf 'TARGET_NO_KERNEL := false\n' >> "$MYRON_VENDOR_DIR/BoardConfigVendor.mk"
    printf 'TARGET_PREBUILT_KERNEL := vendor/xiaomi/myron/prebuilt/Image\n' >> "$MYRON_VENDOR_DIR/BoardConfigVendor.mk"
  fi
  if [[ "$has_prebuilt_dtbo" == true ]]; then
    printf 'BOARD_PREBUILT_DTBOIMAGE := vendor/xiaomi/myron/prebuilt/dtbo.img\n' >> "$MYRON_VENDOR_DIR/BoardConfigVendor.mk"
  fi
  if [[ "$has_prebuilt_vendor_boot" == true ]]; then
    printf 'BOARD_PREBUILT_VENDOR_BOOTIMAGE := vendor/xiaomi/myron/prebuilt/vendor_boot.img\n' >> "$MYRON_VENDOR_DIR/BoardConfigVendor.mk"
  fi
  if [[ "$has_prebuilt_vendor" == true ]]; then
    printf 'BOARD_PREBUILT_VENDORIMAGE := vendor/xiaomi/myron/prebuilt/vendor.img\n' >> "$MYRON_VENDOR_DIR/BoardConfigVendor.mk"
  fi
  if [[ "$has_prebuilt_odm" == true ]]; then
    printf 'BOARD_PREBUILT_ODMIMAGE := vendor/xiaomi/myron/prebuilt/odm.img\n' >> "$MYRON_VENDOR_DIR/BoardConfigVendor.mk"
  fi
  if [[ "$has_prebuilt_vendor_dlkm" == true ]]; then
    printf 'BOARD_PREBUILT_VENDOR_DLKMIMAGE := vendor/xiaomi/myron/prebuilt/vendor_dlkm.img\n' >> "$MYRON_VENDOR_DIR/BoardConfigVendor.mk"
  fi
  if [[ "$has_prebuilt_system_dlkm" == true ]]; then
    printf 'BOARD_PREBUILT_SYSTEM_DLKMIMAGE := vendor/xiaomi/myron/prebuilt/system_dlkm.img\n' >> "$MYRON_VENDOR_DIR/BoardConfigVendor.mk"
  fi

  log "Extraction complete: $found_count extracted, $missing_count missing."
  log "Generated: $COMMON_VENDOR_DIR/sm8850-common-vendor.mk (${#common_files[@]} reference files, prebuilt_vendor=$use_prebuilt_images)"
  log "Generated: $MYRON_VENDOR_DIR/myron-vendor.mk (${#myron_files[@]} reference files, prebuilt_vendor=$use_prebuilt_images)"
  log "Prebuilt images: kernel=$has_prebuilt_kernel dtb=$has_prebuilt_dtb dtbo=$has_prebuilt_dtbo vendor_boot=$has_prebuilt_vendor_boot vendor=$has_prebuilt_vendor odm=$has_prebuilt_odm vendor_dlkm=$has_prebuilt_vendor_dlkm system_dlkm=$has_prebuilt_system_dlkm"
}

write_vendor_makefiles() {
  local out_dir="$1"
  local mk_name="$2"
  local prebuilt_mode="$3"
  shift 3
  local mk_path="$out_dir/$mk_name"
  local count="$#"

  {
    printf '# Generated by extract-myron-vendor.sh (local, gitignored)\n'
    printf '# SPDX-License-Identifier: Apache-2.0\n\n'
    if [[ "$prebuilt_mode" == true ]]; then
      printf '# Prebuilt vendor/odm/vendor_dlkm/system_dlkm partition images are active.\n'
      printf '# Verified reference blobs are preserved under proprietary/ without redundant\n'
      printf '# PRODUCT_COPY_FILES entries:\n'
      local f
      for f in "$@"; do
        printf '#   %s\n' "$f"
      done
    elif (( count > 0 )); then
      printf 'PRODUCT_COPY_FILES += \\\n'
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
          vendor_dlkm/*) dst="\$(TARGET_COPY_OUT_VENDOR_DLKM)/${f#vendor_dlkm/}" ;;
          system_dlkm/*) dst="\$(TARGET_COPY_OUT_SYSTEM_DLKM)/${f#system_dlkm/}" ;;
          *) dst="$f" ;;
        esac
        local suffix=" \\"
        if (( idx == count )); then
          suffix=""
        fi
        printf '    %s/proprietary/%s:%s%s\n' "${out_dir#"$AOSP_ROOT"/}" "$f" "$dst" "$suffix"
      done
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
