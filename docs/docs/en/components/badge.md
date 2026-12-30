---
title: Badge
order: 7
---

A compact status pill (`EuvBadge`) that highlights short labels using semantic `EuvTone` surfaces.

## Installation

```shell
cargo add euv euv-ui
```

## Declarative Macro Usage

```rust
view! {
    EuvBadge {
        label: "Stable"
        tone: EuvTone::Success
        tokens: tokens
    }
}
```

## Composition

```text
EuvBadge
├── Pill Surface (EuvUiPart::Root)
└── Badge Label (EuvUiPart::Label, EuvUiPart::Text)
```

## Parts

| Part         | Export / Slot                         | Purpose                                                                                   |
| ------------ | ------------------------------------- | ----------------------------------------------------------------------------------------- |
| Badge        | `EuvBadge`                            | Compact pill badge component (`label`, `tone`, `tokens`)                                  |
| Tone         | `EuvTone`                             | Semantic badge tone (`Neutral`, `Primary`, `Success`, `Warning`, `Destructive`, `Custom`) |
| Root         | `EuvUiPart::Root`                     | Badge pill container surface slot                                                         |
| Label / Text | `EuvUiPart::Label`, `EuvUiPart::Text` | Badge text style slots                                                                    |
