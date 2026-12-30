---
title: Toggle
order: 62
---

A pressable two-state toggle pill (`EuvToggle`) bound to a reactive `Signal<bool>`.

## Installation

```shell
cargo add euv euv-ui
```

## Declarative Macro Usage

```rust
let pinned: Signal<bool> = Signal::new(false);
view! {
    EuvToggle {
        pressed: pinned
        label: "Pin Toolbar"
        tokens: tokens
    }
}
```

## Composition

```text
EuvToggle
├── Toggle Button Surface (EuvUiPart::Root, EuvUiPart::ActiveItem)
└── Toggle Label (EuvUiPart::Label, EuvUiPart::Text)
```

## Parts

| Part               | Export / Slot                              | Purpose                                                                      |
| ------------------ | ------------------------------------------ | ---------------------------------------------------------------------------- |
| Toggle             | `EuvToggle`                                | Two-state pressable toggle pill (`pressed: Signal<bool>`, `label`, `tokens`) |
| Root / Active Item | `EuvUiPart::Root`, `EuvUiPart::ActiveItem` | Resting and pressed surface style slots                                      |
| Label / Text       | `EuvUiPart::Label`, `EuvUiPart::Text`      | Toggle button label typography slots                                         |
