---
title: Separator
order: 50
---

A hairline horizontal separator (`EuvSeparator`) with an optional centered caption, alongside orientation-aware `EuvDivider`.

## Installation

```shell
cargo add euv euv-ui
```

## Declarative Macro Usage

```rust
view! {
    EuvSeparator {
        label: "OR"
        tokens: tokens
    }
}
```

## Composition

```text
EuvSeparator
├── Hairline Rule (EuvUiPart::Separator, EuvUiPart::Divider)
└── Optional Centered Caption (EuvUiPart::Label)
```

## Parts

| Part                       | Export / Slot                                                   | Purpose                                                                                                 |
| -------------------------- | --------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------- |
| Separator                  | `EuvSeparator`                                                  | Hairline horizontal separator with optional inline `label: String`                                      |
| Divider                    | `EuvDivider`                                                    | Horizontal or vertical hairline rule (`EuvDivider::horizontal(tokens)`, `EuvDivider::vertical(tokens)`) |
| Root / Separator / Divider | `EuvUiPart::Root`, `EuvUiPart::Separator`, `EuvUiPart::Divider` | Outer container and hairline stroke slots                                                               |
| Label                      | `EuvUiPart::Label`                                              | Centered caption text slot when `label` is non-empty                                                    |
