use super::*;

/// Declarative vertical or horizontal flex stack layout primitive with configurable alignment, justification, wrapping, and spacing.
#[component]
#[derive(Clone, Data, Debug, New, Props)]
pub struct EuvStack {
    /// Flex main-axis direction (`Column` by default).
    #[new(skip)]
    #[get(skip)]
    #[prop(custom)]
    pub(crate) direction: Option<FlexDirection>,
    /// Inter-child gap in logical pixels (`SPACE_MD` by default).
    #[new(skip)]
    #[get(skip)]
    #[prop(custom)]
    pub(crate) gap: Option<f32>,
    /// Cross-axis alignment of stack children.
    #[new(skip)]
    #[get(type(copy))]
    pub(crate) align: AlignItems,
    /// Main-axis justification of stack children.
    #[new(skip)]
    #[get(type(copy))]
    pub(crate) justify: JustifyContent,
    /// Line-wrapping behavior for horizontal or vertical flex runs.
    #[new(skip)]
    #[get(type(copy))]
    pub(crate) wrap: FlexWrap,
    /// Ordered child node handles arranged by the stack.
    #[new(skip)]
    pub(crate) children: Vec<NodeId>,
    /// Active theme token bundle.
    #[get(type(copy))]
    pub(crate) tokens: ThemeTokens,
    /// Optional style overrides merged onto the stack container (`style! { ... }`).
    #[new(skip)]
    #[get(type(copy))]
    pub(crate) style: Option<Style>,
    /// Optional per-sub-part style overrides merged onto internal child nodes (`EuvPartStyles`).
    #[new(skip)]
    pub(crate) parts: EuvPartStyles,
}

/// Breakpoint-aware multi-column grid adapting automatically across `Compact`, `Medium`, and `Expanded` viewports.
#[component]
#[derive(Clone, Data, Debug, New, Props)]
pub struct EuvResponsiveGrid {
    /// Column count on `Breakpoint::Compact` (`< 768px`, defaults to `1`).
    #[new(skip)]
    #[get(skip)]
    #[prop(custom)]
    pub(crate) cols_compact: Option<u16>,
    /// Column count on `Breakpoint::Medium` (`768px..1024px`, defaults to `2`).
    #[new(skip)]
    #[get(skip)]
    #[prop(custom)]
    pub(crate) cols_medium: Option<u16>,
    /// Column count on `Breakpoint::Expanded` (`>= 1024px`, defaults to `3`).
    #[new(skip)]
    #[get(skip)]
    #[prop(custom)]
    pub(crate) cols_expanded: Option<u16>,
    /// Uniform row and column gap in logical pixels (`SPACE_MD` by default).
    #[new(skip)]
    #[get(skip)]
    #[prop(custom)]
    pub(crate) gap: Option<f32>,
    /// Ordered child node handles distributed across grid cells.
    #[new(skip)]
    pub(crate) children: Vec<NodeId>,
    /// Active theme token bundle.
    #[get(type(copy))]
    pub(crate) tokens: ThemeTokens,
    /// Optional style overrides merged onto the grid container (`style! { ... }`).
    #[new(skip)]
    #[get(type(copy))]
    pub(crate) style: Option<Style>,
    /// Optional per-sub-part style overrides merged onto internal child nodes (`EuvPartStyles`).
    #[new(skip)]
    pub(crate) parts: EuvPartStyles,
}

/// Multi-column responsive masonry container distributing variable-height cards across independent column lanes.
#[component]
#[derive(Clone, Data, Debug, New, Props)]
pub struct EuvMasonry {
    /// Lane count on `Breakpoint::Compact` (`< 768px`, defaults to `1`).
    #[new(skip)]
    #[get(skip)]
    #[prop(custom)]
    pub(crate) cols_compact: Option<u16>,
    /// Lane count on `Breakpoint::Medium` (`768px..1024px`, defaults to `2`).
    #[new(skip)]
    #[get(skip)]
    #[prop(custom)]
    pub(crate) cols_medium: Option<u16>,
    /// Lane count on `Breakpoint::Expanded` (`>= 1024px`, defaults to `3`).
    #[new(skip)]
    #[get(skip)]
    #[prop(custom)]
    pub(crate) cols_expanded: Option<u16>,
    /// Uniform gap between lanes and stacked cards in logical pixels (`SPACE_MD` by default).
    #[new(skip)]
    #[get(skip)]
    #[prop(custom)]
    pub(crate) gap: Option<f32>,
    /// Ordered variable-height card node handles distributed across masonry lanes.
    #[new(skip)]
    pub(crate) children: Vec<NodeId>,
    /// Active theme token bundle.
    #[get(type(copy))]
    pub(crate) tokens: ThemeTokens,
    /// Optional style overrides merged onto the masonry container (`style! { ... }`).
    #[new(skip)]
    #[get(type(copy))]
    pub(crate) style: Option<Style>,
    /// Optional per-sub-part style overrides merged onto internal child nodes (`EuvPartStyles`).
    #[new(skip)]
    pub(crate) parts: EuvPartStyles,
}

/// Interactive draggable horizontal or vertical split pane with ratio clamping, hover/active gutter highlights, keyboard nudging, and double-click reset.
#[component]
#[derive(Clone, Data, Debug, New, Props)]
pub struct EuvSplitPane {
    /// Controlled reactive primary pane fraction in `[min_ratio, max_ratio]`.
    #[get(type(copy))]
    pub(crate) ratio: Signal<f32>,
    /// Minimum allowed primary pane fraction (`0.15` by default).
    #[new(skip)]
    #[get(skip)]
    #[prop(custom)]
    pub(crate) min_ratio: Option<f32>,
    /// Maximum allowed primary pane fraction (`0.85` by default).
    #[new(skip)]
    #[get(skip)]
    #[prop(custom)]
    pub(crate) max_ratio: Option<f32>,
    /// Default ratio restored on gutter double-click or `Home` key press (`0.5` by default).
    #[new(skip)]
    #[get(skip)]
    #[prop(custom)]
    pub(crate) default_ratio: Option<f32>,
    /// Split axis (`Horizontal` side-by-side or `Vertical` stacked).
    #[new(skip)]
    #[get(type(copy))]
    pub(crate) orientation: EuvSplitOrientation,
    /// Mounted primary pane node handle.
    #[get(type(copy))]
    pub(crate) first: NodeId,
    /// Mounted secondary pane node handle.
    #[get(type(copy))]
    pub(crate) second: NodeId,
    /// Active theme token bundle.
    #[get(type(copy))]
    pub(crate) tokens: ThemeTokens,
    /// Optional style overrides merged onto the split pane frame (`style! { ... }`).
    #[new(skip)]
    #[get(type(copy))]
    pub(crate) style: Option<Style>,
    /// Optional per-sub-part style overrides merged onto internal child nodes (`EuvPartStyles`).
    #[new(skip)]
    pub(crate) parts: EuvPartStyles,
}
