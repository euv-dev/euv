---
title: Tooltip
order: 64
---

A compact floating tooltip (`EuvTooltip`) attached to a trigger node that displays help text on hover or continuously when `always_visible` is enabled.

## Installation

```shell
cargo add euv euv-ui
```

## Declarative Macro Usage

```rust
let trigger: NodeId = view! {
    EuvButton {
        label: "Info"
        outline()
        tokens: tokens
    }
};
view! {
    EuvTooltip {
        text: "Runs a deterministic headless verification frame."
        trigger: trigger
        tokens: tokens
    }
}
```

## Composition

```text
EuvTooltip
├── Trigger Node (trigger: NodeId)
├── Tooltip Bubble Surface (EuvUiPart::Popover, EuvUiPart::Tooltip)
└── Tooltip Text (EuvUiPart::Label, EuvUiPart::Text)
```

## Parts

| Part              | Export / Slot                              | Purpose                                                                                    |
| ----------------- | ------------------------------------------ | ------------------------------------------------------------------------------------------ |
| Tooltip           | `EuvTooltip`                               | Floating help label (`text`, `trigger: NodeId`, optional `always_visible: bool`, `tokens`) |
| Root              | `EuvUiPart::Root`                          | Outer trigger/tooltip wrapper slot                                                         |
| Popover / Tooltip | `EuvUiPart::Popover`, `EuvUiPart::Tooltip` | Floating tooltip bubble surface slots                                                      |
| Label / Text      | `EuvUiPart::Label`, `EuvUiPart::Text`      | Tooltip caption typography slots                                                           |
