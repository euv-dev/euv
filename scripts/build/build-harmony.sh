#!/usr/bin/env bash
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
# shellcheck source=../env/common.sh
source "${SCRIPT_DIR}/../env/common.sh"
load_local_env

DEVICE_TYPE="${EUV_HARMONY_DEVICE:-phone}"
EXTRA_ARGS=()

while [ "$#" -gt 0 ]; do
  case "$1" in
    --device|--form-factor)
      DEVICE_TYPE="${2:-phone}"
      shift 2
      ;;
    --abi)
      if [ "${2:-auto}" != "auto" ]; then
        EXTRA_ARGS+=("--abi" "$2")
      fi
      shift 2
      ;;
    --install)
      EXTRA_ARGS+=("--install")
      shift
      ;;
    --out-dir)
      EXTRA_ARGS+=("--out-dir" "$2")
      shift 2
      ;;
    --release|--shell-only)
      shift
      ;;
    *)
      EXTRA_ARGS+=("$1")
      shift
      ;;
  esac
done

case "${DEVICE_TYPE}" in
  2in1|pc|harmony-pc|desktop) FORM_FACTOR="pc" ;;
  watch|wearable) FORM_FACTOR="wearable" ;;
  vision|tv) FORM_FACTOR="tv" ;;
  automotive|car) FORM_FACTOR="car" ;;
  tablet) FORM_FACTOR="tablet" ;;
  foldable) FORM_FACTOR="foldable" ;;
  *) FORM_FACTOR="phone" ;;
esac

CMD_ARGS=("build" "--target" "harmony" "--form-factor" "${FORM_FACTOR}" "--release")
if [ "${#EXTRA_ARGS[@]}" -gt 0 ]; then
  CMD_ARGS+=("${EXTRA_ARGS[@]}")
fi

EUV_BIN="${CARGO_TARGET_DIR:-${REPO_ROOT}/target}/cli-fast/euv"
cd "${REPO_ROOT}"
cargo build --profile cli-fast -p euv-cli
exec "${EUV_BIN}" "${CMD_ARGS[@]}"
