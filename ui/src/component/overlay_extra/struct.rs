use super::*;

/// Side slide-over drawer portal controlled by `Signal<bool>`.
#[component]
#[derive(Clone, Data, New, Props)]
pub struct EuvDrawer {
    /// Reactive open state.
    #[get(type(copy))]
    pub(crate) open: Signal<bool>,
    /// Drawer header title.
    pub(crate) title: String,
    /// Mounted drawer body node.
    #[get(type(copy))]
    pub(crate) body: NodeId,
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

/// Bottom sheet portal ideal for iOS / Android / iPadOS action flows.
#[component]
#[derive(Clone, Data, New, Props)]
pub struct EuvSheet {
    /// Reactive open state.
    #[get(type(copy))]
    pub(crate) open: Signal<bool>,
    /// Sheet header title.
    pub(crate) title: String,
    /// Mounted sheet body node.
    #[get(type(copy))]
    pub(crate) body: NodeId,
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

/// Anchored popover surface toggled by `Signal<bool>`.
#[component]
#[derive(Clone, Data, New, Props)]
pub struct EuvPopover {
    /// Reactive open state.
    #[get(type(copy))]
    pub(crate) open: Signal<bool>,
    /// Trigger child node.
    #[get(type(copy))]
    pub(crate) trigger: NodeId,
    /// Popover content node.
    #[get(type(copy))]
    pub(crate) content: NodeId,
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

/// Compact floating tooltip label attached to a trigger node.
#[component]
#[derive(Clone, Data, New, Props)]
pub struct EuvTooltip {
    /// Tooltip help text.
    pub(crate) text: String,
    /// Trigger child node.
    #[get(type(copy))]
    pub(crate) trigger: NodeId,
    /// When `true`, keeps the tooltip permanently displayed instead of toggling on hover.
    #[new(skip)]
    #[get(type(copy))]
    #[prop(custom)]
    pub(crate) always_visible: bool,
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

/// Click-triggered dropdown action menu.
#[component]
#[derive(Clone, Data, New, Props)]
pub struct EuvDropdown {
    /// Trigger button label.
    pub(crate) label: String,
    /// Action item labels.
    pub(crate) items: Vec<String>,
    /// Optional controlled reactive open flag (creates internal state when omitted).
    #[new(skip)]
    #[get(skip)]
    #[prop(custom)]
    pub(crate) open: Option<Signal<bool>>,
    /// Optional controlled last-selected item index signal.
    #[new(skip)]
    #[get(skip)]
    pub(crate) last_selected: Option<Signal<Option<usize>>>,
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

/// Rich corner notification card with title, message, and semantic tone.
#[component]
#[derive(Clone, Data, New, Props)]
pub struct EuvNotification {
    /// Reactive visibility signal.
    #[get(type(copy))]
    pub(crate) visible: Signal<bool>,
    /// Notification heading.
    pub(crate) title: String,
    /// Notification detail message.
    pub(crate) message: String,
    /// Semantic tone (`Neutral` by default).
    #[new(skip)]
    #[get(type(copy))]
    #[prop(custom)]
    pub(crate) tone: EuvTone,
    /// Active theme tokens.
    #[get(type(copy))]
    pub(crate) tokens: ThemeTokens,
    /// Optional click handler invoked when the notification card is clicked.
    #[new(skip)]
    #[get(skip)]
    #[prop(custom)]
    pub(crate) on_click: Option<EventHandler>,
    /// Optional style overrides merged onto the resolved root component style (`style! { ... }`).
    #[new(skip)]
    #[get(type(copy))]
    pub(crate) style: Option<Style>,
    /// Optional per-sub-part style overrides merged onto internal child nodes (`EuvPartStyles`).
    #[new(skip)]
    pub(crate) parts: EuvPartStyles,
}

/// Full-surface loading indicator overlay with spinner and caption.
#[component]
#[derive(Clone, Data, New, Props)]
pub struct EuvLoading {
    /// Reactive active loading state.
    #[get(type(copy))]
    pub(crate) active: Signal<bool>,
    /// Status message.
    pub(crate) label: String,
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

/// Bottom half-sheet embedded WebView drawer controlled by reactive `open` and `url` signals.
#[component]
#[derive(Clone, Data, New, Props)]
pub struct EuvWebViewSheet {
    /// Reactive sheet open state.
    #[get(type(copy))]
    pub(crate) open: Signal<bool>,
    /// Reactive target URL loaded inside the half-sheet WebView.
    #[get(type(copy))]
    pub(crate) url: Signal<String>,
    /// Drawer header title.
    pub(crate) title: String,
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

/// Interactive external hyperlink component launching validated URLs in the system default browser.
#[component]
#[derive(Clone, Data, New, Props)]
pub struct EuvExternalLink {
    /// Visible hyperlink button/chip label.
    pub(crate) label: String,
    /// Validated destination `http://` or `https://` URL.
    pub(crate) url: String,
    /// Active theme tokens.
    #[get(type(copy))]
    pub(crate) tokens: ThemeTokens,
    /// Optional callback invoked with `(url, launched_ok)` after dispatching to the system browser.
    #[new(skip)]
    #[get(skip)]
    #[prop(custom)]
    pub(crate) on_open: Option<EuvExternalOpenCallback>,
    /// Optional style overrides merged onto the resolved root component style (`style! { ... }`).
    #[new(skip)]
    #[get(type(copy))]
    pub(crate) style: Option<Style>,
    /// Optional per-sub-part style overrides merged onto internal child nodes (`EuvPartStyles`).
    #[new(skip)]
    pub(crate) parts: EuvPartStyles,
}

/// Anchoring and viewport-clamping geometry descriptor for a floating top-layer portal popup.
#[derive(Clone, Copy, Data, Debug)]
pub(crate) struct FloatingPortalAnchor {
    /// Scene node handle of the trigger control anchoring the popup.
    #[get(type(copy))]
    pub(crate) trigger: NodeId,
    /// Scene node handle of the floating `NodeKind::Portal` popup panel.
    #[get(type(copy))]
    pub(crate) popup: NodeId,
    /// Optional scene node handle of the transparent click-outside backdrop portal.
    #[get(type(copy))]
    pub(crate) backdrop: Option<NodeId>,
    /// Whether the popup width aligns 1:1 to the trigger's screen width.
    #[get(type(copy))]
    pub(crate) match_trigger_width: bool,
    /// Optional positive maximum height cap in logical pixels (`0.0` leaves height unconstrained).
    #[get(type(copy))]
    pub(crate) max_height_cap: f32,
    /// Optional auxiliary node (such as a trigger disclosure chevron) repainted on open/close changes.
    #[get(type(copy))]
    pub(crate) extra_dirty: Option<NodeId>,
}

/// Geometry and presentation descriptor shared by `EuvDrawer` and `EuvSheet`.
#[derive(Clone, Copy, Debug)]
pub(crate) struct SlidingOverlaySpec {
    /// Overlay stack registration name.
    pub(crate) overlay_name: &'static str,
    /// When `true`, mounts a right-edge horizontal drawer; otherwise mounts a bottom sheet.
    pub(crate) is_horizontal: bool,
    /// Fraction of the viewport axis used for the resting panel extent.
    pub(crate) default_ratio: f32,
    /// Minimum resting panel extent in logical pixels.
    pub(crate) default_min: f32,
    /// Maximum resting panel extent in logical pixels.
    pub(crate) default_max: f32,
    /// Fraction of the viewport axis used for the expanded panel extent.
    pub(crate) expanded_ratio: f32,
    /// Minimum extra pixels added above the resting extent when expanded.
    pub(crate) expanded_min_delta: f32,
    /// Maximum expanded panel extent in logical pixels.
    pub(crate) expanded_max: f32,
}
