#!/usr/bin/env bash
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
# shellcheck source=../env/common.sh
source "${SCRIPT_DIR}/../env/common.sh"
load_local_env

RENDER_MODE="${EUV_IOS_RENDER_MODE:-hardware}"
NO_LAUNCH_FLAG=()
RELEASE_FLAG=("--release")
EXTRA_ARGS=()

if [ "${EUV_IOS_SKIP_LAUNCH:-0}" = "1" ]; then
  NO_LAUNCH_FLAG=("--no-launch")
fi

while [ "$#" -gt 0 ]; do
  case "$1" in
    --render-mode|--render)
      RENDER_MODE="${2:-hardware}"
      shift 2
      ;;
    --no-launch)
      NO_LAUNCH_FLAG=("--no-launch")
      shift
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
  --target ios-sim \
  --render "${RENDER_MODE}" \
  "${RELEASE_FLAG[@]}" \
  "${NO_LAUNCH_FLAG[@]}" \
  "${EXTRA_ARGS[@]}"
