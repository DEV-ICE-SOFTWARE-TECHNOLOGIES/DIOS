#!/usr/bin/env bash
#
# SPDX-FileCopyrightText: DEV-ICE-SOFTWARE-TECHNOLOGIES / DIOS Project
# SPDX-License-Identifier: Apache-2.0
#
# Automated hygiene, zero-blob, Clean-AOSP, manifest & devices.toml audit gate.
# Exits 0 only when every single check passes.
#

set -euo pipefail

DIOS_ROOT="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$DIOS_ROOT"

FAILURES=0

pass() {
  printf '[audit] PASS: %s\n' "$*"
}

fail() {
  printf '[audit] FAIL: %s\n' "$*" >&2
  FAILURES=$((FAILURES + 1))
}

# 1. Zero-Blob & Size Guard over tracked Git files
check_blobs_and_sizes() {
  local blob_hits="" size_hits="" file sz
  while IFS= read -r -d '' file; do
    case "$file" in
      aosp/vendor/dios/aura/prebuilt/*|aosp/vendor/aura-gapps/*|*.pub|pkmd.bin|*/pkmd.bin|*.apk|*.so|*.ko|*.jar|*.img|*.dtb|*.zip|*.xz|*.tgz|*.tar.gz|*.jks|*.keystore|*.pem|*.pk8|*.p12)
        blob_hits="${blob_hits}  $file"$'\n'
        ;;
    esac
    if [[ -f "$file" ]]; then
      case "$file" in
        *.ttf|*.otf|DIOS.png) continue ;;
      esac
      sz="$(stat -c%s "$file")"
      if (( sz > 5242880 )); then
        size_hits="${size_hits}  $file (${sz} bytes)"$'\n'
      fi
    fi
  done < <(git ls-files -z)

  if [[ -n "$blob_hits" ]]; then
    fail "Tracked binary/blob files detected:\n$blob_hits"
  elif [[ -n "$size_hits" ]]; then
    fail "Tracked files > 5 MiB (not allowlisted):\n$size_hits"
  else
    pass "Zero-Blob & file-size guard"
  fi
}

# 2. Internal-Docs & Checkout Leak Guard
check_internal_leaks() {
  local leaks="" file base
  while IFS= read -r -d '' file; do
    base="$(basename -- "$file")"
    case "$file" in
      aosp-src/*|out/*|refs/*|aosp/local_manifests/*|aosp/vendor/aura-gapps/*)
        leaks="${leaks}  $file"$'\n'
        continue
        ;;
    esac
    case "$base" in
      AGENTS.md|PROGRESS.md|CURRENT_BLOCKER.md|PLAN.md|PLAN-*.md|PLAN_*.md)
        leaks="${leaks}  $file"$'\n'
        ;;
    esac
  done < <(git ls-files -z)

  if [[ -n "$leaks" ]]; then
    fail "Internal docs or checkout leaks tracked in Git:\n$leaks"
  else
    pass "Internal-docs & checkout leak guard"
  fi
}

# 3. Zero-Third-Party-Repos Guard (Clean AOSP 17 + DIOS monorepo + local extract-files only)
check_zero_third_party_repos() {
  local pattern='lolipuru|LineageOS|K90PM|device/qcom/sepolicy|kernel/xiaomi|qcom-caf'
  local hits=""
  hits="$(grep -rnIE -i --exclude='audit-monorepo.sh' "$pattern" manifests/ devices.toml scripts/ aosp/ 2>/dev/null || true)"
  if [[ -n "$hits" ]]; then
    printf '%s\n' "$hits" >&2
    fail "Forbidden third-party ROM/kernel repo reference detected"
  elif grep -rnI -i "lineage" aosp/vendor/dios/ aosp/device/dios/ >/dev/null 2>&1; then
    grep -rnI -i "lineage" aosp/vendor/dios/ aosp/device/dios/ >&2 || true
    fail "Forbidden 'lineage' reference found in aosp/vendor/dios/ or aosp/device/dios/"
  else
    pass "Zero-Third-Party-Repos & lineage-free guard"
  fi
}

# 4. devices.toml schema & path existence guard
check_devices_toml() {
  if [[ ! -r "$DIOS_ROOT/devices.toml" ]]; then
    fail "Missing devices.toml"
    return 0
  fi

  if python3 - "$DIOS_ROOT/devices.toml" "$DIOS_ROOT" <<'PY'
import os, sys, tomllib

toml_path, root = sys.argv[1], sys.argv[2]
with open(toml_path, "rb") as f:
    data = tomllib.load(f)

devices = data.get("devices")
if not isinstance(devices, dict) or not devices:
    sys.stderr.write("devices.toml must define a non-empty [devices] table\n")
    sys.exit(1)

aura = data.get("aura")
if not isinstance(aura, dict):
    sys.stderr.write("devices.toml must define an [aura] table\n")
    sys.exit(1)
if aura.get("source") not in ("sibling", "release"):
    sys.stderr.write(f"Invalid [aura].source: {aura.get('source')!r} (expected sibling|release)\n")
    sys.exit(1)
for key in ("recovery_bin", "daemon_bin"):
    val = aura.get(key, "")
    if not val:
        sys.stderr.write(f"[aura] missing required key '{key}'\n")
        sys.exit(1)
    if "lite" in str(val).lower():
        sys.stderr.write(f"[aura].{key} must not contain 'lite': {val}\n")
        sys.exit(1)

required = ("lunch_target", "device_dir", "build_target")
for dev_id, d in devices.items():
    for key in required:
        if not d.get(key):
            sys.stderr.write(f"Device '{dev_id}' missing required key '{key}'\n")
            sys.exit(1)
    if not isinstance(d.get("aura_engine"), bool):
        sys.stderr.write(f"Device '{dev_id}' must set boolean aura_engine\n")
        sys.exit(1)
    if d.get("aura_recovery_mode") not in ("native", "stock-hijack"):
        sys.stderr.write(
            f"Device '{dev_id}' invalid aura_recovery_mode: {d.get('aura_recovery_mode')!r}\n"
        )
        sys.exit(1)
    if d.get("avb_lock_mode") not in ("none", "orange-unlocked", "yellow-custom-key"):
        sys.stderr.write(
            f"Device '{dev_id}' invalid avb_lock_mode: {d.get('avb_lock_mode')!r}\n"
        )
        sys.exit(1)
    if not os.path.isdir(os.path.join(root, d["device_dir"])):
        sys.stderr.write(f"Device '{dev_id}' device_dir missing: {d['device_dir']}\n")
        sys.exit(1)
    soc_common = d.get("soc_common", "")
    if soc_common and not os.path.isdir(os.path.join(root, "aosp", "device", "dios", soc_common)):
        sys.stderr.write(f"Device '{dev_id}' soc_common missing: aosp/device/dios/{soc_common}\n")
        sys.exit(1)
    for m in d.get("manifests", []):
        if not os.path.isfile(os.path.join(root, m)):
            sys.stderr.write(f"Device '{dev_id}' manifest missing: {m}\n")
            sys.exit(1)
    es = d.get("extract_script", "")
    if es and not os.path.isfile(os.path.join(root, es)):
        sys.stderr.write(f"Device '{dev_id}' extract_script missing: {es}\n")
        sys.exit(1)
PY
  then
    pass "devices.toml schema & path guard"
  else
    fail "devices.toml validation failed"
  fi
}

# 5. XML validity guard
check_xml() {
  if ! command -v xmllint >/dev/null 2>&1; then
    fail "xmllint not found"
    return 0
  fi

  local bad=0 f
  while IFS= read -r -d '' f; do
    if ! xmllint --noout "$f" 2>&1; then
      bad=1
    fi
  done < <(find manifests aosp/vendor/dios aosp/device/dios aosp/packages -name '*.xml' -print0 2>/dev/null)

  if (( bad != 0 )); then
    fail "XML validation failed"
  else
    pass "XML validity guard (manifests/, aosp/vendor/dios/, aosp/device/dios/, aosp/packages/)"
  fi
}

# 6. Retired Rust-UI & MicroG guard
check_no_legacy_rust_ui_or_microg() {
  local pattern='DIOS-UI|DIOSShell|DIOSBridge|DIOSFallbackThemeOverlay|libdios_android|dios-desktop|microg'
  local hits=""
  hits="$(grep -rnIE -i --exclude='audit-monorepo.sh' "$pattern" aosp/ scripts/ devices.toml DIOS.cfg README.md 2>/dev/null | grep -v '/target/' | grep -vE '^scripts/DIOS-build\.sh:[0-9]+: +"(packages/apps/DIOSShell|packages/services/DIOSBridge|vendor/dios/overlays/DIOSFallbackThemeOverlay)" \\$' || true)"
  if [[ -n "$hits" ]]; then
    printf '%s\n' "$hits" >&2
    fail "Legacy Rust-UI or MicroG reference detected"
  else
    pass "Zero legacy Rust-UI & zero MicroG guard"
  fi
}

# 6. Shell script syntax & shellcheck guard
check_shell() {
  local scripts=() f
  for f in scripts/*.sh; do
    [[ -f "$f" ]] && scripts+=("$f")
  done
  while IFS= read -r -d '' f; do
    scripts+=("$f")
  done < <(find aosp/device/dios -path '*/extract-files/extract-*.sh' -print0 2>/dev/null)

  if (( ${#scripts[@]} == 0 )); then
    pass "Shell script guard (none found)"
    return 0
  fi

  local bad=0
  for f in "${scripts[@]}"; do
    if ! bash -n "$f"; then
      bad=1
    fi
  done
  if command -v shellcheck >/dev/null 2>&1; then
    if ! shellcheck "${scripts[@]}"; then
      bad=1
    fi
  else
    fail "shellcheck not found"
    return 0
  fi

  if (( bad != 0 )); then
    fail "Shell syntax / shellcheck failed"
  else
    pass "Shell syntax & shellcheck guard (${#scripts[@]} scripts)"
  fi
}

check_blobs_and_sizes
check_internal_leaks
check_zero_third_party_repos
check_devices_toml
check_xml
check_no_legacy_rust_ui_or_microg
check_shell

if (( FAILURES > 0 )); then
  printf '[audit] FAILED with %d error(s).\n' "$FAILURES" >&2
  exit 1
fi

printf '[audit] ALL CHECKS PASSED.\n'
