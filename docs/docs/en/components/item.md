---
title: Item
order: 33
---

A structured list row (`EuvItem`) with optional leading monogram/tag, primary title, muted description, trailing metadata, and click handler.

## Installation

```shell
cargo add euv euv-ui
```

## Declarative Macro Usage

```rust
view! {
    EuvItem {
        leading: "RS"
        title: "Cargo.toml"
        description: "Workspace manifest and dependency pins"
        trailing: "2.1 KB"
        tokens: tokens
    }
}
```

## Composition

```text
EuvItem
├── Leading Slot (EuvUiPart::Leading)
├── Body Column (EuvUiPart::Body, EuvUiPart::Title, EuvUiPart::Description)
└── Trailing Metadata (EuvUiPart::Trailing)
```

## Parts

| Part                       | Export / Slot                                                   | Purpose                                                                                                 |
| -------------------------- | --------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------- |
| Item                       | `EuvItem`                                                       | Structured row component (`title`, optional `leading`, `description`, `trailing`, `on_click`, `tokens`) |
| Root / Item                | `EuvUiPart::Root`, `EuvUiPart::Item`                            | Outer row container slots                                                                               |
| Leading                    | `EuvUiPart::Leading`                                            | Leading tag or monogram slot                                                                            |
| Body / Title / Description | `EuvUiPart::Body`, `EuvUiPart::Title`, `EuvUiPart::Description` | Central text column, title, and description slots                                                       |
| Trailing                   | `EuvUiPart::Trailing`                                           | Trailing metadata badge slot                                                                            |
