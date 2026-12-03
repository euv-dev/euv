#!/usr/bin/env bash
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
# shellcheck source=../env/common.sh
source "${SCRIPT_DIR}/../env/common.sh"
load_local_env

VENDOR="${EUV_QUICKAPP_VENDOR:-all}"
RELEASE_FLAG=("--release")
EXTRA_ARGS=()

while [ "$#" -gt 0 ]; do
  case "$1" in
    --vendor)
      VENDOR="${2:-all}"
      shift 2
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

TARGET="quickapp"
case "${VENDOR}" in
  alliance|quickapp-alliance) TARGET="quickapp-alliance" ;;
  huawei|quickapp-huawei) TARGET="quickapp-huawei" ;;
  *) TARGET="quickapp" ;;
esac

cd "${REPO_ROOT}"
cargo build --profile cli-fast -p euv-cli
exec "${REPO_ROOT}/target/cli-fast/euv" build \
  --target "${TARGET}" \
  "${RELEASE_FLAG[@]}" \
  "${EXTRA_ARGS[@]}"
