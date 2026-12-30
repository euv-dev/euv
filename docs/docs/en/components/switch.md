---
title: Switch
order: 57
---

A cross-platform reactive boolean toggle switch (`EuvSwitch`) bound to `Signal<bool>` with optional disabled state.

## Installation

```shell
cargo add euv euv-ui
```

## Declarative Macro Usage

```rust
let dark_mode: Signal<bool> = Signal::new(true);
view! {
    EuvSwitch {
        checked: dark_mode
        label: "Dark Mode"
        tokens: tokens
    }
}
```

## Composition

```text
EuvSwitch
├── Switch Track (EuvUiPart::Track)
├── Sliding Thumb (EuvUiPart::Thumb)
└── Label Text (EuvUiPart::Label)
```

## Parts

| Part          | Export / Slot                          | Purpose                                                                    |
| ------------- | -------------------------------------- | -------------------------------------------------------------------------- |
| Switch        | `EuvSwitch`                            | Boolean switch control (`checked`, `label`, optional `disabled`, `tokens`) |
| Root          | `EuvUiPart::Root`                      | Outer clickable switch row slot                                            |
| Track / Thumb | `EuvUiPart::Track`, `EuvUiPart::Thumb` | Pill track rail and sliding toggle knob slots                              |
| Label         | `EuvUiPart::Label`                     | Adjacent label text slot                                                   |
