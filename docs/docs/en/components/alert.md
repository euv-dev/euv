---
title: Alert
order: 2
---

A semantic callout banner (`EuvAlert`) displaying a heading and supporting message styled with `EuvTone`.

## Installation

```shell
cargo add euv euv-ui
```

## Declarative Macro Usage

```rust
view! {
    EuvAlert {
        title: "Heads up"
        description: "Workspace settings have been saved for this profile."
        tone: EuvTone::Primary
        tokens: tokens
    }
}
```

## Composition

```text
EuvAlert
├── Alert Title (EuvUiPart::Title)
└── Alert Description (EuvUiPart::Body, EuvUiPart::Description)
```

## Parts

| Part               | Export / Slot                               | Purpose                                                                                   |
| ------------------ | ------------------------------------------- | ----------------------------------------------------------------------------------------- |
| Alert              | `EuvAlert`                                  | Semantic alert banner component (`title`, `description`, `tone`, `tokens`)                |
| Tone               | `EuvTone`                                   | Semantic color role (`Neutral`, `Primary`, `Success`, `Warning`, `Destructive`, `Custom`) |
| Root               | `EuvUiPart::Root`                           | Outer banner surface container slot                                                       |
| Title              | `EuvUiPart::Title`                          | Bold heading text slot                                                                    |
| Body / Description | `EuvUiPart::Body`, `EuvUiPart::Description` | Supporting description text slots                                                         |
