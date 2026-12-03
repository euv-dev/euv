#!/usr/bin/env bash
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
# shellcheck source=../env/common.sh
source "${SCRIPT_DIR}/../env/common.sh"
load_local_env

FORM_FACTOR="${EUV_HARMONY_DEVICE:-phone}"
ARGS=("--target" "harmony" "--release")

while [ "$#" -gt 0 ]; do
  case "$1" in
    --device|--form-factor)
      FORM_FACTOR="${2:-phone}"
      shift 2
      ;;
    --abi)
      if [ "${2:-auto}" != "auto" ]; then
        ARGS+=("--abi" "$2")
      fi
      shift 2
      ;;
    --install)
      ARGS+=("--install")
      shift
      ;;
    --out-dir)
      ARGS+=("--out-dir" "$2")
      shift 2
      ;;
    --release|--shell-only)
      shift
      ;;
    *)
      ARGS+=("$1")
      shift
      ;;
  esac
done

if [ "${FORM_FACTOR}" = "2in1" ] || [ "${FORM_FACTOR}" = "pc" ]; then
  FORM_FACTOR="pc"
fi

cd "${REPO_ROOT}"
cargo build --profile cli-fast -p euv-cli
exec "${REPO_ROOT}/target/cli-fast/euv" build --form-factor "${FORM_FACTOR}" "${ARGS[@]}"
