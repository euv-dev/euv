---
# Site-level configuration for the euv-docs demo home page
# (consumed by build.rs when EUV_DOCS_SRC_DIR is unset, e.g.
# during `cargo clippy` / `cargo test` in the euv-docs crate itself).
site:
  title: Euv-docs
  description: A documentation site generator powered by euv + euv-ui.
  logo: '📘'
locales:
  - prefix: /
    # Content directory under docs/docs/. Required: the build refuses to
    # guess a locale's content location, and fails loudly when it is empty
    # instead of emitting a one-page site.
    dir: en
    lang: en-US
    label: English
    title: Euv-docs
    description: A documentation site generator powered by euv + euv-ui.
    footer: MIT Licensed | Built with euv + euv-ui
    toc_label: On this page
    prev_label: Previous
    next_label: Next
    navbar:
      - { text: Home, link: / }
      - { text: Guide, link: /guide/ }
      - { text: Components, link: /components/ }
      - { text: GitHub, link: https://github.com/euv-dev/euv }
---

<div align="center">

<img src="https://devhub.vip/pages/docs/img/euv.png" alt="euv-docs logo" height="120">

# euv-docs

**Static HTML and WebAssembly documentation sites**

[![Crates.io Version](https://flat.badgen.net/crates/v/euv-docs)](https://crates.io/crates/euv-docs)
[![Docs.rs](https://img.shields.io/docsrs/euv-docs?style=flat-square)](https://docs.rs/euv-docs)
[![CI Status](https://img.shields.io/github/actions/workflow/status/euv-dev/euv/rust.yml?style=flat-square&label=CI)](https://github.com/euv-dev/euv/actions)
[![Rust 2024](https://img.shields.io/badge/edition-2024-orange.svg?style=flat-square)](https://www.rust-lang.org)
[![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg?style=flat-square)](../LICENSE)

[Workspace Overview](../README.md) · [API Docs](https://docs.rs/euv-docs/latest/)

</div>

---

## Overview

`euv-docs` turns Markdown into a searchable site with `EuvErrorBoundary` isolation across routes, sidebars, and article bodies. Static HTML and the WebAssembly viewer have different build requirements. The YAML frontmatter in this file configures the bundled example site.

## Installation

```sh
cargo install euv-docs
```

## Usage

From the repository root, generate the English site into a separate directory:

```sh
euv-docs docs/docs/en --out target/docs-preview --static-html
```

The same operation using the local workspace binary:

```sh
cargo run -p euv-docs -- docs/docs/en --out target/docs-preview --static-html
```

The output includes `index.html` and `search-index.json`. Use `euv-docs --help` to see the locale and viewer options.

## Verification

From the workspace root:

```sh
cargo run -p euv-cli -- fmt --check
cargo clippy -p euv-docs --all-features --all-targets -- -D warnings
cargo test -p euv-docs --all-features
```

## License

This project is licensed under the MIT License. See the [LICENSE](../LICENSE) file for details.

## Contact

For inquiries, please contact the author at [root@devhub.vip](mailto:root@devhub.vip).
