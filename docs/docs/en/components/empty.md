---
title: Empty
order: 26
---

An empty-state placeholder card (`EuvEmpty`) displaying a heading and explanation, alongside `EuvEmptyState` for rich icon and action-button empty states.

## Installation

```shell
cargo add euv euv-ui
```

## Declarative Macro Usage

```rust
view! {
    EuvEmpty {
        title: "No recordings yet"
        description: "Capture your first trace to inspect frame timings here."
        tokens: tokens
    }
}
```

## Composition

```text
EuvEmpty
├── Placeholder Card Surface (EuvUiPart::Root, EuvUiPart::Empty)
├── Optional Illustration Icon (EuvUiPart::Icon)
├── Empty Heading (EuvUiPart::Title)
└── Supporting Description (EuvUiPart::Description)
```

## Parts

| Part                | Export / Slot                                | Purpose                                                                                          |
| ------------------- | -------------------------------------------- | ------------------------------------------------------------------------------------------------ |
| Empty               | `EuvEmpty`                                   | Minimal empty-state card (`title`, `description`, `tokens`)                                      |
| Empty State         | `EuvEmptyState`                              | Extended empty-state card with optional `icon: Option<EuvIconName>` and `action: Option<NodeId>` |
| Root / Empty        | `EuvUiPart::Root`, `EuvUiPart::Empty`        | Placeholder card container slots                                                                 |
| Icon                | `EuvUiPart::Icon`                            | Empty-state glyph container slot                                                                 |
| Title / Description | `EuvUiPart::Title`, `EuvUiPart::Description` | Heading and guidance copy slots                                                                  |
