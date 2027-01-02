#!/usr/bin/env bash
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
# shellcheck source=../env/common.sh
source "${SCRIPT_DIR}/../env/common.sh"
load_local_env
export RUST_TEST_THREADS="${RUST_TEST_THREADS:-1}"

cd "${REPO_ROOT}"
log_info "1/7 Checking formatting & clippy..."
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --all-features -- -D warnings

log_info "2/7 Running full workspace unit & E2E tests..."
python3 scripts/test/test-githooks.py
python3 scripts/test/test-hot-update-e2e.py
python3 -B scripts/test/test-automation-batch.py
python3 scripts/test/ci-parity-guard.py --repo "${REPO_ROOT}" --check all
cargo test --workspace --all-features
cargo test --workspace --exclude euv-cli --no-default-features
RUSTFLAGS="-D warnings" cargo test -p euv-automation --release
RUSTFLAGS="-D warnings" cargo test -p euv-automation --release --all-features

log_info "3/7 Verifying all 8 cross-platform target triples (including Linux & Windows --tests)..."
for t in wasm32-unknown-unknown aarch64-apple-darwin aarch64-apple-ios aarch64-apple-ios-sim aarch64-linux-android aarch64-unknown-linux-ohos x86_64-pc-windows-msvc x86_64-unknown-linux-gnu; do
  RUSTFLAGS="-D warnings" cargo check --workspace --exclude euv-cli --target "${t}"
done
for cross_target in x86_64-unknown-linux-gnu x86_64-pc-windows-msvc; do
  RUSTFLAGS="-D warnings" cargo check -p euv-core -p euv-reactive -p euv-binding -p euv-ui --all-features --lib --tests --target "${cross_target}"
done
RUSTFLAGS="-D warnings" cargo check -p euv-cli --all-features

log_info "4/7 Proving devtools debug auto-enable and Release stripping across Native and WASM..."
DEVTOOLS_MARKER_PATTERN='euv\.ai\.schema\.v1|euv\.ai\.schema\.v2|euv-verify-protocol|euv-display-snapshot|euv-event-trace|euv-runtime-telemetry|__euvAiProtocol|euv_ai_protocol_dispatch'
cargo build -p euv-showcase --bin euv-showcase
cargo build --release -p euv-showcase --bin euv-showcase
DEV_MATCHES="$(strings target/debug/euv-showcase | grep -Ec "${DEVTOOLS_MARKER_PATTERN}" || true)"
REL_MATCHES="$(strings target/release/euv-showcase | grep -Ec "${DEVTOOLS_MARKER_PATTERN}" || true)"
PANIC_MATCHES="$(strings target/release/euv-showcase | grep -c "EUV_PANIC_FORENSICS_JSON" || true)"
log_info "Native marker scan: debug_devtools=${DEV_MATCHES}, release_devtools=${REL_MATCHES}, release_panic_forensics=${PANIC_MATCHES}"
[ "${DEV_MATCHES}" -ge 1 ] && [ "${REL_MATCHES}" -eq 0 ] && [ "${PANIC_MATCHES}" -ge 1 ]
cargo build --target wasm32-unknown-unknown -p euv-showcase --lib
cargo build --release --target wasm32-unknown-unknown -p euv-showcase --lib
WASM_DEV_MATCHES="$(strings target/wasm32-unknown-unknown/debug/euv_showcase.wasm | grep -Ec "${DEVTOOLS_MARKER_PATTERN}" || true)"
WASM_REL_MATCHES="$(strings target/wasm32-unknown-unknown/release/euv_showcase.wasm | grep -Ec "${DEVTOOLS_MARKER_PATTERN}" || true)"
WASM_PANIC_MATCHES="$(strings target/wasm32-unknown-unknown/release/euv_showcase.wasm | grep -c "EUV_PANIC_FORENSICS_JSON" || true)"
log_info "WASM marker scan: debug_devtools=${WASM_DEV_MATCHES}, release_devtools=${WASM_REL_MATCHES}, release_panic_forensics=${WASM_PANIC_MATCHES}"
[ "${WASM_DEV_MATCHES}" -ge 1 ] && [ "${WASM_REL_MATCHES}" -eq 0 ] && [ "${WASM_PANIC_MATCHES}" -ge 1 ]

log_info "5/7 Running real-artifact automated hot-update E2E and full batch automation suite..."
python3 -B scripts/test/hot_update_e2e.py --json-out target/hot-update-e2e.json
python3 -B scripts/test/automation_batch.py --tier full --with-guest-wasm --fail-fast --json-out target/automation-batch-full.json

log_info "6/7 Validating Observability Report v1 schema, catalog & fixtures..."
python3 benchmarks/observability/scripts/validate_report.py --self-test

log_info "7/7 Running release performance benchmark & stress-matrix suite..."
cargo run --release -p euv-benchmarks
cargo run --release -p euv-benchmarks -- --stress-matrix
log_info "All E2E checks passed."
