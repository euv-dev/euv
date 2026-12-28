<div align="center">

<img src="https://devhub.vip/pages/docs/img/euv.png" alt="euv-reactive logo" height="120">

# euv-reactive

**Standalone arena-based fine-grained reactive runtime for Rust**

[![Crates.io Version](https://flat.badgen.net/crates/v/euv-reactive)](https://crates.io/crates/euv-reactive)
[![Docs.rs](https://img.shields.io/docsrs/euv-reactive?style=flat-square)](https://docs.rs/euv-reactive)
[![CI Status](https://img.shields.io/github/actions/workflow/status/euv-dev/euv/rust.yml?style=flat-square&label=CI)](https://github.com/euv-dev/euv/actions)
[![Rust 2024](https://img.shields.io/badge/edition-2024-orange.svg?style=flat-square)](https://www.rust-lang.org)
[![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg?style=flat-square)](../LICENSE)

[Workspace Overview](../README.md) · [API Docs](https://docs.rs/euv-reactive/latest/)

</div>

---

## Overview

`euv-reactive` provides a standalone, GUI-free fine-grained reactive runtime with SBO signals (`Signal`), lazy push-pull memos (`Memo`), topological effects (`Effect`), ownership scopes (`Scope`), selectors (`Selector`), async resources (`Resource`), a typed event bus (`EventBus`), and extensible host hooks (`ReactiveHostHooks`). It has zero dependency on `euv-core` and can be used independently or bridged into any UI/runtime layer via [`euv-binding`](../binding/README.md).

## Installation

```sh
cargo add euv-reactive
```

## Usage

```rust
use euv_reactive::{Memo, Signal};

fn main() {
    let count: Signal<u32> = Signal::new(1);
    let doubled: Memo<u32> = Memo::new(move || count.get() * 2);
    assert_eq!(doubled.get(), 2);
    let _: bool = count.set(4);
    assert_eq!(doubled.get(), 8);
}
```

## Verification

From the workspace root:

```sh
cargo run -p euv-cli -- fmt --check
cargo clippy -p euv-reactive --all-features --all-targets -- -D warnings
cargo test -p euv-reactive --all-features
```

## License

This project is licensed under the MIT License. See the [LICENSE](../LICENSE) file for details.

## Contact

For inquiries, please contact the author at [root@devhub.vip](mailto:root@devhub.vip).
