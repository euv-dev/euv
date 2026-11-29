<div align="center">

# Euv-macros

<img src="https://devhub.vip/pages/docs/img/euv.png" alt="Euv-macros logo" height="160">

**Zero-Overhead Declarative UI, Style, Lifecycle & Reactive Proc Macros**

[![Crates.io Version](https://flat.badgen.net/crates/v/euv-macros)](https://crates.io/crates/euv-macros)
[![Crates.io Downloads](https://flat.badgen.net/crates/d/euv-macros)](https://crates.io/crates/euv-macros)
[![Docs.rs](https://img.shields.io/docsrs/euv-macros?style=flat-square)](https://docs.rs/euv-macros)
[![CI Status](https://img.shields.io/github/actions/workflow/status/euv-dev/euv/rust.yml?style=flat-square&label=CI)](https://github.com/euv-dev/euv/actions)
[![Rust 2024](https://img.shields.io/badge/edition-2024-orange.svg?style=flat-square)](https://www.rust-lang.org)
[![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg?style=flat-square)](../LICENSE)

[Workspace Overview](../README.md) · [API Docs](https://docs.rs/euv-macros/latest/) · [Agent Engineering Rules](../AGENTS.md)

</div>

---

## Overview

Zero-overhead procedural macros for `euv`, compiling declarative UI (`view!`), newline-separated styles (`style!`), reactive bindings, component lifecycles, global/local state, and typed cross-component events directly into retained scene operations with full rust-analyzer Go-to-Definition support and zero macro-emitted `use` statements.

## Responsibilities & Module Layout

- `view! { ... }` — Zero-context declarative scene construction requiring strict `style: { ... }` / `style: style! { ... }` / `style: expr` encapsulation on both built-in elements and custom components, plus named component props (`Component { prop: value }`) with IDE Go-to-Definition on exported schema structs (`euv::ViewElement`, `euv::ColumnElement`, `euv::TextElement`, `euv::StyleProps`), properties, component structs, and prop fields
- `#[derive(Props)]` — Implements `ComponentProps` and span-preserving fluent named-prop setters (with `impl Into<String>` for `String`, `impl Into<Option<Style>>` for `Option<Style>` enabling inline `style: { ... }` blocks, `#[prop(custom)]`, and `#[prop(default = expr)]`)
- `style! { ... }` — Compile-time newline-separated `Style` builder (one rule per line, no `;`) with IDE Go-to-Definition via `euv::StyleProps`
- `#[component(retention = Freeze)]` — Splits `impl MyComp` into `Lifecycle` + `Component` (auto-emitting `const NEEDS_LIFECYCLE: bool` so stateless components skip `Rc` and `NodeExtras` allocations on mount) with configurable retention (`Freeze`, `Destroy`, `Alive`)
- `#[event]` / `emit!` / `on!` — Typed cross-component `EventBus` declarations, dispatching, and scope-owned subscriptions
- `#[store]` / `state!` — Unified scoped local state (`state!(init)`) and typed app-wide global state (`state!(global Type)` / `state!(global Type = init)`)
- `watch!` / `computed!` / `var!` / `#[euv]` — Concise reactive effects, memos, typed design token constants, and unified cross-platform entry points (incl. `euv_web_start`, `euv_miniapp_entry`, `euv_blueos_entry`, `euv_android_entry`, `euv_ios_entry`, `euv_harmony_entry`, `euv_wearable_entry`)

## Installation & Usage

```sh
cargo add euv-macros
```

## Verification

```sh
cargo run -p euv-cli -- fmt --check
cargo clippy -p euv-macros --all-features --all-targets -- -D warnings
cargo test -p euv-macros --all-features
```

## Documentation & Governance

- Update this `README.md` alongside any public API, macro, component, CLI, or module-boundary change per [`../AGENTS.md`](../AGENTS.md#4-unified-documentation--skill-maintenance-policy).
- Project standards and workflows live in [`../.agents/skills/euv/SKILL.md`](../.agents/skills/euv/SKILL.md).

## License

This project is licensed under the MIT License. See the [LICENSE](../LICENSE) file for details.

## Contact

For inquiries, please contact the author at [root@devhub.vip](mailto:root@devhub.vip).
