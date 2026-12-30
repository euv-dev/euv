---
title: Direction
order: 23
---

A direction-aware layout container (`EuvDirection`) that switches horizontal content alignment between left-to-right and right-to-left using `EuvTextDirection`.

## Installation

```shell
cargo add euv euv-ui
```

## Declarative Macro Usage

```rust
let content_node: NodeId = view! {
    text { "Direction-aligned content block" }
};
view! {
    EuvDirection {
        direction: EuvTextDirection::Rtl
        child: content_node
        tokens: tokens
    }
}
```

## Composition

```text
EuvDirection
├── Directional Container (EuvUiPart::Root)
└── Child Subtree (child: NodeId)
```

## Parts

| Part           | Export / Slot      | Purpose                                                                                                 |
| -------------- | ------------------ | ------------------------------------------------------------------------------------------------------- |
| Direction      | `EuvDirection`     | Container component aligning `child: NodeId` according to `direction: EuvTextDirection`                 |
| Text Direction | `EuvTextDirection` | Reading direction enum with `Ltr` (default, `AlignItems::Start`) and `Rtl` (`AlignItems::End`) variants |
| Root           | `EuvUiPart::Root`  | Outer directional container style override slot                                                         |
