<div align="center">

<img src="https://devhub.vip/pages/docs/img/euv.png" alt="euv-ui logo" height="120">

# euv-ui

**Adaptive controls, themes, routing and Markdown**

[![Crates.io Version](https://flat.badgen.net/crates/v/euv-ui)](https://crates.io/crates/euv-ui)
[![Docs.rs](https://img.shields.io/docsrs/euv-ui?style=flat-square)](https://docs.rs/euv-ui)
[![CI Status](https://img.shields.io/github/actions/workflow/status/euv-dev/euv/rust.yml?style=flat-square&label=CI)](https://github.com/euv-dev/euv/actions)
[![Rust 2024](https://img.shields.io/badge/edition-2024-orange.svg?style=flat-square)](https://www.rust-lang.org)
[![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg?style=flat-square)](../LICENSE)

[Workspace Overview](../README.md) · [API Docs](https://docs.rs/euv-ui/latest/)

</div>

---

## Overview

`euv-ui` adds input controls (unified inline right-side trailing action slots across `EuvInput`, `EuvTextarea`, `EuvSearchBar`, `EuvAutocomplete`, `EuvMentionInput`, and `EuvInputGroup`, real `NodeKind::Input`-backed `EuvInputOtp` and `EuvNumberInput`, and extended grapheme-cluster `EuvValidationRule` checks), navigation, data tables, overlays, declarative panic isolation (`EuvErrorBoundary`), and Markdown to [`euv`](../README.md). Its 17 built-in design schemes (plus runtime-registered `DesignScheme::Custom(u16)` palettes) each support light and dark modes, every theme/role/component visual enum exposes a `Custom(...)` variant, and every component accepts external root `style: Option<Style>` and sub-part `parts: EuvPartStyles` overrides preserved across hover, press, and theme transitions. The [component catalog](../docs/docs/en/components/README.md) lists documented parts and slots.

## Installation

```sh
cargo add euv euv-ui
```

## Usage

This headless example mounts a primary button, then switches to dark mode without remounting the component. Call `UiThemeState::provide` inside the mount context so the scene shares the active theme.

```rust
use {euv::*, euv_ui::*};

fn main() -> Result<(), PlatformError> {
    let mut config: AppConfig = AppConfig::default();
    let _: &mut AppConfig = config.set_mode(AppMode::Headless);
    let mut app: App = App::new(config)?;
    let theme: UiThemeState = UiThemeState::new(DesignScheme::Shadcn, ThemeMode::Light);
    let theme_mount: UiThemeState = theme.clone();
    let build_root = move || -> NodeId {
        UiThemeState::provide(theme_mount.clone());
        let tokens: ThemeTokens = theme_mount.current_tokens();
        view! {
            EuvButton {
                label: "Continue"
                tokens: tokens
                variant: EuvButtonVariant::Primary
            }
        }
    };
    let _: NodeId = app.mount(build_root);
    let _: FrameStats = app.step_frame()?;
    theme.toggle_mode();
    let _: FrameStats = app.step_frame()?;
    Ok(())
}
```

Pair text inputs with inline right-side actions using `.trailing(node)`, `.trailing_action(node)`, or `.trailing_actions(nodes)` (so buttons never wrap below the input or overlap typed text), rely on native IME/paste/keyboard editing in `EuvInputOtp`, `EuvNumberInput`, and `EuvChatComposer`, and isolate dynamic subtrees or routes with `EuvErrorBoundary`.

## Verification

From the workspace root:

```sh
cargo run -p euv-cli -- fmt --check
cargo clippy -p euv-ui --no-default-features --all-targets -- -D warnings
cargo clippy -p euv-ui --all-features --all-targets -- -D warnings
cargo test -p euv-ui --all-features
```

## License

This project is licensed under the MIT License. See the [LICENSE](../LICENSE) file for details.

## Contact

For inquiries, please contact the author at [root@devhub.vip](mailto:root@devhub.vip).
