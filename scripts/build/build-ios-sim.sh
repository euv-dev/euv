#!/usr/bin/env bash
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
# shellcheck source=../env/common.sh
source "${SCRIPT_DIR}/../env/common.sh"
load_local_env

RENDER_MODE="${EUV_IOS_RENDER_MODE:-hardware}"
NO_LAUNCH=0
RELEASE_MODE=1
ARGS=()

if [ "${EUV_IOS_SKIP_LAUNCH:-0}" = "1" ]; then
  NO_LAUNCH=1
fi

while [ "$#" -gt 0 ]; do
  case "$1" in
    --render-mode|--render)
      RENDER_MODE="${2:-hardware}"
      shift 2
      ;;
    --no-launch)
      NO_LAUNCH=1
      shift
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

CMD_ARGS=("build" "--target" "ios-sim" "--render" "${RENDER_MODE}")
if [ "${RELEASE_MODE}" = "1" ]; then
  CMD_ARGS+=("--release")
fi
if [ "${NO_LAUNCH}" = "1" ]; then
  CMD_ARGS+=("--no-launch")
fi
if [ "${#ARGS[@]}" -gt 0 ]; then
  CMD_ARGS+=("${ARGS[@]}")
fi

EUV_BIN="${CARGO_TARGET_DIR:-${REPO_ROOT}/target}/cli-fast/euv"
cd "${REPO_ROOT}"
cargo build --profile cli-fast -p euv-cli
exec "${EUV_BIN}" "${CMD_ARGS[@]}"
