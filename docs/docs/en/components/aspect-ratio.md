---
title: Aspect Ratio
order: 4
---

An aspect-ratio constrained container (`EuvAspectRatio`) that maintains a target width-to-height proportion for its child node.

## Installation

```shell
cargo add euv euv-ui
```

## Declarative Macro Usage

```rust
let media_node: NodeId = view! {
    text { "16:9 Preview Surface" }
};
view! {
    EuvAspectRatio {
        ratio: 16.0 / 9.0
        child: media_node
        tokens: tokens
    }
}
```

## Composition

```text
EuvAspectRatio
├── Proportional Frame (EuvUiPart::Root)
└── Child Node (child: NodeId)
```

## Parts

| Part         | Export / Slot     | Purpose                                                           |
| ------------ | ----------------- | ----------------------------------------------------------------- |
| Aspect Ratio | `EuvAspectRatio`  | Container component enforcing `ratio: f32` around `child: NodeId` |
| Root         | `EuvUiPart::Root` | Outer aspect-ratio frame style override slot                      |
