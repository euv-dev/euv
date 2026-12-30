---
title: Calendar
order: 12
---

An interactive 7-column monthly day picker (`EuvCalendar`) bound to a reactive `Signal<u32>` selected day.

## Installation

```shell
cargo add euv euv-ui
```

## Declarative Macro Usage

```rust
let selected_day: Signal<u32> = Signal::new(15);
view! {
    EuvCalendar {
        month_label: "December 2026"
        days_in_month: 31
        selected_day: selected_day
        tokens: tokens
    }
}
```

## Composition

```text
EuvCalendar
├── Month Header Title (EuvUiPart::Title)
├── Weekday & Day Grid (EuvUiPart::Item, EuvUiPart::ActiveItem)
└── Day Cell Label (EuvUiPart::Label, EuvUiPart::Text)
```

## Parts

| Part               | Export / Slot                              | Purpose                                                                            |
| ------------------ | ------------------------------------------ | ---------------------------------------------------------------------------------- |
| Calendar           | `EuvCalendar`                              | Monthly calendar picker (`month_label`, `days_in_month`, `selected_day`, `tokens`) |
| Root               | `EuvUiPart::Root`                          | Calendar card container slot                                                       |
| Title              | `EuvUiPart::Title`                         | Month and year heading slot                                                        |
| Item / Active Item | `EuvUiPart::Item`, `EuvUiPart::ActiveItem` | Individual day cell and selected day highlight slots                               |
| Label / Text       | `EuvUiPart::Label`, `EuvUiPart::Text`      | Day number text style slots                                                        |
