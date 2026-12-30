---
title: Breadcrumb
order: 8
---

A horizontal navigation trail (`EuvBreadcrumb`) separated by `/` with optional reactive segment selection.

## Installation

```shell
cargo add euv euv-ui
```

## Declarative Macro Usage

```rust
let active: Signal<usize> = Signal::new(2);
view! {
    EuvBreadcrumb {
        segments: vec!["Home".to_string(), "Components".to_string(), "Breadcrumb".to_string()]
        active: active
        tokens: tokens
    }
}
```

## Composition

```text
EuvBreadcrumb
├── Segment Item (EuvUiPart::Item, EuvUiPart::ActiveItem, EuvUiPart::ItemHover)
├── Segment Label (EuvUiPart::Label, EuvUiPart::Text)
└── Slash Separator (EuvUiPart::Separator)
```

## Parts

| Part                  | Export / Slot                                                      | Purpose                                                                                      |
| --------------------- | ------------------------------------------------------------------ | -------------------------------------------------------------------------------------------- |
| Breadcrumb            | `EuvBreadcrumb`                                                    | Horizontal trail component with `segments: Vec<String>` and optional `active: Signal<usize>` |
| Root                  | `EuvUiPart::Root`                                                  | Outer wrapping row container slot                                                            |
| Item / Active / Hover | `EuvUiPart::Item`, `EuvUiPart::ActiveItem`, `EuvUiPart::ItemHover` | Interactive breadcrumb segment surface slots                                                 |
| Label / Text          | `EuvUiPart::Label`, `EuvUiPart::Text`                              | Segment text typography slots                                                                |
| Separator             | `EuvUiPart::Separator`                                             | Slash (`/`) delimiter text slot                                                              |
