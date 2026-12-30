---
title: Tabs
order: 59
---

A horizontal tab bar (`EuvTabs`) that switches the active tab index reactively via `Signal<usize>`.

## Installation

```shell
cargo add euv euv-ui
```

## Declarative Macro Usage

```rust
let active: Signal<usize> = Signal::new(0);
view! {
    EuvTabs {
        labels: vec!["Overview".to_string(), "Metrics".to_string(), "Logs".to_string()]
        active: active
        tokens: tokens
    }
}
```

## Composition

```text
EuvTabs
├── Tab Track Row (EuvUiPart::Root, EuvUiPart::Track)
├── Tab Item Button (EuvUiPart::Item, EuvUiPart::ActiveItem, EuvUiPart::ItemHover)
└── Active Indicator & Label (EuvUiPart::Indicator, EuvUiPart::Label, EuvUiPart::Text)
```

## Parts

| Part                     | Export / Slot                                                      | Purpose                                                                            |
| ------------------------ | ------------------------------------------------------------------ | ---------------------------------------------------------------------------------- |
| Tabs                     | `EuvTabs`                                                          | Horizontal tab switcher (`labels: Vec<String>`, `active: Signal<usize>`, `tokens`) |
| Root / Track             | `EuvUiPart::Root`, `EuvUiPart::Track`                              | Outer tab strip container and track slots                                          |
| Item / Active / Hover    | `EuvUiPart::Item`, `EuvUiPart::ActiveItem`, `EuvUiPart::ItemHover` | Individual tab button and state surface slots                                      |
| Indicator / Label / Text | `EuvUiPart::Indicator`, `EuvUiPart::Label`, `EuvUiPart::Text`      | Active selection indicator and tab label slots                                     |
