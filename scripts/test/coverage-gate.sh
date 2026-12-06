#!/usr/bin/env bash
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
# shellcheck source=../env/common.sh
source "${SCRIPT_DIR}/../env/common.sh"
load_local_env

cd "${REPO_ROOT}"

COV_JSON="${EUV_COVERAGE_JSON:-/tmp/euv-cov.json}"
REPORT_JSON="${EUV_COVERAGE_REPORT_JSON:-/tmp/euv-cov-report.json}"
BASELINE_PATH="${EUV_COVERAGE_BASELINE:-performance/observability/baselines/coverage-v1.json}"
BASE_REF="${EUV_COVERAGE_BASE_REF:-}"

python3 scripts/test/coverage-gate.py --self-test

log_info "Collecting workspace line + branch coverage via cargo +nightly llvm-cov..."
cargo +nightly llvm-cov \
  --all-features \
  --workspace \
  --branch \
  --json \
  --output-path "${COV_JSON}"

EXTRA_ARGS=()
if [ -n "${BASE_REF}" ]; then
  EXTRA_ARGS+=(--base-ref "${BASE_REF}")
fi
if [ -f "${BASELINE_PATH}" ]; then
  EXTRA_ARGS+=(--baseline "${BASELINE_PATH}")
fi

python3 scripts/test/coverage-gate.py \
  --cov-json "${COV_JSON}" \
  --repo-root "${REPO_ROOT}" \
  --json-out "${REPORT_JSON}" \
  "${EXTRA_ARGS[@]}" \
  "$@"
