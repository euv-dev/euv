---
title: Dialog
order: 22
---

A reactive modal dialog overlay (`EuvModal`) that renders above the page in a fixed portal without unmounting its child subtree, paired with `EuvAlertDialog` for binary confirmations.

## Installation

```shell
cargo add euv euv-ui
```

## Declarative Macro Usage

```rust
let open: Signal<bool> = Signal::new(false);
let on_close = move |_: &Event| {
    let _: bool = open.set_if_changed(false);
};
let body: NodeId = view! {
    column {
        text { "Update your display preferences below." }
        EuvButton {
            label: "Done"
            tokens: tokens
            on_click: on_close
        }
    }
};
view! {
    EuvModal {
        open: open
        title: "Preferences"
        body: body
        tokens: tokens
    }
}
```

## Composition

```text
EuvModal
├── Fixed Scrim Portal (EuvUiPart::Root, EuvUiPart::Overlay, EuvUiPart::Backdrop)
├── Dialog Card Surface (EuvUiPart::Panel, EuvUiPart::Dialog)
├── Dialog Heading (EuvUiPart::Title)
└── Mounted Body Node (body: NodeId)
```

## Parts

| Part               | Export / Slot                                                  | Purpose                                                                                                                     |
| ------------------ | -------------------------------------------------------------- | --------------------------------------------------------------------------------------------------------------------------- |
| Modal Dialog       | `EuvModal`                                                     | Modal dialog overlay (`open`, `title`, `body`, `tokens`) with `Escape`/backdrop dismissal and `EuvOverlayStack` integration |
| Alert Dialog       | `EuvAlertDialog`                                               | Companion confirmation modal with built-in Cancel and Confirm actions                                                       |
| Overlay / Backdrop | `EuvUiPart::Root`, `EuvUiPart::Overlay`, `EuvUiPart::Backdrop` | Fixed portal wrapper and dimmed backdrop scrim slots                                                                        |
| Panel / Dialog     | `EuvUiPart::Panel`, `EuvUiPart::Dialog`                        | Centered dialog card surface slots                                                                                          |
| Title              | `EuvUiPart::Title`                                             | Modal heading text slot                                                                                                     |
