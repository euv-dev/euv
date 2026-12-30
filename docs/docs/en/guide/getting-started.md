---
title: Getting Started
order: 1
section: guide
tagline: Build a reactive Rust counter, run a desktop window, and verify it without a display.
---

## Install

Create a Rust 2024 binary crate and add the `0.78` series of `euv` and `euv-ui` (`euv = "0.78"`, `euv-ui = "0.78"`):

```sh
cargo new --edition 2024 euv-counter
cd euv-counter
cargo add euv@0.78 euv-ui@0.78
```

## Minimal Cross-Platform App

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

## IDE Go-to-Definition & Formatting

- **`Cmd+Click` / `F12` in `view!` & `style!`**: Built-in element tags (`column`, `row`, `text`, `input`, `canvas`, etc.) and properties jump directly to their re-exported schema docs (`euv::ColumnElement`, `euv::TextElement`), while keyless `style!` rules resolve directly to the typed `StyleApply` rules (`Flex`, `Layout`, `Width`, `Height`, `Aspect`, `Space`, `Paint`, `Text`, `Interact`). Custom component names (`EuvButton`, `EuvCard`, etc.) jump directly to the component struct definition.
- **Formatting**: Run `cargo run -p euv-cli -- fmt` followed by `cargo fmt --all` to normalize both Rust code and all `view!` / `style!` / `var!` / `watch!` / `computed!` / `on!` / `emit!` / `state!` macro blocks idempotently.
