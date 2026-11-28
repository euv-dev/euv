#!/usr/bin/env bash
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
# shellcheck source=common.sh
source "${SCRIPT_DIR}/common.sh"
load_local_env

HOST_OS="$(detect_os)"
HOST_ARCH="$(detect_arch)"
LIMA_VM_NAME="${EUV_LIMA_VM_NAME:-euv-linux}"

log_info "=== euv Cross-Platform Toolchain, Emulator & VM Doctor ==="
printf '  os/arch           : %s/%s\n' "${HOST_OS}" "${HOST_ARCH}"

printf '\n[1] Rust & WebAssembly\n'
printf '  rustc             : %s\n' "$(rustc --version 2>/dev/null || echo missing)"
printf '  cargo             : %s\n' "$(cargo --version 2>/dev/null || echo missing)"
printf '  wasm-bindgen      : %s\n' "$(wasm-bindgen --version 2>/dev/null || echo missing)"
printf '  wasm-pack         : %s\n' "$(wasm-pack --version 2>/dev/null || echo missing)"
printf '  wasm-opt          : %s\n' "$(wasm-opt --version 2>/dev/null | head -n 1 || echo missing)"
if command -v rustup >/dev/null 2>&1; then
  INSTALLED_TARGETS="$(rustup target list --installed 2>/dev/null || true)"
  REQUIRED_TARGETS=(
    "wasm32-unknown-unknown"
    "aarch64-apple-darwin"
    "aarch64-apple-ios"
    "aarch64-apple-ios-sim"
    "aarch64-apple-watchos-sim"
    "aarch64-linux-android"
    "armv7-linux-androideabi"
    "x86_64-linux-android"
    "aarch64-unknown-linux-gnu"
    "aarch64-unknown-linux-musl"
    "x86_64-unknown-linux-gnu"
    "x86_64-pc-windows-msvc"
    "aarch64-unknown-linux-ohos"
  )
  MISSING_TARGETS=()
  for t in "${REQUIRED_TARGETS[@]}"; do
    if ! printf '%s\n' "${INSTALLED_TARGETS}" | grep -qx "${t}"; then
      MISSING_TARGETS+=("${t}")
    fi
  done
  printf '  rustup targets    : %s installed' "$(printf '%s\n' "${INSTALLED_TARGETS}" | grep -c . || echo 0)"
  if [ "${#MISSING_TARGETS[@]}" -eq 0 ]; then
    printf ' (all required targets present)\n'
  else
    printf ' (missing: %s)\n' "${MISSING_TARGETS[*]}"
  fi
fi

printf '\n[2] Web & MiniApp Runtime Tooling\n'
printf '  node              : %s\n' "$(node --version 2>/dev/null || echo missing)"
printf '  npm               : %s\n' "$(npm --version 2>/dev/null || echo missing)"
printf '  playwright        : %s\n' "$(playwright --version 2>/dev/null || echo missing)"
CHROME_BIN="$(resolve_chrome_bin 2>/dev/null || true)"
if [ -n "${CHROME_BIN}" ]; then
  printf '  browser           : %s (%s)\n' "$("${CHROME_BIN}" --version 2>/dev/null || echo present)" "${CHROME_BIN}"
else
  printf '  browser           : missing\n'
fi
MINIAPP_CLIS=()
command -v cli >/dev/null 2>&1 && MINIAPP_CLIS+=("wechat-cli")
[ -x "/Applications/wechatwebdevtools.app/Contents/MacOS/cli" ] && MINIAPP_CLIS+=("wechat-devtools")
command -v minidev >/dev/null 2>&1 && MINIAPP_CLIS+=("alipay-minidev")
command -v tt >/dev/null 2>&1 && MINIAPP_CLIS+=("bytedance-tt")
command -v hap >/dev/null 2>&1 && MINIAPP_CLIS+=("quickapp-hap")
if [ "${#MINIAPP_CLIS[@]}" -gt 0 ]; then
  printf '  miniapp CLIs      : %s\n' "${MINIAPP_CLIS[*]}"
else
  printf '  miniapp CLIs      : none installed (proprietary vendor IDEs optional)\n'
fi

printf '\n[3] Apple SDKs & Simulators (macOS / iOS / iPadOS / watchOS)\n'
if [ "${HOST_OS}" = "macos" ] && command -v xcrun >/dev/null 2>&1; then
  printf '  xcode-select      : %s\n' "$(xcode-select -p 2>/dev/null || echo missing)"
  printf '  macOS SDK         : %s\n' "$(xcrun --sdk macosx --show-sdk-path 2>/dev/null || echo missing)"
  if xcrun simctl list runtimes >/dev/null 2>&1; then
    printf '  Xcode             : %s\n' "$(xcodebuild -version 2>/dev/null | tr '\n' ' ' || echo unknown)"
    printf '  iOS Sim SDK       : %s\n' "$(xcrun --sdk iphonesimulator --show-sdk-path 2>/dev/null || echo missing)"
    printf '  watchOS Sim SDK   : %s\n' "$(xcrun --sdk watchsimulator --show-sdk-path 2>/dev/null || echo missing)"
    IOS_COUNT="$(xcrun simctl list devices available 2>/dev/null | grep -c 'iPhone' || true)"
    IPAD_COUNT="$(xcrun simctl list devices available 2>/dev/null | grep -c 'iPad' || true)"
    WATCH_COUNT="$(xcrun simctl list devices available 2>/dev/null | grep -c 'Apple Watch' || true)"
    printf '  simulators        : iPhone=%s, iPad=%s, AppleWatch=%s\n' "${IOS_COUNT}" "${IPAD_COUNT}" "${WATCH_COUNT}"
  else
    printf '  Xcode / simctl    : missing (CommandLineTools only; install Xcode.app from App Store for iOS/iPadOS/watchOS simulators)\n'
  fi
else
  printf '  apple toolchain   : skipped (requires macOS)\n'
fi

printf '\n[4] Android & Wear OS Emulators\n'
JAVA_BIN_HOME="$(resolve_java_home 2>/dev/null || true)"
if [ -n "${JAVA_BIN_HOME}" ]; then
  printf '  java              : %s\n' "$("${JAVA_BIN_HOME}/bin/java" -version 2>&1 | head -n 1 || echo missing)"
else
  printf '  java              : missing\n'
fi
ANDROID_HOME_DISP="${ANDROID_HOME:-$(resolve_default_android_home)}"
if [ -d "${ANDROID_HOME_DISP}" ]; then
  printf '  ANDROID_HOME      : %s\n' "${ANDROID_HOME_DISP}"
else
  printf '  ANDROID_HOME      : missing\n'
fi
ANDROID_NDK_DISP="$(resolve_android_ndk_dir "${ANDROID_HOME_DISP}" 2>/dev/null || true)"
printf '  ANDROID_NDK_HOME  : %s\n' "${ANDROID_NDK_DISP:-missing}"
printf '  adb               : %s\n' "$(adb version 2>/dev/null | head -n 1 || echo missing)"
if command -v emulator >/dev/null 2>&1; then
  printf '  emulator          : %s\n' "$(emulator -version 2>/dev/null | grep -E 'version|Android emulator' | head -n 1 || echo present)"
  AVDS="$(emulator -list-avds 2>/dev/null | tr '\n' ',' | sed 's/,$//' || true)"
  printf '  AVDs              : %s\n' "${AVDS:-none}"
else
  printf '  emulator          : missing\n'
fi
if command -v adb >/dev/null 2>&1; then
  ADB_DEVS="$(adb devices 2>/dev/null | awk 'NR>1 && NF>=2 {print $1 "(" $2 ")"}' | tr '\n' ' ' || true)"
  printf '  ADB devices       : %s\n' "${ADB_DEVS:-none connected}"
fi

printf '\n[5] Linux VM (QEMU / Lima) & Containers\n'
printf '  qemu-aarch64      : %s\n' "$(qemu-system-aarch64 --version 2>/dev/null | head -n 1 || echo missing)"
printf '  limactl           : %s\n' "$(limactl --version 2>/dev/null || echo missing)"
if command -v limactl >/dev/null 2>&1; then
  LIMA_SUMMARY="$(limactl list --format '{{.Name}}={{.Status}}({{.Arch}}/{{.VMType}})' 2>/dev/null | tr '\n' ' ' || true)"
  printf '  Lima VMs          : %s\n' "${LIMA_SUMMARY:-none}"
fi
if command -v docker >/dev/null 2>&1; then
  if docker info >/dev/null 2>&1; then
    printf '  docker            : %s (%s)\n' "$(docker --version 2>/dev/null)" "$(docker info --format '{{.OperatingSystem}} {{.Architecture}}' 2>/dev/null)"
  else
    printf '  docker            : installed (daemon stopped)\n'
  fi
else
  printf '  docker            : missing\n'
fi

printf '\n[6] HarmonyOS / OpenHarmony Tooling\n'
OHOS_SDK_DISP="$(resolve_ohos_sdk_root 2>/dev/null || true)"
OHOS_NDK_DISP="$(resolve_ohos_ndk "${OHOS_SDK_DISP}" 2>/dev/null || true)"
OHOS_HDC_DISP="$(resolve_ohos_hdc "${OHOS_SDK_DISP}" 2>/dev/null || true)"
OHOS_OHPM_DISP="$(resolve_ohos_ohpm 2>/dev/null || true)"
printf '  OHOS_SDK_HOME     : %s\n' "${OHOS_SDK_DISP:-missing}"
printf '  OHOS_NDK_HOME     : %s\n' "${OHOS_NDK_DISP:-missing}"
if [ -n "${OHOS_HDC_DISP}" ]; then
  if is_native_host_binary "${OHOS_HDC_DISP}"; then
    printf '  hdc               : %s (%s)\n' "$("${OHOS_HDC_DISP}" -v 2>/dev/null | head -n 1 || echo present)" "${OHOS_HDC_DISP}"
  else
    printf '  hdc               : present but non-native arch (%s)\n' "${OHOS_HDC_DISP}"
  fi
else
  printf '  hdc               : missing\n'
fi
if [ -n "${OHOS_NDK_DISP}" ] && [ -x "${OHOS_NDK_DISP}/llvm/bin/clang" ]; then
  if is_native_host_binary "${OHOS_NDK_DISP}/llvm/bin/clang"; then
    printf '  ohos-clang        : %s\n' "$("${OHOS_NDK_DISP}/llvm/bin/clang" --version 2>/dev/null | head -n 1 || echo present)"
  else
    printf '  ohos-clang        : present but non-native arch (%s)\n' "${OHOS_NDK_DISP}/llvm/bin/clang"
  fi
else
  printf '  ohos-clang        : missing\n'
fi
if [ -n "${OHOS_OHPM_DISP}" ]; then
  printf '  ohpm              : %s (%s)\n' "$("${OHOS_OHPM_DISP}" -v 2>/dev/null | head -n 1 || echo present)" "${OHOS_OHPM_DISP}"
else
  printf '  ohpm              : missing\n'
fi
if [ -d "/Applications/DevEco-Studio.app" ]; then
  printf '  DevEco Studio     : /Applications/DevEco-Studio.app\n'
else
  printf '  DevEco Studio     : not installed (proprietary Huawei Developer login required)\n'
fi

printf '\n[7] Wearable & vivo BlueOS Studio Tooling\n'
if [ -d "/Applications/BlueOS Studio.app" ]; then
  printf '  BlueOS Studio     : /Applications/BlueOS Studio.app\n'
elif [ -d "${HOME}/Applications/BlueOS Studio.app" ]; then
  printf '  BlueOS Studio     : %s/Applications/BlueOS Studio.app\n' "${HOME}"
else
  printf '  BlueOS Studio     : not installed (optional vivo BlueOS Watch IDE)\n'
fi
if command -v blueos >/dev/null 2>&1; then
  printf '  blueos CLI        : %s (%s)\n' "$(blueos --version 2>/dev/null | head -n 1 || echo present)" "$(command -v blueos)"
else
  printf '  blueos CLI        : missing (optional; use build-wearable.sh --vendor vivo-watch)\n'
fi
