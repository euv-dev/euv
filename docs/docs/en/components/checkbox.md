---
title: Checkbox
order: 16
---

A cross-platform reactive checkbox control (`EuvCheckbox`) bound to `Signal<bool>` with optional disabled state.

## Installation

```shell
cargo add euv euv-ui
```

## Declarative Macro Usage

```rust
let accepted: Signal<bool> = Signal::new(false);
view! {
    EuvCheckbox {
        checked: accepted
        label: "Accept terms and conditions"
        tokens: tokens
    }
}
```

## Composition

```text
EuvCheckbox
├── Checkbox Box Track (EuvUiPart::Track)
├── Checkmark Indicator (EuvUiPart::Indicator)
└── Label Text (EuvUiPart::Label)
```

## Parts

| Part              | Export / Slot                              | Purpose                                                                      |
| ----------------- | ------------------------------------------ | ---------------------------------------------------------------------------- |
| Checkbox          | `EuvCheckbox`                              | Boolean checkbox control (`checked`, `label`, optional `disabled`, `tokens`) |
| Root              | `EuvUiPart::Root`                          | Outer clickable checkbox row slot                                            |
| Track / Indicator | `EuvUiPart::Track`, `EuvUiPart::Indicator` | Checkbox box frame and vector checkmark slots                                |
| Label             | `EuvUiPart::Label`                         | Adjacent label text slot                                                     |
