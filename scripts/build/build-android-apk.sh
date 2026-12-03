#!/usr/bin/env bash
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
# shellcheck source=../env/common.sh
source "${SCRIPT_DIR}/../env/common.sh"
load_local_env

TARGET="android"
RENDER_MODE="${EUV_ANDROID_RENDER_MODE:-auto}"
INSTALL_FLAG=()
RELEASE_FLAG=("--release")
EXTRA_ARGS=()

if [ "${EUV_ANDROID_TARGET:-phone}" = "wearos" ] || [ "${EUV_ANDROID_TARGET:-phone}" = "watch" ]; then
  TARGET="wearos"
fi

while [ "$#" -gt 0 ]; do
  case "$1" in
    --install)
      INSTALL_FLAG=("--install")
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
      RELEASE_FLAG=()
      shift
      ;;
    --release)
      RELEASE_FLAG=("--release")
      shift
      ;;
    *)
      EXTRA_ARGS+=("$1")
      shift
      ;;
  esac
done

cd "${REPO_ROOT}"
cargo build --profile cli-fast -p euv-cli
exec "${REPO_ROOT}/target/cli-fast/euv" build \
  --target "${TARGET}" \
  --render "${RENDER_MODE}" \
  "${RELEASE_FLAG[@]}" \
  "${INSTALL_FLAG[@]}" \
  "${EXTRA_ARGS[@]}"
