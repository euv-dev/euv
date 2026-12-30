---
title: Button
order: 10
---

An interactive push button (`EuvButton`) styled from `ThemeTokens` with emphasis variants (`EuvButtonVariant`), size presets (`EuvButtonSize`), reactive `disabled`/`loading` states, and custom overrides.

## Installation

```shell
cargo add euv euv-ui
```

## Declarative Macro Usage

```rust
let on_save = move |_: &Event| {
    let _: bool = saved.set_if_changed(true);
};
view! {
    EuvButton {
        label: "Save Changes"
        variant: EuvButtonVariant::Primary
        size: EuvButtonSize::Default
        tokens: tokens
        on_click: on_save
    }
}
```

## Composition

```text
EuvButton
├── Button Surface (EuvUiPart::Root)
└── Button Label (EuvUiPart::Label, EuvUiPart::Text)
```

## Parts

| Part           | Export / Slot                          | Purpose                                                                                                                                                                  |
| -------------- | -------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| Button         | `EuvButton`                            | Primary action control with `secondary()`, `outline()`, `ghost()`, `destructive()`, `link()`, `small()`, `large()`, `icon()`, `fill`, `disabled`, and `loading` builders |
| Button Variant | `EuvButtonVariant`                     | Visual emphasis (`Primary`, `Secondary`, `Destructive`, `Outline`, `Ghost`, `Link`, `Custom`)                                                                            |
| Button Size    | `EuvButtonSize`, `CustomButtonMetrics` | Geometry preset (`Small`, `Default`, `Large`, `Icon`, `Custom(CustomButtonMetrics)`)                                                                                     |
| Root           | `EuvUiPart::Root`                      | Outer clickable button container slot                                                                                                                                    |
| Label / Text   | `EuvUiPart::Label`, `EuvUiPart::Text`  | Button label text style slots                                                                                                                                            |
