<div align="center">

<img src="https://devhub.vip/pages/docs/img/euv.png" alt="euv-automation logo" height="120">

# euv-automation

**Headless UI Automation, Layout Anomaly Auditor, E2E Replay & Dev-Only AI Bridge**

[![Crates.io Version](https://flat.badgen.net/crates/v/euv-automation)](https://crates.io/crates/euv-automation)
[![Docs.rs](https://img.shields.io/docsrs/euv-automation?style=flat-square)](https://docs.rs/euv-automation)
[![CI Status](https://img.shields.io/github/actions/workflow/status/euv-dev/euv/rust.yml?style=flat-square&label=CI)](https://github.com/euv-dev/euv/actions)
[![Rust 2024](https://img.shields.io/badge/edition-2024-orange.svg?style=flat-square)](https://www.rust-lang.org)
[![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg?style=flat-square)](../LICENSE)

[Workspace Overview](../README.md) · [API Docs](https://docs.rs/euv-automation/latest/)

</div>

---

## Overview

`euv-automation` provides deterministic headless UI testing, `euv.ui-e2e.v1` flow recording and replay, layout anomaly auditing, and an opt-in `devtools` async loopback HTTP/FFI/WASM bridge for inspecting live [`euv`](../README.md) scene trees. All dev-bridge endpoints are gated behind the opt-in `devtools` feature (`default = []`) via internal compile-time isolation macros and compile to zero bytes in default production builds.

## Installation

```sh
cargo add euv-automation
```

## Usage

```rust
use euv_automation::{AutomationError, UiAutomator, UiSelector};

fn verify_button_visible(automator: &mut UiAutomator<'_>) -> Result<(), AutomationError> {
    let _ = automator.step()?;
    automator.assert_visible(&UiSelector::test_id("submit-button"))?;
    automator.assert_no_horizontal_overflow()?;
    Ok(())
}
```

## Verification

From the workspace root, run `python3 -B scripts/test/ui_verify.py example` for quick UI and interaction checks. Use `both` with the sibling `euv-agent` checkout. See the [UI test matrix and failure replay guide](../scripts/test/UI-AUTOMATION.md) for expanded coverage.

```sh
cargo run -p euv-cli -- fmt --check
cargo clippy -p euv-automation --all-features --all-targets -- -D warnings
cargo test -p euv-automation --features devtools
RUSTFLAGS="-D warnings" cargo test -p euv-automation --release
```

## License

This project is licensed under the MIT License. See the [LICENSE](../LICENSE) file for details.

## Contact

For inquiries, please contact the author at [root@devhub.vip](mailto:root@devhub.vip).
