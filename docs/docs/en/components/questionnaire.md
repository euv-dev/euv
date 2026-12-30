---
title: Questionnaire
order: 45
---

An interactive single-choice questionnaire card (`EuvQuestionnaire`) displaying a prompt and selectable answer options bound to `Signal<Option<usize>>`.

## Installation

```shell
cargo add euv euv-ui
```

## Declarative Macro Usage

```rust
let selected: Signal<Option<usize>> = Signal::new(None);
view! {
    EuvQuestionnaire {
        prompt: "Which target are you shipping first?"
        options: vec!["Desktop".to_string(), "Mobile".to_string(), "WebAssembly".to_string()]
        selected: selected
        tokens: tokens
    }
}
```

## Composition

```text
EuvQuestionnaire
├── Prompt Title (EuvUiPart::Title)
└── Choice Option Row (EuvUiPart::Item, EuvUiPart::ActiveItem, EuvUiPart::Label, EuvUiPart::Text)
```

## Parts

| Part               | Export / Slot                              | Purpose                                                                                      |
| ------------------ | ------------------------------------------ | -------------------------------------------------------------------------------------------- |
| Questionnaire      | `EuvQuestionnaire`                         | Single-choice prompt card (`prompt`, `options`, `selected: Signal<Option<usize>>`, `tokens`) |
| Root               | `EuvUiPart::Root`                          | Outer questionnaire card container slot                                                      |
| Title              | `EuvUiPart::Title`                         | Question prompt heading slot                                                                 |
| Item / Active Item | `EuvUiPart::Item`, `EuvUiPart::ActiveItem` | Choice button and selected option surface slots                                              |
| Label / Text       | `EuvUiPart::Label`, `EuvUiPart::Text`      | Option label typography slots                                                                |
