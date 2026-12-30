---
title: Select
order: 49
---

A native dropdown option selector (`EuvSelect`) bound to `Signal<usize>` and `Signal<bool>` with 1:1 trigger-to-menu width parity, keyboard navigation, and live theme synchronization.

## Installation

```shell
cargo add euv euv-ui
```

## Declarative Macro Usage

```rust
let selected: Signal<usize> = Signal::new(0);
let open: Signal<bool> = Signal::new(false);
view! {
    EuvSelect {
        options: vec!["Shadcn".to_string(), "Material".to_string(), "Fluent".to_string()]
        selected: selected
        open: open
        tokens: tokens
    }
}
```

## Keyboard & Interaction Behavior

- **Keyboard Navigation**: Focus the trigger and press `ArrowDown` or `ArrowUp` to open the menu and move the highlighted option, `Enter` or `Space` to commit the highlighted option, and `Escape` or `Back` to close the menu.
- **1:1 Trigger & Menu Parity**: The trigger matches `ThemeGeometry::get_control_md()` height and draws a live-themed vector chevron; the popup menu spans the exact trigger width with concentric item corner radii and hover/selected states from `EuvSelect::option_colors`.
- **Accessibility**: Option rows emit `A11yRole::ListItem` with each option label, and the trigger toggles open/close state cleanly without double-firing on keyboard selection.

## Related Selectors

- **`EuvRichSelect`** (with `EuvRichSelectOption`): Dropdown selector supporting icons, color swatches, avatars, subtitles, checkmarks, and `on_change`.
- **`EuvMultiSelect`**: Searchable multi-selection dropdown displaying removable chips inside the trigger with `+N` overflow collapse.
- **`EuvNativeSelect`**: Compact inline click-to-cycle selector without a floating menu.

## Composition

```text
EuvSelect
├── Trigger Row (EuvUiPart::Trigger, EuvUiPart::Label, EuvUiPart::Icon)
├── Dropdown Menu Surface (EuvUiPart::Popover, EuvUiPart::Menu)
└── Option Row (EuvUiPart::Item, EuvUiPart::ActiveItem, EuvUiPart::ItemHover, EuvUiPart::Text)
```

## Parts

| Part                         | Export / Slot                                                                         | Purpose                                                                                                      |
| ---------------------------- | ------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------ |
| Select                       | `EuvSelect`                                                                           | Dropdown option selector (`options: Vec<String>`, `selected: Signal<usize>`, `open: Signal<bool>`, `tokens`) |
| Rich / Multi Select          | `EuvRichSelect`, `EuvMultiSelect`                                                     | Extended selectors for rich metadata rows and multi-value chip selection                                     |
| Root                         | `EuvUiPart::Root`                                                                     | Outer select container wrapper slot                                                                          |
| Trigger / Label / Icon       | `EuvUiPart::Trigger`, `EuvUiPart::Label`, `EuvUiPart::Icon`                           | Trigger bar, active selection text, and vector chevron slots                                                 |
| Popover / Menu               | `EuvUiPart::Popover`, `EuvUiPart::Menu`                                               | Floating dropdown menu container slots                                                                       |
| Item / Active / Hover / Text | `EuvUiPart::Item`, `EuvUiPart::ActiveItem`, `EuvUiPart::ItemHover`, `EuvUiPart::Text` | Option row surface, active/hover states, and option label slots                                              |
