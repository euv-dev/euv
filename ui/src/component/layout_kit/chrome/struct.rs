use super::*;

/// Standardized horizontal toolbar with left, center, and right slots, responsive compact wrapping, and optional sticky surface chrome.
#[component]
#[derive(Clone, Data, Debug, New, Props)]
pub struct EuvToolbar {
    /// Leading (left-aligned) toolbar item nodes.
    #[new(skip)]
    pub(crate) left: Vec<NodeId>,
    /// Center-aligned toolbar item nodes.
    #[new(skip)]
    pub(crate) center: Vec<NodeId>,
    /// Trailing (right-aligned) toolbar item nodes.
    #[new(skip)]
    pub(crate) right: Vec<NodeId>,
    /// Renders an elevated card surface with hairline border when `true` (defaults to `true`).
    #[new(skip)]
    #[get(skip)]
    #[prop(custom)]
    pub(crate) surface: Option<bool>,
    /// Applies sticky chrome z-index and elevation shadow when `true`.
    #[new(skip)]
    #[get(type(copy))]
    pub(crate) sticky: bool,
    /// Gap between toolbar items in logical pixels (`SPACE_SM` by default).
    #[new(skip)]
    #[get(skip)]
    #[prop(custom)]
    pub(crate) gap: Option<f32>,
    /// Active theme token bundle.
    #[get(type(copy))]
    pub(crate) tokens: ThemeTokens,
    /// Optional style overrides merged onto the toolbar root (`style! { ... }`).
    #[new(skip)]
    #[get(type(copy))]
    pub(crate) style: Option<Style>,
    /// Optional per-sub-part style overrides merged onto internal child nodes (`EuvPartStyles`).
    #[new(skip)]
    pub(crate) parts: EuvPartStyles,
}

/// Standardized horizontal action and filter bar separating leading summary/filter controls from trailing primary actions.
#[component]
#[derive(Clone, Data, Debug, New, Props)]
pub struct EuvActionBar {
    /// Leading filter or metadata nodes.
    #[new(skip)]
    pub(crate) leading: Vec<NodeId>,
    /// Trailing action buttons or controls.
    #[new(skip)]
    pub(crate) trailing: Vec<NodeId>,
    /// Renders a subtle bordered surface background when `true` (defaults to `true`).
    #[new(skip)]
    #[get(skip)]
    #[prop(custom)]
    pub(crate) surface: Option<bool>,
    /// Inter-item gap in logical pixels (`SPACE_SM` by default).
    #[new(skip)]
    #[get(skip)]
    #[prop(custom)]
    pub(crate) gap: Option<f32>,
    /// Active theme token bundle.
    #[get(type(copy))]
    pub(crate) tokens: ThemeTokens,
    /// Optional style overrides merged onto the action bar root (`style! { ... }`).
    #[new(skip)]
    #[get(type(copy))]
    pub(crate) style: Option<Style>,
    /// Optional per-sub-part style overrides merged onto internal child nodes (`EuvPartStyles`).
    #[new(skip)]
    pub(crate) parts: EuvPartStyles,
}

/// Floating scroll-to-top button reacting to vertical scroll offset and jumping smoothly back to the top on activation.
#[component]
#[derive(Clone, Data, Debug, New, Props)]
pub struct EuvBackToTop {
    /// Reactive vertical scroll offset signal in logical pixels.
    #[get(type(copy))]
    pub(crate) scroll_offset: Signal<f32>,
    /// Optional target scroll container `NodeId` reset via `SceneTree::set_scroll_offset` on click.
    #[new(skip)]
    #[get(skip)]
    #[prop(custom)]
    pub(crate) target_scroll_node: Option<NodeId>,
    /// Scroll offset threshold in logical pixels above which the button becomes visible (`240.0` by default).
    #[new(skip)]
    #[get(skip)]
    #[prop(custom)]
    pub(crate) threshold_px: Option<f32>,
    /// Optional visible tooltip/button label text (`"Back to top"` when empty).
    #[new(skip)]
    pub(crate) label: String,
    /// Active theme token bundle.
    #[get(type(copy))]
    pub(crate) tokens: ThemeTokens,
    /// Optional style overrides merged onto the floating button (`style! { ... }`).
    #[new(skip)]
    #[get(type(copy))]
    pub(crate) style: Option<Style>,
    /// Optional per-sub-part style overrides merged onto internal child nodes (`EuvPartStyles`).
    #[new(skip)]
    pub(crate) parts: EuvPartStyles,
}

/// Single navigable section entry rendered inside `EuvAnchorNav`.
#[derive(Clone, Data, Debug, Eq, New, PartialEq)]
pub struct EuvAnchorItem {
    /// Unique section anchor identifier.
    pub(crate) id: String,
    /// Visible navigation link text.
    pub(crate) label: String,
    /// Optional indentation nesting depth (`0` = top-level section).
    #[new(skip)]
    #[get(type(copy))]
    pub(crate) depth: u8,
}

/// Active-section vertical anchor navigation rail with left accent indicator bar and click-to-jump callback.
#[component]
#[derive(Clone, CustomDebug, Data, New, Props)]
pub struct EuvAnchorNav {
    /// Ordered anchor items.
    pub(crate) items: Vec<EuvAnchorItem>,
    /// Reactive currently active anchor identifier signal.
    #[get(type(copy))]
    pub(crate) active_id: Signal<String>,
    /// Optional navigation header title (`"On This Page"` when empty).
    #[new(skip)]
    pub(crate) title: String,
    /// Optional callback invoked with the activated anchor identifier.
    #[new(skip)]
    #[debug(skip)]
    #[get(skip)]
    #[prop(custom)]
    pub(crate) on_select: Option<EuvAnchorSelectCallback>,
    /// Active theme token bundle.
    #[get(type(copy))]
    pub(crate) tokens: ThemeTokens,
    /// Optional style overrides merged onto the anchor navigation root (`style! { ... }`).
    #[new(skip)]
    #[get(type(copy))]
    pub(crate) style: Option<Style>,
    /// Optional per-sub-part style overrides merged onto internal child nodes (`EuvPartStyles`).
    #[new(skip)]
    pub(crate) parts: EuvPartStyles,
}

/// Offset-pinned container preserving sticky chrome elevation and pinned state reactivity without layout shift.
#[component]
#[derive(Clone, Data, Debug, New, Props)]
pub struct EuvAffix {
    /// Top pin threshold offset in logical pixels.
    #[new(skip)]
    #[get(type(copy))]
    pub(crate) offset_top: f32,
    /// Optional scroll offset signal observed to toggle pinned elevation state.
    #[new(skip)]
    #[get(skip)]
    #[prop(custom)]
    pub(crate) scroll_offset: Option<Signal<f32>>,
    /// Optional reactive output signal reflecting whether the affix container is currently pinned.
    #[new(skip)]
    #[get(skip)]
    #[prop(custom)]
    pub(crate) pinned: Option<Signal<bool>>,
    /// Layer stacking z-index applied while pinned (`Z_INDEX_CHROME` by default).
    #[new(skip)]
    #[get(skip)]
    #[prop(custom)]
    pub(crate) z_index: Option<i32>,
    /// Mounted child content node hosted inside the affix container.
    #[get(type(copy))]
    pub(crate) child: NodeId,
    /// Active theme token bundle.
    #[get(type(copy))]
    pub(crate) tokens: ThemeTokens,
    /// Optional style overrides merged onto the affix container (`style! { ... }`).
    #[new(skip)]
    #[get(type(copy))]
    pub(crate) style: Option<Style>,
    /// Optional per-sub-part style overrides merged onto internal child nodes (`EuvPartStyles`).
    #[new(skip)]
    pub(crate) parts: EuvPartStyles,
}

/// Non-interactive (`PointerEvents::None`) tiled diagonal canvas watermark overlay with configurable text, angle, opacity, spacing, and theme-aware alpha.
#[component]
#[derive(Clone, Data, Debug, New, Props)]
pub struct EuvWatermark {
    /// Repeating watermark label text.
    pub(crate) text: String,
    /// Diagonal slant angle in degrees (negative slants up-right; `-24.0` by default).
    #[new(skip)]
    #[get(skip)]
    #[prop(custom)]
    pub(crate) angle_deg: Option<f32>,
    /// Normalized watermark opacity in `[0.0, 1.0]` (`0.14` by default).
    #[new(skip)]
    #[get(skip)]
    #[prop(custom)]
    pub(crate) opacity: Option<f32>,
    /// Horizontal tile step in logical pixels (`180.0` by default).
    #[new(skip)]
    #[get(skip)]
    #[prop(custom)]
    pub(crate) spacing_x: Option<f32>,
    /// Vertical tile step in logical pixels (`110.0` by default).
    #[new(skip)]
    #[get(skip)]
    #[prop(custom)]
    pub(crate) spacing_y: Option<f32>,
    /// Watermark text font size in logical pixels (`14.0` by default).
    #[new(skip)]
    #[get(skip)]
    #[prop(custom)]
    pub(crate) font_size: Option<f32>,
    /// Active theme token bundle.
    #[get(type(copy))]
    pub(crate) tokens: ThemeTokens,
    /// Optional style overrides merged onto the watermark overlay canvas (`style! { ... }`).
    #[new(skip)]
    #[get(type(copy))]
    pub(crate) style: Option<Style>,
    /// Optional per-sub-part style overrides merged onto internal child nodes (`EuvPartStyles`).
    #[new(skip)]
    pub(crate) parts: EuvPartStyles,
}
