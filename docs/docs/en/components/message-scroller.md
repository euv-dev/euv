---
title: Message Scroller
order: 39
---

A scrollable reactive conversation thread (`EuvChatThread`) with sticky auto-scroll, Jump-to-latest pill, and empty state, paired with `EuvChatComposer` for drafting messages.

## Installation

```shell
cargo add euv euv-ui
```

## Declarative Macro Usage

```rust
let messages: Signal<Vec<ChatMessageData>> = Signal::new(vec![
    ChatMessageData::new(
        "m1".to_string(),
        ChatRole::User,
        "Developer".to_string(),
        "14:20".to_string(),
        "Summarize the layout cache.".to_string(),
    ),
]);
view! {
    EuvChatThread {
        messages: messages
        max_height: 440.0
        empty_title: "Start a conversation"
        tokens: tokens
    }
}
```

## Composition

```text
EuvChatThread
├── Scrollable Message List (EuvUiPart::Root, EuvUiPart::List)
├── Rendered Message Cards (EuvChatMessage)
└── Empty Thread Placeholder (EuvUiPart::Empty, EuvUiPart::Title, EuvUiPart::Subtitle)
```

## Parts

| Part                     | Export / Slot                                                 | Purpose                                                                                                              |
| ------------------------ | ------------------------------------------------------------- | -------------------------------------------------------------------------------------------------------------------- |
| Chat Thread              | `EuvChatThread`                                               | Scrollable reactive message thread (`messages: Signal<Vec<ChatMessageData>>`, `max_height`, `auto_height`, `tokens`) |
| Message Data             | `ChatMessageData`                                             | Structured message entry rendered inside each thread row                                                             |
| Chat Composer            | `EuvChatComposer`                                             | Companion auto-growing multi-line composer with Send/Stop toggle and attachment support                              |
| Root / List              | `EuvUiPart::Root`, `EuvUiPart::List`                          | Outer thread viewport and scrollable message list slots                                                              |
| Empty / Title / Subtitle | `EuvUiPart::Empty`, `EuvUiPart::Title`, `EuvUiPart::Subtitle` | Empty-thread placeholder container and text slots                                                                    |
