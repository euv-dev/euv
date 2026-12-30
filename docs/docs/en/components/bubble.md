---
title: Bubble
order: 9
---

A standalone chat or assistant message bubble (`EuvBubble`) supporting incoming and outgoing alignment plus optional timestamps.

## Installation

```shell
cargo add euv euv-ui
```

## Declarative Macro Usage

```rust
view! {
    EuvBubble {
        author: "Assistant"
        content: "Build completed with zero warnings."
        timestamp: "10:42"
        outgoing: false
        tokens: tokens
    }
}
```

## Composition

```text
EuvBubble
├── Message Header (EuvUiPart::Header)
├── Bubble Surface (EuvUiPart::Body, EuvUiPart::Content)
└── Message Text (EuvUiPart::Text)
```

## Parts

| Part           | Export / Slot                           | Purpose                                                                          |
| -------------- | --------------------------------------- | -------------------------------------------------------------------------------- |
| Bubble         | `EuvBubble`                             | Chat bubble component (`author`, `content`, optional `timestamp` and `outgoing`) |
| Root           | `EuvUiPart::Root`                       | Outer alignment wrapper slot                                                     |
| Header         | `EuvUiPart::Header`                     | Author and timestamp metadata header slot                                        |
| Body / Content | `EuvUiPart::Body`, `EuvUiPart::Content` | Rounded message bubble container slots                                           |
| Text           | `EuvUiPart::Text`                       | Message copy text slot                                                           |
