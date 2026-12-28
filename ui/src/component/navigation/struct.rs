use super::*;

/// Single sidebar navigation destination descriptor with optional category section header.
#[derive(Clone, Data, Debug, Eq, New, PartialEq)]
pub struct EuvNavItem {
    /// Route path identifier.
    pub(crate) path: String,
    /// Human-readable navigation label.
    pub(crate) label: String,
    /// Optional uppercase sidebar section heading (e.g. `"WORKSPACE"`, `"ENGINE & MEDIA"`).
    #[new(skip)]
    pub(crate) section: String,
}

/// Vertical sidebar navigation list highlighting the active route reactively.
#[component]
#[derive(Clone, Data, Debug, New, Props)]
pub struct EuvSidebarNav {
    /// Ordered navigation items.
    pub(crate) items: Vec<EuvNavItem>,
    /// Reactive current route signal.
    #[get(type(copy))]
    pub(crate) active_route: Signal<String>,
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

/// Horizontal tab bar switching active tab index reactively.
#[component]
#[derive(Clone, Data, Debug, New, Props)]
pub struct EuvTabs {
    /// Ordered tab labels.
    pub(crate) labels: Vec<String>,
    /// Reactive active tab index signal.
    #[get(type(copy))]
    pub(crate) active: Signal<usize>,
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

/// Twitter/X-style persistent bottom navigation bar highlighting the active route reactively.
#[component]
#[derive(Clone, Data, Debug, New, Props)]
pub struct EuvBottomNav {
    /// Ordered primary bottom-tab items (uses `section` as compact icon glyph when provided).
    pub(crate) items: Vec<EuvNavItem>,
    /// Reactive current route signal.
    #[get(type(copy))]
    pub(crate) active_route: Signal<String>,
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

/// Reactive tab node and visual-state cell bundle for `EuvBottomNav`.
pub(crate) struct BottomNavTabEntry {
    /// Zero-based tab index.
    pub(crate) tab_idx: usize,
    /// Hoverable inner pill column node.
    pub(crate) tab_col: NodeId,
    /// Vector icon canvas node.
    pub(crate) icon_canvas: NodeId,
    /// Tab caption text node.
    pub(crate) label_node: NodeId,
    /// Shared active-pill coverage flag read by the icon painter.
    pub(crate) under_cell: Rc<Cell<bool>>,
    /// Shared non-active hover flag read by the icon painter.
    pub(crate) hover_cell: Rc<Cell<bool>>,
}
