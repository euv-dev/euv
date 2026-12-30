---
title: Spinner
order: 56
---

A vector circular activity indicator (`EuvSpinner`) rendered cleanly on `Canvas` at any logical pixel diameter.

## Installation

```shell
cargo add euv euv-ui
```

## Declarative Macro Usage

```rust
view! {
    EuvSpinner {
        size: 24.0
        tokens: tokens
    }
}
```

## Composition

```text
EuvSpinner
├── Spinner Wrapper (EuvUiPart::Root)
└── Vector Arc Canvas (EuvUiPart::Indicator)
```

## Parts

| Part             | Export / Slot                             | Purpose                                                    |
| ---------------- | ----------------------------------------- | ---------------------------------------------------------- |
| Spinner          | `EuvSpinner`                              | Circular vector activity indicator (`size: f32`, `tokens`) |
| Root / Indicator | `EuvUiPart::Root`, `EuvUiPart::Indicator` | Outer box container and animated vector canvas slots       |
