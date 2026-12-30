---
title: Sonner
order: 55
---

A reactive stacking toast notification deck (`EuvSonner`) displaying `(title, description)` entries with built-in dismiss controls and optional click selection.

## Installation

```shell
cargo add euv euv-ui
```

## Declarative Macro Usage

```rust
let messages: Signal<Vec<(String, String)>> = Signal::new(vec![
    ("Deployment complete".to_string(), "Production bundle promoted cleanly.".to_string()),
]);
let on_select_toast = move |idx: usize, _title: &str, _desc: &str| {
    let _: bool = selected_toast.set_if_changed(Some(idx));
};
view! {
    EuvSonner {
        messages: messages
        tokens: tokens
        on_select: on_select_toast
    }
}
```

## Composition

```text
EuvSonner
├── Toast Deck Column (EuvUiPart::Root)
├── Toast Entry Row (EuvUiPart::Item)
├── Entry Title & Description (EuvUiPart::Title, EuvUiPart::Description)
└── Dismiss Button (EuvButton)
```

## Parts

| Part                | Export / Slot                                | Purpose                                                                                         |
| ------------------- | -------------------------------------------- | ----------------------------------------------------------------------------------------------- |
| Sonner              | `EuvSonner`                                  | Stacking toast deck (`messages: Signal<Vec<(String, String)>>`, optional `on_select`, `tokens`) |
| Select Callback     | `EuvSonnerSelectCallback`                    | Callback alias `Rc<dyn Fn(usize, &str, &str)>` invoked when a toast entry body is clicked       |
| Root / Item         | `EuvUiPart::Root`, `EuvUiPart::Item`         | Outer stack container and per-toast card row slots                                              |
| Title / Description | `EuvUiPart::Title`, `EuvUiPart::Description` | Toast heading and muted detail caption slots                                                    |
