<div align="center">

<img src="https://devhub.vip/pages/docs/img/euv.png" alt="Euv logo" height="140">

# Euv

**Unified cross-platform Rust UI, 2D/3D PBR graphics, and 3-tier hot-updatable WASM runtime**

_Single-codebase Rust across Desktop, Mobile, Web, and Guest WASM · Pixel-identical rendering · Component / Page / Full-App OTA_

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

Euv builds native interfaces from Rust. `view!` creates a retained scene graph, `style!` supplies typed layout and paint rules, and signals update the nodes that read them. The `euv` crate exports the runtime and macros; add `euv-ui` for components, themes and routing.

The workspace has **11 crates**, cleanly separating the pure imperative GUI foundation (`euv-core`), the standalone reactive runtime (`euv-reactive`), and the one-directional binding bridge (`euv-binding`) behind the unified `euv` facade. The [showcase](./showcase/README.md) covers **27 routes** (including `/error-boundary` for zero-cost panic isolation and full-app ABI v2 dynamic WASM hot-replacement with automatic LKG rollback) and the [component library](./ui/README.md) offers **17 built-in design schemes** plus custom palettes (`DesignScheme::Custom`), `Custom(...)` variants across visual style enums, and full external `Style` / `EuvPartStyles` overrides across all components. The CLI lists **36 build targets**, including simulator and packaging variants. Run `euv targets --target all` to check which ones your host can build.

```mermaid
flowchart LR
    App["Rust app"] --> Facade["euv: umbrella facade & macros"]
    App --> UI["euv-ui: controls, routing, themes & custom styles"]
    UI --> Facade
    Facade --> Binding["euv-binding: one-directional reactive bridge"]
    Binding --> Reactive["euv-reactive: standalone signals & scopes"]
    Binding --> Core["euv-core: pure imperative scene, layout & renderers"]
    Core --> Tests["euv-automation: interaction and layout checks"]
```

---

## Quick Start

Create a Rust 2024 binary crate and add `euv` and `euv-ui`:

```sh
cargo new --edition 2024 euv-counter
cd euv-counter
cargo add euv euv-ui
```

Replace `src/main.rs` with this counter. The label tracks `count`; the button reads the previous value without registering a new subscription.

```rust
use std::{env::args_os, ffi::OsString};

use {euv::*, euv_ui::*};

fn main() -> Result<(), PlatformError> {
    let is_headless_arg = |arg: OsString| -> bool { arg == "--headless" };
    let headless: bool = args_os().skip(1).any(is_headless_arg);
    let mode: AppMode = if headless {
        AppMode::Headless
    } else {
        AppMode::Windowed
    };
    let mut config: AppConfig = AppConfig::default();
    let _: &mut AppConfig = config.set_mode(mode);
    let mut app: App = App::new(config)?;
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Light);
    let count: Signal<u32> = Signal::new(0);
    let build_root = move || -> NodeId {
        let layout: Style = style! {
            Flex::Direction(FlexDirection::Column)
            Space::Padding(Edges::all(SPACE_LG))
            Space::Gap(Length::Number(SPACE_MD))
            Paint::Background(tokens.get_palette().get_background())
        };
        let label = move || -> String { format!("Count: {}", count.get()) };
        let increment = move |_: &Event| {
            let _: bool = count.set(count.get_untracked().saturating_add(1));
        };
        view! {
            column {
                style: layout
                text { { label } }
                EuvButton {
                    label: "Increment"
                    tokens: tokens
                    on_click: increment
                }
            }
        }
    };
    let _: NodeId = app.mount(build_root);
    let _: FrameStats = app.run_frames(headless.then_some(1))?;
    Ok(())
}
```

Run `cargo run` to keep the desktop window open until you close it. For a one-frame smoke test without a window, run `cargo run -- --headless`.

**From a clone of this repository**, you can run the full showcase instead:

```sh
cargo run -p euv-showcase
cargo run -p euv-showcase -- --headless --software
python3 -B scripts/test/ui_verify.py showcase --suite quick
```

---

## Workspace Architecture

All eleven crates inherit their version and Rust edition from the [workspace manifest](./Cargo.toml).

| Crate                                      | Path          | Responsibility                                                                                                                                                                            |
| ------------------------------------------ | ------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| [`euv`](https://docs.rs/euv/latest/)       | `src/`        | Umbrella facade re-exporting `euv-core`, `euv-reactive`, `euv-binding`, and `euv-macros`                                                                                                  |
| [`euv-core`](./core/README.md)             | `core/`       | Pure imperative retained scene graph, layout, rendering, BiDi/IME, full-app WASM hot-swap (ABI v2), release updates, platform services, media, audio and 3D                               |
| [`euv-reactive`](./reactive/README.md)     | `reactive/`   | Standalone GUI-free fine-grained reactive runtime (`Signal`, `Memo`, `Effect`, `Scope`, `Selector`, `Resource`, `EventBus`, `ReactiveHostHooks`)                                          |
| [`euv-binding`](./binding/README.md)       | `binding/`    | Strict one-directional reactive bridge connecting `euv-reactive` and `euv-core` for retained scene updates, context state, routing, error boundaries, dynamic updates and platform events |
| [`euv-macros`](./macros/README.md)         | `macros/`     | Procedural macros for views, styles, components and reactive state                                                                                                                        |
| [`euv-ui`](./ui/README.md)                 | `ui/`         | Controls (inline input trailing slots, input-backed OTP/numeric fields, grapheme validation), error boundaries, themes, responsive layouts, routing and Markdown                          |
| [`euv-cli`](./cli/README.md)               | `cli/`        | Project templates, target checks, native PC installers, builds, formatting and verification                                                                                               |
| [`euv-docs`](./docs/README.md)             | `docs/`       | Static HTML generation, WebAssembly sites and a native documentation viewer                                                                                                               |
| [`euv-automation`](./automation/README.md) | `automation/` | Full headless UI driver, compact semantic-diff snapshots, 19 anomaly rules, stability gates and live inspection                                                                           |
| [`euv-benchmarks`](./benchmarks/README.md) | `benchmarks/` | Release benchmarks, allocation counts, frame-time distributions and startup measurements                                                                                                  |
| [`euv-showcase`](./showcase/README.md)     | `showcase/`   | Interactive showcase for UI, games, media and platform behavior                                                                                                                           |

---

## Benchmarks

Local release-profile measurements for the 0.73.27 workspace on **Darwin arm64** (2026-12-18 UTC). These are headless workload timings (`submission_proxy`), not display scanout frame rates or mobile device measurements. See the [full report](./benchmarks/BENCHMARK_REPORT.md) for all 34 benchmarks and 19 stress scenarios. All 34 benchmark budgets (including the `<= 15 ms` p50 / `<= 30 ms` p95 cold-start white-screen non-blank first-frame gate), 19 stress-matrix invariants, the observability v1 schema check, and all 81 release automation tests passed.

**Standard suite.** Each time is the median of five warmed runs, using the mean time per operation from each run. The median wall time for the standard suite was 0.679 s.

| Operation                                | Iterations per run | Time per operation |
| ---------------------------------------- | -----------------: | -----------------: |
| Diamond signal propagation               |              10000 |            84.8 ns |
| Switch the selected row                  |              10000 |            31.1 ns |
| Reuse a clean layout subtree             |               1000 |            11.6 ns |
| Mount a Markdown code block              |                 40 |           81.98 µs |
| Switch a cached route                    |                100 |          105.62 µs |
| Filter and select a table row            |                100 |           76.66 µs |
| Clipped EChart render                    |                120 |            6.44 µs |
| Text-update damage repaint               |                120 |           29.65 µs |
| Cold-start white-screen TTFF (non-blank) |                  8 |            1.52 ms |
| Dense city, 960 × 540                    |                 60 |            2.49 ms |
| Cinematic ray tracing at 125%            |                 60 |            3.80 ms |

**Stress matrix.** These percentiles come from individual samples within one separate stress run. The scrolling test measures steady-state frames, not initial list construction.

| Scenario                                         | Samples |      p50 |      p99 |
| ------------------------------------------------ | ------: | -------: | -------: |
| Single-row partial redraw                        |      60 |  22.5 µs |  70.2 µs |
| Scroll a 100,000-row virtual list                |     120 |  51.2 µs |  56.9 µs |
| Resize and reflow a window                       |      60 | 167.8 µs |  1.11 ms |
| Scroll 80 cards at 1280 × 720                    |     240 |  98.8 µs | 137.7 µs |
| 2D game, 40 entities                             |     240 | 134.1 µs | 191.8 µs |
| 3D stability at 240 Hz                           |     120 |  2.44 ms |  2.62 ms |
| 3D city with HUD                                 |     120 |  2.38 ms |  2.65 ms |
| Cold-start white-screen to first non-blank frame |       8 | 789.1 µs |  1.14 ms |
| Resource pool UI isolation at 240 Hz             |     120 |   0.2 µs |  28.3 µs |

For a single-row update at 1280 × 720, partial redraw reduced the median from 159.8 µs to 22.5 µs (-85.9%, -99.2% dirty ratio) with bit-exact output pixel parity. Cold-start boot to the first verified non-blank frame (`692,873` painted pixels at 1280 × 720) completed in `0.789 ms` p50 / `1.144 ms` p95 (strictly enforced by the `<= 15 ms` p50 / `<= 30 ms` p95 CI gate). 3D stability at 240 Hz met the 240 Hz budget across all 120 samples (`0` frames over `2.78 ms`, `0` frames over `4.17 ms`), while 3D city with HUD recorded `1` frame over `2.78 ms`, `1` frame over `4.17 ms` (`4.23 ms` max, `0.83%`), and `0` frames over `6.94 ms` across 120 samples; both ran with `0.0` allocations per frame.

**Latest CI & stress verification (`v0.73.30`, Darwin arm64, 2026-12-19 UTC):** `1,740` workspace tests passing (`0` failed, `0` ignored), `87.48%` full line coverage (`70.13%` branch coverage), cold-start white-screen TTFF `p50 = 764.5 µs` (`0.76 ms`) / `p95 = 1.17 ms`, single-row partial redraw `p50 = 17.3 µs` (`-90.5%`, `-99.2%` dirty ratio), window resize reflow `p50 = 162.5 µs` / `p95 = 205.0 µs`, text-update damage repaint `avg = 0.030 ms` (`0` ghost pixels), and cinematic ray tracing at 125% `avg = 3.806 ms` (`<= 4.17 ms`).

```sh
python3 -B scripts/bench/run-stress-report.py --runs 5 --write-report
```

---

## Documentation

- **[Getting Started](./docs/docs/en/guide/getting-started.md)** — Install, compose components, and target native and web platforms.
- **[Architecture & Backends](./docs/docs/en/guide/architecture.md)** — Scene tree, Freeze routing, game audio output, and rendering modes.
- **[Native GPU Drivers & System Fonts](./docs/docs/en/guide/native-gpu-and-fonts.md)** — Metal, Vulkan, D3D12, WebGL2, and OS glyph rasterization.
- **[Component Catalog](./docs/docs/en/components/README.md)** — Interactive reference for `euv-ui` components.
- **[Markdown Syntax & Eva Theme Showcase](./docs/docs/en/guide/markdown-syntax.md)** — Full GFM and Eva Light/Dark Bold verification page.
- **[Scripts Directory](./scripts/README.md)** — Environment diagnostics, cross-platform build scripts, and verification gates.

---

## Contributing

https://github.com/euv-dev/euv/pulls

## License

This project is licensed under the MIT License. See the [LICENSE](./LICENSE) file for details.

## Contact

For inquiries, please reach out to [root@devhub.vip](mailto:root@devhub.vip).
