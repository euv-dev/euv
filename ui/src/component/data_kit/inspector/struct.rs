use super::*;

/// Collapsible category section grouping related `EuvPropertyField` controls inside `EuvPropertyInspector`.
#[derive(Clone, Data, Debug, New)]
pub struct EuvPropertyGroup {
    /// Category heading label (e.g. `"Transform"`, `"Material"`, `"Lighting"`).
    pub(crate) title: String,
    /// Ordered typed property fields inside this category.
    #[new(skip)]
    pub(crate) fields: Vec<EuvPropertyField>,
    /// Whether this category starts collapsed (`false` = expanded by default).
    #[new(skip)]
    #[get(type(copy))]
    pub(crate) collapsed: bool,
    /// Optional controlled reactive open state signal synchronized with the category disclosure toggle.
    #[new(skip)]
    #[get(skip)]
    pub(crate) open_signal: Option<Signal<bool>>,
}

/// Collapsible categorized property editor panel designed for 3D, shader, scene, and complex configuration studios.
#[component]
#[derive(Clone, Data, Debug, New, Props)]
pub struct EuvPropertyInspector {
    /// Optional inspector panel heading (`"Property Inspector"` when empty).
    #[new(skip)]
    pub(crate) title: String,
    /// Ordered categorized property groups.
    pub(crate) groups: Vec<EuvPropertyGroup>,
    /// Active theme token bundle.
    #[get(type(copy))]
    pub(crate) tokens: ThemeTokens,
    /// Optional style overrides merged onto the inspector card (`style! { ... }`).
    #[new(skip)]
    #[get(type(copy))]
    pub(crate) style: Option<Style>,
    /// Optional per-sub-part style overrides merged onto internal child nodes (`EuvPartStyles`).
    #[new(skip)]
    pub(crate) parts: EuvPartStyles,
}
