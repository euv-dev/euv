---
title: Pagination
order: 42
---

An interactive page navigation bar (`EuvPagination`) bound to a 1-based `Signal<usize>` current page and `total_pages` count.

## Installation

```shell
cargo add euv euv-ui
```

## Declarative Macro Usage

```rust
let current: Signal<usize> = Signal::new(1);
view! {
    EuvPagination {
        current: current
        total_pages: 10
        tokens: tokens
    }
}
```

## Composition

```text
EuvPagination
├── Pagination Row (EuvUiPart::Root)
├── Previous / Next Buttons (EuvButton)
└── Page Counter Indicator (EuvUiPart::Indicator, EuvUiPart::Label, EuvUiPart::Text)
```

## Parts

| Part                     | Export / Slot                                                 | Purpose                                                                            |
| ------------------------ | ------------------------------------------------------------- | ---------------------------------------------------------------------------------- |
| Pagination               | `EuvPagination`                                               | Page switcher component (`current: Signal<usize>`, `total_pages: usize`, `tokens`) |
| Root                     | `EuvUiPart::Root`                                             | Horizontal pagination bar container slot                                           |
| Indicator / Label / Text | `EuvUiPart::Indicator`, `EuvUiPart::Label`, `EuvUiPart::Text` | Current page indicator badge and counter text slots                                |
