use super::*;

/// Unified cross-platform icon-only fullscreen enter/exit button matching `EuvEChart` pixel-for-pixel across all 34 themes.
#[component]
#[derive(Clone, CustomDebug, Data, Props)]
pub struct EuvFullscreenButton {
    /// Static visual mode used when `reactive_mode` is `false`.
    #[get(pub(crate), type(copy))]
    #[set(pub(crate))]
    #[get_mut(skip)]
    #[prop(custom)]
    pub(crate) mode: EuvFullscreenButtonMode,
    /// Optional controlled fullscreen signal synchronized on click and `Escape`/`Back` dismissal.
    #[get(skip)]
    #[set(pub(crate))]
    #[get_mut(skip)]
    #[prop(custom)]
    pub(crate) fullscreen: Option<Signal<bool>>,
    /// Dynamically switches icon, surface role, and default accessible label from `fullscreen` when `true`.
    #[get(pub(crate), type(copy))]
    #[set(pub(crate))]
    #[get_mut(skip)]
    #[prop(custom)]
    pub(crate) reactive_mode: bool,
    /// Optional fullscreen signal whose `true` state hides this button (`Display::None`).
    #[get(skip)]
    #[set(pub(crate))]
    #[get_mut(skip)]
    #[prop(custom)]
    pub(crate) hide_when_fullscreen: Option<Signal<bool>>,
    /// Optional custom accessible label overriding `"Fullscreen"` / `"Exit Fullscreen"`.
    #[get(skip)]
    #[set(pub(crate))]
    #[get_mut(skip)]
    #[prop(custom)]
    pub(crate) a11y_label: Option<String>,
    /// Optional accessibility hint or test identifier attached to `A11yProps`.
    #[get(skip)]
    #[set(pub(crate))]
    #[get_mut(skip)]
    #[prop(custom)]
    pub(crate) a11y_hint: Option<String>,
    /// Active theme token bundle.
    #[get(pub(crate), type(copy))]
    #[set(pub(crate))]
    #[get_mut(skip)]
    pub(crate) tokens: ThemeTokens,
    /// Optional style overrides merged onto the resolved button style (`style! { ... }`).
    #[get(pub(crate), type(copy))]
    #[set(pub(crate))]
    #[get_mut(skip)]
    pub(crate) style: Option<Style>,
    /// Optional click event handler invoked when the button is clicked or activated via keyboard.
    #[debug(skip)]
    #[get(skip)]
    #[set(pub(crate))]
    #[get_mut(skip)]
    #[prop(custom)]
    pub(crate) on_click: Option<EventHandler>,
    /// Optional per-sub-part style overrides merged onto internal child nodes (`EuvPartStyles`).
    pub(crate) parts: EuvPartStyles,
}
