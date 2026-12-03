#!/usr/bin/env bash
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
# shellcheck source=../env/common.sh
source "${SCRIPT_DIR}/../env/common.sh"
load_local_env

ARGS=("--target" "web" "--release" "--verify")
if [ "${EUV_SKIP_WASM_OPT:-0}" = "1" ]; then
  ARGS+=("--skip-wasm-opt")
fi

cd "${REPO_ROOT}"
cargo build --profile cli-fast -p euv-cli
exec "${REPO_ROOT}/target/cli-fast/euv" build "${ARGS[@]}" "$@"
