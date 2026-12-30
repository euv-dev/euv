---
title: Native Select
order: 40
---

A compact inline cycling selector (`EuvNativeSelect`) rendered natively in Rust with dual-chevron indicators and control-height parity with `EuvSelect` and `EuvInput`.

## Installation

```shell
cargo add euv euv-ui
```

## Declarative Macro Usage

```rust
let selected: Signal<usize> = Signal::new(0);
view! {
    EuvNativeSelect {
        options: vec!["Auto".to_string(), "Hardware".to_string(), "Software".to_string()]
        selected: selected
        tokens: tokens
    }
}
```

## Interaction & Styling

Clicking or tapping `EuvNativeSelect` cycles `selected: Signal<usize>` through `options` in place without opening a floating popup menu. It shares `ThemeGeometry::get_control_md()` height, border radius, and padding with `EuvSelect`, `EuvCombobox`, and `EuvInput`. For a full popup option menu with keyboard arrow navigation, use [Select](select.md).

## Composition

```text
EuvNativeSelect
├── Selector Trigger Row (EuvUiPart::Root, EuvUiPart::Trigger)
├── Selected Option Label (EuvUiPart::Label, EuvUiPart::Text)
└── Dual-Chevron Vector Indicator (EuvUiPart::Icon)
```

## Parts

| Part           | Export / Slot                           | Purpose                                                                                       |
| -------------- | --------------------------------------- | --------------------------------------------------------------------------------------------- |
| Native Select  | `EuvNativeSelect`                       | Compact inline cycling selector (`options: Vec<String>`, `selected: Signal<usize>`, `tokens`) |
| Root / Trigger | `EuvUiPart::Root`, `EuvUiPart::Trigger` | Outer interactive selector row slots                                                          |
| Label / Text   | `EuvUiPart::Label`, `EuvUiPart::Text`   | Active option label typography slots                                                          |
| Icon           | `EuvUiPart::Icon`                       | Vector up/down chevron canvas slot                                                            |
