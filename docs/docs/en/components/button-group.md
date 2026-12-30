---
title: Button Group
order: 11
---

A contiguous horizontal container (`EuvButtonGroup`) that arranges related action buttons with optional responsive `wrap_fill` balancing.

## Installation

```shell
cargo add euv euv-ui
```

## Declarative Macro Usage

```rust
let btn_back: NodeId = view! {
    EuvButton {
        label: "Back"
        outline()
        tokens: tokens
    }
};
let btn_next: NodeId = view! {
    EuvButton {
        label: "Next"
        tokens: tokens
    }
};
view! {
    EuvButtonGroup {
        children: vec![btn_back, btn_next]
        wrap_fill: true
        tokens: tokens
    }
}
```

## Composition

```text
EuvButtonGroup
├── Group Container (EuvUiPart::Root, EuvUiPart::Group)
└── Child Controls (children: Vec<NodeId>)
```

## Parts

| Part         | Export / Slot                         | Purpose                                                                                            |
| ------------ | ------------------------------------- | -------------------------------------------------------------------------------------------------- |
| Button Group | `EuvButtonGroup`                      | Horizontal button group container accepting `children: Vec<NodeId>` and optional `wrap_fill: bool` |
| Root / Group | `EuvUiPart::Root`, `EuvUiPart::Group` | Outer row container style override slots                                                           |
