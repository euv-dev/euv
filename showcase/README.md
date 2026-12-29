<div align="center">

<img src="https://devhub.vip/pages/docs/img/euv.png" alt="euv-showcase logo" height="120">

# euv-showcase

**Interactive showcase for Euv components, games and rendering**

[![Crates.io Version](https://flat.badgen.net/crates/v/euv-showcase)](https://crates.io/crates/euv-showcase)
[![Docs.rs](https://img.shields.io/docsrs/euv-showcase?style=flat-square)](https://docs.rs/euv-showcase)
[![CI Status](https://img.shields.io/github/actions/workflow/status/euv-dev/euv/rust.yml?style=flat-square&label=CI)](https://github.com/euv-dev/euv/actions)
[![Rust 2024](https://img.shields.io/badge/edition-2024-orange.svg?style=flat-square)](https://www.rust-lang.org)
[![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg?style=flat-square)](../LICENSE)

[Workspace Overview](../README.md) · [API Docs](https://docs.rs/euv-showcase/latest/)

</div>

---

## Overview

The showcase has 27 routes. Try `/error-boundary` for zero-cost panic isolation across mount, effects, events, and canvas paint, `/settings` for in-app release checks and `.wasm` hot updates (`ReleaseUpdateController`), `/kit-gallery` for forms and data tables, `/ai-studio` for streaming Markdown and logs, `/game` for the 2D arena, `/game3d` for driving, and `/water` for the fluid simulation. The theme picker offers 17 design schemes, each in light and dark modes.

## Installation

```sh
cargo install euv-showcase
```

## Usage

Run `euv-showcase --interactive` with an installed binary. The following commands use the current **source checkout** and its launcher options:

```sh
cargo run -p euv-showcase
cargo run -p euv-showcase -- --single-frame
cargo run -p euv-showcase -- --headless --software
```

The default desktop window stays open until closed. `--single-frame` opens the native window for one frame; `--headless --software` prints frame statistics without opening a window or audio device.

The three game routes share the Sound toggle. A browser needs a user gesture to start playback. To check a mobile build, trigger an effect, mute it, unmute it, then leave the game. See [game audio](../docs/docs/en/guide/architecture.md#game-audio) for the playback backends.

Build a native desktop installer, browser bundle, or Android APK with the corresponding SDK installed:

```sh
cargo run -p euv-cli -- build --target macos --release --installer --app-name "Euv Showcase" --bundle-id dev.euv.showcase
bash scripts/build/build-web.sh
bash scripts/build/build-android-apk.sh --release --abi arm64-v8a
```

## Verification

From the workspace root:

```sh
cargo run -p euv-cli -- fmt --check
cargo clippy -p euv-showcase --all-features --all-targets -- -D warnings
cargo test -p euv-showcase --all-features
python3 -B scripts/test/ui_verify.py showcase --suite quick
```

## License

This project is licensed under the MIT License. See the [LICENSE](../LICENSE) file for details.

## Contact

For inquiries, please contact the author at [root@devhub.vip](mailto:root@devhub.vip).
