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
SKIP_RUST=false
TEST_JAVA=false
DO_INSTALL=false
PLATFORM_SIGN=false
ORIG_ARGS=("$@")
CONTAINER_NAME="${DIOS_APK_CONTAINER:-aosp17-build}"

ANDROID_SDK_ROOT="${ANDROID_SDK_ROOT:-$HOME/.android-sdk}"
ANDROID_BUILD_TOOLS="${ANDROID_BUILD_TOOLS:-$ANDROID_SDK_ROOT/build-tools/35.0.0}"
ANDROID_PLATFORM_JAR="${ANDROID_PLATFORM_JAR:-$ANDROID_SDK_ROOT/platforms/android-35/android.jar}"
ANDROID_NDK_ROOT="${ANDROID_NDK_ROOT:-$ANDROID_SDK_ROOT/ndk/27.2.12479018}"
ANDROID_DEBUG_KEYSTORE="${ANDROID_DEBUG_KEYSTORE:-$HOME/.android/debug.keystore}"
ADB_BIN="${ADB_BIN:-$ANDROID_SDK_ROOT/platform-tools/adb}"

usage() {
  cat <<'EOF'
Usage: DIOS-build-apk.sh [OPTIONS]

Build standalone signed ARM64 Android APKs (DIOSBridge.apk + DIOSShell.apk)
under out/apk/ without requiring a full AOSP checkout.

Options:
  --dry-run            Print commands without executing them
  --container <name>   Override Distrobox container (default: aosp17-build)
  --skip-rust          Skip cargo build --target aarch64-linux-android
  --test-java          Run DIOSBridgeProtocolTest on the host JVM before packaging
  --platform           Sign DIOSShell.apk with AOSP platform key (for fast ~10s UI updates on GSI)
  --install            Install APKs via adb (or DIOSShell-platform.apk when --platform is set) and launch DIOSShell
  -h, --help           Show this help message
EOF
}

log() {
  printf '[DIOS-build-apk] %s\n' "$*"
}

die() {
  printf '[DIOS-build-apk] ERROR: %s\n' "$*" >&2
  exit 1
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
    log "[dry-run] Host requires container delegation: distrobox enter $CONTAINER_NAME -- $DIOS_ROOT/scripts/DIOS-build-apk.sh ${ORIG_ARGS[*]}"
    NO_REEXEC=true
    return 0
  fi

  command -v distrobox >/dev/null 2>&1 || die "distrobox is required on this host."
  if ! container_exists "$CONTAINER_NAME"; then
    if container_exists "$DIOS_DISTROBOX_NAME"; then
      CONTAINER_NAME="$DIOS_DISTROBOX_NAME"
    else
      die "Distrobox container '$CONTAINER_NAME' not found."
    fi
  fi
  exec distrobox enter "$CONTAINER_NAME" -- "$DIOS_ROOT/scripts/DIOS-build-apk.sh" --no-reexec "${ORIG_ARGS[@]}"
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

ensure_debug_keystore() {
  if [[ -f "$ANDROID_DEBUG_KEYSTORE" ]]; then
    return 0
  fi
  log "Generating debug keystore at $ANDROID_DEBUG_KEYSTORE..."
  run_cmd mkdir -p "$(dirname -- "$ANDROID_DEBUG_KEYSTORE")"
  run_cmd keytool -genkey -v \
    -keystore "$ANDROID_DEBUG_KEYSTORE" \
    -storepass android \
    -alias androiddebugkey \
    -keypass android \
    -keyalg RSA \
    -keysize 2048 \
    -validity 10000 \
    -dname "CN=Android Debug,O=Android,C=US"
}

run_java_tests() {
  local bridge_dir="$DIOS_ROOT/aosp/packages/services/DIOSBridge"
  local test_out="$DIOS_ROOT/out/apk/java-test"
  log "Running DIOSBridgeProtocolTest on host JVM..."
  run_cmd rm -rf "$test_out"
  run_cmd mkdir -p "$test_out"
  run_cmd javac -d "$test_out" \
    "$bridge_dir/src/org/dios/bridge/DIOSBridgeProtocol.java" \
    "$bridge_dir/test/org/dios/bridge/DIOSBridgeProtocolTest.java"
  if [[ "$DRY_RUN" == true ]]; then
    log "[dry-run] java -cp $test_out org.dios.bridge.DIOSBridgeProtocolTest"
  else
    java -cp "$test_out" org.dios.bridge.DIOSBridgeProtocolTest
  fi
}

build_rust_ndk() {
  local ndk_bin="$ANDROID_NDK_ROOT/toolchains/llvm/prebuilt/linux-x86_64/bin"
  local clang_bin="$ndk_bin/aarch64-linux-android35-clang"
  local ar_bin="$ndk_bin/llvm-ar"

  if [[ "$DRY_RUN" == false ]]; then
    [[ -x "$clang_bin" ]] || die "NDK clang not found: $clang_bin"
    [[ -x "$ar_bin" ]] || die "NDK llvm-ar not found: $ar_bin"
  fi

  log "Cross-compiling dios-android (aarch64-linux-android, release)..."
  if [[ "$DRY_RUN" == true ]]; then
    log "[dry-run] (cd $DIOS_ROOT/DIOS-UI && cargo build -p dios-android --release --target aarch64-linux-android)"
    return 0
  fi

  (
    cd "$DIOS_ROOT/DIOS-UI"
    CARGO_TARGET_AARCH64_LINUX_ANDROID_LINKER="$clang_bin" \
    CC_aarch64_linux_android="$clang_bin" \
    AR_aarch64_linux_android="$ar_bin" \
      cargo build -p dios-android --release --target aarch64-linux-android
  )
}

sign_and_verify_apk() {
  local unaligned_apk="$1"
  local aligned_apk="$2"
  local final_apk="$3"

  run_cmd "$ANDROID_BUILD_TOOLS/zipalign" -f -p 4 "$unaligned_apk" "$aligned_apk"
  run_cmd "$ANDROID_BUILD_TOOLS/apksigner" sign \
    --ks "$ANDROID_DEBUG_KEYSTORE" \
    --ks-key-alias androiddebugkey \
    --ks-pass pass:android \
    --key-pass pass:android \
    --out "$final_apk" \
    "$aligned_apk"
  run_cmd "$ANDROID_BUILD_TOOLS/apksigner" verify --verbose "$final_apk"
}

package_bridge_apk() {
  local src_dir="$DIOS_ROOT/aosp/packages/services/DIOSBridge"
  local work_dir="$DIOS_ROOT/out/apk/work-bridge"
  local final_apk="$DIOS_ROOT/out/apk/DIOSBridge.apk"

  log "Packaging DIOSBridge.apk..."
  run_cmd rm -rf "$work_dir"
  run_cmd mkdir -p "$work_dir/res-flat" "$work_dir/classes" "$work_dir/dex"

  if [[ "$DRY_RUN" == true ]]; then
    log "[dry-run] aapt2 compile/link + javac + d8 + zipalign + apksigner -> $final_apk"
    return 0
  fi

  "$ANDROID_BUILD_TOOLS/aapt2" compile \
    --dir "$src_dir/res" \
    -o "$work_dir/res-compiled.zip"

  "$ANDROID_BUILD_TOOLS/aapt2" link \
    -I "$ANDROID_PLATFORM_JAR" \
    --manifest "$src_dir/AndroidManifest.xml" \
    --java "$work_dir/gen" \
    -o "$work_dir/unaligned.apk" \
    "$work_dir/res-compiled.zip"

  local java_files=()
  while IFS= read -r -d '' f; do
    java_files+=("$f")
  done < <(find "$src_dir/src" "$work_dir/gen" -name '*.java' -print0)

  javac -source 17 -target 17 -cp "$ANDROID_PLATFORM_JAR" -d "$work_dir/classes" "${java_files[@]}"

  local class_files=()
  while IFS= read -r -d '' c; do
    class_files+=("$c")
  done < <(find "$work_dir/classes" -name '*.class' -print0)

  "$ANDROID_BUILD_TOOLS/d8" \
    --min-api 31 \
    --lib "$ANDROID_PLATFORM_JAR" \
    --output "$work_dir/dex" \
    "${class_files[@]}"

  (cd "$work_dir/dex" && zip -q "$work_dir/unaligned.apk" classes.dex)
  sign_and_verify_apk "$work_dir/unaligned.apk" "$work_dir/aligned.apk" "$final_apk"
  log "Built $final_apk"
}

package_shell_apk() {
  local src_dir="$DIOS_ROOT/aosp/packages/apps/DIOSShell"
  local work_dir="$DIOS_ROOT/out/apk/work-shell"
  local so_path="$DIOS_ROOT/DIOS-UI/target/aarch64-linux-android/release/libdios_android.so"
  local final_apk="$DIOS_ROOT/out/apk/DIOSShell.apk"

  log "Packaging DIOSShell.apk..."
  run_cmd rm -rf "$work_dir"
  run_cmd mkdir -p "$work_dir/classes" "$work_dir/dex" "$work_dir/lib/arm64-v8a"

  if [[ "$DRY_RUN" == true ]]; then
    log "[dry-run] aapt2 link + javac + d8 + store libdios_android.so + zipalign + apksigner -> $final_apk"
    return 0
  fi

  [[ -f "$so_path" ]] || die "Compiled NDK library not found: $so_path"

  "$ANDROID_BUILD_TOOLS/aapt2" link \
    -I "$ANDROID_PLATFORM_JAR" \
    --manifest "$src_dir/AndroidManifest.xml" \
    -o "$work_dir/unaligned.apk"

  local java_files=()
  while IFS= read -r -d '' f; do
    java_files+=("$f")
  done < <(find "$src_dir/src" -name '*.java' -print0)

  javac -source 17 -target 17 -cp "$ANDROID_PLATFORM_JAR" -d "$work_dir/classes" "${java_files[@]}"

  local class_files=()
  while IFS= read -r -d '' c; do
    class_files+=("$c")
  done < <(find "$work_dir/classes" -name '*.class' -print0)

  "$ANDROID_BUILD_TOOLS/d8" \
    --min-api 31 \
    --lib "$ANDROID_PLATFORM_JAR" \
    --output "$work_dir/dex" \
    "${class_files[@]}"

  cp -f "$so_path" "$work_dir/lib/arm64-v8a/libdios_android.so"
  (cd "$work_dir/dex" && zip -q "$work_dir/unaligned.apk" classes.dex)
  (cd "$work_dir" && zip -q -0 "$work_dir/unaligned.apk" lib/arm64-v8a/libdios_android.so)
  sign_and_verify_apk "$work_dir/unaligned.apk" "$work_dir/aligned.apk" "$final_apk"
  if [[ "$PLATFORM_SIGN" == true ]]; then
    local plat_pk8="$DIOS_ROOT/aosp-src/build/make/target/product/security/platform.pk8"
    local plat_pem="$DIOS_ROOT/aosp-src/build/make/target/product/security/platform.x509.pem"
    local plat_apk="$DIOS_ROOT/out/apk/DIOSShell-platform.apk"
    [[ -f "$plat_pk8" && -f "$plat_pem" ]] || die "AOSP platform keys missing under $DIOS_ROOT/aosp-src/build/make/target/product/security/"
    cp -f "$final_apk" "$plat_apk"
    "$ANDROID_BUILD_TOOLS/apksigner" sign --key "$plat_pk8" --cert "$plat_pem" "$plat_apk"
    "$ANDROID_BUILD_TOOLS/apksigner" verify "$plat_apk" >/dev/null
    log "Platform-signed $plat_apk"
  fi
}

install_apks() {
  local bridge_apk="$DIOS_ROOT/out/apk/DIOSBridge.apk"
  local shell_apk="$DIOS_ROOT/out/apk/DIOSShell.apk"
  local plat_shell_apk="$DIOS_ROOT/out/apk/DIOSShell-platform.apk"

  if [[ "$DRY_RUN" == true ]]; then
    if [[ "$PLATFORM_SIGN" == true ]]; then
      log "[dry-run] $ADB_BIN install -r -d $plat_shell_apk"
      log "[dry-run] $ADB_BIN shell 'am force-stop org.dios.shell && am start -n org.dios.shell/.DIOSShellActivity'"
      return 0
    fi
    log "[dry-run] $ADB_BIN install -r $bridge_apk"
    log "[dry-run] $ADB_BIN install -r $shell_apk"
    log "[dry-run] $ADB_BIN shell cmd notification allow_listener org.dios.bridge/org.dios.bridge.DIOSNotificationService"
    log "[dry-run] $ADB_BIN shell am start-foreground-service -n org.dios.bridge/.DIOSBridgeService"
    log "[dry-run] $ADB_BIN shell am start -n org.dios.shell/.DIOSShellActivity"
    return 0
  fi

  [[ -x "$ADB_BIN" ]] || die "adb not found: $ADB_BIN"
  local devs
  devs="$("$ADB_BIN" devices | awk 'NR>1 && $2=="device" {print $1}')"
  [[ -n "$devs" ]] || die "No connected adb device/emulator found."

  if [[ "$PLATFORM_SIGN" == true ]]; then
    "$ADB_BIN" install -r -d "$plat_shell_apk"
    "$ADB_BIN" shell 'am force-stop org.dios.shell && am start -n org.dios.shell/.DIOSShellActivity'
    log "Installed and restarted platform-signed DIOSShell on device."
    return 0
  fi

  "$ADB_BIN" install -r "$bridge_apk"
  "$ADB_BIN" install -r "$shell_apk"
  "$ADB_BIN" shell cmd notification allow_listener org.dios.bridge/org.dios.bridge.DIOSNotificationService || true
  "$ADB_BIN" shell am start-foreground-service -n org.dios.bridge/.DIOSBridgeService
  "$ADB_BIN" shell am start -n org.dios.shell/.DIOSShellActivity
  log "Installed and launched DIOSBridge + DIOSShell on device."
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
      CONTAINER_NAME="$2"
      CONTAINER_EXPLICIT=true
      shift 2
      ;;
    --skip-rust)
      SKIP_RUST=true
      shift
      ;;
    --test-java)
      TEST_JAVA=true
      shift
      ;;
    --platform)
      PLATFORM_SIGN=true
      shift
      ;;
    --install)
      DO_INSTALL=true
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

maybe_delegate_container

if [[ "$DRY_RUN" == false ]]; then
  for tool in javac java zip keytool; do
    command -v "$tool" >/dev/null 2>&1 || die "Required tool not found in PATH: $tool"
  done
  for sdk_tool in aapt2 d8 zipalign apksigner; do
    [[ -x "$ANDROID_BUILD_TOOLS/$sdk_tool" ]] || die "Android build-tool missing: $ANDROID_BUILD_TOOLS/$sdk_tool"
  done
  [[ -f "$ANDROID_PLATFORM_JAR" ]] || die "Android platform jar missing: $ANDROID_PLATFORM_JAR"
fi

mkdir -p "$DIOS_ROOT/out/apk"
ensure_debug_keystore

if [[ "$TEST_JAVA" == true ]]; then
  run_java_tests
fi

if [[ "$SKIP_RUST" == false ]]; then
  build_rust_ndk
fi

package_bridge_apk
package_shell_apk

if [[ "$DO_INSTALL" == true ]]; then
  install_apks
fi
