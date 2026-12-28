use super::*;

/// Elevated surface card container with optional title, subtitle, and child nodes.
#[component]
#[derive(Clone, Data, Debug, New, Props)]
pub struct EuvCard {
    /// Optional card heading.
    pub(crate) title: String,
    /// Optional muted subtitle.
    #[new(skip)]
    #[prop(custom)]
    pub(crate) subtitle: String,
    /// Active theme tokens.
    #[get(type(copy))]
    pub(crate) tokens: ThemeTokens,
    /// Pre-mounted child nodes appended inside the card body.
    #[new(skip)]
    pub(crate) children: Vec<NodeId>,
    /// Optional style overrides merged onto the card surface (`style! { ... }`).
    #[new(skip)]
    #[get(type(copy))]
    pub(crate) style: Option<Style>,
    /// Optional per-sub-part style overrides merged onto internal child nodes (`EuvPartStyles`).
    #[new(skip)]
    pub(crate) parts: EuvPartStyles,
}

/// Page header banner component displaying title and subtitle consistently across all pages.
#[component]
#[derive(Clone, Data, Debug, New, Props)]
pub struct EuvHeader {
    /// Page title text.
    pub(crate) title: String,
    /// Page description subtitle.
    pub(crate) subtitle: String,
    /// Active theme tokens.
    #[get(type(copy))]
    pub(crate) tokens: ThemeTokens,
    /// Optional style overrides merged onto the header container (`style! { ... }`).
    #[new(skip)]
    #[get(type(copy))]
    pub(crate) style: Option<Style>,
    /// Optional per-sub-part style overrides merged onto internal child nodes (`EuvPartStyles`).
    #[new(skip)]
    pub(crate) parts: EuvPartStyles,
}

/// Compact KPI / telemetry metric card.
#[component]
#[derive(Clone, Data, Debug, New, Props)]
pub struct EuvStatCard {
    /// Metric label.
    pub(crate) label: String,
    /// Primary formatted metric value.
    pub(crate) value: String,
    /// Supporting caption or delta text.
    pub(crate) caption: String,
    /// Active theme tokens.
    #[get(type(copy))]
    pub(crate) tokens: ThemeTokens,
    /// Optional style overrides merged onto the stat card surface (`style! { ... }`).
    #[new(skip)]
    #[get(type(copy))]
    pub(crate) style: Option<Style>,
    /// Optional per-sub-part style overrides merged onto internal child nodes (`EuvPartStyles`).
    #[new(skip)]
    pub(crate) parts: EuvPartStyles,
}
