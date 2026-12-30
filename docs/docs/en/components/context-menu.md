---
title: Context Menu
order: 21
---

A cross-platform context action menu (`EuvContextMenu`) opened via secondary click, click, or touch long-press.

## Installation

```shell
cargo add euv euv-ui
```

## Declarative Macro Usage

```rust
let selected: Signal<Option<usize>> = Signal::new(None);
view! {
    EuvContextMenu {
        trigger_label: "Right-click or long-press here"
        items: vec!["Copy".to_string(), "Duplicate".to_string(), "Delete".to_string()]
        selected: selected
        tokens: tokens
    }
}
```

## Composition

```text
EuvContextMenu
├── Target Trigger Zone (EuvUiPart::Trigger, EuvUiPart::Label, EuvUiPart::Helper)
├── Floating Menu Surface (EuvUiPart::Popover, EuvUiPart::Menu)
└── Menu Action Row (EuvUiPart::Item, EuvUiPart::Text)
```

## Parts

| Part                     | Export / Slot                                                 | Purpose                                                                           |
| ------------------------ | ------------------------------------------------------------- | --------------------------------------------------------------------------------- |
| Context Menu             | `EuvContextMenu`                                              | Context menu component (`trigger_label`, `items`, optional `open` and `selected`) |
| Root                     | `EuvUiPart::Root`                                             | Outer context menu container slot                                                 |
| Trigger / Label / Helper | `EuvUiPart::Trigger`, `EuvUiPart::Label`, `EuvUiPart::Helper` | Interactive target area, label, and hint caption slots                            |
| Popover / Menu           | `EuvUiPart::Popover`, `EuvUiPart::Menu`                       | Floating menu panel slots                                                         |
| Item / Text              | `EuvUiPart::Item`, `EuvUiPart::Text`                          | Action row and item text slots                                                    |
