---
title: Chart
order: 15
---

Pure-Rust vector charting with compact `EuvChart` (`Bar`, `Line`, `Area`) for quick series plots and full-featured `EuvEChart` for 20+ Apache ECharts series types.

## Installation

```shell
cargo add euv euv-ui
```

## Declarative Macro Usage

```rust
let points: Vec<EuvChartPoint> = vec![
    EuvChartPoint::new("Mon".to_string(), 42.0),
    EuvChartPoint::new("Tue".to_string(), 68.0),
    EuvChartPoint::new("Wed".to_string(), 55.0),
];
view! {
    EuvChart {
        title: "Daily Throughput"
        kind: EuvChartKind::Bar
        data: points
        tokens: tokens
    }
}
```

## Composition

```text
EuvChart
├── Chart Title (EuvUiPart::Title)
└── Vector Plot Canvas (EuvUiPart::Content)
```

## Parts

| Part                   | Export / Slot                                               | Purpose                                                                                      |
| ---------------------- | ----------------------------------------------------------- | -------------------------------------------------------------------------------------------- |
| Chart                  | `EuvChart`                                                  | Compact vector chart component (`title`, `kind`, `data`, `tokens`)                           |
| Chart Kind             | `EuvChartKind`                                              | Visualization mode (`Bar`, `Line`, `Area`)                                                   |
| Chart Point            | `EuvChartPoint`                                             | Labeled data point (`label: String`, `value: f32`)                                           |
| Apache ECharts Widget  | `EuvEChart`                                                 | Full multi-series interactive chart with legends, tooltips, DataZoom, and fullscreen toolbox |
| Root / Title / Content | `EuvUiPart::Root`, `EuvUiPart::Title`, `EuvUiPart::Content` | Chart container, heading, and plot viewport slots                                            |
