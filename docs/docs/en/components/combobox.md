---
title: Combobox
order: 19
---

A searchable dropdown selector (`EuvCombobox`) combining a trigger bar, live filter query, and popover option list.

## Installation

```shell
cargo add euv euv-ui
```

## Declarative Macro Usage

```rust
let selected: Signal<usize> = Signal::new(0);
let open: Signal<bool> = Signal::new(false);
view! {
    EuvCombobox {
        options: vec!["Rust".to_string(), "Metal".to_string(), "Vulkan".to_string()]
        selected: selected
        open: open
        placeholder: "Filter backends..."
        tokens: tokens
    }
}
```

## Composition

```text
EuvCombobox
├── Combobox Trigger (EuvUiPart::Trigger, EuvUiPart::Label, EuvUiPart::Icon)
├── Search & Options Popover (EuvUiPart::Popover, EuvUiPart::Panel)
└── Filtered Option Row (EuvUiPart::Item, EuvUiPart::ActiveItem, EuvUiPart::Text)
```

## Parts

| Part                   | Export / Slot                                                 | Purpose                                                                                 |
| ---------------------- | ------------------------------------------------------------- | --------------------------------------------------------------------------------------- |
| Combobox               | `EuvCombobox`                                                 | Searchable selector (`options`, `selected`, `open`, optional `placeholder` and `query`) |
| Root                   | `EuvUiPart::Root`                                             | Outer combobox wrapper slot                                                             |
| Trigger / Label / Icon | `EuvUiPart::Trigger`, `EuvUiPart::Label`, `EuvUiPart::Icon`   | Trigger button bar, selected label, and chevron slots                                   |
| Popover / Panel        | `EuvUiPart::Popover`, `EuvUiPart::Panel`                      | Floating search and option list container slots                                         |
| Item / Active / Text   | `EuvUiPart::Item`, `EuvUiPart::ActiveItem`, `EuvUiPart::Text` | Option row, active selection, and row text slots                                        |
