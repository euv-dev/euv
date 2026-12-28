<div align="center">

<img src="https://devhub.vip/pages/docs/img/euv.png" alt="euv-core logo" height="120">

# euv-core

**Unified cross-platform UI runtime, PBR rendering, audio, storage, assets, and 3-tier WASM hot updates**

[![Crates.io Version](https://flat.badgen.net/crates/v/euv-core)](https://crates.io/crates/euv-core)
[![Docs.rs](https://img.shields.io/docsrs/euv-core?style=flat-square)](https://docs.rs/euv-core)
[![CI Status](https://img.shields.io/github/actions/workflow/status/euv-dev/euv/rust.yml?style=flat-square&label=CI)](https://github.com/euv-dev/euv/actions)
[![Rust 2024](https://img.shields.io/badge/edition-2024-orange.svg?style=flat-square)](https://www.rust-lang.org)
[![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg?style=flat-square)](../LICENSE)

[Workspace Overview](../README.md) · [API Docs](https://docs.rs/euv-core/latest/)

</div>

---

## Overview

`euv-core` is a pure imperative cross-platform GUI runtime (with zero reactive dependencies) owning the retained scene graph (`SceneHandle` and `WeakSceneHandle` with deterministic `App::drop` teardown), layout, rendering, native Unicode/BiDi text shaping (`CoreText`, `DirectWrite`, `FreeType`/`Fontconfig`/`HarfBuzz`) with bounded `GlyphAtlas` LRU caching, cross-platform IME (`macOS`, `Windows`, `Linux`, `iOS`, `Android`, `Web`), zero-cost scene error boundaries (`Context::mount_error_boundary`), Full-App Dynamic WASM Hot-Replacement (`GuestApp`, `GuestSdkHost`, `GuestHotSwapManager`, `GuestPersistenceStore` with ABI v2 `wasmi`/WebAssembly sandboxing, state handoff, and automatic LKG rollback), non-blocking release updates (`ReleaseUpdateController`), extensible runtime hooks (`CoreRuntimeHooks`), and platform services. Use it directly for imperative apps or custom reactive integrations; for `view!`, `style!`, and built-in reactivity, use the [`euv` facade](../README.md).

## Installation

```sh
cargo add euv-core
```

## Usage

This program renders a single headless frame and prints the selected backend. It does not open a desktop window.

```rust
use euv_core::{App, AppConfig, AppMode, FrameStats, PlatformError};

fn main() -> Result<(), PlatformError> {
    let mut config: AppConfig = AppConfig::default();
    let _: &mut AppConfig = config.set_mode(AppMode::Headless);
    let mut app: App = App::new(config)?;
    let frame: FrameStats = app.step_frame()?;
    println!("Backend: {:?}", frame.get_active_backend());
    Ok(())
}
```

`GameAudioSession` shares game effects and continuous beds across scenes. `AudioOutputBackend::start_native` reports device startup failures; `start_best_effort` supports deferred output and deterministic headless mixing. See [Game audio](../docs/docs/en/guide/architecture.md#game-audio) for the platform drivers and lifecycle.

## Verification

From the workspace root:

```sh
cargo run -p euv-cli -- fmt --check
cargo clippy -p euv-core --all-features --all-targets -- -D warnings
cargo test -p euv-core --all-features
```

## License

This project is licensed under the MIT License. See the [LICENSE](../LICENSE) file for details.

## Contact

For inquiries, please contact the author at [root@devhub.vip](mailto:root@devhub.vip).
