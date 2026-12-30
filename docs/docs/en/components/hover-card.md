---
title: Hover Card
order: 29
---

An interactive preview card (`EuvHoverCard`) anchored to a trigger label that opens a floating title and description panel.

## Installation

```shell
cargo add euv euv-ui
```

## Declarative Macro Usage

```rust
view! {
    EuvHoverCard {
        trigger_label: "@euv-dev"
        title: "Euv Framework"
        description: "Cross-platform native Rust UI and 2D/3D PBR rendering engine."
        tokens: tokens
    }
}
```

## Composition

```text
EuvHoverCard
├── Trigger Control (EuvUiPart::Trigger)
├── Floating Preview Surface (EuvUiPart::Popover, EuvUiPart::Panel)
└── Card Title & Description (EuvUiPart::Title, EuvUiPart::Description)
```

## Parts

| Part                | Export / Slot                                | Purpose                                                                                       |
| ------------------- | -------------------------------------------- | --------------------------------------------------------------------------------------------- |
| Hover Card          | `EuvHoverCard`                               | Anchored preview card (`trigger_label`, `title`, optional `description` and `open`, `tokens`) |
| Root / Trigger      | `EuvUiPart::Root`, `EuvUiPart::Trigger`      | Outer wrapper and trigger link button slots                                                   |
| Popover / Panel     | `EuvUiPart::Popover`, `EuvUiPart::Panel`     | Floating preview card container slots                                                         |
| Title / Description | `EuvUiPart::Title`, `EuvUiPart::Description` | Preview heading and supporting body text slots                                                |
