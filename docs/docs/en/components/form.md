---
title: Form
order: 28
---

A structured form stack (`EuvForm`) paired with `EuvField`, `EuvFormField`, `EuvLabel`, and the reactive `EuvFormValidator` validation suite.

## Installation

```shell
cargo add euv euv-ui
```

## Declarative Macro Usage

```rust
let name: Signal<String> = Signal::new(String::new());
let validator: EuvFormValidator = EuvFormValidator::new();
let name_error: Signal<Option<String>> =
    validator.register_field("name", name, vec![EuvValidationRule::Required]);

let name_input: NodeId = view! {
    EuvInput {
        value: name
        placeholder: "Enter display name"
        tokens: tokens
    }
};
view! {
    EuvForm {
        tokens: tokens
        EuvField {
            label: "Display Name"
            control: name_input
            error_signal: name_error
            tokens: tokens
        }
    }
}
```

## Composition

```text
EuvForm
├── Form Container (EuvUiPart::Root)
├── Field Wrapper (EuvField / EuvFormField)
├── Label & Indicator (EuvLabel, EuvUiPart::Label, EuvUiPart::Indicator)
└── Control Node & Feedback (EuvUiPart::Body, EuvUiPart::Helper, EuvUiPart::Error)
```

## Parts

| Part             | Export / Slot        | Purpose                                                                                                     |
| ---------------- | -------------------- | ----------------------------------------------------------------------------------------------------------- |
| Form             | `EuvForm`            | Vertical form container stacking child field nodes with uniform spacing (`EuvUiPart::Root`)                 |
| Field            | `EuvField`           | Compact labeled wrapper for a single control node and optional error signal                                 |
| Form Field       | `EuvFormField`       | Full-featured field wrapper with `required`, `hint`, `error`, `validation_state`, and `disabled` props      |
| Form Validator   | `EuvFormValidator`   | Multi-field reactive registry coordinating per-field rules and form-wide validation                         |
| Validation Rule  | `EuvValidationRule`  | Declarative constraint enum (`Required`, `MinLen`, `MaxLen`, `MinVal`, `MaxVal`, `Email`, `Url`, `Pattern`) |
| Validation State | `EuvValidationState` | Field status enum (`Idle`, `Valid`, `Warning`, `Error`)                                                     |
| Label            | `EuvLabel`           | Standalone accessible control label with optional required indicator                                        |
