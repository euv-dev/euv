---
title: Toast
order: 61
---

A floating toast notification banner (`EuvToast`) rendered in a safe-area-aware portal at `Z_INDEX_TOAST` with semantic `EuvTone` surfaces, alongside rich corner cards via `EuvNotification`.

## Installation

```shell
cargo add euv euv-ui
```

## Declarative Macro Usage

```rust
let visible: Signal<bool> = Signal::new(true);
let on_dismiss = move |_: &Event| {
    let _: bool = visible.set_if_changed(false);
};
view! {
    EuvToast {
        visible: visible
        message: "Profile saved successfully."
        tone: EuvTone::Success
        tokens: tokens
        on_click: on_dismiss
    }
}
```

## Composition

```text
EuvToast
├── Fixed Safe-Area Portal Banner (EuvUiPart::Root, EuvUiPart::Panel)
└── Message Text (EuvUiPart::Label, EuvUiPart::Text)
```

## Parts

| Part         | Export / Slot                         | Purpose                                                                                                                                                |
| ------------ | ------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------ |
| Toast        | `EuvToast`                            | Floating toast banner (`visible: Signal<bool>`, `message`, `tone: EuvTone`, optional `on_click`, `tokens`) with polite/assertive live-region semantics |
| Tone         | `EuvTone`                             | Semantic notification tone (`Neutral`, `Primary`, `Success`, `Warning`, `Destructive`, `Custom`)                                                       |
| Notification | `EuvNotification`                     | Companion corner notification card displaying both `title` and `message`                                                                               |
| Root / Panel | `EuvUiPart::Root`, `EuvUiPart::Panel` | Fixed toast portal banner container slots                                                                                                              |
| Label / Text | `EuvUiPart::Label`, `EuvUiPart::Text` | Toast message typography slots                                                                                                                         |
