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
MODE="auto"
IN_CONTAINER=false
SKIP_DISK_CHECK=false

usage() {
  cat <<'EOF'
Usage: setup-env.sh [OPTIONS]

Automated multi-host environment setup for DIOS (Arch/SteamOS native, Ubuntu 26.04 native, or Distrobox fallback).

Options:
  --dry-run                         Print planned actions without modifying the system
  --mode <auto|arch-native|steamos-native|ubuntu-native|distrobox-host>
                                    Override OS mode detection (default: auto)
  --in-container                    Run container-side Ubuntu 26.04 provisioning only
  --container <name>                Override Distrobox container name (default from DIOS.cfg)
  --skip-disk-check                 Do not fail if free space is below DIOS_MIN_DISK_GB
  -h, --help                        Show this help message
EOF
}

log() {
  printf '[setup-env] %s\n' "$*"
}

warn() {
  printf '[setup-env] WARNING: %s\n' "$*" >&2
}

die() {
  printf '[setup-env] ERROR: %s\n' "$*" >&2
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

while [[ $# -gt 0 ]]; do
  case "$1" in
    --dry-run)
      DRY_RUN=true
      shift
      ;;
    --mode)
      [[ $# -ge 2 ]] || die "--mode requires an argument"
      MODE="$2"
      shift 2
      ;;
    --in-container)
      IN_CONTAINER=true
      shift
      ;;
    --container)
      [[ $# -ge 2 ]] || die "--container requires an argument"
      DIOS_DISTROBOX_NAME="$2"
      shift 2
      ;;
    --skip-disk-check)
      SKIP_DISK_CHECK=true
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

ccache_enabled() {
  [[ "${DIOS_ENABLE_CCACHE:-false}" == "true" || "${USE_CCACHE:-0}" == "1" ]]
}

detect_mode() {
  local requested="${MODE}"
  if [[ "$requested" == "auto" && "${DIOS_BUILD_MODE:-auto}" != "auto" ]]; then
    requested="$DIOS_BUILD_MODE"
  fi

  if [[ "$requested" != "auto" ]]; then
    case "$requested" in
      arch-native|steamos-native|ubuntu-native|distrobox-host)
        printf '%s\n' "$requested"
        return 0
        ;;
      *)
        die "Invalid --mode '$requested'. Expected: auto, arch-native, steamos-native, ubuntu-native, or distrobox-host."
        ;;
    esac
  fi

  local os_id="" os_version="" os_like=""
  if [[ -r /etc/os-release ]]; then
    # shellcheck source=/dev/null
    source /etc/os-release
    os_id="${ID:-}"
    os_version="${VERSION_ID:-}"
    os_like="${ID_LIKE:-}"
  fi

  if [[ -f /run/.containerenv || -f /.dockerenv ]] && [[ "$os_id" == "ubuntu" ]]; then
    printf 'ubuntu-native\n'
    return 0
  fi

  if [[ "$os_id" == "ubuntu" ]]; then
    if [[ "$os_version" != "26.04" ]]; then
      warn "Detected Ubuntu $os_version (recommended: 26.04 LTS); proceeding with ubuntu-native mode."
    fi
    printf 'ubuntu-native\n'
    return 0
  fi

  if [[ "$os_id" == "steamos" ]]; then
    if [[ "${DIOS_USE_DISTROBOX:-false}" == "true" ]]; then
      printf 'distrobox-host\n'
    else
      printf 'steamos-native\n'
    fi
    return 0
  fi

  if [[ "$os_id" == "arch" || "$os_like" == *"arch"* ]]; then
    if [[ "${DIOS_USE_DISTROBOX:-false}" == "true" ]]; then
      printf 'distrobox-host\n'
    else
      printf 'arch-native\n'
    fi
    return 0
  fi

  die "Unsupported host OS (ID='${os_id:-unknown}', ID_LIKE='${os_like:-unknown}'). Supported: Arch/SteamOS native, Ubuntu 26.04 LTS, or Distrobox."
}

check_disk_space() {
  local avail_gb
  avail_gb="$(df -BG --output=avail "$DIOS_ROOT" | awk 'NR==2 {gsub(/G/,"",$1); print $1}')"
  if [[ -z "$avail_gb" ]]; then
    die "Unable to determine free disk space at $DIOS_ROOT"
  fi

  if (( avail_gb < DIOS_MIN_DISK_GB )); then
    if [[ "$SKIP_DISK_CHECK" == true || "$DRY_RUN" == true ]]; then
      warn "Disk pre-check: ${avail_gb}G free at $DIOS_ROOT (recommended >= ${DIOS_MIN_DISK_GB}G)."
    else
      die "Insufficient disk space at $DIOS_ROOT: ${avail_gb}G free, need >= ${DIOS_MIN_DISK_GB}G (pass --skip-disk-check to override)."
    fi
  else
    log "Disk pre-check PASS: ${avail_gb}G free at $DIOS_ROOT (>= ${DIOS_MIN_DISK_GB}G required)."
  fi
}

ensure_zram() {
  local zram_gb="${DIOS_ZRAM_SIZE_GB:-24}"
  local min_bytes=$(( zram_gb * 1024 * 1024 * 1024 * 99 / 100 ))
  local active_zram_bytes=0

  if [[ -r /proc/swaps ]]; then
    active_zram_bytes="$(awk 'NR>1 && $1 ~ /^\/dev\/zram/ {sum += $3 * 1024} END {printf "%.0f", sum+0}' /proc/swaps)"
  fi

  if (( active_zram_bytes >= min_bytes )); then
    log "ZRAM check PASS: active /dev/zram >= ${zram_gb}G."
    return 0
  fi

  log "Configuring persistent ${zram_gb}G zstd-ZRAM (priority 100) via systemd..."
  if [[ "$DRY_RUN" == true ]]; then
    log "[dry-run] Would install /etc/systemd/system/aosp-zram.service (${zram_gb}G zstd /dev/zram0, swapon -p 100)"
    log "[dry-run] Would run sudo systemctl daemon-reload && sudo systemctl enable --now aosp-zram.service"
    return 0
  fi

  local service_tmp
  service_tmp="$(mktemp)"
  cat >"$service_tmp" <<EOF
[Unit]
Description=Enable ${zram_gb}GB zstd ZRAM for AOSP Builds
After=local-fs.target

[Service]
Type=oneshot
RemainAfterExit=yes
ExecStart=/usr/bin/bash -c 'set -e; modprobe zram; if ! grep -Fq /dev/zram0 /proc/swaps; then echo zstd > /sys/block/zram0/comp_algorithm; echo ${zram_gb}G > /sys/block/zram0/disksize; mkswap /dev/zram0; swapon -p 100 /dev/zram0; fi'
ExecStop=/usr/bin/bash -c '! grep -Fq /dev/zram0 /proc/swaps || swapoff /dev/zram0'

[Install]
WantedBy=multi-user.target
EOF

  sudo install -m 0644 "$service_tmp" /etc/systemd/system/aosp-zram.service
  rm -f "$service_tmp"
  sudo systemctl daemon-reload
  sudo systemctl enable --now aosp-zram.service
}

ensure_vm_tuning() {
  local sysctl_conf="/etc/sysctl.d/99-dios-aosp.conf"
  log "Configuring kernel VM tuning ($sysctl_conf)..."
  if [[ "$DRY_RUN" == true ]]; then
    log "[dry-run] Would install $sysctl_conf (vm.swappiness=100, vm.page-cluster=0, vm.vfs_cache_pressure=50, vm.dirty_ratio=15, vm.dirty_background_ratio=5)"
    log "[dry-run] Would run sudo sysctl --system"
    return 0
  fi

  local conf_tmp
  conf_tmp="$(mktemp)"
  cat >"$conf_tmp" <<'EOF'
# DIOS / AOSP 17 Build Host VM Tuning (MOTHERBASE: ZRAM priority 100 + NVMe swap priority 10)
vm.swappiness=100
vm.page-cluster=0
vm.vfs_cache_pressure=50
vm.dirty_ratio=15
vm.dirty_background_ratio=5
EOF
  sudo install -m 0644 "$conf_tmp" "$sysctl_conf"
  rm -f "$conf_tmp"
  sudo sysctl --system
}

ensure_swapfile() {
  local swap_file="$1"
  local min_bytes=$(( DIOS_SWAP_SIZE_GB * 1024 * 1024 * 1024 * 99 / 100 ))
  local active_file_bytes=0
  local target_active=false

  if [[ -r /proc/swaps ]]; then
    if grep -Fq "$swap_file " /proc/swaps; then
      target_active=true
    fi
    active_file_bytes="$(awk 'NR>1 && $2 == "file" {sum += $3 * 1024} END {printf "%.0f", sum+0}' /proc/swaps)"
  fi

  if [[ "$target_active" == true ]] && (( active_file_bytes >= min_bytes )); then
    log "Swap check PASS: $swap_file is active (total file swap >= ${DIOS_SWAP_SIZE_GB}G)."
    return 0
  fi

  if (( active_file_bytes >= min_bytes )); then
    log "Swap check PASS: active file swap >= ${DIOS_SWAP_SIZE_GB}G."
    return 0
  fi

  log "Configuring persistent ${DIOS_SWAP_SIZE_GB}G swapfile at $swap_file via systemd (priority 10, no /etc/fstab edits)..."
  if [[ "$DRY_RUN" == true ]]; then
    log "[dry-run] Would create ${DIOS_SWAP_SIZE_GB}G swapfile at $swap_file (fallocate/dd, chmod 600, mkswap)"
    log "[dry-run] Would install /etc/systemd/system/aosp-swap.service (swapon -p 10) and run systemctl enable --now aosp-swap.service"
    return 0
  fi

  if [[ ! -f "$swap_file" ]]; then
    if ! sudo fallocate -l "${DIOS_SWAP_SIZE_GB}G" "$swap_file" 2>/dev/null; then
      sudo dd if=/dev/zero of="$swap_file" bs=1M count="$(( DIOS_SWAP_SIZE_GB * 1024 ))" status=progress
    fi
  fi
  sudo chmod 600 "$swap_file"
  if ! grep -qx 'swap' < <(sudo blkid -o value -s TYPE "$swap_file" 2>/dev/null || true); then
    sudo mkswap "$swap_file"
  fi

  local service_tmp
  service_tmp="$(mktemp)"
  cat >"$service_tmp" <<EOF
[Unit]
Description=Enable ${DIOS_SWAP_SIZE_GB}GB AOSP Swapfile
After=local-fs.target
ConditionPathExists=${swap_file}

[Service]
Type=oneshot
RemainAfterExit=yes
ExecStart=/usr/bin/bash -c '/usr/bin/grep -Fq ${swap_file} /proc/swaps || /usr/bin/swapon -p 10 ${swap_file}'
ExecStop=/usr/bin/bash -c '! /usr/bin/grep -Fq ${swap_file} /proc/swaps || /usr/bin/swapoff ${swap_file}'

[Install]
WantedBy=multi-user.target
EOF

  sudo install -m 0644 "$service_tmp" /etc/systemd/system/aosp-swap.service
  rm -f "$service_tmp"
  sudo systemctl daemon-reload
  sudo systemctl enable --now aosp-swap.service
}

ensure_monofolder_dirs() {
  log "Ensuring monofolder directories exist under $DIOS_ROOT..."
  run_cmd mkdir -p "$DIOS_ROOT/aosp-src" "$HOME/.local/bin"
  if ccache_enabled; then
    run_cmd mkdir -p "$DIOS_ROOT/.ccache"
  fi
}

configure_ccache() {
  if ! ccache_enabled; then
    log "ccache disabled (USE_CCACHE=0; incremental out/ active)."
    return 0
  fi

  local ccache_dir="$DIOS_ROOT/.ccache"
  run_cmd mkdir -p "$ccache_dir"
  if command -v ccache >/dev/null 2>&1; then
    log "Configuring ccache (${DIOS_CCACHE_SIZE}) at $ccache_dir..."
    if [[ "$DRY_RUN" == true ]]; then
      log "[dry-run] ccache -d $ccache_dir -M $DIOS_CCACHE_SIZE -F 0 && ccache -d $ccache_dir -o compression=true -o compression_level=3"
    else
      ccache -d "$ccache_dir" -M "$DIOS_CCACHE_SIZE" -F 0
      ccache -d "$ccache_dir" -o compression=true -o compression_level=3
    fi
  elif [[ "$DRY_RUN" == true ]]; then
    log "[dry-run] Would configure ccache (${DIOS_CCACHE_SIZE}) at $ccache_dir after package install"
  else
    warn "ccache binary not found; skipping ccache configuration."
  fi
}

ensure_repo_and_rust() {
  if ! command -v repo >/dev/null 2>&1 && [[ ! -x "$HOME/.local/bin/repo" ]]; then
    log "Installing git-repo to $HOME/.local/bin/repo..."
    run_cmd mkdir -p "$HOME/.local/bin"
    run_cmd curl -fsSL https://storage.googleapis.com/git-repo-downloads/repo -o "$HOME/.local/bin/repo"
    run_cmd chmod +x "$HOME/.local/bin/repo"
  else
    log "repo tool already available."
  fi

  if ! command -v cargo >/dev/null 2>&1 && [[ ! -x "$HOME/.cargo/bin/cargo" ]]; then
    log "Installing Rust toolchain via rustup..."
    if [[ "$DRY_RUN" == true ]]; then
      log "[dry-run] curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y --default-toolchain stable --component rustfmt,clippy"
    else
      curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y --default-toolchain stable --component rustfmt,clippy
    fi
  else
    log "Rust toolchain already installed."
  fi
}

provision_arch() {
  local packages=(
    git git-lfs gnupg flex bison base-devel zip unzip curl rsync bc
    xz pigz python libxml2 libxslt fontconfig erofs-utils squashfs-tools
    shellcheck android-tools pkgconf openssl wayland libxkbcommon
    vulkan-tools ncurses zlib
  )

  log "Provisioning native Arch/SteamOS build dependencies..."
  run_cmd sudo pacman -S --needed --noconfirm "${packages[@]}"
  ensure_repo_and_rust
  configure_ccache
}

provision_ubuntu() {
  local packages=(
    git git-lfs gnupg flex bison build-essential zip curl
    zlib1g-dev libc6-dev-i386 x11proto-dev libx11-dev lib32z1-dev
    libgl1-mesa-dev libxml2-utils xsltproc unzip fontconfig
    python3 python-is-python3 rsync bc ccache xz-utils
    android-sdk-libsparse-utils erofs-utils squashfs-tools shellcheck
    adb fastboot pkg-config libssl-dev libwayland-dev libxkbcommon-dev
    vulkan-tools
  )

  log "Provisioning Ubuntu 26.04 build dependencies..."
  run_cmd sudo apt-get update
  run_cmd sudo apt-get install -y "${packages[@]}"
  ensure_repo_and_rust
  configure_ccache
}

container_exists() {
  local target="$1"
  grep -Fxq "$target" < <(
    distrobox list --no-color 2>/dev/null \
      | awk -F'|' 'NR>1 {gsub(/^[ \t]+|[ \t]+$/, "", $2); if ($2 != "") print $2}'
  )
}

setup_distrobox_host() {
  if [[ "$DRY_RUN" == false ]]; then
    command -v distrobox >/dev/null 2>&1 || die "distrobox is required on Arch/SteamOS hosts."
    if ! command -v podman >/dev/null 2>&1 && ! command -v docker >/dev/null 2>&1; then
      die "podman or docker is required for distrobox."
    fi
  elif ! command -v distrobox >/dev/null 2>&1; then
    warn "[dry-run] distrobox not installed on this host; showing planned actions."
  fi

  ensure_swapfile "$DIOS_SWAP_FILE_DISTROBOX"
  ensure_monofolder_dirs

  if [[ "$DRY_RUN" == false ]] && container_exists "$DIOS_DISTROBOX_NAME"; then
    log "Distrobox container '$DIOS_DISTROBOX_NAME' already exists."
  else
    log "Creating Distrobox container '$DIOS_DISTROBOX_NAME' ($DIOS_DISTROBOX_IMAGE)..."
    run_cmd distrobox create --yes --name "$DIOS_DISTROBOX_NAME" --image "$DIOS_DISTROBOX_IMAGE"
  fi

  local container_args=("$DIOS_ROOT/scripts/setup-env.sh" "--in-container")
  if [[ "$DRY_RUN" == true ]]; then
    container_args+=("--dry-run")
  fi
  if [[ "$SKIP_DISK_CHECK" == true ]]; then
    container_args+=("--skip-disk-check")
  fi

  log "Running container provisioning inside '$DIOS_DISTROBOX_NAME'..."
  if [[ "$DRY_RUN" == true ]]; then
    log "[dry-run] distrobox enter $DIOS_DISTROBOX_NAME -- ${container_args[*]}"
    provision_ubuntu
  else
    distrobox enter "$DIOS_DISTROBOX_NAME" -- "${container_args[@]}"
  fi
}

main() {
  if [[ "$IN_CONTAINER" == true ]]; then
    log "Mode: ubuntu-container (--in-container)"
    ensure_monofolder_dirs
    provision_ubuntu
    log "Container setup complete."
    return 0
  fi

  local resolved_mode
  resolved_mode="$(detect_mode)"
  log "Detected mode: $resolved_mode (DIOS_ROOT=$DIOS_ROOT)"
  check_disk_space

  case "$resolved_mode" in
    arch-native|steamos-native)
      ensure_zram
      ensure_swapfile "$DIOS_SWAP_FILE_NATIVE"
      ensure_vm_tuning
      ensure_monofolder_dirs
      provision_arch
      ;;
    ubuntu-native)
      ensure_swapfile "$DIOS_SWAP_FILE_NATIVE"
      ensure_monofolder_dirs
      provision_ubuntu
      ;;
    distrobox-host)
      setup_distrobox_host
      ;;
  esac

  log "Environment setup complete."
}

main
