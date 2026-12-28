<div align="center">

<img src="https://devhub.vip/pages/docs/img/euv.png" alt="euv-binding logo" height="120">

# euv-binding

**One-directional reactive bridge connecting `euv-reactive` and imperative `euv-core`**

[![Crates.io Version](https://flat.badgen.net/crates/v/euv-binding)](https://crates.io/crates/euv-binding)
[![Docs.rs](https://img.shields.io/docsrs/euv-binding?style=flat-square)](https://docs.rs/euv-binding)
[![CI Status](https://img.shields.io/github/actions/workflow/status/euv-dev/euv/rust.yml?style=flat-square&label=CI)](https://github.com/euv-dev/euv/actions)
[![Rust 2024](https://img.shields.io/badge/edition-2024-orange.svg?style=flat-square)](https://www.rust-lang.org)
[![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg?style=flat-square)](../LICENSE)

[Workspace Overview](../README.md) · [API Docs](https://docs.rs/euv-binding/latest/)

</div>

---

## Overview

`euv-binding` connects standalone [`euv-reactive`](../reactive/README.md) signals and scopes to the pure imperative [`euv-core`](../core/README.md) scene graph, `App`, `Context`, `Router`, and platform services through extension traits (`ReactiveContextExt`, `ReactiveSceneExt`, `ReactiveAppExt`, `ReactiveRouterExt`, `ReactiveSystemEventExt`) and `ReactiveBridge::ensure_installed()`. Application code typically consumes these re-exports through the umbrella [`euv`](../README.md) crate.

## Installation

```sh
cargo add euv-binding
```

## Usage

```rust
use {euv_binding::*, euv_core::*, euv_reactive::*};

fn main() -> Result<(), PlatformError> {
    let mut config: AppConfig = AppConfig::default();
    let _: &mut AppConfig = config.set_mode(AppMode::Headless);
    let mut app: App = App::new(config)?;
    let title: Signal<String> = Signal::new("Hello from euv-binding".to_string());
    let _: NodeId = app.mount(move || {
        let root: NodeId = Context::create_node(NodeKind::Column);
        let label: NodeId = ReactiveBinding::mount_text_current(move || title.get());
        Context::append_child(root, label);
        root
    });
    let _: FrameStats = app.step_frame()?;
    Ok(())
}
```

## Verification

From the workspace root:

```sh
cargo run -p euv-cli -- fmt --check
cargo clippy -p euv-binding --all-features --all-targets -- -D warnings
cargo test -p euv-binding --all-features
```

## License

This project is licensed under the MIT License. See the [LICENSE](../LICENSE) file for details.

## Contact

For inquiries, please contact the author at [root@devhub.vip](mailto:root@devhub.vip).
