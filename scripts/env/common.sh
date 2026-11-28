#!/usr/bin/env bash
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
REPO_ROOT="$(cd "${SCRIPT_DIR}/../.." && pwd)"
ENV_LOCAL_FILE="${SCRIPT_DIR}/env.sh"

log_info() {
  printf '[euv-env] %s\n' "$*"
}

log_warn() {
  printf '[euv-env][warn] %s\n' "$*" >&2
}

log_error() {
  printf '[euv-env][error] %s\n' "$*" >&2
}

detect_os() {
  case "$(uname -s)" in
    Darwin) echo "macos" ;;
    Linux) echo "linux" ;;
    MINGW*|MSYS*|CYGWIN*) echo "windows" ;;
    *) echo "unknown" ;;
  esac
}

detect_arch() {
  case "$(uname -m)" in
    arm64|aarch64) echo "arm64" ;;
    x86_64|amd64) echo "x86_64" ;;
    *) uname -m ;;
  esac
}

brew_install_formula() {
  if ! command -v brew >/dev/null 2>&1; then
    log_error "Homebrew is not installed."
    return 1
  fi
  HOMEBREW_NO_AUTO_UPDATE=1 HOMEBREW_NO_ASK=1 brew install "$@"
}

brew_install_cask() {
  if ! command -v brew >/dev/null 2>&1; then
    log_error "Homebrew is not installed."
    return 1
  fi
  HOMEBREW_NO_AUTO_UPDATE=1 HOMEBREW_NO_ASK=1 brew install --cask "$@"
}

resolve_java_home() {
  if [ -n "${JAVA_HOME:-}" ] && [ -x "${JAVA_HOME}/bin/java" ]; then
    echo "${JAVA_HOME}"
    return 0
  fi
  local candidates=(
    "/Applications/Android Studio.app/Contents/jbr/Contents/Home"
    "/opt/homebrew/opt/openjdk@17/libexec/openjdk.jdk/Contents/Home"
    "/opt/homebrew/opt/openjdk@21/libexec/openjdk.jdk/Contents/Home"
    "/opt/homebrew/opt/openjdk/libexec/openjdk.jdk/Contents/Home"
    "/usr/local/opt/openjdk@17/libexec/openjdk.jdk/Contents/Home"
    "/usr/local/opt/openjdk@21/libexec/openjdk.jdk/Contents/Home"
    "/usr/lib/jvm/java-17-openjdk-amd64"
    "/usr/lib/jvm/java-17-openjdk-arm64"
    "/usr/lib/jvm/java-21-openjdk-amd64"
    "/usr/lib/jvm/java-21-openjdk-arm64"
  )
  local c
  for c in "${candidates[@]}"; do
    if [ -x "${c}/bin/java" ]; then
      echo "${c}"
      return 0
    fi
  done
  if [ "$(detect_os)" = "macos" ] && /usr/libexec/java_home -v 17 >/dev/null 2>&1; then
    /usr/libexec/java_home -v 17
    return 0
  fi
  return 1
}

resolve_default_android_home() {
  if [ -n "${ANDROID_HOME:-}" ]; then
    echo "${ANDROID_HOME}"
  elif [ -n "${ANDROID_SDK_ROOT:-}" ]; then
    echo "${ANDROID_SDK_ROOT}"
  elif [ "$(detect_os)" = "macos" ]; then
    echo "${HOME}/Library/Android/sdk"
  else
    echo "${HOME}/Android/Sdk"
  fi
}

resolve_android_ndk_dir() {
  local sdk_root="${1:-$(resolve_default_android_home)}"
  local preferred="${EUV_ANDROID_NDK_VERSION:-27.2.12479018}"
  if [ -n "${ANDROID_NDK_HOME:-}" ] && [ -d "${ANDROID_NDK_HOME}" ]; then
    echo "${ANDROID_NDK_HOME}"
    return 0
  fi
  if [ -d "${sdk_root}/ndk/${preferred}" ]; then
    echo "${sdk_root}/ndk/${preferred}"
    return 0
  fi
  if [ -d "${sdk_root}/ndk" ]; then
    local latest
    latest="$(find "${sdk_root}/ndk" -mindepth 1 -maxdepth 1 -type d | sort -V | tail -n 1 || true)"
    if [ -n "${latest}" ]; then
      echo "${latest}"
      return 0
    fi
  fi
  return 1
}

is_native_host_binary() {
  local bin_path="$1"
  if [ ! -x "${bin_path}" ]; then
    return 1
  fi
  if ! command -v file >/dev/null 2>&1; then
    return 0
  fi
  local host_os host_arch desc
  host_os="$(detect_os)"
  host_arch="$(detect_arch)"
  desc="$(file -b "${bin_path}" 2>/dev/null || true)"
  if [ "${host_os}" = "macos" ]; then
    if [ "${host_arch}" = "arm64" ]; then
      case "${desc}" in
        *arm64*|*universal*) return 0 ;;
        *) return 1 ;;
      esac
    else
      case "${desc}" in
        *x86_64*|*universal*) return 0 ;;
        *) return 1 ;;
      esac
    fi
  fi
  return 0
}

resolve_ohos_sdk_root() {
  local candidates=()
  if [ -n "${OHOS_SDK_HOME:-}" ]; then
    candidates+=("${OHOS_SDK_HOME}")
  fi
  if [ "$(detect_os)" = "macos" ] && [ "$(detect_arch)" = "arm64" ]; then
    candidates+=(
      "${HOME}/Library/OpenHarmony/sdk-arm64"
      "/Applications/DevEco-Studio.app/Contents/sdk/default/openharmony"
      "${HOME}/Library/OpenHarmony/sdk/sdk/packages/ohos-sdk/darwin"
      "${HOME}/Library/OpenHarmony/sdk"
    )
  else
    candidates+=(
      "${HOME}/Library/OpenHarmony/sdk"
      "${HOME}/Library/OpenHarmony/sdk/sdk/packages/ohos-sdk/darwin"
      "${HOME}/OpenHarmony/Sdk"
      "/Applications/DevEco-Studio.app/Contents/sdk/default/openharmony"
    )
  fi
  local root hdc_bin clang_bin fallback=""
  for root in "${candidates[@]}"; do
    [ -d "${root}" ] || continue
    hdc_bin="$(find "${root}" -maxdepth 5 -path "*/toolchains/hdc" -type f 2>/dev/null | head -n 1 || true)"
    clang_bin="$(find "${root}" -maxdepth 6 -path "*/native/llvm/bin/clang" -type f 2>/dev/null | head -n 1 || true)"
    if [ -n "${hdc_bin}" ] || [ -n "${clang_bin}" ]; then
      if [ -n "${hdc_bin}" ] && is_native_host_binary "${hdc_bin}"; then
        echo "${root}"
        return 0
      fi
      if [ -n "${clang_bin}" ] && is_native_host_binary "${clang_bin}"; then
        echo "${root}"
        return 0
      fi
      if [ -z "${fallback}" ]; then
        fallback="${root}"
      fi
    fi
  done
  if [ -n "${fallback}" ]; then
    echo "${fallback}"
    return 0
  fi
  return 1
}

resolve_ohos_hdc() {
  local sdk_root="${1:-}"
  if [ -z "${sdk_root}" ]; then
    sdk_root="$(resolve_ohos_sdk_root 2>/dev/null || true)"
  fi
  if [ -n "${sdk_root}" ] && [ -d "${sdk_root}" ]; then
    local found
    found="$(find "${sdk_root}" -maxdepth 5 -path "*/toolchains/hdc" -type f 2>/dev/null | head -n 1 || true)"
    if [ -n "${found}" ]; then
      echo "${found}"
      return 0
    fi
  fi
  if command -v hdc >/dev/null 2>&1; then
    command -v hdc
    return 0
  fi
  return 1
}

resolve_ohos_ndk() {
  local sdk_root="${1:-}"
  if [ -z "${sdk_root}" ]; then
    sdk_root="$(resolve_ohos_sdk_root 2>/dev/null || true)"
  fi
  if [ -n "${sdk_root}" ] && [ -d "${sdk_root}" ]; then
    local clang_bin
    clang_bin="$(find "${sdk_root}" -maxdepth 6 -path "*/native/llvm/bin/clang" -type f 2>/dev/null | head -n 1 || true)"
    if [ -n "${clang_bin}" ]; then
      dirname "$(dirname "$(dirname "${clang_bin}")")"
      return 0
    fi
  fi
  return 1
}

resolve_ohos_ohpm() {
  local candidates=(
    "${HOME}/Library/OpenHarmony/command-line-tools/oh-command-line-tools/bin/ohpm"
    "${HOME}/Library/OpenHarmony/command-line-tools/bin/ohpm"
    "/Applications/DevEco-Studio.app/Contents/tools/ohpm/bin/ohpm"
  )
  local c
  for c in "${candidates[@]}"; do
    if [ -x "${c}" ]; then
      echo "${c}"
      return 0
    fi
  done
  if command -v ohpm >/dev/null 2>&1; then
    command -v ohpm
    return 0
  fi
  return 1
}

resolve_chrome_bin() {
  if [ -n "${EUV_CHROME_BIN:-}" ] && [ -x "${EUV_CHROME_BIN}" ]; then
    echo "${EUV_CHROME_BIN}"
    return 0
  fi
  local candidates=(
    "/Applications/Google Chrome.app/Contents/MacOS/Google Chrome"
    "/Applications/Chromium.app/Contents/MacOS/Chromium"
    "/Applications/Google Chrome Canary.app/Contents/MacOS/Google Chrome Canary"
  )
  local c
  for c in "${candidates[@]}"; do
    if [ -x "${c}" ]; then
      echo "${c}"
      return 0
    fi
  done
  local cmd
  for cmd in google-chrome chromium chromium-browser; do
    if command -v "${cmd}" >/dev/null 2>&1; then
      command -v "${cmd}"
      return 0
    fi
  done
  return 1
}

write_local_env() {
  local host_os java_home android_home android_api android_bt android_ndk_dir ndk_host_tag ndk_llvm_bin android_linker
  local android_avd wearos_avd ohos_sdk ohos_ndk ohos_hdc ohos_hdc_dir ohos_ohpm ohos_ohpm_dir chrome_bin lima_vm
  local extra_paths=()

  host_os="$(detect_os)"
  java_home="$(resolve_java_home 2>/dev/null || true)"
  android_home="$(resolve_default_android_home)"
  android_api="${EUV_ANDROID_API_LEVEL:-${ANDROID_API_LEVEL:-35}}"
  android_bt="${EUV_ANDROID_BUILD_TOOLS:-${ANDROID_BUILD_TOOLS:-35.0.0}}"
  android_avd="${EUV_ANDROID_AVD_NAME:-${ANDROID_AVD_NAME:-euv_android_phone}}"
  wearos_avd="${EUV_WEAROS_AVD_NAME:-${WEAROS_AVD_NAME:-euv_wearos_watch}}"
  lima_vm="${EUV_LIMA_VM_NAME:-euv-linux}"

  android_ndk_dir="$(resolve_android_ndk_dir "${android_home}" 2>/dev/null || true)"
  case "${host_os}" in
    macos) ndk_host_tag="darwin-x86_64" ;;
    linux) ndk_host_tag="linux-x86_64" ;;
    *) ndk_host_tag="darwin-x86_64" ;;
  esac
  ndk_llvm_bin=""
  android_linker=""
  if [ -n "${android_ndk_dir}" ] && [ -d "${android_ndk_dir}/toolchains/llvm/prebuilt/${ndk_host_tag}/bin" ]; then
    ndk_llvm_bin="${android_ndk_dir}/toolchains/llvm/prebuilt/${ndk_host_tag}/bin"
    android_linker="${ndk_llvm_bin}/aarch64-linux-android${android_api}-clang"
    if [ ! -x "${android_linker}" ]; then
      android_linker="$(find "${ndk_llvm_bin}" -maxdepth 1 -name 'aarch64-linux-android*-clang' | sort -V | tail -n 1 || true)"
    fi
  fi

  ohos_sdk="$(resolve_ohos_sdk_root 2>/dev/null || true)"
  ohos_ndk="$(resolve_ohos_ndk "${ohos_sdk}" 2>/dev/null || true)"
  ohos_hdc="$(resolve_ohos_hdc "${ohos_sdk}" 2>/dev/null || true)"
  ohos_hdc_dir=""
  if [ -n "${ohos_hdc}" ]; then
    ohos_hdc_dir="$(dirname "${ohos_hdc}")"
  fi
  ohos_ohpm="$(resolve_ohos_ohpm 2>/dev/null || true)"
  ohos_ohpm_dir=""
  if [ -n "${ohos_ohpm}" ]; then
    ohos_ohpm_dir="$(dirname "${ohos_ohpm}")"
  fi
  chrome_bin="$(resolve_chrome_bin 2>/dev/null || true)"

  [ -n "${java_home}" ] && extra_paths+=("${java_home}/bin")
  [ -d "${android_home}/cmdline-tools/latest/bin" ] && extra_paths+=("${android_home}/cmdline-tools/latest/bin")
  [ -d "${android_home}/platform-tools" ] && extra_paths+=("${android_home}/platform-tools")
  [ -d "${android_home}/build-tools/${android_bt}" ] && extra_paths+=("${android_home}/build-tools/${android_bt}")
  [ -d "${android_home}/emulator" ] && extra_paths+=("${android_home}/emulator")
  [ -n "${ndk_llvm_bin}" ] && extra_paths+=("${ndk_llvm_bin}")
  [ -n "${ohos_hdc_dir}" ] && extra_paths+=("${ohos_hdc_dir}")
  [ -n "${ohos_ohpm_dir}" ] && extra_paths+=("${ohos_ohpm_dir}")

  local joined_path=""
  local p
  for p in "${extra_paths[@]}"; do
    if [ -z "${joined_path}" ]; then
      joined_path="${p}"
    else
      joined_path="${joined_path}:${p}"
    fi
  done

  {
    printf '#!/usr/bin/env bash\n'
    [ -n "${java_home}" ] && printf 'export JAVA_HOME=%q\n' "${java_home}"
    if [ -d "${android_home}" ]; then
      printf 'export ANDROID_HOME=%q\n' "${android_home}"
      printf 'export ANDROID_SDK_ROOT=%q\n' "${android_home}"
    fi
    [ -n "${android_ndk_dir}" ] && printf 'export ANDROID_NDK_HOME=%q\n' "${android_ndk_dir}"
    printf 'export ANDROID_API_LEVEL=%q\n' "${android_api}"
    printf 'export ANDROID_BUILD_TOOLS=%q\n' "${android_bt}"
    printf 'export ANDROID_AVD_NAME=%q\n' "${android_avd}"
    printf 'export WEAROS_AVD_NAME=%q\n' "${wearos_avd}"
    if [ -n "${android_linker}" ]; then
      printf 'export CARGO_TARGET_AARCH64_LINUX_ANDROID_LINKER=%q\n' "${android_linker}"
      printf 'export CC_aarch64_linux_android=%q\n' "${android_linker}"
    fi
    if [ -n "${ndk_llvm_bin}" ] && [ -x "${ndk_llvm_bin}/llvm-ar" ]; then
      printf 'export AR_aarch64_linux_android=%q\n' "${ndk_llvm_bin}/llvm-ar"
    fi
    [ -n "${ohos_sdk}" ] && printf 'export OHOS_SDK_HOME=%q\n' "${ohos_sdk}"
    [ -n "${ohos_ndk}" ] && printf 'export OHOS_NDK_HOME=%q\n' "${ohos_ndk}"
    [ -n "${ohos_hdc}" ] && printf 'export OHOS_HDC_BIN=%q\n' "${ohos_hdc}"
    [ -n "${chrome_bin}" ] && printf 'export EUV_CHROME_BIN=%q\n' "${chrome_bin}"
    printf 'export EUV_LIMA_VM_NAME=%q\n' "${lima_vm}"
    if [ -n "${joined_path}" ]; then
      printf 'export PATH="%s:${PATH}"\n' "${joined_path}"
    fi
  } > "${ENV_LOCAL_FILE}"
  chmod +x "${ENV_LOCAL_FILE}"
}

load_local_env() {
  if [ -f "${ENV_LOCAL_FILE}" ]; then
    # shellcheck source=/dev/null
    source "${ENV_LOCAL_FILE}"
  fi
}
