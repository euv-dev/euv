---
title: Skeleton
order: 53
---

A loading placeholder rectangle (`EuvSkeleton`) sized with pre-bound `style!` rules while content loads.

## Installation

```shell
cargo add euv euv-ui
```

## Declarative Macro Usage

```rust
let skeleton_style: Style = style! {
    Width::Size(Length::Number(220.0))
    Height::Size(Length::Number(18.0))
};
view! {
    EuvSkeleton {
        style: skeleton_style
        tokens: tokens
    }
}
```

## Composition

```text
EuvSkeleton
└── Placeholder Surface (EuvUiPart::Root)
```

## Parts

| Part     | Export / Slot     | Purpose                                                                  |
| -------- | ----------------- | ------------------------------------------------------------------------ |
| Skeleton | `EuvSkeleton`     | Loading placeholder block (`tokens`, optional `style` dimensions/radius) |
| Root     | `EuvUiPart::Root` | Placeholder rectangle surface style override slot                        |
