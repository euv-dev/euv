<div align="center">

# Euv-example

<img src="https://devhub.vip/pages/docs/img/euv.png" alt="Euv-example logo" height="160">

**22-Route Modular Cross-Platform Reference Showcase & Interactive Stress Lab**

[![Crates.io Version](https://flat.badgen.net/crates/v/euv-example)](https://crates.io/crates/euv-example)
[![Crates.io Downloads](https://flat.badgen.net/crates/d/euv-example)](https://crates.io/crates/euv-example)
[![Docs.rs](https://img.shields.io/docsrs/euv-example?style=flat-square)](https://docs.rs/euv-example)
[![CI Status](https://img.shields.io/github/actions/workflow/status/euv-dev/euv/rust.yml?style=flat-square&label=CI)](https://github.com/euv-dev/euv/actions)
[![Rust 2024](https://img.shields.io/badge/edition-2024-orange.svg?style=flat-square)](https://www.rust-lang.org)
[![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg?style=flat-square)](../LICENSE)

[Workspace Overview](../README.md) · [API Docs](https://docs.rs/euv-example/latest/) · [Agent Engineering Rules](../AGENTS.md)

</div>

---

## Overview

Full 22-route modular cross-platform reference showcase for `euv` + `euv-ui`, featuring lazy route-scoped boot, `EuvAppShell` (`SHELL_TOPBAR_CONTROL_HEIGHT = 32.0`, `auto_hide_chrome_on_scroll`, reactive topbar theming), equal-inset zero-drift `EuvBottomNav`, home module directory, horizontal swipe routing, live navbar FPS telemetry, symmetric close motion & gesture-draggable drawers & sheets, 20+ series `EuvEChart` gallery, 11-family vector Mermaid & VS Code Eva Light/Dark Bold Markdown Studio (`EuvCodeBlockSizeMode::AutoExpand`), BVH4/BVH8 SIMD interpolated 2D physics & pooled 3D ray-traced sandbox, SI PBF `GyroLiquidGameScene` (`/water` with fullscreen & 6-DOF `DeviceMotionSample`), real GIF89a/MP4 Media Studio, Dynamic WASM OTA, and an interactive Stress Lab. Continuously deployed to `euv-dev/euv` GitHub Pages via `.github/workflows/pages.yml` (`dist/web` with SHA-256 `euv-release.json` verification).

## Responsibilities & Module Layout

- `app` — Multi-platform bootstrap across all 13 `PlatformKind` targets, responsive shell, bottom navigation, and system-back double-tap exit guard
- `pages`, `charts`, `stress` & `state` — 22 modular lazy `PageRetention::Freeze` showcase routes (`SHOWCASE_ROUTES`) with route-scoped state initialization, double-buffered 2D/3D snapshot interpolation, SI PBF `GyroLiquidGameScene` (`/water` + 6-DOF motion), `RenderBufferPool`/`GpuCompositeTarget`, real GIF89a/MP4 decoding, OTA, and Stress Lab
- `scripts/build/build-*.sh` & `.github/workflows/pages.yml` — Zero-JS WebAssembly (plus GitHub Pages deployment), Android/Wear OS, iOS, HarmonyOS, Wearable, MiniApp, QuickApp, and 17-theme variant packaging

## Installation & Usage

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

## Documentation & Governance

- Update this `README.md` alongside any public API, macro, component, CLI, or module-boundary change per [`../AGENTS.md`](../AGENTS.md#4-unified-documentation--skill-maintenance-policy).
- Project standards and workflows live in [`../.agents/skills/euv/SKILL.md`](../.agents/skills/euv/SKILL.md).

## License

This project is licensed under the MIT License. See the [LICENSE](../LICENSE) file for details.

## Contact

For inquiries, please contact the author at [root@devhub.vip](mailto:root@devhub.vip).
