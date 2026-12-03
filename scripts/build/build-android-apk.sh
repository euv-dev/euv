#!/usr/bin/env bash
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
# shellcheck source=../env/common.sh
source "${SCRIPT_DIR}/../env/common.sh"
load_local_env

TARGET="android"
RENDER_MODE="${EUV_ANDROID_RENDER_MODE:-auto}"
INSTALL_APK=0
RELEASE_MODE=1
ARGS=()

if [ "${EUV_ANDROID_TARGET:-phone}" = "wearos" ] || [ "${EUV_ANDROID_TARGET:-phone}" = "watch" ]; then
  TARGET="wearos"
fi

while [ "$#" -gt 0 ]; do
  case "$1" in
    --install)
      INSTALL_APK=1
      shift
      ;;
    --wearos)
      TARGET="wearos"
      shift
      ;;
    --target)
      if [ "${2:-phone}" = "wearos" ] || [ "${2:-phone}" = "watch" ]; then
        TARGET="wearos"
      else
        TARGET="android"
      fi
      shift 2
      ;;
    --render-mode|--render)
      RENDER_MODE="${2:-auto}"
      shift 2
      ;;
    --debug)
      RELEASE_MODE=0
      shift
      ;;
    --release)
      RELEASE_MODE=1
      shift
      ;;
    *)
      ARGS+=("$1")
      shift
      ;;
  esac
done

CMD_ARGS=("build" "--target" "${TARGET}" "--render" "${RENDER_MODE}")
if [ "${RELEASE_MODE}" = "1" ]; then
  CMD_ARGS+=("--release")
fi
if [ "${INSTALL_APK}" = "1" ]; then
  CMD_ARGS+=("--install")
fi
if [ "${#ARGS[@]}" -gt 0 ]; then
  CMD_ARGS+=("${ARGS[@]}")
fi

EUV_BIN="${CARGO_TARGET_DIR:-${REPO_ROOT}/target}/cli-fast/euv"
cd "${REPO_ROOT}"
cargo build --profile cli-fast -p euv-cli
exec "${EUV_BIN}" "${CMD_ARGS[@]}"
