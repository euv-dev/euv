---
title: Field
order: 27
---

A labeled form field wrapper (`EuvField`) pairing a label, control node, and static or reactive validation error caption, with `EuvFormField` for richer hint and validation states.

## Installation

```shell
cargo add euv euv-ui
```

## Declarative Macro Usage

```rust
let email: Signal<String> = Signal::new(String::new());
let email_input: NodeId = view! {
    EuvInput {
        value: email
        placeholder: "name@example.com"
        tokens: tokens
    }
};
view! {
    EuvField {
        label: "Email"
        control: email_input
        tokens: tokens
    }
}
```

## Composition

```text
EuvField
├── Field Label (EuvUiPart::Label)
├── Mounted Control Node (control: NodeId)
└── Error Caption (EuvUiPart::Error)
```

## Parts

| Part       | Export / Slot      | Purpose                                                                                                  |
| ---------- | ------------------ | -------------------------------------------------------------------------------------------------------- |
| Field      | `EuvField`         | Compact labeled field wrapper (`label`, `control`, optional `error` or `error_signal`, `tokens`)         |
| Form Field | `EuvFormField`     | Extended field wrapper adding `required`, `hint`, `validation_state`, `disabled`, and multi-child layout |
| Root       | `EuvUiPart::Root`  | Outer vertical field container slot                                                                      |
| Label      | `EuvUiPart::Label` | Field heading label slot                                                                                 |
| Error      | `EuvUiPart::Error` | Destructive validation error caption slot                                                                |
