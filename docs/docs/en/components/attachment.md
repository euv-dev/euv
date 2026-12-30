---
title: Attachment
order: 5
---

A file or media attachment chip (`EuvAttachment`) showing a filename, size/MIME caption, and reactive dismissibility.

## Installation

```shell
cargo add euv euv-ui
```

## Declarative Macro Usage

```rust
let visible: Signal<bool> = Signal::new(true);
view! {
    EuvAttachment {
        filename: "release-notes.pdf"
        meta: "420 KB · application/pdf"
        visible: visible
        tokens: tokens
    }
}
```

## Composition

```text
EuvAttachment
├── Filename Title (EuvUiPart::Title)
├── Metadata Caption (EuvUiPart::Subtitle)
└── Dismiss Control (EuvButton)
```

## Parts

| Part       | Export / Slot         | Purpose                                                         |
| ---------- | --------------------- | --------------------------------------------------------------- |
| Attachment | `EuvAttachment`       | Attachment card component controlled by `visible: Signal<bool>` |
| Root       | `EuvUiPart::Root`     | Outer attachment chip surface slot                              |
| Title      | `EuvUiPart::Title`    | Filename text slot                                              |
| Subtitle   | `EuvUiPart::Subtitle` | File size or MIME metadata text slot                            |
