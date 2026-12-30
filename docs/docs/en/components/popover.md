---
title: Popover
order: 43
---

An anchored floating popover (`EuvPopover`) that pairs a mounted trigger node with a portal content surface toggled by `Signal<bool>`.

## Installation

```shell
cargo add euv euv-ui
```

## Declarative Macro Usage

```rust
let open: Signal<bool> = Signal::new(false);
let on_toggle = move |_: &Event| {
    let _: bool = open.set(!open.get_untracked());
};
let trigger: NodeId = view! {
    EuvButton {
        label: "Open Popover"
        outline()
        tokens: tokens
        on_click: on_toggle
    }
};
let content: NodeId = view! {
    text { "Anchored panel details." }
};
view! {
    EuvPopover {
        open: open
        trigger: trigger
        content: content
        tokens: tokens
    }
}
```

## Composition

```text
EuvPopover
├── Trigger Node (trigger: NodeId)
├── Floating Popover Surface (EuvUiPart::Popover, EuvUiPart::Panel)
└── Popover Content Node (content: NodeId)
```

## Parts

| Part            | Export / Slot                            | Purpose                                                                                                                                   |
| --------------- | ---------------------------------------- | ----------------------------------------------------------------------------------------------------------------------------------------- |
| Popover         | `EuvPopover`                             | Anchored portal component (`open`, `trigger: NodeId`, `content: NodeId`, `tokens`) with viewport clamping and `EuvOverlayStack` dismissal |
| Root            | `EuvUiPart::Root`                        | Outer anchor wrapper slot                                                                                                                 |
| Popover / Panel | `EuvUiPart::Popover`, `EuvUiPart::Panel` | Floating card surface container slots                                                                                                     |
