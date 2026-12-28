use super::*;

/// Custom geometry metrics payload for `EuvInputSize::Custom`.
#[derive(Clone, Copy, Data, Debug, Default, New, PartialEq)]
pub struct CustomInputMetrics {
    /// Input height in logical pixels.
    #[get(type(copy))]
    pub(crate) height: f32,
    /// Horizontal inner padding in logical pixels.
    #[get(type(copy))]
    pub(crate) padding_x: f32,
    /// Input text font size in logical pixels.
    #[get(type(copy))]
    pub(crate) font_size: f32,
    /// Corner radius in logical pixels.
    #[get(type(copy))]
    pub(crate) radius: f32,
}

/// Cross-platform reactive text input field with placeholder, masking, and change callback.
#[component]
#[derive(Clone, CustomDebug, Data, New, Props)]
pub struct EuvInput {
    /// Reactive bound value signal.
    #[get(type(copy))]
    pub(crate) value: Signal<String>,
    /// Placeholder text.
    pub(crate) placeholder: String,
    /// Password masking flag.
    #[new(skip)]
    #[get(type(copy))]
    #[prop(custom)]
    pub(crate) password: bool,
    /// Disabled flag.
    #[new(skip)]
    #[get(type(copy))]
    #[prop(custom)]
    pub(crate) disabled: bool,
    /// Removes outer border and background for seamless embedding inside `EuvInputGroup`.
    #[new(skip)]
    #[get(type(copy))]
    #[prop(custom)]
    pub(crate) borderless: bool,
    /// Control height, padding, and typography scale preset (`Sm`, `Md`, `Lg`).
    #[new(skip)]
    #[get(type(copy))]
    #[prop(custom)]
    pub(crate) size: EuvInputSize,
    /// Optional style overrides merged onto the resolved input style.
    #[new(skip)]
    #[get(type(copy))]
    #[prop(custom)]
    pub(crate) style: Option<Style>,
    /// Optional leading inline node placed inside the input row before the editable text area.
    #[new(skip)]
    #[get(type(copy))]
    #[prop(custom)]
    pub(crate) leading: Option<NodeId>,
    /// Optional list of leading inline nodes placed inside the input row before the editable text area.
    #[new(skip)]
    #[prop(custom)]
    pub(crate) leading_actions: Vec<NodeId>,
    /// Optional trailing inline action node placed inside the input row without overlapping text.
    #[new(skip)]
    #[get(type(copy))]
    #[prop(custom)]
    pub(crate) trailing: Option<NodeId>,
    /// Optional list of trailing inline action nodes placed inside the input row with concentric spacing.
    #[new(skip)]
    #[prop(custom)]
    pub(crate) trailing_actions: Vec<NodeId>,
    /// Active theme tokens.
    #[get(type(copy))]
    pub(crate) tokens: ThemeTokens,
    /// Optional per-sub-part style overrides merged onto internal child nodes (`EuvPartStyles`).
    #[new(skip)]
    pub(crate) parts: EuvPartStyles,
}

/// Labeled form field wrapper combining label, control node, and optional error caption.
#[component]
#[derive(Clone, Data, Debug, New, Props)]
pub struct EuvField {
    /// Field label.
    pub(crate) label: String,
    /// Optional validation error message.
    #[new(skip)]
    #[prop(custom)]
    pub(crate) error: String,
    /// Optional reactive validation error signal (`None` or empty hides the caption).
    #[new(skip)]
    #[get(type(copy))]
    #[prop(custom)]
    pub(crate) error_signal: Option<Signal<Option<String>>>,
    /// Mounted input/select control node.
    #[get(type(copy))]
    pub(crate) control: NodeId,
    /// Active theme tokens.
    #[get(type(copy))]
    pub(crate) tokens: ThemeTokens,
    /// Optional style overrides merged onto the resolved root component style (`style! { ... }`).
    #[new(skip)]
    #[get(type(copy))]
    pub(crate) style: Option<Style>,
    /// Optional per-sub-part style overrides merged onto internal child nodes (`EuvPartStyles`).
    #[new(skip)]
    pub(crate) parts: EuvPartStyles,
}

/// Cross-platform reactive boolean toggle switch.
#[component]
#[derive(Clone, Data, Debug, New, Props)]
pub struct EuvSwitch {
    /// Reactive checked state signal.
    #[get(type(copy))]
    pub(crate) checked: Signal<bool>,
    /// Label text displayed alongside the toggle.
    pub(crate) label: String,
    /// Disables user toggling and shows a not-allowed cursor when `true`.
    #[new(skip)]
    #[get(type(copy))]
    #[prop(custom)]
    pub(crate) disabled: bool,
    /// Active theme tokens.
    #[get(type(copy))]
    pub(crate) tokens: ThemeTokens,
    /// Optional style overrides merged onto the resolved root component style (`style! { ... }`).
    #[new(skip)]
    #[get(type(copy))]
    pub(crate) style: Option<Style>,
    /// Optional per-sub-part style overrides merged onto internal child nodes (`EuvPartStyles`).
    #[new(skip)]
    pub(crate) parts: EuvPartStyles,
}

/// Cross-platform reactive checkbox control.
#[component]
#[derive(Clone, Data, Debug, New, Props)]
pub struct EuvCheckbox {
    /// Reactive checked state signal.
    #[get(type(copy))]
    pub(crate) checked: Signal<bool>,
    /// Label text displayed next to the checkbox.
    pub(crate) label: String,
    /// Disables user toggling and shows a not-allowed cursor when `true`.
    #[new(skip)]
    #[get(type(copy))]
    #[prop(custom)]
    pub(crate) disabled: bool,
    /// Active theme tokens.
    #[get(type(copy))]
    pub(crate) tokens: ThemeTokens,
    /// Optional style overrides merged onto the resolved root component style (`style! { ... }`).
    #[new(skip)]
    #[get(type(copy))]
    pub(crate) style: Option<Style>,
    /// Optional per-sub-part style overrides merged onto internal child nodes (`EuvPartStyles`).
    #[new(skip)]
    pub(crate) parts: EuvPartStyles,
}

/// Cross-platform segmented option selector.
#[component]
#[derive(Clone, Data, Debug, New, Props)]
pub struct EuvSegmented {
    /// Ordered option labels.
    pub(crate) options: Vec<String>,
    /// Reactive active index signal.
    #[get(type(copy))]
    pub(crate) selected: Signal<usize>,
    /// Active theme tokens.
    #[get(type(copy))]
    pub(crate) tokens: ThemeTokens,
    /// Optional style overrides merged onto the resolved root component style (`style! { ... }`).
    #[new(skip)]
    #[get(type(copy))]
    pub(crate) style: Option<Style>,
    /// Optional per-sub-part style overrides merged onto internal child nodes (`EuvPartStyles`).
    #[new(skip)]
    pub(crate) parts: EuvPartStyles,
}
