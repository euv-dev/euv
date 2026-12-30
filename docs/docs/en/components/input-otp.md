---
title: Input Otp
order: 32
---

A segmented one-time passcode input (`EuvInputOtp`) bound to `Signal<String>` across `4..=8` digit slots.

## Installation

```shell
cargo add euv euv-ui
```

## Declarative Macro Usage

```rust
let code: Signal<String> = Signal::new(String::new());
view! {
    EuvInputOtp {
        value: code
        length: 6
        tokens: tokens
    }
}
```

## Composition

```text
EuvInputOtp
├── Passcode Input Backing (EuvUiPart::Input)
└── Segmented Digit Cells (EuvUiPart::Item, EuvUiPart::Text)
```

## Parts

| Part         | Export / Slot                         | Purpose                                                                       |
| ------------ | ------------------------------------- | ----------------------------------------------------------------------------- |
| Input OTP    | `EuvInputOtp`                         | Segmented passcode input (`value: Signal<String>`, `length: usize`, `tokens`) |
| Root / Input | `EuvUiPart::Root`, `EuvUiPart::Input` | Outer OTP wrapper and underlying input node slots                             |
| Item / Text  | `EuvUiPart::Item`, `EuvUiPart::Text`  | Individual digit slot box and glyph typography slots                          |
