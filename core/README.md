<div align="center">

<img src="https://devhub.vip/pages/docs/img/euv.png" alt="euv-core logo" height="120">

# euv-core

**Cross-Platform Native UI Runtime, Direct GPU Renderer, 3D Engine & 13 Platform Backends**

[![Crates.io Version](https://flat.badgen.net/crates/v/euv-core)](https://crates.io/crates/euv-core)
[![Docs.rs](https://img.shields.io/docsrs/euv-core?style=flat-square)](https://docs.rs/euv-core)
[![CI Status](https://img.shields.io/github/actions/workflow/status/euv-dev/euv/rust.yml?style=flat-square&label=CI)](https://github.com/euv-dev/euv/actions)
[![Rust 2024](https://img.shields.io/badge/edition-2024-orange.svg?style=flat-square)](https://www.rust-lang.org)
[![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg?style=flat-square)](../LICENSE)

[Workspace Overview](../README.md) · [API Docs](https://docs.rs/euv-core/latest/)

</div>

---

## Overview

`euv-core` is the zero-WebView, zero-VDOM runtime powering the [`euv`](../README.md) workspace. It provides fine-grained reactivity, deterministic Flexbox/Grid layout, retained scene graphs, native OS typography, direct GPU/software/terminal renderers, procedural 3D modeling, PBR path tracing with SVGF denoising, Ocean/SPH/MAC fluid simulation, physical sky/LTC lighting, game AI/navigation/IK/GJK/cloth algorithms, pure-Rust media decoding, runtime-flavor-safe `tokio::sync::RwLock` bridges and numeric/UTF-8 safety helpers (`safe_rwlock_read`, `safe_rwlock_write`, `try_safe_rwlock_read`, `try_safe_rwlock_write`, `safe_clamp_f32`, `safe_clamp_f64`, `safe_utf8_prefix`), and signed dynamic OTA updates across 13 platforms.

## Installation

```sh
cargo add euv-core
```

## Usage

```rust
use euv_core::{App, AppConfig, NodeId, PlatformError};

fn build_app() -> Result<App, PlatformError> {
    let mut app: App = App::new(AppConfig::default())?;
    let _: NodeId = app.mount(|| -> NodeId { NodeId::default() });
    Ok(app)
}
```

## Verification

```sh
cargo run -p euv-cli -- fmt --check
cargo clippy -p euv-core --all-features --all-targets -- -D warnings
cargo test -p euv-core --all-features
```

## License

This project is licensed under the MIT License. See the [LICENSE](../LICENSE) file for details.

## Contact

For inquiries, please contact the author at [root@devhub.vip](mailto:root@devhub.vip).
