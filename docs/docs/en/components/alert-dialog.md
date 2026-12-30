---
title: Alert Dialog
order: 3
---

A modal confirmation dialog (`EuvAlertDialog`) that interrupts the user with a message and cancel/confirm actions.

## Installation

```shell
cargo add euv euv-ui
```

## Declarative Macro Usage

```rust
let open: Signal<bool> = Signal::new(false);
let confirmed: Signal<bool> = Signal::new(false);
view! {
    EuvAlertDialog {
        open: open
        title: "Delete workspace snapshot?"
        description: "This action removes the cached snapshot permanently."
        confirmed: confirmed
        tokens: tokens
    }
}
```

## Composition

```text
EuvAlertDialog
├── Modal Backdrop Portal (EuvUiPart::Overlay, EuvUiPart::Backdrop)
├── Dialog Surface (EuvUiPart::Panel, EuvUiPart::Dialog)
├── Dialog Title & Description (EuvUiPart::Title, EuvUiPart::Description)
└── Action Buttons Row (EuvUiPart::Actions)
```

## Parts

| Part               | Export / Slot                                                  | Purpose                                                                                                     |
| ------------------ | -------------------------------------------------------------- | ----------------------------------------------------------------------------------------------------------- |
| Alert Dialog       | `EuvAlertDialog`                                               | Modal confirmation dialog updating `open` and `confirmed` signals (`labels` builder customizes button text) |
| Overlay / Backdrop | `EuvUiPart::Root`, `EuvUiPart::Overlay`, `EuvUiPart::Backdrop` | Fixed portal layer and dimmed scrim backdrop slots                                                          |
| Panel / Dialog     | `EuvUiPart::Panel`, `EuvUiPart::Dialog`                        | Centered modal card surface slots                                                                           |
| Title              | `EuvUiPart::Title`                                             | Confirmation dialog heading slot                                                                            |
| Description        | `EuvUiPart::Description`                                       | Explanatory body text slot                                                                                  |
| Actions            | `EuvUiPart::Actions`                                           | Footer row containing the cancel and confirm `EuvButton` controls                                           |
