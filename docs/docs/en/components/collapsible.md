---
title: Collapsible
order: 18
---

An interactive disclosure panel (`EuvCollapsible`) that toggles visibility of a mounted child node via `Signal<bool>`.

## Installation

```shell
cargo add euv euv-ui
```

## Declarative Macro Usage

```rust
let open: Signal<bool> = Signal::new(false);
let details_node: NodeId = view! {
    text { "Additional build metadata and diagnostics." }
};
view! {
    EuvCollapsible {
        open: open
        title: "Build Diagnostics"
        content: details_node
        tokens: tokens
    }
}
```

## Composition

```text
EuvCollapsible
├── Header Trigger (EuvUiPart::Header, EuvUiPart::Trigger, EuvUiPart::Title, EuvUiPart::Label)
├── Separator Rule (EuvUiPart::Divider)
└── Collapsible Content (EuvUiPart::Body, EuvUiPart::Content)
```

## Parts

| Part                     | Export / Slot                                                     | Purpose                                                           |
| ------------------------ | ----------------------------------------------------------------- | ----------------------------------------------------------------- |
| Collapsible              | `EuvCollapsible`                                                  | Disclosure panel component (`open`, `title`, `content`, `tokens`) |
| Root                     | `EuvUiPart::Root`                                                 | Outer collapsible card wrapper slot                               |
| Header / Trigger / Hover | `EuvUiPart::Header`, `EuvUiPart::Trigger`, `EuvUiPart::ItemHover` | Clickable disclosure header bar and hover state slots             |
| Title / Label            | `EuvUiPart::Title`, `EuvUiPart::Label`                            | Header heading and toggle indicator text slots                    |
| Divider / Body / Content | `EuvUiPart::Divider`, `EuvUiPart::Body`, `EuvUiPart::Content`     | Separator rule and toggled content region slots                   |
