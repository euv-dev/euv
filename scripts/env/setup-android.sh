#!/usr/bin/env bash
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
# shellcheck source=common.sh
source "${SCRIPT_DIR}/common.sh"

ANDROID_API_LEVEL="${EUV_ANDROID_API_LEVEL:-35}"
ANDROID_BUILD_TOOLS="${EUV_ANDROID_BUILD_TOOLS:-35.0.0}"
ANDROID_NDK_VERSION="${EUV_ANDROID_NDK_VERSION:-27.2.12479018}"
ANDROID_AVD_NAME="${EUV_ANDROID_AVD_NAME:-euv_android_phone}"
WEAROS_API_LEVEL="${EUV_WEAROS_API_LEVEL:-34}"
WEAROS_AVD_NAME="${EUV_WEAROS_AVD_NAME:-euv_wearos_watch}"
INSTALL_EMULATOR="${EUV_ANDROID_INSTALL_EMULATOR:-1}"
INSTALL_WEAROS="${EUV_ANDROID_INSTALL_WEAROS:-1}"

HOST_OS="$(detect_os)"
HOST_ARCH="$(detect_arch)"
ANDROID_HOME_DIR="$(resolve_default_android_home)"

log_info "Provisioning Android & Wear OS environment (${HOST_OS}/${HOST_ARCH}) -> ${ANDROID_HOME_DIR}"

if JAVA_FOUND="$(resolve_java_home)"; then
  export JAVA_HOME="${JAVA_FOUND}"
  export PATH="${JAVA_HOME}/bin:${PATH}"
  log_info "Using JAVA_HOME=${JAVA_HOME}"
else
  if [ "${HOST_OS}" = "macos" ] && command -v brew >/dev/null 2>&1; then
    log_info "Installing OpenJDK 17 via Homebrew..."
    brew_install_formula openjdk@17
    JAVA_FOUND="$(resolve_java_home)"
    export JAVA_HOME="${JAVA_FOUND}"
    export PATH="${JAVA_HOME}/bin:${PATH}"
  else
    log_error "Java 17+ runtime not found. Install Android Studio JBR or OpenJDK 17."
    exit 1
  fi
fi

mkdir -p "${ANDROID_HOME_DIR}/cmdline-tools"

SDKMANAGER="${ANDROID_HOME_DIR}/cmdline-tools/latest/bin/sdkmanager"
if [ ! -x "${SDKMANAGER}" ] || [ -L "${ANDROID_HOME_DIR}/cmdline-tools/latest" ]; then
  BREW_CMDLINE="/opt/homebrew/share/android-commandlinetools/cmdline-tools/latest"
  if [ "${HOST_OS}" = "macos" ] && command -v brew >/dev/null 2>&1; then
    if [ ! -x "${BREW_CMDLINE}/bin/sdkmanager" ]; then
      log_info "Installing android-commandlinetools via Homebrew..."
      brew_install_cask android-commandlinetools
    fi
    if [ -x "${BREW_CMDLINE}/bin/sdkmanager" ]; then
      rm -rf "${ANDROID_HOME_DIR}/cmdline-tools/latest"
      cp -R "${BREW_CMDLINE}" "${ANDROID_HOME_DIR}/cmdline-tools/latest"
    fi
  fi
fi

if [ ! -x "${SDKMANAGER}" ]; then
  case "${HOST_OS}" in
    macos) CMDLINE_ZIP="commandlinetools-mac-11076708_latest.zip" ;;
    linux) CMDLINE_ZIP="commandlinetools-linux-11076708_latest.zip" ;;
    *)
      log_error "Unsupported OS for automated cmdline-tools download: ${HOST_OS}"
      exit 1
      ;;
  esac
  TMP_DIR="$(mktemp -d)"
  trap 'rm -rf "${TMP_DIR}"' EXIT
  URL="https://dl.google.com/android/repository/${CMDLINE_ZIP}"
  log_info "Downloading Android command-line tools from ${URL}..."
  curl -fsSL "${URL}" -o "${TMP_DIR}/cmdline-tools.zip"
  unzip -q "${TMP_DIR}/cmdline-tools.zip" -d "${TMP_DIR}/unzipped"
  rm -rf "${ANDROID_HOME_DIR}/cmdline-tools/latest"
  mv "${TMP_DIR}/unzipped/cmdline-tools" "${ANDROID_HOME_DIR}/cmdline-tools/latest"
  chmod +x "${ANDROID_HOME_DIR}/cmdline-tools/latest/bin/"*
fi

export ANDROID_HOME="${ANDROID_HOME_DIR}"
export ANDROID_SDK_ROOT="${ANDROID_HOME_DIR}"
export PATH="${ANDROID_HOME}/cmdline-tools/latest/bin:${ANDROID_HOME}/platform-tools:${ANDROID_HOME}/emulator:${PATH}"

log_info "Accepting Android SDK licenses..."
set +o pipefail
printf 'y\n%.0s' {1..50} | "${SDKMANAGER}" --sdk_root="${ANDROID_HOME}" --licenses >/dev/null 2>&1 || true
set -o pipefail

PACKAGES=(
  "platform-tools"
  "platforms;android-${ANDROID_API_LEVEL}"
  "build-tools;${ANDROID_BUILD_TOOLS}"
  "ndk;${ANDROID_NDK_VERSION}"
)

PHONE_SYS_IMG=""
WEAR_SYS_IMG=""
if [ "${INSTALL_EMULATOR}" = "1" ]; then
  if [ "${HOST_ARCH}" = "arm64" ]; then
    PHONE_SYS_IMG="system-images;android-${ANDROID_API_LEVEL};google_apis;arm64-v8a"
    WEAR_SYS_IMG="system-images;android-${WEAROS_API_LEVEL};android-wear;arm64-v8a"
  else
    PHONE_SYS_IMG="system-images;android-${ANDROID_API_LEVEL};google_apis;x86_64"
    WEAR_SYS_IMG="system-images;android-${WEAROS_API_LEVEL};android-wear;x86_64"
  fi
  PACKAGES+=("emulator" "${PHONE_SYS_IMG}")
  if [ "${INSTALL_WEAROS}" = "1" ]; then
    PACKAGES+=("${WEAR_SYS_IMG}")
  fi
fi

log_info "Installing Android SDK packages: ${PACKAGES[*]}"
"${SDKMANAGER}" --sdk_root="${ANDROID_HOME}" "${PACKAGES[@]}"

if command -v rustup >/dev/null 2>&1; then
  log_info "Ensuring Android Rust targets are installed..."
  rustup target add aarch64-linux-android armv7-linux-androideabi x86_64-linux-android
fi

AVDMANAGER="${ANDROID_HOME}/cmdline-tools/latest/bin/avdmanager"
if [ "${INSTALL_EMULATOR}" = "1" ] && [ -x "${AVDMANAGER}" ]; then
  if ! "${AVDMANAGER}" list avd -c 2>/dev/null | grep -qx "${ANDROID_AVD_NAME}"; then
    log_info "Creating Android phone AVD '${ANDROID_AVD_NAME}' (${PHONE_SYS_IMG})..."
    echo "no" | "${AVDMANAGER}" create avd \
      --force \
      --name "${ANDROID_AVD_NAME}" \
      --package "${PHONE_SYS_IMG}" \
      --device "pixel_6"
  else
    log_info "Android phone AVD '${ANDROID_AVD_NAME}' already exists."
  fi

  if [ "${INSTALL_WEAROS}" = "1" ]; then
    if ! "${AVDMANAGER}" list avd -c 2>/dev/null | grep -qx "${WEAROS_AVD_NAME}"; then
      log_info "Creating Wear OS AVD '${WEAROS_AVD_NAME}' (${WEAR_SYS_IMG})..."
      echo "no" | "${AVDMANAGER}" create avd \
        --force \
        --name "${WEAROS_AVD_NAME}" \
        --package "${WEAR_SYS_IMG}" \
        --device "wearos_large_round"
    else
      log_info "Wear OS AVD '${WEAROS_AVD_NAME}' already exists."
    fi
  fi
fi

export ANDROID_API_LEVEL ANDROID_BUILD_TOOLS ANDROID_AVD_NAME WEAROS_AVD_NAME
export ANDROID_NDK_HOME="${ANDROID_HOME}/ndk/${ANDROID_NDK_VERSION}"
write_local_env

log_info "Wrote local environment profile to ${ENV_LOCAL_FILE}"
log_info "adb version: $("${ANDROID_HOME}/platform-tools/adb" version | head -n 1)"
if [ -x "${ANDROID_HOME}/emulator/emulator" ]; then
  log_info "Configured AVDs:"
  "${ANDROID_HOME}/emulator/emulator" -list-avds || true
fi
log_info "Android & Wear OS environment setup complete."
