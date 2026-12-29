<div align="center">

<img src="https://devhub.vip/pages/docs/img/euv.png" alt="euv-automation logo" height="120">

# euv-automation

**Headless UI tests, interaction replay and layout checks**

[![Crates.io Version](https://flat.badgen.net/crates/v/euv-automation)](https://crates.io/crates/euv-automation)
[![Docs.rs](https://img.shields.io/docsrs/euv-automation?style=flat-square)](https://docs.rs/euv-automation)
[![CI Status](https://img.shields.io/github/actions/workflow/status/euv-dev/euv/rust.yml?style=flat-square&label=CI)](https://github.com/euv-dev/euv/actions)
[![Rust 2024](https://img.shields.io/badge/edition-2024-orange.svg?style=flat-square)](https://www.rust-lang.org)
[![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg?style=flat-square)](../LICENSE)

[Workspace Overview](../README.md) · [API Docs](https://docs.rs/euv-automation/latest/)

</div>

---

## Overview

`euv-automation` provides a complete headless UI testing and verification driver over `App::new` with `AppConfig::set_mode(AppMode::Headless)`, covering pointer/secondary-click/touch/scroll/keyboard/modifier/IME input, window focus/resize/safe-area/theme/lifecycle/deep-link/system events, animation settling, RGBA framebuffer hashing and snapshots, compact single-line and `~/+/-` semantic-diff snapshots (`AiSchemaProtocol::compact_snapshot` and `AiSchemaRequest::CompactSnapshot`), declarative `UiTestScript` execution, 19 `UiAnomalyAuditor` layout/contrast/ghost/z-order checks, `euv-verify-protocol/v1` stability gates (idle CPU/RSS, long-scroll, and soak), and `euv.ui-e2e.v1` replay. Debug builds enable the live inspection bridge; optimized builds without debug assertions require the `devtools` feature.

## Installation

```sh
cargo add euv euv-automation
```

## Usage

Run full headless UI interaction, event, and anomaly checks without a display or windowing server:

```rust
use euv::*;
use euv_automation::{AutomationError, UiAnomalyAuditConfig, UiAutomator, UiSelector};

fn main() -> Result<(), String> {
    let mut win: WindowConfig = WindowConfig::default();
    win.set_size(1280, 800).set_render(RenderConfig::software());
    let mut config: AppConfig = AppConfig::default();
    config.set_window(win);
    let _: &mut AppConfig = config.set_mode(AppMode::Headless);
    let mut app: App = App::new(config).map_err(|err: PlatformError| err.to_string())?;
    let build_root = || -> NodeId { view! { text { "Ready" } } };
    let _: NodeId = app.mount(build_root);
    let mut driver: UiAutomator<'_> = UiAutomator::new(&mut app);
    let _: FrameStats = driver
        .step()
        .map_err(|err: AutomationError| format!("{err:?}"))?;
    let _: FrameStats = driver
        .set_theme(ThemeMode::Dark)
        .map_err(|err: AutomationError| format!("{err:?}"))?;
    let _: usize = driver
        .settle_animations(30)
        .map_err(|err: AutomationError| format!("{err:?}"))?;
    driver
        .assert_visible(&UiSelector::text("Ready"))
        .map_err(|err: AutomationError| format!("{err:?}"))?;
    driver
        .assert_within_viewport(&UiSelector::text("Ready"))
        .map_err(|err: AutomationError| format!("{err:?}"))?;
    let audit_cfg: UiAnomalyAuditConfig = UiAnomalyAuditConfig::default();
    driver
        .assert_no_ui_anomalies(&audit_cfg)
        .map_err(|err: AutomationError| format!("{err:?}"))
}
```

## Verification

From the workspace root, run `python3 -B scripts/test/ui_verify.py showcase` for quick UI and interaction checks. Use `both` with the sibling `euv-agent` checkout. See the [UI test matrix and failure replay guide](../scripts/test/UI-AUTOMATION.md) for expanded coverage.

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
