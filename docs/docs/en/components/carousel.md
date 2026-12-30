---
title: Carousel
order: 14
---

A responsive slide switcher (`EuvCarousel`) with previous/next actions and dot indicators bound to `Signal<usize>`.

## Installation

```shell
cargo add euv euv-ui
```

## Declarative Macro Usage

```rust
let active_slide: Signal<usize> = Signal::new(0);
view! {
    EuvCarousel {
        slides: vec![
            "Zero-VDOM retained scene graph".to_string(),
            "Hardware PBR & 2D vector canvas".to_string(),
            "17 built-in design schemes".to_string(),
        ]
        active_slide: active_slide
        tokens: tokens
    }
}
```

## Composition

```text
EuvCarousel
├── Slide Viewport (EuvUiPart::Body, EuvUiPart::Content, EuvUiPart::Text)
├── Previous / Next Controls (EuvUiPart::Actions)
└── Slide Indicator Dots (EuvUiPart::Indicator, EuvUiPart::ActiveItem)
```

## Parts

| Part                    | Export / Slot                                              | Purpose                                                                                   |
| ----------------------- | ---------------------------------------------------------- | ----------------------------------------------------------------------------------------- |
| Carousel                | `EuvCarousel`                                              | Slide carousel component bound to `slides: Vec<String>` and `active_slide: Signal<usize>` |
| Root                    | `EuvUiPart::Root`                                          | Outer carousel frame slot                                                                 |
| Body / Content / Text   | `EuvUiPart::Body`, `EuvUiPart::Content`, `EuvUiPart::Text` | Active slide viewport and slide caption text slots                                        |
| Actions                 | `EuvUiPart::Actions`                                       | Navigation controls container slot                                                        |
| Indicator / Active Item | `EuvUiPart::Indicator`, `EuvUiPart::ActiveItem`            | Pagination dot and active dot indicator slots                                             |
