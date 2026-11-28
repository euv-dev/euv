#!/usr/bin/env bash
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
# shellcheck source=common.sh
source "${SCRIPT_DIR}/common.sh"

CORE_TARGETS=(
  "wasm32-unknown-unknown"
  "aarch64-apple-darwin"
  "aarch64-apple-ios"
  "aarch64-apple-ios-sim"
  "aarch64-linux-android"
  "armv7-linux-androideabi"
  "x86_64-linux-android"
  "aarch64-unknown-linux-gnu"
  "aarch64-unknown-linux-musl"
  "x86_64-unknown-linux-gnu"
  "x86_64-pc-windows-msvc"
)

EXTENDED_TARGETS=(
  "aarch64-apple-watchos"
  "aarch64-apple-watchos-sim"
  "aarch64-unknown-linux-ohos"
  "x86_64-unknown-linux-ohos"
  "armv7-unknown-linux-ohos"
)

if ! command -v rustup >/dev/null 2>&1; then
  log_error "rustup is not installed. Visit https://rustup.rs"
  exit 1
fi

log_info "Installing core cross-platform Rust targets..."
rustup target add "${CORE_TARGETS[@]}"

log_info "Installing extended wearable & OpenHarmony Rust targets (when available)..."
for target in "${EXTENDED_TARGETS[@]}"; do
  if ! rustup target add "${target}" >/dev/null 2>&1; then
    log_warn "Optional Rust target '${target}' is not available in the active toolchain; skipping."
  fi
done

if ! command -v wasm-bindgen >/dev/null 2>&1; then
  if [ "$(detect_os)" = "macos" ] && command -v brew >/dev/null 2>&1; then
    log_info "Installing wasm-bindgen via Homebrew..."
    brew_install_formula wasm-bindgen
  else
    log_info "Installing wasm-bindgen-cli via cargo..."
    cargo install wasm-bindgen-cli --locked
  fi
fi

log_info "Rust targets ready ($(rustup target list --installed | wc -l | tr -d ' ') installed; $(wasm-bindgen --version 2>/dev/null || echo 'wasm-bindgen missing'))."
