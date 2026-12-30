---
title: Input Group
order: 31
---

A unified input row (`EuvInputGroup`) combining an embedded borderless `EuvInput` with leading prefix text, trailing suffix text, and optional trailing inline action nodes.

## Installation

```shell
cargo add euv euv-ui
```

## Declarative Macro Usage

```rust
let domain: Signal<String> = Signal::new(String::new());
view! {
    EuvInputGroup {
        value: domain
        prefix: "https://"
        placeholder: "docs.example"
        suffix: ".dev"
        tokens: tokens
    }
}
```

## Composition

```text
EuvInputGroup
├── Prefix Addon (EuvUiPart::Prefix)
├── Embedded Input (EuvUiPart::Input)
└── Suffix Addon & Trailing Actions (EuvUiPart::Suffix)
```

## Parts

| Part        | Export / Slot       | Purpose                                                                                                       |
| ----------- | ------------------- | ------------------------------------------------------------------------------------------------------------- |
| Input Group | `EuvInputGroup`     | Grouped input component (`value`, optional `prefix`, `placeholder`, `suffix`, `trailing`, `trailing_actions`) |
| Root        | `EuvUiPart::Root`   | Shared outer bordered row container slot                                                                      |
| Prefix      | `EuvUiPart::Prefix` | Leading static prefix addon slot                                                                              |
| Input       | `EuvUiPart::Input`  | Embedded borderless editable text input slot                                                                  |
| Suffix      | `EuvUiPart::Suffix` | Trailing static suffix badge or unit slot                                                                     |
