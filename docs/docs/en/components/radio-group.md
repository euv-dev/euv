---
title: Radio Group
order: 46
---

A mutually exclusive radio button group (`EuvRadioGroup`) bound to `Signal<usize>`.

## Installation

```shell
cargo add euv euv-ui
```

## Declarative Macro Usage

```rust
let selected: Signal<usize> = Signal::new(0);
view! {
    EuvRadioGroup {
        options: vec!["Auto".to_string(), "Hardware".to_string(), "Software".to_string()]
        selected: selected
        tokens: tokens
    }
}
```

## Composition

```text
EuvRadioGroup
├── Option Row (EuvUiPart::Item, EuvUiPart::ActiveItem)
├── Radio Ring & Dot (EuvUiPart::Indicator, EuvUiPart::Fill)
└── Option Label (EuvUiPart::Label, EuvUiPart::Text)
```

## Parts

| Part               | Export / Slot                              | Purpose                                                                                      |
| ------------------ | ------------------------------------------ | -------------------------------------------------------------------------------------------- |
| Radio Group        | `EuvRadioGroup`                            | Mutually exclusive option list (`options: Vec<String>`, `selected: Signal<usize>`, `tokens`) |
| Root               | `EuvUiPart::Root`                          | Outer vertical radio group container slot                                                    |
| Item / Active Item | `EuvUiPart::Item`, `EuvUiPart::ActiveItem` | Clickable radio option row slots                                                             |
| Indicator / Fill   | `EuvUiPart::Indicator`, `EuvUiPart::Fill`  | Outer radio ring and inner selected dot slots                                                |
| Label / Text       | `EuvUiPart::Label`, `EuvUiPart::Text`      | Option label typography slots                                                                |
