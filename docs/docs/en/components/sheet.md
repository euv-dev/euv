---
title: Sheet
order: 51
---

A zero-overshoot bottom sheet (`EuvSheet`) featuring an interactive top floating grabber pill that supports dragging downward to dismiss and dragging upward to expand to an aesthetic maximum height.

## Installation

```shell
cargo add euv euv-ui
```

## Declarative Macro Usage

```rust
let on_close = move |_: &Event| {
    let _: bool = sheet_open.set_if_changed(false);
};
let column_style: Style = style! {
    Width::Size(Length::Percent(100.0))
    Space::Gap(Length::Number(SPACE_MD))
};
let text_style: Style = style! {
    Width::Size(Length::Percent(100.0))
};
let sheet_body: NodeId = view! {
    column {
        style: column_style
        text {
            style: text_style
            "Hold the top grabber pill: drag down to close or drag up to expand."
        }
        EuvButton {
            label: "Close Sheet"
            tokens: tokens
            outline()
            on_click: on_close
        }
    }
};
view! {
    EuvSheet {
        open: sheet_open
        title: "Quick Sheet"
        body: sheet_body
        tokens: tokens
    }
}
```

## Gesture & Animation Behavior

- **Drag Up to Expand**: Smoothly expands panel height up to `min(86% viewport, 760px)` with an internal scroll body.
- **Drag Down to Collapse / Dismiss**: Dragging down from expanded collapses to the compact resting height, and dragging further downward dismisses the sheet smoothly.
- **Zero Overshoot**: Uses strictly monotonic `Easing::EaseOutQuint` / `Easing::EaseOutCubic` transitions.

## Composition

```text
EuvSheet
├── Scrim Portal (EuvUiPart::Root, EuvUiPart::Overlay, EuvUiPart::Backdrop)
├── Bottom Sheet Surface (EuvUiPart::Panel, EuvUiPart::Dialog)
├── Top Drag Grabber Pill (EuvUiPart::Handle)
├── Sheet Heading (EuvUiPart::Title)
└── Scrollable Body Region (EuvUiPart::Body, EuvUiPart::Content)
```

## Parts

| Part                   | Export / Slot                                                  | Purpose                                                           |
| ---------------------- | -------------------------------------------------------------- | ----------------------------------------------------------------- |
| Sheet                  | `EuvSheet`                                                     | Bottom sheet portal component (`open`, `title`, `body`, `tokens`) |
| Overlay / Backdrop     | `EuvUiPart::Root`, `EuvUiPart::Overlay`, `EuvUiPart::Backdrop` | Fixed portal layer and dimmed backdrop scrim slots                |
| Panel / Dialog         | `EuvUiPart::Panel`, `EuvUiPart::Dialog`                        | Animated bottom sheet card container slots                        |
| Handle                 | `EuvUiPart::Handle`                                            | Top horizontal drag-to-expand / drag-to-dismiss grabber pill slot |
| Title / Body / Content | `EuvUiPart::Title`, `EuvUiPart::Body`, `EuvUiPart::Content`    | Header heading and scrollable body viewport slots                 |
