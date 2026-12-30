---
title: Label
order: 35
---

An accessible form control label (`EuvLabel`) with an optional destructive required indicator.

## Installation

```shell
cargo add euv euv-ui
```

## Declarative Macro Usage

```rust
view! {
    EuvLabel {
        text: "API Token"
        required: true
        tokens: tokens
    }
}
```

## Composition

```text
EuvLabel
├── Label Text (EuvUiPart::Label, EuvUiPart::Text)
└── Required Indicator (EuvUiPart::Indicator)
```

## Parts

| Part         | Export / Slot                         | Purpose                                                           |
| ------------ | ------------------------------------- | ----------------------------------------------------------------- |
| Label        | `EuvLabel`                            | Form control label component (`text`, `required: bool`, `tokens`) |
| Root         | `EuvUiPart::Root`                     | Inline row container slot                                         |
| Label / Text | `EuvUiPart::Label`, `EuvUiPart::Text` | Label caption typography slots                                    |
| Indicator    | `EuvUiPart::Indicator`                | Required asterisk indicator slot shown when `required` is `true`  |
