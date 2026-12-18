use super::*;

/// Configuration bundle describing a viewport-clamped topbar dropdown portal shell.
pub(crate) struct DocsDropdownPortalSpec {
    /// Overlay stack identifier for escape-key and dismissal coordination.
    pub(crate) overlay_name: &'static str,
    /// Accessibility label attached to the floating menu card.
    pub(crate) a11y_label: &'static str,
    /// Reactive dropdown open-state signal.
    pub(crate) open_sig: Signal<bool>,
    /// Reactive hovered option index signal cleared when the portal closes.
    pub(crate) hovered_idx: Signal<Option<usize>>,
    /// Candidate desktop and mobile trigger button node handles.
    pub(crate) triggers: Vec<NodeId>,
    /// Preferred floating menu width in logical pixels.
    pub(crate) menu_width: f32,
    /// Preferred floating menu maximum height in logical pixels before viewport clamping.
    pub(crate) desired_max_h: f32,
    /// Optional header control mounted above the scrollable option list.
    pub(crate) header_node: Option<NodeId>,
    /// Ordered mounted menu option row nodes placed inside the scroll container.
    pub(crate) item_nodes: Vec<NodeId>,
    /// Base theme tokens used for initial paint and live geometry resolution.
    pub(crate) tokens: ThemeTokens,
}

/// Layout and state specification for a shared collapsible documentation tree branch.
pub(crate) struct DocsTreeBranchSpec {
    /// Visible branch row title and accessibility label.
    pub(crate) title: String,
    /// Semantic accessibility role attached to the branch row.
    pub(crate) role: A11yRole,
    /// Reactive pointer hover state signal for the branch row.
    pub(crate) hovered_sig: Signal<bool>,
    /// Reactive branch expansion state signal.
    pub(crate) expanded_sig: Signal<bool>,
    /// Places the disclosure chevron before the label when `true`, or after it when `false`.
    pub(crate) chevron_before_label: bool,
    /// Square hit-target size in logical pixels for the disclosure chevron button.
    pub(crate) chevron_box_px: f32,
    /// Vertical gap in logical pixels between the row and its sibling branches.
    pub(crate) branch_gap_px: f32,
    /// Left padding in logical pixels applied before the nested vertical guide hairline.
    pub(crate) indent_left_px: f32,
    /// Optional leading decorative indicator node (such as the TOC active bar).
    pub(crate) leading_node: Option<NodeId>,
    /// Optional trailing decorative indicator node (such as the locked-page dot).
    pub(crate) trailing_node: Option<NodeId>,
    /// Optional mounted child list node; `None` indicates a leaf branch with no chevron.
    pub(crate) children_node: Option<NodeId>,
    /// Optional reactive route signal whose changes trigger a chevron repaint.
    pub(crate) chevron_dirty_route: Option<Signal<String>>,
    /// Base theme tokens used for border guide styling and chevron repaints.
    pub(crate) tokens: ThemeTokens,
}

/// Shared reactive state driving the showcase-parity `euv-docs` viewer across native desktop, headless, and WebAssembly targets.
#[derive(Clone, Data)]
pub struct DocsViewerState {
    /// Immutable documentation site data shared across routes.
    pub(crate) site: Rc<DocSite>,
    /// Reactive theme controller supporting all 17 `euv-ui` schemes and Light/Dark switching.
    pub(crate) theme: UiThemeState,
    /// Persistent `PageRetention::Freeze` router preserving scroll state per documentation page.
    pub(crate) router: EuvRouter,
    /// Active canonical route path signal.
    #[get(type(copy))]
    pub(crate) active_route: Signal<String>,
    /// Live sidebar search query signal.
    #[get(type(copy))]
    pub(crate) search_query: Signal<String>,
    /// Active table-of-contents heading anchor slug signal.
    #[get(type(copy))]
    pub(crate) active_toc_slug: Signal<String>,
    /// Quick-search command palette modal visibility signal.
    #[get(type(copy))]
    pub(crate) cmd_open: Signal<bool>,
    /// Quick-search command palette query signal.
    #[get(type(copy))]
    pub(crate) cmd_query: Signal<String>,
    /// Mobile catalog drawer visibility signal toggled by the bottom navigation `Catalog` tab.
    #[get(type(copy))]
    pub(crate) catalog_drawer_open: Signal<bool>,
    /// Topbar locale dropdown visibility signal.
    #[get(type(copy))]
    pub(crate) locale_menu_open: Signal<bool>,
    /// Topbar 17-scheme theme color dropdown visibility signal.
    #[get(type(copy))]
    pub(crate) scheme_menu_open: Signal<bool>,
    /// Most recently selected locale navigation href (recorded across all targets for deterministic verification).
    #[get(type(copy))]
    pub(crate) last_locale_href: Signal<String>,
    /// Most recently opened external or new-tab URL (recorded across all targets for deterministic verification).
    #[get(type(copy))]
    pub(crate) last_opened_url: Signal<String>,
    /// Unlocked directory/page password secrets entered by the user during this session.
    #[get(type(copy))]
    pub(crate) unlocked_passwords: Signal<Vec<String>>,
    /// Monotonic scroll tick signal pulsed whenever the active documentation viewport scrolls.
    #[get(type(copy))]
    pub(crate) scroll_tick: Signal<u64>,
    /// Optional heading anchor slug queued to scroll into view after initial layout or deep-link navigation.
    #[get(type(copy))]
    pub(crate) pending_anchor_scroll: Signal<Option<String>>,
    /// Optional persisted `(scroll_y, slug)` snapshot queued to restore after page refresh once layout completes.
    #[get(type(copy))]
    pub(crate) pending_scroll_restore: Signal<Option<(f32, Option<String>)>>,
    /// Click/restore TOC guard `(route, slug, scroll_y)` preventing ScrollSpy from overwriting a clicked or restored TOC heading until user scrolls.
    pub(crate) toc_click_lock: Rc<RefCell<Option<(String, String, f32)>>>,
    /// Registry mapping canonical routes to their mounted left-sidebar catalog row `NodeId` handles.
    pub(crate) catalog_row_nodes: Rc<RefCell<HashMap<String, NodeId>>>,
    /// Mounted left-sidebar catalog container handle for scrolling active items into view.
    pub(crate) sidebar_root: Rc<Cell<NodeId>>,
    /// Mounted router outlet container handle for hooking page scroll views and post-layout sync.
    pub(crate) outlet_root: Rc<Cell<NodeId>>,
    /// Deferred flag signaling that active sidebar scroll-into-view / anchor alignment must run once layout completes.
    pub(crate) pending_post_layout_sync: Rc<Cell<bool>>,
    /// Cached recursive filesystem catalog tree computed once from `site`.
    pub(crate) catalog_tree: Rc<Vec<DocCatalogNode>>,
    /// Precomputed O(1) lookup index mapping canonical route strings to indices into `site.pages`.
    pub(crate) route_index: Rc<HashMap<String, usize>>,
    /// Cached canonical depth-first ordered readable routes computed once from `catalog_tree`.
    pub(crate) ordered_routes_cache: Rc<Vec<String>>,
    /// Shared registry of outlet page `NodeKind::ScrollView` handles hooked to pulse `scroll_tick`.
    pub(crate) hooked_page_scrolls: Rc<RefCell<Vec<NodeId>>>,
    /// Last `(route, scroll_y, slug)` persisted to browser `sessionStorage` to throttle redundant writes.
    pub(crate) last_persisted_scroll: Rc<RefCell<(String, f32, String)>>,
    /// Loaded `/api/page-artifacts` catalog records rendered on `home: true` pages.
    #[get(type(copy))]
    pub(crate) catalog_items: Signal<Vec<DocsCatalogArtifact>>,
    /// Whether the `/api/page-artifacts` catalog request is currently loading.
    #[get(type(copy))]
    pub(crate) catalog_loading: Signal<bool>,
    /// Whether the latest `/api/page-artifacts` catalog request failed (enabling localized Retry).
    #[get(type(copy))]
    pub(crate) catalog_error: Signal<bool>,
    /// Guard preventing duplicate route registration on `router`.
    pub(crate) router_ready: Rc<Cell<bool>>,
}
