---
title: Card
order: 13
---

An elevated surface container (`EuvCard`) with an optional title, muted subtitle, and nested child nodes, alongside companion `EuvHeader` and `EuvStatCard` surfaces.

## Installation

```shell
cargo add euv euv-ui
```

## Declarative Macro Usage

```rust
view! {
    EuvCard {
        title: "Storage Usage"
        subtitle: "Local workspace cache"
        tokens: tokens
        text { "12.4 MB used across 4 active bundles." }
    }
}
```

## Composition

```text
EuvCard
├── Card Title (EuvUiPart::Title)
├── Card Subtitle (EuvUiPart::Subtitle)
└── Card Children (children: Vec<NodeId>)
```

## Parts

| Part        | Export / Slot         | Purpose                                                                       |
| ----------- | --------------------- | ----------------------------------------------------------------------------- |
| Card        | `EuvCard`             | Elevated card surface accepting `title`, optional `subtitle`, and child nodes |
| Page Header | `EuvHeader`           | Companion header banner with `title` and `subtitle`                           |
| Stat Card   | `EuvStatCard`         | Companion KPI metric card (`label`, `value`, `caption`)                       |
| Root        | `EuvUiPart::Root`     | Outer bordered card surface slot                                              |
| Title       | `EuvUiPart::Title`    | Card heading text slot                                                        |
| Subtitle    | `EuvUiPart::Subtitle` | Muted subtitle caption slot                                                   |
