---
title: Menubar
order: 37
---

A responsive horizontal menubar (`EuvMenubar`) tracking the active menu index via `Signal<Option<usize>>`.

## Installation

```shell
cargo add euv euv-ui
```

## Declarative Macro Usage

```rust
let active_menu: Signal<Option<usize>> = Signal::new(None);
view! {
    EuvMenubar {
        menus: vec!["File".to_string(), "Edit".to_string(), "View".to_string()]
        active_menu: active_menu
        tokens: tokens
    }
}
```

## Composition

```text
EuvMenubar
├── Toolbar Strip (EuvUiPart::Root, EuvUiPart::Toolbar)
├── Menu Item Button (EuvUiPart::Item, EuvUiPart::ActiveItem, EuvUiPart::ItemHover)
└── Menu Label (EuvUiPart::Label, EuvUiPart::Text)
```

## Parts

| Part                  | Export / Slot                                                      | Purpose                                                                                      |
| --------------------- | ------------------------------------------------------------------ | -------------------------------------------------------------------------------------------- |
| Menubar               | `EuvMenubar`                                                       | Horizontal menu strip (`menus: Vec<String>`, `active_menu: Signal<Option<usize>>`, `tokens`) |
| Root / Toolbar        | `EuvUiPart::Root`, `EuvUiPart::Toolbar`                            | Outer menubar strip container slots                                                          |
| Item / Active / Hover | `EuvUiPart::Item`, `EuvUiPart::ActiveItem`, `EuvUiPart::ItemHover` | Top-level menu trigger surface slots                                                         |
| Label / Text          | `EuvUiPart::Label`, `EuvUiPart::Text`                              | Menu trigger text typography slots                                                           |
