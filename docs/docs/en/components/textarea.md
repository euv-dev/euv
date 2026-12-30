---
title: Textarea
order: 60
---

A multi-line reactive text input surface (`EuvTextarea`) bound to `Signal<String>` with configurable style height and optional inline trailing action nodes.

## Installation

```shell
cargo add euv euv-ui
```

## Declarative Macro Usage

```rust
let notes: Signal<String> = Signal::new(String::new());
let area_style: Style = style! {
    Height::Size(Length::Number(120.0))
};
view! {
    EuvTextarea {
        value: notes
        placeholder: "Write release notes..."
        style: area_style
        tokens: tokens
    }
}
```

## Composition

```text
EuvTextarea
├── Textarea Frame (EuvUiPart::Root)
├── Multi-line Input Surface (EuvUiPart::Input)
└── Optional Trailing Actions (trailing / trailing_actions)
```

## Parts

| Part         | Export / Slot                         | Purpose                                                                                                    |
| ------------ | ------------------------------------- | ---------------------------------------------------------------------------------------------------------- |
| Textarea     | `EuvTextarea`                         | Multi-line text input (`value`, `placeholder`, optional `style`, `trailing`, `trailing_actions`, `tokens`) |
| Root / Input | `EuvUiPart::Root`, `EuvUiPart::Input` | Outer bordered container and inner editable text surface slots                                             |
