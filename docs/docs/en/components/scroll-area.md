---
title: Scroll Area
order: 48
---

A clipped scrollable viewport container (`EuvScrollArea`) with configurable style height (default `240px`) and native smooth/touch scrolling.

## Installation

```shell
cargo add euv euv-ui
```

## Declarative Macro Usage

```rust
let scroll_style: Style = style! {
    Height::Size(Length::Number(240.0))
};
view! {
    EuvScrollArea {
        tokens: tokens
        style: scroll_style
        EuvList {
            items: vec!["First item".to_string(), "Second item".to_string(), "Third item".to_string()]
            tokens: tokens
        }
    }
}
```

## Composition

```text
EuvScrollArea
├── Scrollable Viewport Container (EuvUiPart::Root)
└── Child Subtree (children: Vec<NodeId>)
```

## Parts

| Part        | Export / Slot     | Purpose                                                                                             |
| ----------- | ----------------- | --------------------------------------------------------------------------------------------------- |
| Scroll Area | `EuvScrollArea`   | Clipped scrollable container accepting child nodes, `tokens`, and optional `style` height overrides |
| Root        | `EuvUiPart::Root` | Scrollable viewport container style override slot                                                   |
