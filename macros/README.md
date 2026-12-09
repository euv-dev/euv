<div align="center">

<img src="https://devhub.vip/pages/docs/img/euv.png" alt="euv-macros logo" height="120">

# euv-macros

**Zero-Overhead Declarative UI, Style, Lifecycle & Reactive Procedural Macros**

[![Crates.io Version](https://flat.badgen.net/crates/v/euv-macros)](https://crates.io/crates/euv-macros)
[![Docs.rs](https://img.shields.io/docsrs/euv-macros?style=flat-square)](https://docs.rs/euv-macros)
[![CI Status](https://img.shields.io/github/actions/workflow/status/euv-dev/euv/rust.yml?style=flat-square&label=CI)](https://github.com/euv-dev/euv/actions)
[![Rust 2024](https://img.shields.io/badge/edition-2024-orange.svg?style=flat-square)](https://www.rust-lang.org)
[![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg?style=flat-square)](../LICENSE)

[Workspace Overview](../README.md) · [API Docs](https://docs.rs/euv-macros/latest/)

</div>

---

## Overview

`euv-macros` compiles declarative UI (`view!`), keyless typed styles (`style!`), reactive state bindings, component lifecycles, typed events, and `#[derive(Props)]` builders directly into flat retained `euv-core` scene operations with full IDE Go-to-Definition support.

## Installation

```sh
cargo add euv-macros
```

## Usage

```rust
use euv::{Length, NodeId, Padding, Edges, Style, Width, style, view};

fn card_view() -> NodeId {
    let card_style: Style = style! {
        Width::new(Length::Percent(100.0))
        Padding::new(Edges::all(16.0))
    };

    view! {
        view {
            style: card_style
            text { "Hello from euv-macros" }
        }
    }
}
```

## Verification

```sh
cargo run -p euv-cli -- fmt --check
cargo clippy -p euv-macros --all-features --all-targets -- -D warnings
cargo test -p euv-macros --all-features
```

## License

This project is licensed under the MIT License. See the [LICENSE](../LICENSE) file for details.

## Contact

For inquiries, please contact the author at [root@devhub.vip](mailto:root@devhub.vip).
