use super::*;

/// Internal field registration entry tracked inside `EuvFormValidator`.
#[derive(Clone)]
pub(crate) struct RegisteredValidationField {
    /// Stable field identifier key.
    pub(crate) name: String,
    /// Bound reactive string input value signal.
    pub(crate) value: Signal<String>,
    /// Ordered validation rules evaluated for this field.
    pub(crate) rules: Vec<EuvValidationRule>,
    /// Reactive optional error message signal bound to `EuvFormField`.
    pub(crate) error: Signal<Option<String>>,
    /// Reactive detailed validation state signal.
    pub(crate) state: Signal<EuvValidationState>,
}

/// Internal collection backing `EuvFormValidator`.
#[derive(Clone, Default)]
pub(crate) struct FormValidatorRegistry {
    /// Ordered registered fields preserving insertion order.
    pub(crate) fields: Vec<RegisteredValidationField>,
}

/// Multi-field reactive form validation registry coordinating field rules, live error signals, and form-wide checks.
#[derive(Clone, CustomDebug, Default, New)]
pub struct EuvFormValidator {
    /// Shared mutable registry enabling ergonomic cloning into event closures.
    #[new(skip)]
    #[debug(skip)]
    pub(crate) registry: Rc<RefCell<FormValidatorRegistry>>,
}

/// Unified accessible form field wrapper pairing label, required indicator, controls, hint, and reactive error feedback.
#[component]
#[derive(Clone, Data, Debug, New, Props)]
pub struct EuvFormField {
    /// Human-readable field label displayed above the controls.
    pub(crate) label: String,
    /// Renders a contrast-safe required asterisk beside the label when `true`.
    #[new(skip)]
    #[get(type(copy))]
    pub(crate) required: bool,
    /// Optional muted helper caption shown when no error or warning is active.
    #[new(skip)]
    pub(crate) hint: String,
    /// Optional reactive validation error signal (`None` or empty falls back to `hint`).
    #[new(skip)]
    #[get(skip)]
    pub(crate) error: Option<Signal<Option<String>>>,
    /// Optional reactive detailed validation state signal (`Warning`/`Error`/`Valid`).
    #[new(skip)]
    #[get(skip)]
    pub(crate) validation_state: Option<Signal<EuvValidationState>>,
    /// Visual and pointer-disabled state propagated onto the field container.
    #[new(skip)]
    #[get(type(copy))]
    pub(crate) disabled: bool,
    /// Pre-mounted child control nodes rendered inside the field body.
    #[new(skip)]
    pub(crate) children: Vec<NodeId>,
    /// Active UI theme tokens.
    #[get(type(copy))]
    pub(crate) tokens: ThemeTokens,
    /// Optional style overrides merged onto the root container (`style! { ... }`).
    #[new(skip)]
    #[get(type(copy))]
    pub(crate) style: Option<Style>,
    /// Optional per-sub-part style overrides merged onto internal child nodes (`EuvPartStyles`).
    #[new(skip)]
    pub(crate) parts: EuvPartStyles,
}
