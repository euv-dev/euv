---
title: Slider
order: 54
---

A continuous range slider (`EuvSlider`) bound to `Signal<f32>` in `[min, max]`, alongside dual-thumb `EuvRangeSlider` for interval selection.

## Installation

```shell
cargo add euv euv-ui
```

## Declarative Macro Usage

```rust
let volume: Signal<f32> = Signal::new(65.0);
view! {
    EuvSlider {
        value: volume
        min: 0.0
        max: 100.0
        tokens: tokens
    }
}
```

## Composition

```text
EuvSlider
├── Slider Track & Active Fill (EuvUiPart::Track, EuvUiPart::Fill)
├── Draggable Thumb (EuvUiPart::Thumb)
└── Value Readout Label (EuvUiPart::Label, EuvUiPart::Text)
```

## Parts

| Part                        | Export / Slot                                                                | Purpose                                                                                   |
| --------------------------- | ---------------------------------------------------------------------------- | ----------------------------------------------------------------------------------------- |
| Slider                      | `EuvSlider`                                                                  | Single-thumb continuous range slider (`value: Signal<f32>`, `min`, `max`, `tokens`)       |
| Range Slider                | `EuvRangeSlider`                                                             | Dual-thumb interval slider bound to `Signal<(f32, f32)>` with `step` and `min_separation` |
| Root / Track / Fill / Thumb | `EuvUiPart::Root`, `EuvUiPart::Track`, `EuvUiPart::Fill`, `EuvUiPart::Thumb` | Container, rail track, filled range, and draggable knob slots                             |
| Label / Text                | `EuvUiPart::Label`, `EuvUiPart::Text`                                        | Numeric value readout typography slots                                                    |
