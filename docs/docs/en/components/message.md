---
title: Message
order: 38
---

A rich conversation message card (`EuvChatMessage`) with role avatar, timestamp, embedded `EuvStreamingMarkdown`, tool-call status pills, attachments, and copy/regenerate/feedback actions.

## Installation

```shell
cargo add euv euv-ui
```

## Declarative Macro Usage

```rust
let content: Signal<String> = Signal::new("All 65 component docs are now synced.".to_string());
let is_streaming: Signal<bool> = Signal::new(false);
view! {
    EuvChatMessage {
        role: ChatRole::Assistant
        content: content
        is_streaming: is_streaming
        author: "Euv Assistant"
        timestamp: "14:22"
        tokens: tokens
    }
}
```

## Composition

```text
EuvChatMessage
├── Message Header (EuvUiPart::Header, EuvUiPart::Avatar, EuvUiPart::Title, EuvUiPart::Subtitle)
├── Streaming Markdown Body (EuvUiPart::Body, EuvUiPart::Content, EuvUiPart::Text)
├── Attachments & Tool Pills (EuvUiPart::Label, EuvUiPart::Helper)
└── Action Toolbar (EuvUiPart::Actions)
```

## Parts

| Part                     | Export / Slot                                                                                                             | Purpose                                                                                                             |
| ------------------------ | ------------------------------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------- |
| Chat Message             | `EuvChatMessage`                                                                                                          | Single conversation turn card (`role`, `content`, `is_streaming`, `tokens`, optional metadata and action callbacks) |
| Chat Role                | `ChatRole`                                                                                                                | Participant role enum (`User`, `Assistant`, `System`)                                                               |
| Message Record           | `ChatMessageData`, `ChatToolCall`, `ChatAttachment`                                                                       | Serializable message, tool-call pill, and attachment chip data structs                                              |
| Header / Avatar / Title  | `EuvUiPart::Root`, `EuvUiPart::Header`, `EuvUiPart::Avatar`, `EuvUiPart::Title`, `EuvUiPart::Subtitle`                    | Card wrapper, role avatar, author title, and timestamp slots                                                        |
| Body / Content / Actions | `EuvUiPart::Body`, `EuvUiPart::Content`, `EuvUiPart::Text`, `EuvUiPart::Label`, `EuvUiPart::Helper`, `EuvUiPart::Actions` | Markdown message body, metadata labels, and copy/regenerate/feedback toolbar slots                                  |
