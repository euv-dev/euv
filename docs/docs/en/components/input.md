---
title: Input
order: 30
---

A cross-platform reactive single-line text input (`EuvInput`) bound to `Signal<String>` with password masking, size presets (`EuvInputSize`), and leading/trailing inline action slots.

## Installation

```shell
cargo add euv euv-ui
```

## Declarative Macro Usage

```rust
let username: Signal<String> = Signal::new(String::new());
view! {
    EuvInput {
        value: username
        placeholder: "Enter username"
        size: EuvInputSize::Md
        tokens: tokens
    }
}
```

## Composition

```text
EuvInput
├── Leading Slot (EuvUiPart::Leading, EuvUiPart::Prefix)
├── Editable Text Surface (EuvUiPart::Input)
└── Trailing Slot (EuvUiPart::Trailing, EuvUiPart::Suffix)
```

## Parts

| Part              | Export / Slot                              | Purpose                                                                                                                    |
| ----------------- | ------------------------------------------ | -------------------------------------------------------------------------------------------------------------------------- |
| Input             | `EuvInput`                                 | Reactive text field (`value`, `placeholder`, optional `password`, `disabled`, `borderless`, `size`, `leading`, `trailing`) |
| Input Size        | `EuvInputSize`, `CustomInputMetrics`       | Control size tier (`Sm`, `Md`, `Lg`, `Custom(CustomInputMetrics)`)                                                         |
| Root / Input      | `EuvUiPart::Root`, `EuvUiPart::Input`      | Outer input box chrome and inner editable text node slots                                                                  |
| Leading / Prefix  | `EuvUiPart::Leading`, `EuvUiPart::Prefix`  | Inline leading icon or adornment slots                                                                                     |
| Trailing / Suffix | `EuvUiPart::Trailing`, `EuvUiPart::Suffix` | Inline trailing button or password-reveal adornment slots                                                                  |
