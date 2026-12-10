<div align="center">

<img src="https://devhub.vip/pages/docs/img/euv.png" alt="Euv logo" height="140">

# Euv

**High-Performance Cross-Platform Native UI Framework, 3D Engine & Markdown Studio for Pure Rust**

_Zero WebView · Zero Virtual DOM · Direct OS APIs · 13 Target Platforms · Bit-Identical Rendering_

[![Crates.io Version](https://flat.badgen.net/crates/v/euv)](https://crates.io/crates/euv)
[![Crates.io Downloads](https://flat.badgen.net/crates/d/euv)](https://crates.io/crates/euv)
[![Docs.rs](https://img.shields.io/docsrs/euv?style=flat-square)](https://docs.rs/euv)
[![CI Status](https://img.shields.io/github/actions/workflow/status/euv-dev/euv/rust.yml?style=flat-square&label=CI)](https://github.com/euv-dev/euv/actions)
[![Rust 2024](https://img.shields.io/badge/edition-2024-orange.svg?style=flat-square)](https://www.rust-lang.org)
[![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg?style=flat-square)](./LICENSE)

[API Docs](https://docs.rs/euv/latest/) · [Guide](./docs/docs/en/guide/getting-started.md) · [Components](./docs/docs/en/components/README.md) · [Quick Start](#quick-start) · [Benchmarks](#benchmarks)

</div>

---

## Overview

**Euv** is a full-stack native Rust UI framework built for production desktop, mobile, tablet, wearable, terminal, and WebAssembly applications. Instead of embedding a browser engine or diffing a virtual DOM, `euv` compiles declarative Rust macros directly into a flat retained scene graph powered by fine-grained push-pull reactivity, deterministic Flexbox/Grid layout, native OS typography, and a unified GPU/Software/Hybrid rendering pipeline.

```mermaid
flowchart LR
    Macros["Declarative Macros\nview! · style! · #[component]"] --> Core["euv-core\nSignals · Freeze Router · EventBus"]
    Core --> Layout["Deterministic Layout\nFlexbox · Grid · Subtree Cache"]
    Layout --> Render["Multi-Mode Renderer\nSoftware SDF · Metal · Vulkan · D3D12 · WebGPU/WebGL2"]
    Render --> Targets["13 Platform Targets\nWeb · Mobile · Desktop · HarmonyOS · Wearables · MiniApp · TUI/CLI"]
    Core --> UI["euv-ui\n90+ Components · 17 Compiled Themes · Streaming Markdown & Studios"]
```

---

## Quick Start

Add `euv` and `euv-ui` to a Rust edition 2024 crate:

```sh
cargo add euv euv-ui
```

Define pre-bound `style!` variables and handlers outside `view!`, then compose declarative reactive components:

```rust
use {euv::*, euv_ui::*};

#[component(retention = Freeze)]
#[derive(Clone)]
pub struct CounterCard {
    tokens: ThemeTokens,
}

impl CounterCard {
    pub fn render(&self) -> NodeId {
        let count: LocalState<i32> = state!(0);
        let tokens: ThemeTokens = self.tokens;
        let palette: ThemePalette = tokens.get_palette();
        let geometry: ThemeGeometry = tokens.get_geometry();

        let container_style: Style = style! {
            Flex::Direction(FlexDirection::Column)
            Layout::Overflow(Overflow::Hidden)
            Width::Size(Length::Percent(100.0))
            Space::Padding(Edges::all(SPACE_XL))
            Space::Gap(Length::Number(SPACE_MD))
            Paint::Background(palette.get_card())
            Paint::Border(Border::new(geometry.get_border_width(), palette.get_border()))
            Paint::Radius(Length::Number(geometry.get_radius_lg()))
        };
        let text_style: Style = style! {
            Width::Size(Length::Percent(100.0))
            Text::Size(Length::Number(20.0))
            Text::Weight(FontWeight::Bold)
            Text::Color(palette.get_foreground())
        };

        let count_text = move || -> String { format!("Count: {}", count.get()) };
        let on_increment = move |_: &Event| {
            let _: bool = count.set(count.get_untracked() + 1);
        };

        view! {
            view {
                style: container_style
                text {
                    style: text_style
                    { count_text }
                }
                EuvButton {
                    label: "Increment (+1)"
                    tokens: tokens
                    on_click: on_increment
                }
            }
        }
    }
}
```

Run the interactive showcase locally:

```sh
cargo run -p euv-example
```

---

## Workspace Architecture

All crates share a unified version in root [`Cargo.toml`](./Cargo.toml) (Rust edition `2024`):

| Crate                                        | Path           | Responsibility                                                                                           |
| :------------------------------------------- | :------------- | :------------------------------------------------------------------------------------------------------- |
| [`euv`](https://docs.rs/euv/latest/)         | `src/`         | Umbrella facade crate re-exporting `euv-core` and `euv-macros`                                           |
| [`euv-core`](./core/README.md)               | `core/`        | Core runtime: reactivity, layout, scene tree, OS fonts, GPU/TUI renderers, 3D modeling/RT/fluid/AI, OTA  |
| [`euv-macros`](./macros/README.md)           | `macros/`      | Zero-overhead declarative UI, style, reactive, lifecycle, event, and `Props` procedural macros           |
| [`euv-ui`](./ui/README.md)                   | `ui/`          | Standalone 90+ component library, 17 themes, forms/layout/data/AI-dev kits, streaming Markdown & studios |
| [`euv-cli`](./cli/README.md)                 | `cli/`         | Multi-target build/dev CLI, layered `euv fmt` formatter, docs bundler, and embedded OTA server           |
| [`euv-docs`](./docs/README.md)               | `docs/`        | Zero-JS static and multi-locale WASM documentation site generator and interactive viewer                 |
| [`euv-automation`](./automation/README.md)   | `automation/`  | Headless UI automation, layout anomaly auditor, E2E record/replay, and debug-only AI Schema v2 bridge    |
| [`euv-performance`](./performance/README.md) | `performance/` | Reproducible CPU/GPU/allocation/TTFF benchmarks, 240/360/480Hz stress matrix & observability reports     |
| [`euv-example`](./example/README.md)         | `example/`     | 26-route modular showcase app exercising UI kits, streaming Markdown, 3D/Blender/RT, fluids & media      |

---

## Benchmarks

Reproducible `v0.61.0` release benchmarks (`Darwin arm64`, `c46e46fc`) run via [`euv-performance`](./performance/README.md) (`./scripts/bench/stress-bench.sh --runs 5 --write-report` and `cargo run --manifest-path performance/Cargo.toml --release -- --hotspot-stress`), with the full canonical report at [`performance/BENCHMARK_REPORT.md`](./performance/BENCHMARK_REPORT.md):

| Benchmark                                       |      Measured Result       | Notes                                                                             |
| :---------------------------------------------- | :------------------------: | :-------------------------------------------------------------------------------- |
| Reactive diamond signal propagation             |        **87.4 ns**         | Glitch-free topological push-pull (`11.44M ops/s`, `0.0 allocs/op`)               |
| `Selector` O(1) active row switch               |        **31.4 ns**         | Only previous & next keys notified (`31.89M ops/s`, `0.0 allocs/op`)              |
| Retained layout clean-subtree cache             |        **12.2 ns**         | Skips unchanged subtrees in O(1) (`82.19M ops/s`, `0.0 allocs/op`)                |
| Dirty-subtree relayout (10,000 nodes)           |         **0.6 us**         | Skips `4,999` clean subtrees, computes `2` dirty nodes (`796.0k ops/s`)           |
| 10,000-row scroll hit-test / 5,000-row hover    |    **0.2 us / 0.1 us**     | Spatial index visits `4` nodes (`5.11M ops/s` / `1.63M ops/s`, `0.0 allocs/op`)   |
| 10,000-row viewport display-list build          |         **1.4 us**         | Viewport culling emits `49` visible commands (`p99 2.4 us`, `0.0 allocs/op`)      |
| GPU batching & frustum culling (5,000 cmds)     |        **<0.1 us**         | Culls `4,500` off-screen cmds, uploads `500` in 1 batch (`p99 0.2 us`, `0 alloc`) |
| 100,000-row virtualized scroll frame            | **51.5 us (p99 59.4 us)**  | Mounts only visible viewport + overscan (`19,162 FPS`, `0.0 allocs/f`)            |
| Single-row partial-layout damage (`1280×720`)   | **14.5 us (-99.3% dirty)** | Interleaved A/B `+92.1%` p50 / `+84.1%` p99, bit-exact RGBA parity                |
| Sustained 480Hz scroll stability (`1280×720`)   | **86.5 us (p99 125.2 us)** | Composite-only (`0` layout nodes, `0.00%` miss at 240/360/480Hz, `0.0 allocs/f`)  |
| 3D Dense City Hi-Z + TSR (`960×540`, 749 objs)  |   **3.09 ms (324 FPS)**    | Hi-Z culling, temporal reprojection, 33 dynamic lights (`0.0 allocs/f`)           |
| 3D Cinematic Max RT (`125%`, `1200×600`)        |   **4.09 ms (244 FPS)**    | Split static/dynamic BVH, lock-free thread pool, `0.0 allocs/f`                   |
| 3D Water Horizon Quality & Perf (`960×540`)     |   **6.59 ms (150 FPS)**    | Horizon AA & temporal stability (`gpu_prep 41.3 us`, `0.0 allocs/f`)              |
| Cold-start TTFF (`1280×720`, 101 nodes)         | **0.88 ms (p95 1.30 ms)**  | Init `0.04ms` · font `0.02ms` · layout `0.01ms` · present `0.79ms`                |
| Terminal TUI 1-cell incremental diff (`120×40`) | **12.3 us (48 B / diff)**  | O(1) `0.0 us` / `0 B` idle short-circuit verified across `200/200` frames         |

---

## Documentation

- **[Getting Started](./docs/docs/en/guide/getting-started.md)** — Install, compose components, and target native and web platforms.
- **[Architecture & Backends](./docs/docs/en/guide/architecture.md)** — Scene tree, Freeze routing, and rendering modes.
- **[Native GPU Drivers & System Fonts](./docs/docs/en/guide/native-gpu-and-fonts.md)** — Metal, Vulkan, D3D12, WebGL2, and OS glyph rasterization.
- **[Component Catalog](./docs/docs/en/components/README.md)** — Interactive reference for `euv-ui` components.
- **[Markdown Syntax & Eva Theme Showcase](./docs/docs/en/guide/markdown-syntax.md)** — Full GFM and Eva Light/Dark Bold verification page.
- **[Scripts Directory](./scripts/README.md)** — Environment diagnostics, cross-platform build scripts, and verification gates.

---

## Contributing

Contributions are welcome. Open a pull request at [https://github.com/euv-dev/euv/pulls](https://github.com/euv-dev/euv/pulls).

## License

This project is licensed under the MIT License. See the [LICENSE](./LICENSE) file for details.

## Contact

For inquiries, please reach out to [root@devhub.vip](mailto:root@devhub.vip).
