#!/usr/bin/env bash
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
# shellcheck source=common.sh
source "${SCRIPT_DIR}/common.sh"

HOST_OS="$(detect_os)"
HOST_ARCH="$(detect_arch)"
OHOS_RELEASE="${EUV_OHOS_RELEASE:-7.0-Release}"

log_info "Provisioning OpenHarmony / HarmonyOS CLI & NDK tooling (${HOST_OS}/${HOST_ARCH}, release=${OHOS_RELEASE})..."

if [ "${HOST_OS}" = "macos" ] && [ "${HOST_ARCH}" = "arm64" ]; then
  OHOS_TARGET_DIR="${EUV_OHOS_SDK_DIR:-${HOME}/Library/OpenHarmony/sdk-arm64}"
  ARCHIVE_NAME="L2-SDK-MAC-M1-PUBLIC.tar.gz"
elif [ "${HOST_OS}" = "macos" ]; then
  OHOS_TARGET_DIR="${EUV_OHOS_SDK_DIR:-${HOME}/Library/OpenHarmony/sdk}"
  ARCHIVE_NAME="ohos-sdk-mac-public.tar.gz"
elif [ "${HOST_OS}" = "linux" ]; then
  OHOS_TARGET_DIR="${EUV_OHOS_SDK_DIR:-${HOME}/OpenHarmony/Sdk}"
  ARCHIVE_NAME="ohos-sdk-windows_linux-public.tar.gz"
else
  log_warn "Automated OpenHarmony SDK download is supported on macOS and Linux; skipping on ${HOST_OS}."
  exit 0
fi

EXISTING_HDC="$(resolve_ohos_hdc "${OHOS_TARGET_DIR}" 2>/dev/null || true)"
EXISTING_NDK="$(resolve_ohos_ndk "${OHOS_TARGET_DIR}" 2>/dev/null || true)"

if [ -n "${EXISTING_HDC}" ] && [ -n "${EXISTING_NDK}" ] && is_native_host_binary "${EXISTING_HDC}"; then
  log_info "Native OpenHarmony SDK already present at ${OHOS_TARGET_DIR}"
else
  mkdir -p "${OHOS_TARGET_DIR}"
  ARCHIVE_PATH="${TMPDIR:-/tmp}/ohos-${OHOS_RELEASE}-${ARCHIVE_NAME}"
  DOWNLOAD_URL="https://repo.huaweicloud.com/openharmony/os/${OHOS_RELEASE}/${ARCHIVE_NAME}"
  log_info "Downloading OpenHarmony SDK from ${DOWNLOAD_URL}..."
  DOWNLOAD_OK=0
  for attempt in 1 2 3 4 5 6; do
    if curl -fL -4 --http1.1 -C - --speed-limit 50000 --speed-time 20 --connect-timeout 15 "${DOWNLOAD_URL}" -o "${ARCHIVE_PATH}"; then
      DOWNLOAD_OK=1
      break
    fi
    log_warn "Download attempt ${attempt} interrupted; resuming..."
    sleep 2
  done
  if [ "${DOWNLOAD_OK}" -ne 1 ]; then
    log_error "Failed to download OpenHarmony SDK from ${DOWNLOAD_URL}."
    exit 1
  fi

  TMP_EXTRACT="$(mktemp -d)"
  trap 'rm -rf "${TMP_EXTRACT}" "${ARCHIVE_PATH}"' EXIT
  log_info "Extracting OpenHarmony SDK archive..."
  tar -xzf "${ARCHIVE_PATH}" -C "${TMP_EXTRACT}"

  ZIP_FOUND=0
  while IFS= read -r zip_file; do
    [ -n "${zip_file}" ] || continue
    ZIP_FOUND=1
    log_info "Unpacking $(basename "${zip_file}")..."
    unzip -qo "${zip_file}" -d "${OHOS_TARGET_DIR}"
  done < <(find "${TMP_EXTRACT}" -name "*.zip" | sort)

  if [ "${ZIP_FOUND}" -eq 0 ]; then
    for d in "${TMP_EXTRACT}"/sdk* "${TMP_EXTRACT}"/ohos-sdk*; do
      if [ -d "${d}" ]; then
        cp -R "${d}"/. "${OHOS_TARGET_DIR}/"
      fi
    done
  fi

  find "${OHOS_TARGET_DIR}" -path "*/toolchains/hdc" -exec chmod +x {} + || true
  find "${OHOS_TARGET_DIR}" -path "*/native/llvm/bin/*" -exec chmod +x {} + || true
fi

if [ -f "${HOME}/Library/OpenHarmony/command-line-tools/oh-command-line-tools/bin/ohpm" ]; then
  chmod +x "${HOME}/Library/OpenHarmony/command-line-tools/oh-command-line-tools/bin/ohpm" \
    "${HOME}/Library/OpenHarmony/command-line-tools/oh-command-line-tools/ohpm/bin/ohpm" 2>/dev/null || true
fi

if command -v rustup >/dev/null 2>&1; then
  log_info "Ensuring OpenHarmony Rust targets are installed..."
  for target in aarch64-unknown-linux-ohos x86_64-unknown-linux-ohos armv7-unknown-linux-ohos; do
    rustup target add "${target}" >/dev/null 2>&1 || log_warn "Rust target '${target}' unavailable in current toolchain."
  done
fi

OHOS_SDK_FOUND="$(resolve_ohos_sdk_root 2>/dev/null || true)"
OHOS_HDC_FOUND="$(resolve_ohos_hdc "${OHOS_SDK_FOUND}" 2>/dev/null || true)"
OHOS_NDK_FOUND="$(resolve_ohos_ndk "${OHOS_SDK_FOUND}" 2>/dev/null || true)"
OHOS_OHPM_FOUND="$(resolve_ohos_ohpm 2>/dev/null || true)"

write_local_env

log_info "OpenHarmony SDK root : ${OHOS_SDK_FOUND:-missing}"
log_info "OpenHarmony NDK root : ${OHOS_NDK_FOUND:-missing}"
if [ -n "${OHOS_HDC_FOUND}" ]; then
  log_info "hdc                  : ${OHOS_HDC_FOUND} ($("${OHOS_HDC_FOUND}" -v 2>/dev/null | head -n 1 || echo 'non-native binary'))"
fi
if [ -n "${OHOS_OHPM_FOUND}" ]; then
  log_info "ohpm                 : ${OHOS_OHPM_FOUND} ($("${OHOS_OHPM_FOUND}" -v 2>/dev/null | head -n 1 || echo 'requires node'))"
fi
if [ ! -d "/Applications/DevEco-Studio.app" ]; then
  log_warn "Huawei DevEco Studio (HarmonyOS NEXT GUI IDE & proprietary Emulator) requires manual Huawei Developer login at https://developer.huawei.com/consumer/en/deveco-studio/."
fi
log_info "OpenHarmony CLI & NDK setup complete."
