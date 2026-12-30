---
title: Kbd
order: 34
---

A keyboard shortcut keycap indicator (`EuvKbd`) styled in monospace to display shortcuts such as `Cmd+K` or `Shift+Enter`.

## Installation

```shell
cargo add euv euv-ui
```

## Declarative Macro Usage

```rust
view! {
    EuvKbd {
        key: "Cmd+K"
        tokens: tokens
    }
}
```

## Composition

```text
EuvKbd
├── Keycap Surface (EuvUiPart::Root, EuvUiPart::Badge)
└── Keycap Text (EuvUiPart::Code, EuvUiPart::Label, EuvUiPart::Text)
```

## Parts

| Part                | Export / Slot                                            | Purpose                                          |
| ------------------- | -------------------------------------------------------- | ------------------------------------------------ |
| Kbd                 | `EuvKbd`                                                 | Monospace keycap badge (`key: String`, `tokens`) |
| Root / Badge        | `EuvUiPart::Root`, `EuvUiPart::Badge`                    | Keycap pill border and background slots          |
| Code / Label / Text | `EuvUiPart::Code`, `EuvUiPart::Label`, `EuvUiPart::Text` | Monospace key label typography slots             |
