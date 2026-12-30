---
title: Avatar
order: 6
---

A circular initials avatar surface (`EuvAvatar`) sized in logical pixels and styled from active `ThemeTokens`.

## Installation

```shell
cargo add euv euv-ui
```

## Declarative Macro Usage

```rust
view! {
    EuvAvatar {
        initials: "EV"
        size: 40.0
        tokens: tokens
    }
}
```

## Composition

```text
EuvAvatar
├── Avatar Circle Surface (EuvUiPart::Root, EuvUiPart::Avatar)
└── Initials Label (EuvUiPart::Label, EuvUiPart::Text)
```

## Parts

| Part          | Export / Slot                          | Purpose                                                        |
| ------------- | -------------------------------------- | -------------------------------------------------------------- |
| Avatar        | `EuvAvatar`                            | Circular avatar component displaying `initials` at `size: f32` |
| Root / Avatar | `EuvUiPart::Root`, `EuvUiPart::Avatar` | Circular container surface slots                               |
| Label / Text  | `EuvUiPart::Label`, `EuvUiPart::Text`  | Centered initials text slots                                   |
