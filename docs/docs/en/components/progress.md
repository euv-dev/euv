---
title: Progress
order: 44
---

A linear progress bar (`EuvProgress`) displaying normalized completion clamped to `[0.0, 1.0]`.

## Installation

```shell
cargo add euv euv-ui
```

## Declarative Macro Usage

```rust
let bar_style: Style = style! {
    Height::Size(Length::Number(10.0))
};
view! {
    EuvProgress {
        value: 0.72
        style: bar_style
        tokens: tokens
    }
}
```

## Composition

```text
EuvProgress
├── Background Track (EuvUiPart::Root, EuvUiPart::Track)
└── Active Completion Fill (EuvUiPart::Fill)
```

## Parts

| Part         | Export / Slot                         | Purpose                                                            |
| ------------ | ------------------------------------- | ------------------------------------------------------------------ |
| Progress     | `EuvProgress`                         | Linear progress indicator (`value: f32` in `[0.0, 1.0]`, `tokens`) |
| Root / Track | `EuvUiPart::Root`, `EuvUiPart::Track` | Outer background track bar slots                                   |
| Fill         | `EuvUiPart::Fill`                     | Active filled progress segment slot                                |
