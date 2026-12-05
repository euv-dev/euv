#!/usr/bin/env bash
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
# shellcheck source=../env/common.sh
source "${SCRIPT_DIR}/../env/common.sh"
load_local_env

cd "${REPO_ROOT}"
log_info "1/6 Checking formatting & clippy..."
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --all-features -- -D warnings

log_info "2/6 Running full workspace unit & E2E tests..."
cargo test --workspace --all-features
cargo test --workspace --exclude euv-cli --no-default-features
RUSTFLAGS="-D warnings" cargo test -p euv-automation --release
RUSTFLAGS="-D warnings" cargo test -p euv-automation --release --all-features

log_info "3/6 Verifying all 8 cross-platform target triples..."
for t in wasm32-unknown-unknown aarch64-apple-darwin aarch64-apple-ios aarch64-apple-ios-sim aarch64-linux-android aarch64-unknown-linux-ohos x86_64-pc-windows-msvc x86_64-unknown-linux-gnu; do
  RUSTFLAGS="-D warnings" cargo check --workspace --exclude euv-cli --target "${t}"
done
RUSTFLAGS="-D warnings" cargo check -p euv-cli --all-features

log_info "4/6 Proving devtools AI protocol stripping in default Release builds..."
DEVTOOLS_MARKER_PATTERN='euv\.ai\.schema\.v1|euv\.ai\.schema\.v2|euv-verify-protocol|euv-display-snapshot|euv-event-trace|euv-runtime-telemetry|__euvAiProtocol|euv_ai_protocol_dispatch'
cargo build --features devtools -p euv-example --bin euv-example
cargo build --release -p euv-example --bin euv-example
DEV_MATCHES="$(strings target/debug/euv-example | grep -Ec "${DEVTOOLS_MARKER_PATTERN}" || true)"
REL_MATCHES="$(strings target/release/euv-example | grep -Ec "${DEVTOOLS_MARKER_PATTERN}" || true)"
PANIC_MATCHES="$(strings target/release/euv-example | grep -c "EUV_PANIC_FORENSICS_JSON" || true)"
log_info "Native marker scan: devtools=${DEV_MATCHES}, release_devtools=${REL_MATCHES}, release_panic_forensics=${PANIC_MATCHES}"
[ "${DEV_MATCHES}" -ge 1 ] && [ "${REL_MATCHES}" -eq 0 ] && [ "${PANIC_MATCHES}" -ge 1 ]

log_info "5/6 Validating Observability Report v1 schema, catalog & fixtures..."
python3 performance/observability/scripts/validate_report.py --self-test

log_info "6/6 Running release performance benchmark suite..."
cargo run --release -p euv-performance
log_info "All E2E checks passed."
