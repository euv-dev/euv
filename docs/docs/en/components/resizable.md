---
title: Resizable
order: 47
---

A draggable two-pane resizable split layout (`EuvResizable`) bound to `Signal<f32>`, alongside static `EuvSplitter` and oriented `EuvSplitPane` containers.

## Installation

```shell
cargo add euv euv-ui
```

## Declarative Macro Usage

```rust
let split_ratio: Signal<f32> = Signal::new(0.4);
let left_pane: NodeId = view! { text { "Explorer Pane" } };
let right_pane: NodeId = view! { text { "Editor Pane" } };
view! {
    EuvResizable {
        left: left_pane
        right: right_pane
        split_ratio: split_ratio
        tokens: tokens
    }
}
```

## Composition

```text
EuvResizable
├── Leading Pane (EuvUiPart::Leading)
├── Draggable Split Handle (EuvUiPart::Handle)
└── Trailing Pane (EuvUiPart::Trailing)
```

## Parts

| Part                      | Export / Slot                                                  | Purpose                                                                                                                |
| ------------------------- | -------------------------------------------------------------- | ---------------------------------------------------------------------------------------------------------------------- |
| Resizable                 | `EuvResizable`                                                 | Draggable horizontal split container (`left`, `right`, `split_ratio: Signal<f32>` clamped to `[0.25, 0.75]`, `tokens`) |
| Split Pane                | `EuvSplitPane`, `EuvSplitOrientation`                          | Horizontal or vertical draggable split pane with custom `min_ratio`/`max_ratio` and double-click reset                 |
| Splitter                  | `EuvSplitter`                                                  | Fixed proportional two-pane split container (`ratio_percent`, `primary`, `secondary`)                                  |
| Root / Leading / Trailing | `EuvUiPart::Root`, `EuvUiPart::Leading`, `EuvUiPart::Trailing` | Outer container and primary/secondary pane slots                                                                       |
| Handle                    | `EuvUiPart::Handle`                                            | Draggable divider handle slot                                                                                          |
