#!/usr/bin/env bash
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
# shellcheck source=common.sh
source "${SCRIPT_DIR}/common.sh"

"${SCRIPT_DIR}/setup-rust.sh"

HOST_OS="$(detect_os)"

if ! command -v wasm-pack >/dev/null 2>&1; then
  if [ "${HOST_OS}" = "macos" ] && command -v brew >/dev/null 2>&1; then
    log_info "Installing wasm-pack via Homebrew..."
    brew_install_formula wasm-pack
  else
    log_info "Installing wasm-pack via cargo..."
    cargo install wasm-pack --locked
  fi
fi

if ! command -v wasm-opt >/dev/null 2>&1 && [ "${HOST_OS}" = "macos" ] && command -v brew >/dev/null 2>&1; then
  log_info "Installing binaryen (wasm-opt) via Homebrew..."
  brew_install_formula binaryen
fi

if ! command -v node >/dev/null 2>&1; then
  if [ "${HOST_OS}" = "macos" ] && command -v brew >/dev/null 2>&1; then
    log_info "Installing Node.js via Homebrew..."
    brew_install_formula node
  else
    log_warn "Node.js not found. Install Node.js 20+ for Web E2E and MiniApp tooling."
  fi
fi

if command -v npm >/dev/null 2>&1 && ! command -v playwright >/dev/null 2>&1; then
  log_info "Installing Playwright CLI globally via npm..."
  npm install -g playwright
fi

CHROME_BIN="$(resolve_chrome_bin 2>/dev/null || true)"
if [ -n "${CHROME_BIN}" ]; then
  log_info "Headless browser ready: $("${CHROME_BIN}" --version 2>/dev/null || echo "${CHROME_BIN}")"
elif command -v playwright >/dev/null 2>&1; then
  log_info "System Chrome/Chromium not found; installing Playwright Chromium..."
  playwright install chromium
else
  log_warn "No Chrome/Chromium binary detected for headless Web E2E."
fi

write_local_env
log_info "Web toolchain ready: wasm-pack=$(wasm-pack --version 2>/dev/null || echo missing), wasm-bindgen=$(wasm-bindgen --version 2>/dev/null || echo missing), node=$(node --version 2>/dev/null || echo missing), playwright=$(playwright --version 2>/dev/null || echo missing)"
