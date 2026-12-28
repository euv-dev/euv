use super::*;

/// Dual-mode responsive application shell (Desktop / PC `>= 960px`: full-width topbar + permanent left sidebar + zero bottom nav; Mobile `< 960px`: compact topbar + overlay drawer + mobile-only bottom nav).
#[component]
#[derive(Clone, CustomDebug, Data, New, Props)]
pub struct EuvAppShell {
    /// Application brand title shown in sidebar or mobile top bar.
    pub(crate) brand: String,
    /// Mounted sidebar navigation content node.
    #[get(type(copy))]
    pub(crate) sidebar: NodeId,
    /// Mounted main page content node.
    #[get(type(copy))]
    pub(crate) main_content: NodeId,
    /// Active theme tokens.
    #[get(type(copy))]
    pub(crate) tokens: ThemeTokens,
    /// Optional active route signal used to auto-close the mobile drawer on navigation.
    #[new(skip)]
    #[get(skip)]
    pub(crate) route_signal: Option<Signal<String>>,
    /// Optional action controls rendered on the right side of the persistent top header bar.
    #[new(skip)]
    #[get(skip)]
    #[prop(custom)]
    pub(crate) top_bar_actions: Option<NodeId>,
    /// Optional compact inline actions rendered beside the mobile header Menu button.
    #[new(skip)]
    #[get(skip)]
    #[prop(custom)]
    pub(crate) mobile_header_actions: Option<NodeId>,
    /// Optional footer widget rendered at the bottom of the navigation sidebar / mobile drawer.
    #[new(skip)]
    #[get(skip)]
    #[prop(custom)]
    pub(crate) sidebar_footer: Option<NodeId>,
    /// Optional live breadcrumb / page context label rendered in the desktop top header bar.
    #[new(skip)]
    #[get(skip)]
    #[prop(custom)]
    pub(crate) breadcrumb: Option<Signal<String>>,
    /// Optional interactive `(label, route)` breadcrumb trail rendered as clickable path links in the desktop top header bar.
    #[new(skip)]
    #[get(skip)]
    #[prop(custom)]
    pub(crate) breadcrumb_trail: Option<Signal<Vec<(String, String)>>>,
    /// Optional click callback invoked with the target route when a top-bar breadcrumb segment is clicked.
    #[new(skip)]
    #[debug(skip)]
    #[get(skip)]
    #[prop(custom)]
    pub(crate) on_breadcrumb_click: Option<ShellBreadcrumbClickHandler>,
    /// When `true`, suppresses the built-in mobile header hamburger menu button (for shells supplying their own drawer toggle in `mobile_header_actions`).
    #[new(skip)]
    #[get(type(copy))]
    #[prop(custom)]
    pub(crate) hide_mobile_menu_button: bool,
    /// Optional mobile bottom navigation bar displayed exclusively on Mobile (`< 960px`) and hidden with zero padding reservation on Desktop (`>= 960px`).
    #[new(skip)]
    #[get(skip)]
    #[prop(custom)]
    pub(crate) bottom_nav: Option<NodeId>,
    /// Ordered route paths cycled directly by horizontal left/right swipes across the viewport.
    #[new(skip)]
    #[prop(custom)]
    pub(crate) swipe_routes: Vec<String>,
    /// Optional reactive toggle enabling or disabling horizontal swipe route navigation live.
    #[new(skip)]
    #[get(skip)]
    #[prop(custom)]
    pub(crate) swipe_routes_enabled: Option<Signal<bool>>,
    /// Whether the top navigation bar renders a live real-time FPS telemetry pill.
    #[new(skip)]
    #[get(type(copy))]
    #[prop(custom)]
    pub(crate) show_fps: bool,
    /// Optional reactive toggle controlling visibility of the live FPS telemetry pill.
    #[new(skip)]
    #[get(skip)]
    #[prop(custom)]
    pub(crate) show_fps_signal: Option<Signal<bool>>,
    /// Optional reactive theme controller enabling zero-teardown in-place shell restyling.
    #[new(skip)]
    #[get(skip)]
    #[prop(custom)]
    pub(crate) theme: Option<UiThemeState>,
    /// Optional reactive per-page padding signal synchronized with an embedded `EuvRouterOutlet`.
    #[new(skip)]
    #[get(skip)]
    #[prop(custom)]
    pub(crate) page_padding: Option<Signal<Edges>>,
    /// Whether vertical scrolling auto-hides the top bar (and mobile bottom navigation bar) cleanly during scrolling.
    #[new(skip)]
    #[get(type(copy))]
    #[prop(custom)]
    pub(crate) auto_hide_chrome_on_scroll: bool,
    /// Optional reactive toggle enabling or disabling scroll-driven chrome auto-hide live.
    #[new(skip)]
    #[get(skip)]
    #[prop(custom)]
    pub(crate) auto_hide_chrome_signal: Option<Signal<bool>>,
    /// Optional reactive output signal synchronized with the shell's active scroll-driven chrome auto-hide state (`true` when mobile chrome is hidden).
    #[new(skip)]
    #[get(skip)]
    #[prop(custom)]
    pub(crate) chrome_hidden_signal: Option<Signal<bool>>,
    /// Optional external URL dispatched via `open_url` when clicking the brand header (default opens the mobile drawer on Mobile).
    #[new(skip)]
    #[get(skip)]
    #[prop(custom)]
    pub(crate) brand_url: Option<String>,
    /// Optional custom click handler overriding the top-left brand click action (default opens the mobile drawer on Mobile).
    #[new(skip)]
    #[debug(skip)]
    #[get(skip)]
    #[prop(custom)]
    pub(crate) on_brand_click: Option<ShellBrandClickHandler>,
    /// Optional explicit raster brand logo image rendered inside the topbar and drawer brand emblem badge.
    #[new(skip)]
    #[get(skip)]
    #[prop(custom)]
    pub(crate) brand_logo: Option<ImageBuffer>,
    /// Optional external reactive signal synchronizing the Mobile overlay drawer open state (`false` enforced on Desktop and Fullscreen).
    #[new(skip)]
    #[get(skip)]
    #[prop(custom)]
    pub(crate) drawer_open: Option<Signal<bool>>,
    /// Optional reactive output signal synchronized with the active `EuvShellLayoutMode` (`Desktop` >= 960px, `Mobile` < 960px).
    #[new(skip)]
    #[get(skip)]
    #[prop(custom)]
    pub(crate) layout_mode: Option<Signal<EuvShellLayoutMode>>,
    /// Optional reactive toggle controlling visibility of the permanent Desktop left sidebar and its divider (`true` by default when omitted).
    #[new(skip)]
    #[get(skip)]
    #[prop(custom)]
    pub(crate) sidebar_visible: Option<Signal<bool>>,
    /// Optional style overrides merged onto the resolved root component style (`style! { ... }`).
    #[new(skip)]
    #[get(type(copy))]
    pub(crate) style: Option<Style>,
    /// Optional per-sub-part style overrides merged onto internal child nodes (`EuvPartStyles`).
    #[new(skip)]
    pub(crate) parts: EuvPartStyles,
}

/// Hysteresis tracker driving Twitter/X-style top and bottom chrome auto-hide during vertical scrolling.
#[derive(Clone, Copy, Data, Debug, Default)]
pub(crate) struct ChromeScrollAutoHideState {
    /// Most recently observed active scroll container node handle.
    #[get(type(copy))]
    pub(crate) active_scroll_node: NodeId,
    /// Whether `last_scroll_y` has been seeded for `active_scroll_node`.
    #[get(type(copy))]
    pub(crate) has_sample: bool,
    /// Last observed vertical scroll offset in logical pixels.
    #[get(type(copy))]
    pub(crate) last_scroll_y: f32,
    /// Signed accumulated vertical scroll delta in the current uninterrupted direction.
    #[get(type(copy))]
    pub(crate) accum_delta_y: f32,
    /// Remaining downward scroll ticks suppressed after a viewport resize reveals chrome so leftover inertia does not immediately re-hide it.
    #[get(type(copy))]
    pub(crate) suppress_hide_ticks: u8,
}

/// Shared scroll observer state driving Twitter/X-style chrome auto-hide across direct and outlet scroll views.
#[derive(Clone, Getter, New)]
pub(crate) struct ChromeScrollObserver {
    /// Whether auto-hide is statically enabled for the owning shell.
    #[get(type(copy))]
    pub(crate) enabled: bool,
    /// Optional reactive auto-hide toggle overriding `enabled` live.
    #[get(type(copy))]
    pub(crate) auto_hide_signal: Option<Signal<bool>>,
    /// Shared scene handle for reading scroll offsets.
    pub(crate) scene: WeakSceneHandle,
    /// Shared hysteresis tracker state.
    pub(crate) state: Rc<Cell<ChromeScrollAutoHideState>>,
    /// Context-level immersive fullscreen signal.
    #[get(type(copy))]
    pub(crate) ctx_fs: Signal<bool>,
    /// Compact drawer open state signal.
    #[get(type(copy))]
    pub(crate) menu_open: Signal<bool>,
    /// Chrome hidden state signal updated on threshold crossings.
    #[get(type(copy))]
    pub(crate) chrome_hidden: Signal<bool>,
}

/// Shared scene nodes, signals, and policy handles enabling synchronous zero-delay chrome pre-reveal on route switches.
#[derive(Clone, Getter)]
pub(crate) struct ShellChromePreRevealTargets {
    /// Retained scene tree handle for synchronous chrome style updates.
    pub(crate) handle: SceneHandle,
    /// Host platform identity driving platform-aware chrome policy resolution.
    #[get(type(copy))]
    pub(crate) host_platform: PlatformKind,
    /// Reactive responsive breakpoint tier signal.
    #[get(type(copy))]
    pub(crate) bp_sig: Signal<Breakpoint>,
    /// Reactive logical viewport size signal.
    #[get(type(copy))]
    pub(crate) vp_sig: Signal<Size>,
    /// Reactive hardware safe-area insets signal.
    #[get(type(copy))]
    pub(crate) safe_sig: Signal<SafeAreaInsets>,
    /// Reactive soft-keyboard visibility signal.
    #[get(type(copy))]
    pub(crate) keyboard_vis_sig: Signal<bool>,
    /// Reactive UI fullscreen active flag signal.
    #[get(type(copy))]
    pub(crate) fs_active_sig: Signal<bool>,
    /// Context-level immersive fullscreen signal.
    #[get(type(copy))]
    pub(crate) ctx_fs_sig: Signal<bool>,
    /// Whether scroll-driven chrome auto-hide is statically enabled.
    #[get(type(copy))]
    pub(crate) auto_hide_enabled: bool,
    /// Optional reactive override controlling scroll-driven chrome auto-hide.
    #[get(type(copy))]
    pub(crate) auto_hide_chrome_signal: Option<Signal<bool>>,
    /// Shell chrome hidden state signal.
    #[get(type(copy))]
    pub(crate) chrome_hidden: Signal<bool>,
    /// Mobile overlay drawer open state signal.
    #[get(type(copy))]
    pub(crate) menu_open: Signal<bool>,
    /// Whether the shell has a bottom navigation component attached.
    #[get(type(copy))]
    pub(crate) has_bottom_nav: bool,
    /// Optional mounted bottom navigation child node handle.
    #[get(type(copy))]
    pub(crate) bottom_nav: Option<NodeId>,
    /// Overlay portal hosting the auto-hiding top chrome container.
    #[get(type(copy))]
    pub(crate) top_chrome_portal: NodeId,
    /// Mobile top header bar container node handle.
    #[get(type(copy))]
    pub(crate) top_bar_chrome: NodeId,
    /// Desktop top header bar container node handle.
    #[get(type(copy))]
    pub(crate) desktop_top_chrome: NodeId,
    /// Fixed bottom navigation dock host node handle.
    #[get(type(copy))]
    pub(crate) bottom_bar_host: NodeId,
    /// Main content column node handle controlling scroll propagation.
    #[get(type(copy))]
    pub(crate) content_column: NodeId,
    /// Whether `main_content` hosts a managed `EuvRouterOutlet`.
    #[get(type(copy))]
    pub(crate) has_managed_outlet: bool,
    /// Primary content or router outlet container node handle.
    #[get(type(copy))]
    pub(crate) main_content: NodeId,
    /// Fallback shell scroll container node handle.
    #[get(type(copy))]
    pub(crate) main_area: NodeId,
    /// Top divider thickness in logical pixels.
    #[get(type(copy))]
    pub(crate) div_h: f32,
    /// Inner padding applied to the floating bottom dock host surface.
    #[get(type(copy))]
    pub(crate) dock_host_pad: Edges,
    /// Fallback theme tokens resolved dynamically via `live_tokens_untracked`.
    #[get(type(copy))]
    pub(crate) tokens: ThemeTokens,
    /// Shared last-observed top bar hidden flag synchronized with the shell layout effect.
    pub(crate) prev_top_hidden: Rc<Cell<bool>>,
    /// Shared last-observed bottom dock hidden flag synchronized with the shell layout effect.
    pub(crate) prev_dock_hidden: Rc<Cell<bool>>,
    /// Shared scroll auto-hide hysteresis tracker cell.
    pub(crate) scroll_hide_state: Rc<Cell<ChromeScrollAutoHideState>>,
    /// Already-hooked outlet scroll container handles.
    pub(crate) hooked_scroll_nodes: Rc<RefCell<Vec<NodeId>>>,
    /// Shared scroll auto-hide observer instance.
    pub(crate) scroll_observer: ChromeScrollObserver,
}

/// Hairline horizontal or vertical structural divider.
#[component]
#[derive(Clone, Data, Debug, New, Props)]
pub struct EuvDivider {
    /// True for vertical divider; false for horizontal.
    #[get(type(copy))]
    #[prop(custom)]
    pub(crate) vertical: bool,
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

/// Zero-boilerplate standardized page wrapper combining `EuvHeader` and uniform vertical section spacing.
#[component]
#[derive(Clone, Data, Debug, New, Props)]
pub struct EuvPage {
    /// Page title text.
    pub(crate) title: String,
    /// Page subtitle description.
    pub(crate) subtitle: String,
    /// Active theme tokens.
    #[get(type(copy))]
    pub(crate) tokens: ThemeTokens,
    /// Optional style overrides merged onto the root page column (`None` renders full fluid width).
    #[new(skip)]
    #[get(type(copy))]
    #[prop(custom)]
    pub(crate) style: Option<Style>,
    /// Ordered section children rendered beneath the page header.
    #[new(skip)]
    pub(crate) sections: Vec<NodeId>,
    /// Optional per-sub-part style overrides merged onto internal child nodes (`EuvPartStyles`).
    #[new(skip)]
    pub(crate) parts: EuvPartStyles,
}

/// Standardized wrapping horizontal action bar aligning buttons and controls on one center baseline.
#[component]
#[derive(Clone, Data, Debug, Default, New, Props)]
pub struct EuvActionRow {
    /// Pre-mounted child controls inside the action row.
    #[new(skip)]
    pub(crate) children: Vec<NodeId>,
    /// Optional style overrides merged onto the resolved root component style (`style! { ... }`).
    #[new(skip)]
    #[get(type(copy))]
    pub(crate) style: Option<Style>,
    /// Optional per-sub-part style overrides merged onto internal child nodes (`EuvPartStyles`).
    #[new(skip)]
    pub(crate) parts: EuvPartStyles,
}

/// Responsive 1/2/3-column KPI stat grid synchronized with the active viewport breakpoint.
#[component]
#[derive(Clone, Data, Debug, Default, New, Props)]
pub struct EuvStatGrid {
    /// Pre-mounted stat card children.
    #[new(skip)]
    pub(crate) cards: Vec<NodeId>,
    /// Optional style overrides merged onto the resolved root component style (`style! { ... }`).
    #[new(skip)]
    #[get(type(copy))]
    pub(crate) style: Option<Style>,
    /// Optional per-sub-part style overrides merged onto internal child nodes (`EuvPartStyles`).
    #[new(skip)]
    pub(crate) parts: EuvPartStyles,
}
