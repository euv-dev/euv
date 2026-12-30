---
title: Marker
order: 36
---

A status or annotation marker badge (`EuvMarker`) pairing a short index code, descriptive label, and semantic `EuvTone`.

## Installation

```shell
cargo add euv euv-ui
```

## Declarative Macro Usage

```rust
view! {
    EuvMarker {
        code: "01"
        label: "Layout Cache Hit"
        tone: EuvTone::Success
        tokens: tokens
    }
}
```

## Composition

```text
EuvMarker
├── Code Pill (EuvUiPart::Badge, EuvUiPart::Indicator)
└── Marker Label (EuvUiPart::Label)
```

## Parts

| Part                     | Export / Slot                                                 | Purpose                                                              |
| ------------------------ | ------------------------------------------------------------- | -------------------------------------------------------------------- |
| Marker                   | `EuvMarker`                                                   | Annotation marker badge (`code`, `label`, `tone: EuvTone`, `tokens`) |
| Tone                     | `EuvTone`                                                     | Semantic status tone for the marker indicator                        |
| Root / Badge / Indicator | `EuvUiPart::Root`, `EuvUiPart::Badge`, `EuvUiPart::Indicator` | Outer badge wrapper and code pill slots                              |
| Label                    | `EuvUiPart::Label`                                            | Descriptive marker caption slot                                      |
