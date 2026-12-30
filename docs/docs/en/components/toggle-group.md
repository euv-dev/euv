---
title: Toggle Group
order: 63
---

A wrapping multi-option toggle button group (`EuvToggleGroup`) bound to `Signal<usize>`.

## Installation

```shell
cargo add euv euv-ui
```

## Declarative Macro Usage

```rust
let selected: Signal<usize> = Signal::new(0);
view! {
    EuvToggleGroup {
        options: vec!["Left".to_string(), "Center".to_string(), "Right".to_string()]
        selected: selected
        tokens: tokens
    }
}
```

## Composition

```text
EuvToggleGroup
├── Group Track (EuvUiPart::Root, EuvUiPart::Track)
├── Toggle Option Pill (EuvUiPart::Item, EuvUiPart::ActiveItem)
└── Option Label (EuvUiPart::Label, EuvUiPart::Text)
```

## Parts

| Part               | Export / Slot                              | Purpose                                                                                 |
| ------------------ | ------------------------------------------ | --------------------------------------------------------------------------------------- |
| Toggle Group       | `EuvToggleGroup`                           | Multi-option toggle group (`options: Vec<String>`, `selected: Signal<usize>`, `tokens`) |
| Root / Track       | `EuvUiPart::Root`, `EuvUiPart::Track`      | Outer wrapping row and track surface slots                                              |
| Item / Active Item | `EuvUiPart::Item`, `EuvUiPart::ActiveItem` | Individual option pill and pressed-state surface slots                                  |
| Label / Text       | `EuvUiPart::Label`, `EuvUiPart::Text`      | Option label typography slots                                                           |
