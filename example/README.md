<div align="center">

<img src="https://devhub.vip/pages/docs/img/euv.png" alt="euv-example logo" height="120">

# euv-example

**27-Route Modular Cross-Platform Reference Showcase, AI/Kit Studios & Interactive Stress Lab**

[![Crates.io Version](https://flat.badgen.net/crates/v/euv-example)](https://crates.io/crates/euv-example)
[![Docs.rs](https://img.shields.io/docsrs/euv-example?style=flat-square)](https://docs.rs/euv-example)
[![CI Status](https://img.shields.io/github/actions/workflow/status/euv-dev/euv/rust.yml?style=flat-square&label=CI)](https://github.com/euv-dev/euv/actions)
[![Rust 2024](https://img.shields.io/badge/edition-2024-orange.svg?style=flat-square)](https://www.rust-lang.org)
[![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg?style=flat-square)](../LICENSE)

[Workspace Overview](../README.md) · [API Docs](https://docs.rs/euv-example/latest/)

</div>

---

## Overview

`euv-example` is the official cross-platform reference showcase exercising [`euv`](../README.md) and [`euv-ui`](../ui/README.md) across desktop, mobile, web, wearable, and terminal targets. It spans 27 interactive routes including `/ai-studio` (streaming Markdown, AI chat, diff, JSON & 10k virtual logs), `/kit-gallery` (enterprise forms, layout, DataGrid, Kanban & inspector), `/engine-sandbox` (live 3D modeling, PBR ray tracing, Ocean/SPH/MAC fluids, lighting & game algorithms), all 17 Light/Dark themes, ECharts, 3D open-world driving, 6-DOF water physics, media playback, OTA updates, and interactive stress testing.

## Installation

```sh
cargo add euv-example
```

## Usage

```sh
cargo run -p euv-example                     # Native desktop window
cargo run -p euv-example -- --headless       # Headless deterministic verification
./scripts/build/build-web.sh                 # Zero-JS WebAssembly bundle
```

## Verification

```sh
cargo run -p euv-cli -- fmt --check
cargo clippy -p euv-example --all-features --all-targets -- -D warnings
cargo test -p euv-example --all-features
```

## License

This project is licensed under the MIT License. See the [LICENSE](../LICENSE) file for details.

## Contact

For inquiries, please contact the author at [root@devhub.vip](mailto:root@devhub.vip).
