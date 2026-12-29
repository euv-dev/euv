---
# euv-docs site configuration (consumed by `euv-docs` build.rs).
# This frontmatter is the SINGLE source of truth for site-wide
# settings — replaces the legacy `docs/config.toml`.
site:
  title: Euv-docs
  description: A VuePress-style documentation site powered by euv + euv-ui.
  logo: '📘'
locales:
  - prefix: /
    lang: en-US
    label: English
    title: Euv-docs
    description: A VuePress-style documentation site powered by euv + euv-ui.
    footer: MIT Licensed | Built with euv + euv-ui
    toc_label: On this page
    prev_label: Previous
    next_label: Next
    navbar:
      - { text: Home, link: / }
      - { text: Guide, link: /guide/ }
      - { text: GitHub, link: https://github.com/euv-dev/euv }
  - prefix: /zh/
    lang: zh-CN
    label: 简体中文
    title: Euv-docs
    description: 由 euv + euv-ui 驱动的 VuePress 风格文档站。
    footer: MIT 许可 | 基于 euv + euv-ui 构建
    toc_label: 本页目录
    prev_label: 上一页
    next_label: 下一页
    navbar:
      - { text: 首页, link: /zh/ }
      - { text: 指南, link: /zh/guide/ }
      - { text: GitHub, link: https://github.com/euv-dev/euv }
---

<div align="center">

<img src="https://devhub.vip/pages/docs/img/euv.png" alt="euv-cli logo" height="120">

# euv-cli

**Build, inspect and verify Euv projects**

[![Crates.io Version](https://flat.badgen.net/crates/v/euv-cli)](https://crates.io/crates/euv-cli)
[![Docs.rs](https://img.shields.io/docsrs/euv-cli?style=flat-square)](https://docs.rs/euv-cli)
[![CI Status](https://img.shields.io/github/actions/workflow/status/euv-dev/euv/rust.yml?style=flat-square&label=CI)](https://github.com/euv-dev/euv/actions)
[![Rust 2024](https://img.shields.io/badge/edition-2024-orange.svg?style=flat-square)](https://www.rust-lang.org)
[![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg?style=flat-square)](../LICENSE)

[Workspace Overview](../README.md) · [API Docs](https://docs.rs/euv-cli/latest/)

</div>

---

## Overview

The `euv` command scaffolds projects, checks SDK availability, builds desktop applications with native installers (`.dmg` on macOS, graphical `-setup.exe` on Windows, `.deb` on Linux), packages mobile and web bundles, builds and ABI-verifies Full-App Dynamic WASM guest updates (`euv update build-guest`), generates documentation, formats Rust UI macros, and runs verification. The 36 targets include build variants such as simulators, not 36 independent operating systems.

## Installation

```sh
cargo install euv-cli
```

## Usage

Check the tools available on your host before choosing a build target:

```sh
euv --version
euv targets --target all
euv doctor
```

Create a project and build a WebAssembly bundle or a native desktop installer directly from `euv build`:

```sh
euv new my-app
cd my-app
euv fmt --check
euv build --target web --release
euv build --target macos --release --installer --app-name "My App" --bundle-id dev.example.myapp
euv build --target linux --release --installer --app-name "My App" --bundle-id dev.example.myapp
euv build --target windows --release --installer --app-name "My App" --bundle-id dev.example.myapp
euv update push --scope component --slot promo_banner --title "Hot Patch" --wasm-widget
euv update push --scope page --route /dynamic-panel --file dist/page.wasm
euv update build-guest --scope app --package euv-showcase --version 0.74.1 --out dist/euv-0.74.1-guest.wasm --gzip --json
```

Pass `--no-installer` to produce only the standalone binary, or `--rust-target <triple>` when cross-compiling desktop binaries. To run the CLI from the workspace without installing it, use `cargo run -p euv-cli -- targets --target all`.

## Verification

From the workspace root:

```sh
cargo run -p euv-cli -- fmt --check
cargo clippy -p euv-cli --all-features --all-targets -- -D warnings
cargo test -p euv-cli --all-features
```

## License

This project is licensed under the MIT License. See the [LICENSE](../LICENSE) file for details.

## Contact

For inquiries, please contact the author at [root@devhub.vip](mailto:root@devhub.vip).
