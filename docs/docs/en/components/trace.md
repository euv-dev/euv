---
title: Trace
order: 65
---

A waterfall execution trace timeline (`EuvTrace`) displaying ordered `EuvTraceSpan` bars colored by `EuvTone`.

## Installation

```shell
cargo add euv euv-ui
```

## Declarative Macro Usage

```rust
let spans: Vec<EuvTraceSpan> = vec![
    EuvTraceSpan::new("layout.compute".to_string(), 0.28, 0.0, 0.22, EuvTone::Primary),
    EuvTraceSpan::new("display_list.paint".to_string(), 0.45, 0.22, 0.35, EuvTone::Success),
    EuvTraceSpan::new("gpu.present".to_string(), 0.52, 0.57, 0.43, EuvTone::Warning),
];
view! {
    EuvTrace {
        title: "Frame #42 Waterfall"
        spans: spans
        tokens: tokens
    }
}
```

## Composition

```text
EuvTrace
├── Trace Heading (EuvUiPart::Title)
├── Span Row (EuvUiPart::Item, EuvUiPart::Label, EuvUiPart::Subtitle)
└── Waterfall Timeline Track & Bar (EuvUiPart::Track)
```

## Parts

| Part                    | Export / Slot                                                | Purpose                                                                                     |
| ----------------------- | ------------------------------------------------------------ | ------------------------------------------------------------------------------------------- |
| Trace                   | `EuvTrace`                                                   | Waterfall trace timeline card (`title`, `spans: Vec<EuvTraceSpan>`, `tokens`)               |
| Trace Span              | `EuvTraceSpan`                                               | Span entry descriptor (`name`, `duration_ms`, `offset_frac`, `width_frac`, `tone: EuvTone`) |
| Root / Title            | `EuvUiPart::Root`, `EuvUiPart::Title`                        | Outer trace card and header title slots                                                     |
| Item / Label / Subtitle | `EuvUiPart::Item`, `EuvUiPart::Label`, `EuvUiPart::Subtitle` | Per-span row, span operation name, and duration text slots                                  |
| Track                   | `EuvUiPart::Track`                                           | Horizontal waterfall bar track slot                                                         |
