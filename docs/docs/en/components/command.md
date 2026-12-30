---
title: Command
order: 20
---

A searchable command palette (`EuvCommand`) with live filtering, keyboard selection, empty state, and optional frameless embedding inside modals.

## Installation

```shell
cargo add euv euv-ui
```

## Declarative Macro Usage

```rust
let selected: Signal<Option<usize>> = Signal::new(None);
view! {
    EuvCommand {
        items: vec![
            "Open Settings".to_string(),
            "Toggle Dark Mode".to_string(),
            "Run Smoke Check".to_string(),
        ]
        selected: selected
        placeholder: "Type a command or search..."
        tokens: tokens
    }
}
```

## Composition

```text
EuvCommand
├── Search Input (EuvUiPart::Input)
├── Filtered Results List (EuvUiPart::List)
├── Command Row (EuvUiPart::Item, EuvUiPart::ActiveItem, EuvUiPart::ItemHover, EuvUiPart::Label, EuvUiPart::Text)
└── Empty Fallback (EuvUiPart::Empty)
```

## Parts

| Part                  | Export / Slot                                                      | Purpose                                                                                        |
| --------------------- | ------------------------------------------------------------------ | ---------------------------------------------------------------------------------------------- |
| Command               | `EuvCommand`                                                       | Searchable command palette (`items`, `selected`, optional `query`, `placeholder`, `frameless`) |
| Root / Input          | `EuvUiPart::Root`, `EuvUiPart::Input`                              | Outer palette surface and filter input slots                                                   |
| List / Empty          | `EuvUiPart::List`, `EuvUiPart::Empty`                              | Scrollable results list and no-match placeholder slots                                         |
| Item / Active / Hover | `EuvUiPart::Item`, `EuvUiPart::ActiveItem`, `EuvUiPart::ItemHover` | Interactive command row surface slots                                                          |
| Label / Text          | `EuvUiPart::Label`, `EuvUiPart::Text`                              | Command item text typography slots                                                             |
