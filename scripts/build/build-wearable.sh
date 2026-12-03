#!/usr/bin/env bash
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
# shellcheck source=../env/common.sh
source "${SCRIPT_DIR}/../env/common.sh"
load_local_env

VENDOR="${EUV_WEARABLE_VENDOR:-all}"
RELEASE_FLAG=("--release")
EXTRA_ARGS=()

while [ "$#" -gt 0 ]; do
  case "$1" in
    --vendor)
      VENDOR="${2:-all}"
      shift 2
      ;;
    --install)
      EXTRA_ARGS+=("--install")
      shift
      ;;
    --release)
      RELEASE_FLAG=("--release")
      shift
      ;;
    --debug)
      RELEASE_FLAG=()
      shift
      ;;
    --out-dir)
      EXTRA_ARGS+=("--out-dir" "$2")
      shift 2
      ;;
    --shell-only)
      shift
      ;;
    *)
      EXTRA_ARGS+=("$1")
      shift
      ;;
  esac
done

TARGET="wearable"
case "${VENDOR}" in
  all|wearable) TARGET="wearable" ;;
  wearos) TARGET="wearos" ;;
  watchos) TARGET="watchos" ;;
  harmony|harmony-wearable) TARGET="harmony-wearable" ;;
  vela) TARGET="vela" ;;
  vivo|vivo-watch|blueos) TARGET="vivo-watch" ;;
  oppo|oppo-watch) TARGET="oppo-watch" ;;
  garmin) TARGET="garmin" ;;
  zeppos|amazfit) TARGET="zeppos" ;;
  *) TARGET="${VENDOR}" ;;
esac

cd "${REPO_ROOT}"
cargo build --profile cli-fast -p euv-cli
exec "${REPO_ROOT}/target/cli-fast/euv" build \
  --target "${TARGET}" \
  "${RELEASE_FLAG[@]}" \
  "${EXTRA_ARGS[@]}"
