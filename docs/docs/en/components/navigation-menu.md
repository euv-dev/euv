---
title: Navigation Menu
order: 41
---

A top-level horizontal navigation menu (`EuvNavigationMenu`) displaying expandable section summaries controlled by `Signal<Option<usize>>`.

## Installation

```shell
cargo add euv euv-ui
```

## Declarative Macro Usage

```rust
let active: Signal<Option<usize>> = Signal::new(None);
view! {
    EuvNavigationMenu {
        items: vec![
            ("Guide".to_string(), "Getting started, architecture, and rendering.".to_string()),
            ("Components".to_string(), "Interactive controls, layouts, and overlays.".to_string()),
        ]
        active: active
        tokens: tokens
    }
}
```

## Composition

```text
EuvNavigationMenu
├── Navigation Bar (EuvUiPart::Root, EuvUiPart::Toolbar)
├── Section Trigger Item (EuvUiPart::Item, EuvUiPart::ActiveItem, EuvUiPart::Label)
└── Detail Panel (EuvUiPart::Popover, EuvUiPart::Panel)
```

## Parts

| Part                  | Export / Slot                                                  | Purpose                                                                                                        |
| --------------------- | -------------------------------------------------------------- | -------------------------------------------------------------------------------------------------------------- |
| Navigation Menu       | `EuvNavigationMenu`                                            | Horizontal section navigation menu (`items: Vec<(String, String)>`, `active: Signal<Option<usize>>`, `tokens`) |
| Root / Toolbar        | `EuvUiPart::Root`, `EuvUiPart::Toolbar`                        | Outer navigation wrapper and horizontal strip slots                                                            |
| Item / Active / Label | `EuvUiPart::Item`, `EuvUiPart::ActiveItem`, `EuvUiPart::Label` | Top-level navigation item surface and label slots                                                              |
| Popover / Panel       | `EuvUiPart::Popover`, `EuvUiPart::Panel`                       | Expanded section summary surface slots                                                                         |
