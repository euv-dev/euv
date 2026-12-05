<div align="center">

<img src="https://devhub.vip/pages/docs/img/euv.png" alt="euv-ui logo" height="120">

# euv-ui

**90+ Adaptive Native Components, 17 Compiled Themes, Streaming Markdown & 3D Scene Studios**

[![Crates.io Version](https://flat.badgen.net/crates/v/euv-ui)](https://crates.io/crates/euv-ui)
[![Docs.rs](https://img.shields.io/docsrs/euv-ui?style=flat-square)](https://docs.rs/euv-ui)
[![CI Status](https://img.shields.io/github/actions/workflow/status/euv-dev/euv/rust.yml?style=flat-square&label=CI)](https://github.com/euv-dev/euv/actions)
[![Rust 2024](https://img.shields.io/badge/edition-2024-orange.svg?style=flat-square)](https://www.rust-lang.org)
[![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg?style=flat-square)](../LICENSE)

[Workspace Overview](../README.md) · [API Docs](https://docs.rs/euv-ui/latest/)

</div>

---

## Overview

`euv-ui` is the standalone adaptive UI component library for [`euv`](../README.md), providing 90+ accessible `#[derive(Props)]` components (enterprise forms, pickers, selectors, layout scaffolds, DataGrid, Kanban, property inspector, O(Delta) streaming Markdown with LaTeX math, AI chat/diff/JSON/log developer widgets, and reusable 3D raytrace/fluid scene studios), 17 zero-CSS compiled Light/Dark theme presets, responsive navigation shells, overlays, and ECharts data visualization across desktop, mobile, wearable, and web targets.

## Installation

```sh
cargo add euv euv-ui
```

## Usage

```rust
use {euv::*, euv_ui::*};

fn primary_action(tokens: ThemeTokens) -> NodeId {
    let on_click = move |_: &UiEvent| {};

    view! {
        EuvButton {
            label: "Continue"
            tokens: tokens
            variant: EuvButtonVariant::Primary
            on_click: on_click
        }
    }
}
```

## Verification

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
