<div align="center">

<img src="https://devhub.vip/pages/docs/img/euv.png" alt="euv-macros logo" height="120">

# euv-macros

**Declarative views and typed styles for Euv**

[![Crates.io Version](https://flat.badgen.net/crates/v/euv-macros)](https://crates.io/crates/euv-macros)
[![Docs.rs](https://img.shields.io/docsrs/euv-macros?style=flat-square)](https://docs.rs/euv-macros)
[![CI Status](https://img.shields.io/github/actions/workflow/status/euv-dev/euv/rust.yml?style=flat-square&label=CI)](https://github.com/euv-dev/euv/actions)
[![Rust 2024](https://img.shields.io/badge/edition-2024-orange.svg?style=flat-square)](https://www.rust-lang.org)
[![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg?style=flat-square)](../LICENSE)

[Workspace Overview](../README.md) · [API Docs](https://docs.rs/euv-macros/latest/)

</div>

---

## Overview

`euv-macros` supplies `view!`, `style!`, reactive bindings and component macros. Application code normally imports them through [`euv`](../README.md), which also exports the runtime types used by the generated code.

## Installation

```sh
cargo add euv
```

## Usage

This headless example mounts a card. Bind the style before `view!` and put each typed rule on its own line.

```rust
use euv::*;

fn main() -> Result<(), PlatformError> {
    let mut app: App = { let mut headless_cfg: AppConfig = App::new(AppConfig::default(); let _: &mut AppConfig = headless_cfg.set_mode(AppMode::Headless); headless_cfg })?;
    let build_root = || -> NodeId {
        let card: Style = style! {
            Width::Size(Length::Percent(100.0))
            Space::Padding(Edges::all(16.0))
        };
        view! {
            column {
                style: card
                text { "Hello from Euv" }
            }
        }
    };
    let _: NodeId = app.mount(build_root);
    let _: FrameStats = app.step_frame()?;
    Ok(())
}
```

## Verification

From the workspace root:

```sh
cargo run -p euv-cli -- fmt --check
cargo clippy -p euv-macros --all-features --all-targets -- -D warnings
cargo test -p euv-macros --all-features
```

## License

This project is licensed under the MIT License. See the [LICENSE](../LICENSE) file for details.

## Contact

For inquiries, please contact the author at [root@devhub.vip](mailto:root@devhub.vip).
