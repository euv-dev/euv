---
title: Accordion
order: 1
---

A reactive vertical accordion (`EuvAccordion`) that expands one collapsible `EuvAccordionItem` section at a time.

## Installation

```shell
cargo add euv euv-ui
```

## Declarative Macro Usage

```rust
let open_index: Signal<Option<usize>> = Signal::new(Some(0));
let items: Vec<EuvAccordionItem> = vec![
    EuvAccordionItem::new("Architecture".to_string(), "Retained scene graph with zero VDOM.".to_string()),
    EuvAccordionItem::new("Styling".to_string(), "Typed style! rules and EuvPartStyles overrides.".to_string()),
];
view! {
    EuvAccordion {
        items: items
        open_index: open_index
        tokens: tokens
    }
}
```

## Composition

```text
EuvAccordion
├── Item Container (EuvUiPart::Item)
├── Section Header / Trigger (EuvUiPart::Header, EuvUiPart::Trigger, EuvUiPart::Title)
└── Collapsible Content Body (EuvUiPart::Body, EuvUiPart::Content, EuvUiPart::Text)
```

## Parts

| Part                     | Export / Slot                                                 | Purpose                                                                        |
| ------------------------ | ------------------------------------------------------------- | ------------------------------------------------------------------------------ |
| Accordion                | `EuvAccordion`                                                | Root reactive accordion component tracking `open_index: Signal<Option<usize>>` |
| Accordion Item           | `EuvAccordionItem`                                            | Data descriptor storing each section's `title` and `content`                   |
| Root / Item              | `EuvUiPart::Root`, `EuvUiPart::Item`                          | Outer accordion container and per-section wrapper slots                        |
| Header / Trigger / Title | `EuvUiPart::Header`, `EuvUiPart::Trigger`, `EuvUiPart::Title` | Interactive section heading row and title text slots                           |
| Body / Content / Text    | `EuvUiPart::Body`, `EuvUiPart::Content`, `EuvUiPart::Text`    | Expanded panel container and body copy slots                                   |
