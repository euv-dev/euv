use super::*;

/// Custom geometry metrics payload for `EuvButtonSize::Custom`.
#[derive(Clone, Copy, Data, Debug, Default, New, PartialEq)]
pub struct CustomButtonMetrics {
    /// Button height in logical pixels.
    #[get(type(copy))]
    pub(crate) height: f32,
    /// Minimum button width in logical pixels (`0.0` leaves width unconstrained).
    #[get(type(copy))]
    pub(crate) min_width: f32,
    /// Horizontal inner padding in logical pixels.
    #[get(type(copy))]
    pub(crate) padding_x: f32,
    /// Label font size in logical pixels.
    #[get(type(copy))]
    pub(crate) font_size: f32,
    /// Corner radius in logical pixels.
    #[get(type(copy))]
    pub(crate) radius: f32,
    /// Spinner / icon size in logical pixels.
    #[get(type(copy))]
    pub(crate) icon_size: f32,
}

/// Cross-platform interactive button component styled exclusively via `ThemeTokens`.
#[component]
#[derive(Clone, CustomDebug, Data, New, Props)]
pub struct EuvButton {
    /// Visible label string.
    pub(crate) label: String,
    /// Visual emphasis variant.
    #[new(skip)]
    #[get(type(copy))]
    #[prop(custom)]
    pub(crate) variant: EuvButtonVariant,
    /// Control size preset.
    #[new(skip)]
    #[get(type(copy))]
    #[prop(custom)]
    pub(crate) size: EuvButtonSize,
    /// Whether interaction is disabled.
    #[new(skip)]
    #[get(type(copy))]
    #[prop(custom)]
    pub(crate) disabled: bool,
    /// Optional reactive disabled flag signal that takes precedence over static `disabled`.
    #[new(skip)]
    #[get(skip)]
    #[prop(custom)]
    pub(crate) disabled_signal: Option<Signal<bool>>,
    /// Whether the button renders a loading status and suppresses activation.
    #[new(skip)]
    #[get(type(copy))]
    #[prop(custom)]
    pub(crate) loading: bool,
    /// Optional reactive loading flag signal that takes precedence over static `loading`.
    #[new(skip)]
    #[get(skip)]
    #[prop(custom)]
    pub(crate) loading_signal: Option<Signal<bool>>,
    /// Whether the button expands (`flex_grow: 1.0`) to fill available space in flex rows.
    #[new(skip)]
    #[get(type(copy))]
    #[prop(custom)]
    pub(crate) fill: bool,
    /// Optional style overrides merged onto the resolved button style (`style! { ... }`).
    #[new(skip)]
    #[get(type(copy))]
    pub(crate) style: Option<Style>,
    /// Active theme token bundle.
    #[get(type(copy))]
    pub(crate) tokens: ThemeTokens,
    /// Optional click event handler.
    #[new(skip)]
    #[debug(skip)]
    #[get(skip)]
    #[prop(custom)]
    pub(crate) on_click: Option<EventHandler>,
    /// Optional per-sub-part style overrides merged onto internal child nodes (`EuvPartStyles`).
    #[new(skip)]
    pub(crate) parts: EuvPartStyles,
}
