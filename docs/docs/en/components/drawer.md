---
title: Drawer
order: 24
---

A zero-overshoot side drawer (`EuvDrawer`) with an interactive vertical grabber pill supporting drag-to-close (drag toward edge) and drag-to-expand (drag inward up to an aesthetic maximum width).

## Installation

```shell
cargo add euv euv-ui
```

## Declarative Macro Usage

```rust
let on_close = move |_: &Event| {
    let _: bool = drawer_open.set_if_changed(false);
};
let column_style: Style = style! {
    Width::Size(Length::Percent(100.0))
    Space::Gap(Length::Number(SPACE_MD))
};
let text_style: Style = style! {
    Width::Size(Length::Percent(100.0))
};
let drawer_body: NodeId = view! {
    column {
        style: column_style
        text {
            style: text_style
            "Drag the left grabber bar inward to expand or outward to dismiss."
        }
        EuvButton {
            label: "Close Drawer"
            tokens: tokens
            outline()
            on_click: on_close
        }
    }
};
view! {
    EuvDrawer {
        open: drawer_open
        title: "Inspector Drawer"
        body: drawer_body
        tokens: tokens
    }
}
```

## Gesture & Animation Behavior

- **Monotonic Zero-Overshoot Easing**: Opens with `Easing::EaseOutQuint` and closes with `Easing::EaseOutCubic` — never leaves an edge gap or bounces back.
- **Interactive Floating Grabber**: Dragging inward expands the panel smoothly to `min(92% viewport, 560px)`; dragging outward collapses or dismisses the drawer.
- **System Back Stack**: Automatically registers with `EuvOverlayStack` so hardware/OS Back dismisses the drawer before popping routes.

## Composition

```text
EuvDrawer
├── Scrim Portal (EuvUiPart::Root, EuvUiPart::Overlay, EuvUiPart::Backdrop)
├── Sliding Drawer Surface (EuvUiPart::Panel, EuvUiPart::Dialog)
├── Drag Grabber Pill (EuvUiPart::Handle)
├── Drawer Heading (EuvUiPart::Title)
└── Scrollable Body Region (EuvUiPart::Body, EuvUiPart::Content)
```

## Parts

| Part                   | Export / Slot                                                  | Purpose                                                              |
| ---------------------- | -------------------------------------------------------------- | -------------------------------------------------------------------- |
| Drawer                 | `EuvDrawer`                                                    | Side slide-over portal component (`open`, `title`, `body`, `tokens`) |
| Overlay / Backdrop     | `EuvUiPart::Root`, `EuvUiPart::Overlay`, `EuvUiPart::Backdrop` | Fixed portal layer and backdrop scrim slots                          |
| Panel / Dialog         | `EuvUiPart::Panel`, `EuvUiPart::Dialog`                        | Animated sliding side panel container slots                          |
| Handle                 | `EuvUiPart::Handle`                                            | Vertical drag-to-expand / drag-to-dismiss grabber pill slot          |
| Title / Body / Content | `EuvUiPart::Title`, `EuvUiPart::Body`, `EuvUiPart::Content`    | Header heading and body viewport slots                               |
