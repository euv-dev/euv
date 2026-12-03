#!/usr/bin/env bash
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
# shellcheck source=../env/common.sh
source "${SCRIPT_DIR}/../env/common.sh"
load_local_env

CMD_ARGS=("build" "--target" "web" "--release" "--verify")
HAS_SKIP_WASM_OPT=0
for arg in "$@"; do
  if [ "${arg}" = "--skip-wasm-opt" ]; then
    HAS_SKIP_WASM_OPT=1
  fi
done
if [ "${EUV_SKIP_WASM_OPT:-0}" = "1" ] && [ "${HAS_SKIP_WASM_OPT}" = "0" ]; then
  CMD_ARGS+=("--skip-wasm-opt")
fi
if [ "$#" -gt 0 ]; then
  CMD_ARGS+=("$@")
fi

EUV_BIN="${CARGO_TARGET_DIR:-${REPO_ROOT}/target}/cli-fast/euv"
cd "${REPO_ROOT}"
cargo build --profile cli-fast -p euv-cli
exec "${EUV_BIN}" "${CMD_ARGS[@]}"
