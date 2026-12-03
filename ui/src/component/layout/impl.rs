use super::*;

/// Breakpoint classification helpers for `EuvShellLayoutMode`.
impl EuvShellLayoutMode {
    /// Classifies a logical viewport width into `Desktop` (`>= 960px`) or `Mobile` (`< 960px`).
    ///
    /// # Arguments
    ///
    /// - `f32` - Logical viewport width in pixels.
    ///
    /// # Returns
    ///
    /// - `Self` - Matching `EuvShellLayoutMode`.
    #[must_use]
    pub fn from_viewport_width(width: f32) -> Self {
        if width.is_finite() && width >= DESKTOP_LAYOUT_BREAKPOINT {
            Self::Desktop
        } else {
            Self::Mobile
        }
    }

    /// Returns `true` when the layout mode is Desktop / PC (`>= 960px`).
    ///
    /// # Arguments
    ///
    /// - `Self` - Layout mode value.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` for `Desktop`.
    #[must_use]
    pub fn is_desktop(self) -> bool {
        self == Self::Desktop
    }

    /// Returns `true` when the layout mode is Mobile (`< 960px`).
    ///
    /// # Arguments
    ///
    /// - `Self` - Layout mode value.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` for `Mobile`.
    #[must_use]
    pub fn is_mobile(self) -> bool {
        self == Self::Mobile
    }
}

/// Hysteresis state machine helpers for `ChromeScrollAutoHideState`.
impl ChromeScrollAutoHideState {
    /// Seeds or resets hysteresis tracking for `node` at vertical offset `scroll_y`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable tracker state.
    /// - `NodeId` - Active scroll container node handle.
    /// - `f32` - Current vertical scroll offset in logical pixels.
    pub(crate) fn reset(&mut self, node: NodeId, scroll_y: f32) {
        self.set_active_scroll_node(node);
        self.set_has_sample(true);
        self.set_last_scroll_y(scroll_y.max(0.0));
        self.set_accum_delta_y(0.0);
        self.set_suppress_hide_ticks(0);
    }

    /// Clears scroll tracking and suppresses `ticks` subsequent downward coasting events after a resize reveal.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable tracker state.
    /// - `u8` - Number of downward inertia samples to absorb while re-anchoring.
    pub(crate) fn reset_with_suppression(&mut self, ticks: u8) {
        self.set_active_scroll_node(NodeId::default());
        self.set_has_sample(false);
        self.set_last_scroll_y(0.0);
        self.set_accum_delta_y(0.0);
        self.set_suppress_hide_ticks(ticks);
    }

    /// Processes a vertical scroll sample and returns `Some(next_hidden)` when chrome visibility should toggle.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable tracker state.
    /// - `NodeId` - Scrolled container node handle.
    /// - `f32` - Latest vertical scroll offset in logical pixels.
    /// - `f32` - Event vertical scroll delta in logical pixels.
    /// - `bool` - Current chrome hidden state.
    ///
    /// # Returns
    ///
    /// - `Option<bool>` - Desired next `chrome_hidden` state, or `None` when unchanged.
    #[must_use]
    pub(crate) fn on_scroll(
        &mut self,
        node: NodeId,
        scroll_y: f32,
        event_dy: f32,
        currently_hidden: bool,
    ) -> Option<bool> {
        let clamped_y: f32 = scroll_y.max(0.0);
        let dy: f32 = if self.get_active_scroll_node() != node || !self.get_has_sample() {
            self.set_active_scroll_node(node);
            self.set_has_sample(true);
            self.set_last_scroll_y(clamped_y);
            self.set_accum_delta_y(0.0);
            if event_dy.abs() > 0.5 && (clamped_y > 0.5 || event_dy < 0.0) {
                event_dy
            } else {
                0.0
            }
        } else {
            let prev_y: f32 = self.get_last_scroll_y();
            self.set_last_scroll_y(clamped_y);
            let raw_dy: f32 = clamped_y - prev_y;
            if raw_dy.abs() > 0.5 { raw_dy } else { 0.0 }
        };
        if clamped_y <= SHELL_AUTO_HIDE_TOP_REVEAL_Y {
            self.set_accum_delta_y(0.0);
            self.set_suppress_hide_ticks(0);
            return if currently_hidden && (dy < -0.5 || event_dy < -0.5) {
                Some(false)
            } else {
                None
            };
        }
        if dy.abs() <= 0.5 {
            return None;
        }
        if dy > 0.0 && self.get_suppress_hide_ticks() > 0 {
            self.set_suppress_hide_ticks(self.get_suppress_hide_ticks() - 1);
            self.set_accum_delta_y(0.0);
            return None;
        }
        if dy < 0.0 && self.get_suppress_hide_ticks() > 0 {
            self.set_suppress_hide_ticks(0);
        }
        let prev_acc: f32 = self.get_accum_delta_y();
        let next_acc: f32 = if (prev_acc > 0.0 && dy < 0.0) || (prev_acc < 0.0 && dy > 0.0) {
            dy
        } else {
            prev_acc + dy
        };
        self.set_accum_delta_y(next_acc);
        if !currently_hidden
            && clamped_y > SHELL_AUTO_HIDE_MIN_SCROLL_Y
            && next_acc > SHELL_AUTO_HIDE_DOWN_THRESHOLD
        {
            self.set_accum_delta_y(0.0);
            return Some(true);
        }
        if currently_hidden && next_acc < -SHELL_AUTO_HIDE_UP_THRESHOLD {
            self.set_accum_delta_y(0.0);
            return Some(false);
        }
        None
    }
}

/// Scroll observation helpers for `ChromeScrollObserver`.
impl ChromeScrollObserver {
    /// Returns whether scroll-driven chrome auto-hide is currently enabled (respecting reactive overrides).
    ///
    /// # Arguments
    ///
    /// - `&Self` - Shared scroll observer handle.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when scroll auto-hide is active.
    #[must_use]
    pub(crate) fn is_enabled(&self) -> bool {
        self.get_auto_hide_signal()
            .map_or(self.get_enabled(), |sig: Signal<bool>| sig.get_untracked())
    }

    /// Reveals hidden chrome when an upward scroll bubbles past a scroll view already resting at `scroll_y == 0`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Shared scroll observer handle.
    /// - `&UiEvent` - Dispatched scroll event payload.
    pub(crate) fn observe_unconsumed_up(&self, ev: &UiEvent) {
        if !self.is_enabled() || !self.get_chrome_hidden().get_untracked() {
            return;
        }
        if is_fullscreen_active()
            || self.get_ctx_fs().get_untracked()
            || self.get_menu_open().get_untracked()
            || EuvOverlayStack::active_count() > 0
        {
            return;
        }
        let event_dy: f32 = match ev.get_kind() {
            UiEventKind::Scroll(delta) => delta.get_y(),
            _ => 0.0,
        };
        if event_dy < -0.5 {
            self.get_state().set(ChromeScrollAutoHideState::default());
            let _: bool = self.get_chrome_hidden().set_if_changed(false);
        }
    }

    /// Processes a scroll event emitted by `scroll_node` and updates the shell's chrome visibility signal.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Shared scroll observer handle.
    /// - `NodeId` - Scrolled container node handle.
    /// - `&UiEvent` - Dispatched scroll event payload.
    pub(crate) fn observe(&self, scroll_node: NodeId, ev: &UiEvent) {
        if !self.is_enabled() {
            return;
        }
        if is_fullscreen_active()
            || self.get_ctx_fs().get_untracked()
            || self.get_menu_open().get_untracked()
            || EuvOverlayStack::active_count() > 0
        {
            return;
        }
        let event_dy: f32 = match ev.get_kind() {
            UiEventKind::Scroll(delta) => delta.get_y(),
            _ => 0.0,
        };
        let (visible, scroll_y): (bool, f32) = self.get_scene().with_read(
            |tree: &SceneTree| {
                tree.get_node(scroll_node)
                    .map(|n: &SceneNode| {
                        let vis: bool = n.get_alive()
                            && n.style_ref().get_layout().get_display() != Display::None;
                        (vis, n.get_layout_box().get_scroll_offset().get_y())
                    })
                    .unwrap_or((false, 0.0))
            },
            (false, 0.0),
        );
        if !visible {
            return;
        }
        let mut tracker: ChromeScrollAutoHideState = self.get_state().get();
        let next_opt: Option<bool> = tracker.on_scroll(
            scroll_node,
            scroll_y,
            event_dy,
            self.get_chrome_hidden().get_untracked(),
        );
        self.get_state().set(tracker);
        if let Some(next_hidden) = next_opt {
            let _: bool = self.get_chrome_hidden().set_if_changed(next_hidden);
        }
    }
}

/// Builder helpers for `EuvAppShell`.
impl EuvAppShell {
    /// Binds an active route signal so compact mobile navigation drawers auto-close on route change.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source app shell.
    /// - `Signal<String>` - Active route path signal.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated app shell.
    #[must_use]
    pub fn route(mut self, route_signal: Signal<String>) -> Self {
        self.set_route_signal(Some(route_signal));
        self
    }

    /// Attaches global header actions (e.g. Command Palette button, Theme Toggle) to the persistent top chrome bar.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source app shell.
    /// - `NodeId` - Mounted header actions row node.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated app shell.
    #[must_use]
    pub fn top_bar_actions(mut self, actions: NodeId) -> Self {
        self.set_top_bar_actions(Some(actions));
        self
    }

    /// Attaches compact inline actions rendered beside the mobile header `Menu` button.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source app shell.
    /// - `NodeId` - Mounted compact actions node.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated app shell.
    #[must_use]
    pub fn mobile_header_actions(mut self, actions: NodeId) -> Self {
        self.set_mobile_header_actions(Some(actions));
        self
    }

    /// Attaches a footer widget (e.g. theme/DPI indicator) pinned below the sidebar navigation list.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source app shell.
    /// - `NodeId` - Mounted sidebar footer node.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated app shell.
    #[must_use]
    pub fn sidebar_footer(mut self, footer: NodeId) -> Self {
        self.set_sidebar_footer(Some(footer));
        self
    }

    /// Binds a reactive breadcrumb string displayed in the persistent desktop/tablet top header bar.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source app shell.
    /// - `Signal<String>` - Reactive breadcrumb text signal.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated app shell.
    #[must_use]
    pub fn breadcrumb(mut self, breadcrumb: Signal<String>) -> Self {
        self.set_breadcrumb(Some(breadcrumb));
        self
    }

    /// Attaches a mobile bottom navigation bar displayed exclusively on Mobile (`< 960px`) and hidden with zero bottom reservation on Desktop (`>= 960px`).
    ///
    /// # Arguments
    ///
    /// - `Self` - Source app shell.
    /// - `NodeId` - Mounted bottom navigation bar node (typically `EuvBottomNav`).
    ///
    /// # Returns
    ///
    /// - `Self` - Updated app shell.
    #[must_use]
    pub fn bottom_nav(mut self, bottom_bar: NodeId) -> Self {
        self.set_bottom_nav(Some(bottom_bar));
        self
    }

    /// Configures ordered route paths navigated directly via horizontal left/right viewport swipes.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source app shell.
    /// - `Vec<String>` - Ordered route path list.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated app shell.
    #[must_use]
    pub fn swipe_routes(mut self, routes: Vec<String>) -> Self {
        self.set_swipe_routes(routes);
        self
    }

    /// Enables or disables the live real-time FPS telemetry badge in the top navigation bar.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source app shell.
    /// - `bool` - Whether the live FPS badge is displayed.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated app shell.
    #[must_use]
    pub fn show_fps(mut self, show: bool) -> Self {
        self.set_show_fps(show);
        self
    }

    /// Connects a reactive `UiThemeState` so toggling Light/Dark or switching schemes updates shell chrome in-place without tearing down mounted pages.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source app shell.
    /// - `UiThemeState` - Reactive theme controller.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated app shell.
    #[must_use]
    pub fn theme(mut self, theme: UiThemeState) -> Self {
        self.set_theme(Some(theme));
        self
    }

    /// Connects a shared reactive `Signal<Edges>` updated with the shell's responsive page padding (including safe area and bottom-nav clearance).
    ///
    /// # Arguments
    ///
    /// - `Self` - Source app shell.
    /// - `Signal<Edges>` - Shared page padding signal consumed by `EuvRouterOutlet::with_page_padding`.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated app shell.
    #[must_use]
    pub fn page_padding(mut self, padding: Signal<Edges>) -> Self {
        self.set_page_padding(Some(padding));
        self
    }

    /// Enables or disables Twitter/X-style animated auto-hide and reveal of the top bar and bottom navigation bar during vertical scrolling.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source app shell.
    /// - `bool` - `true` to hide chrome when scrolling down and reveal on upward scroll.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated app shell.
    #[must_use]
    pub fn auto_hide_chrome_on_scroll(mut self, enabled: bool) -> Self {
        self.set_auto_hide_chrome_on_scroll(enabled);
        self
    }

    /// Binds a reactive signal that enables or disables scroll-driven top/bottom chrome auto-hide live.
    ///
    /// Setting the signal to `false` immediately restores hidden chrome; setting it to `true` activates scroll hiding.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source app shell.
    /// - `Signal<bool>` - Reactive chrome auto-hide toggle.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated app shell.
    #[must_use]
    pub fn auto_hide_chrome_signal(mut self, enabled: Signal<bool>) -> Self {
        self.set_auto_hide_chrome_signal(Some(enabled));
        self
    }

    /// Binds a reactive signal that toggles visibility of the live FPS telemetry pill in the top navigation bar.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source app shell.
    /// - `Signal<bool>` - Reactive FPS pill visibility signal.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated app shell.
    #[must_use]
    pub fn show_fps_signal(mut self, show: Signal<bool>) -> Self {
        self.set_show_fps_signal(Some(show));
        self
    }

    /// Binds a reactive signal that enables or disables horizontal swipe route navigation live.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source app shell.
    /// - `Signal<bool>` - Reactive horizontal swipe navigation toggle.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated app shell.
    #[must_use]
    pub fn swipe_routes_enabled(mut self, enabled: Signal<bool>) -> Self {
        self.set_swipe_routes_enabled(Some(enabled));
        self
    }

    /// Sets an explicit external URL opened via `open_url` when clicking the brand header (by default clicking the brand opens the left sidebar drawer).
    ///
    /// # Arguments
    ///
    /// - `Self` - Source app shell.
    /// - `impl Into<String>` - Target URL string.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated app shell.
    #[must_use]
    pub fn brand_url(mut self, url: impl Into<String>) -> Self {
        self.set_brand_url(Some(url.into()));
        self
    }

    /// Registers an explicit click handler overriding the default brand click action (by default clicking the brand opens the mobile drawer on Mobile).
    ///
    /// # Arguments
    ///
    /// - `Self` - Source app shell.
    /// - `F` - Click callback invoked when the brand emblem or title is clicked.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated app shell.
    #[must_use]
    pub fn on_brand_click<F>(mut self, handler: F) -> Self
    where
        F: Fn(&UiEvent) + 'static,
    {
        self.set_on_brand_click(Some(Rc::new(handler)));
        self
    }

    /// Sets an explicit raster logo image rendered inside the topbar and drawer brand badge instead of a fallback text initial.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source app shell.
    /// - `ImageBuffer` - Raster brand logo image buffer (for example `euv_brand_logo_image()`).
    ///
    /// # Returns
    ///
    /// - `Self` - Updated app shell.
    #[must_use]
    pub fn brand_logo(mut self, logo: ImageBuffer) -> Self {
        self.set_brand_logo(Some(logo));
        self
    }

    /// Binds an external reactive signal controlling and observing the Mobile overlay drawer open state.
    ///
    /// Entering Desktop (`>= 960px`) or Fullscreen automatically resets the signal to `false`.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source app shell.
    /// - `Signal<bool>` - Reactive Mobile drawer open-state signal.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated app shell.
    #[must_use]
    pub fn drawer_open(mut self, open: Signal<bool>) -> Self {
        self.set_drawer_open(Some(open));
        self
    }

    /// Binds a reactive output signal synchronized with the shell's active `EuvShellLayoutMode` (`Desktop` >= 960px, `Mobile` < 960px).
    ///
    /// # Arguments
    ///
    /// - `Self` - Source app shell.
    /// - `Signal<EuvShellLayoutMode>` - Reactive layout mode signal.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated app shell.
    #[must_use]
    pub fn layout_mode(mut self, mode: Signal<EuvShellLayoutMode>) -> Self {
        self.set_layout_mode(Some(mode));
        self
    }

    /// Applies either frameless safe-area rail presentation (zero border, background, shadow, and host padding) or the canonical floating bottom capsule surface onto `bottom_bar_host`.
    ///
    /// # Arguments
    ///
    /// - `&mut Style` - Target `bottom_bar_host` mutable style.
    /// - `bool` - When `true`, renders borderless directly on the hardware safe-area surface.
    /// - `Edges` - Framed floating capsule host padding.
    /// - `ThemeTokens` - Active design tokens.
    fn apply_dock_host_surface(
        st: &mut Style,
        frameless: bool,
        dock_host_pad: Edges,
        tok: ThemeTokens,
    ) {
        if frameless {
            st.get_mut_layout().set_padding(Edges::all(0.0));
            st.get_mut_paint()
                .set_background(None)
                .set_border(Border::new(0.0, COLOR_TRANSPARENT))
                .set_radius(CornerRadius::all(0.0))
                .set_shadow(None);
        } else {
            let live_p: ThemePalette = tok.get_palette();
            let live_g: ThemeGeometry = tok.get_geometry();
            st.get_mut_layout().set_padding(dock_host_pad);
            st.get_mut_paint()
                .set_background(Some(
                    live_p.get_card().with_alpha(SHELL_BOTTOM_NAV_BG_ALPHA),
                ))
                .set_border(Border::new(live_g.get_border_width(), live_p.get_border()))
                .set_radius(CornerRadius::all(live_g.get_radius_lg()))
                .set_shadow(Some(live_g.get_shadow_lg()));
        }
    }

    /// Synchronizes a mobile or desktop top chrome bar container inside its active host (`top_chrome_inflow_slot` or `top_chrome_portal`) for smooth zero-jump slide transitions.
    ///
    /// # Arguments
    ///
    /// - `&mut SceneTree` - Mutable retained scene tree.
    /// - `NodeId` - Top chrome container node (`top_bar_chrome` or `desktop_top_chrome`).
    /// - `bool` - Whether this chrome container is active in the current breakpoint and fullscreen state.
    /// - `bool` - Whether the chrome bar is currently hidden.
    /// - `bool` - Whether `hidden` toggled during this frame and should animate smoothly.
    /// - `f32` - Total vertical slide distance in logical pixels (`bar_h + divider_h`).
    fn sync_top_chrome_bar(
        tree: &mut SceneTree,
        chrome_node: NodeId,
        active: bool,
        hidden: bool,
        toggled: bool,
        slide_h: f32,
    ) {
        let dirty_l: u16 = DIRTY_LAYOUT | DIRTY_SUBTREE_LAYOUT;
        let mask_all: u16 = dirty_l | DIRTY_PAINT;
        if !active {
            tree.cancel_subtree_transitions(chrome_node);
            if let Some(n) = tree.get_node_mut(chrome_node) {
                let st: &mut Style = n.get_mut_style();
                st.get_mut_layout()
                    .set_display(Display::None)
                    .set_position(Position::Relative)
                    .set_top(None)
                    .set_left(None)
                    .set_right(None);
                st.get_mut_paint()
                    .set_pointer_events(PointerEvents::None)
                    .set_opacity(1.0)
                    .set_transform(Transform2D::default());
            }
            tree.mark_dirty(chrome_node, mask_all);
            return;
        }
        if hidden {
            if toggled {
                tree.cancel_subtree_transitions(chrome_node);
                if let Some(n) = tree.get_node_mut(chrome_node) {
                    let st: &mut Style = n.get_mut_style();
                    st.get_mut_layout()
                        .set_display(Display::Flex)
                        .set_position(Position::Relative)
                        .set_top(None)
                        .set_left(None)
                        .set_right(None)
                        .set_z_index(Z_INDEX_CHROME);
                    st.get_mut_paint()
                        .set_pointer_events(PointerEvents::None)
                        .set_opacity(1.0)
                        .set_transform(Transform2D::default());
                }
                tree.mark_dirty(chrome_node, mask_all);
                tree.start_transition(
                    NodeTransition::slide_fade(
                        chrome_node,
                        Point::new(0.0, 0.0),
                        Point::new(0.0, -slide_h),
                        1.0,
                        0.0,
                        motion_duration(MOTION_EMPHASIZED_SECS),
                        true,
                    )
                    .with_easing(MOTION_EASE_EXIT),
                );
            } else {
                tree.cancel_subtree_transitions(chrome_node);
                if let Some(n) = tree.get_node_mut(chrome_node) {
                    let st: &mut Style = n.get_mut_style();
                    st.get_mut_layout()
                        .set_display(Display::None)
                        .set_position(Position::Relative)
                        .set_top(None)
                        .set_left(None)
                        .set_right(None)
                        .set_z_index(Z_INDEX_CHROME);
                    st.get_mut_paint()
                        .set_pointer_events(PointerEvents::None)
                        .set_opacity(0.0)
                        .set_transform(Transform2D::new(0.0, -slide_h, 1.0, 1.0, 0.0));
                }
                tree.mark_dirty(chrome_node, mask_all);
            }
            return;
        }
        tree.cancel_subtree_transitions(chrome_node);
        if let Some(n) = tree.get_node_mut(chrome_node) {
            let st: &mut Style = n.get_mut_style();
            st.get_mut_layout()
                .set_display(Display::Flex)
                .set_position(Position::Relative)
                .set_top(None)
                .set_left(None)
                .set_right(None)
                .set_z_index(Z_INDEX_CHROME);
            st.get_mut_paint()
                .set_pointer_events(PointerEvents::Auto)
                .set_opacity(if toggled { 0.0 } else { 1.0 })
                .set_transform(if toggled {
                    Transform2D::new(0.0, -slide_h, 1.0, 1.0, 0.0)
                } else {
                    Transform2D::default()
                });
        }
        tree.mark_dirty(chrome_node, mask_all);
        if toggled {
            tree.start_transition(
                NodeTransition::slide_fade(
                    chrome_node,
                    Point::new(0.0, -slide_h),
                    Point::new(0.0, 0.0),
                    0.0,
                    1.0,
                    motion_duration(MOTION_EMPHASIZED_SECS),
                    false,
                )
                .with_easing(MOTION_EASE_ENTER),
            );
        }
    }

    /// Marks every alive descendant `Canvas` node under `root_id` dirty for paint so vector icons repaint immediately after a theme change.
    ///
    /// # Arguments
    ///
    /// - `&mut SceneTree` - Mutable retained scene tree.
    /// - `NodeId` - Subtree root node handle.
    fn mark_descendant_canvases_dirty(tree: &mut SceneTree, root_id: NodeId) {
        let mut stack: Vec<NodeId> = vec![root_id];
        while let Some(nid) = stack.pop() {
            let is_canvas: bool = match tree.get_node(nid) {
                Some(n) if n.get_alive() => matches!(n.get_kind(), NodeKind::Canvas(_)),
                _ => continue,
            };
            stack.extend(tree.children_iter(nid));
            if is_canvas {
                tree.mark_dirty(nid, DIRTY_PAINT);
            }
        }
    }

    /// Hooks every direct `ScrollView` child under a managed outlet `main_content` into the shell's scroll auto-hide observer without replacing existing handlers.
    ///
    /// # Arguments
    ///
    /// - `&SceneHandle` - Shared scene handle.
    /// - `NodeId` - Managed router outlet host node handle.
    /// - `&Rc<RefCell<Vec<NodeId>>>` - Deduplication registry of already-hooked scroll wrappers.
    /// - `&ChromeScrollObserver` - Shared scroll observer handle.
    fn attach_outlet_scroll_observers(
        scene: &SceneHandle,
        outlet_host: NodeId,
        hooked: &Rc<RefCell<Vec<NodeId>>>,
        observer: &ChromeScrollObserver,
    ) {
        let needs_hook: bool = scene.with_read(
            |tree: &SceneTree| {
                let Ok(list) = hooked.try_borrow() else {
                    return false;
                };
                tree.children_iter(outlet_host).any(|kid: NodeId| {
                    !list.contains(&kid)
                        && tree.get_node(kid).is_some_and(|n: &SceneNode| {
                            matches!(n.get_kind(), NodeKind::ScrollView)
                        })
                })
            },
            false,
        );
        if !needs_hook {
            return;
        }
        scene.with_write(
            |tree: &mut SceneTree| {
                let kids: Vec<NodeId> = tree.children_vec(outlet_host);
                for kid in kids.into_iter() {
                    let already_hooked: bool = hooked
                        .try_borrow()
                        .ok()
                        .map(|list: Ref<'_, Vec<NodeId>>| list.contains(&kid))
                        .unwrap_or(false);
                    if already_hooked {
                        continue;
                    }
                    let is_scroll: bool = tree
                        .get_node(kid)
                        .map(|n: &SceneNode| matches!(n.get_kind(), NodeKind::ScrollView))
                        .unwrap_or(false);
                    if !is_scroll {
                        continue;
                    }
                    if let Some(wn) = tree.get_node_mut(kid) {
                        let prev_handler: Option<UiEventHandler> = wn
                            .get_handlers()
                            .handler_for(&UiEventKind::Scroll(Point::default()));
                        let obs_c: ChromeScrollObserver = observer.clone();
                        let wrapped: UiEventHandler = Rc::new(RefCell::new(move |ev: &UiEvent| {
                            if let Some(prev) = prev_handler.as_ref()
                                && let Ok(mut f) = prev.try_borrow_mut()
                            {
                                f(ev);
                            }
                            obs_c.observe(kid, ev);
                        }));
                        wn.get_mut_handlers().set_on_scroll(Some(wrapped));
                        if let Ok(mut list) = hooked.try_borrow_mut() {
                            list.push(kid);
                        }
                    }
                }
            },
            (),
        );
    }

    /// Draws the official `Euv Studio` brand logo decoded from `https://devhub.vip/pages/docs/img/euv.png`.
    ///
    /// # Arguments
    ///
    /// - `Rect` - Emblem canvas bounds in logical pixels.
    /// - `&mut DisplayList` - Target display list.
    fn draw_euv_brand_emblem(bounds: Rect, dl: &mut DisplayList) {
        let x: f32 = bounds.get_x();
        let y: f32 = bounds.get_y();
        let w: f32 = bounds.get_width().max(1.0);
        let h: f32 = bounds.get_height().max(1.0);
        let s: f32 = w.min(h);
        let rect: Rect = Rect::new(x + (w - s) * 0.5, y + (h - s) * 0.5, s, s);
        dl.push(DrawCommand::Image {
            rect,
            buffer: euv_brand_logo_image(),
            radius: CornerRadius::default(),
        });
    }

    /// Mounts the unified brand emblem (`NodeKind::Image` when explicit `custom_logo` is provided, canonical Euv emblem, or a theme-synced initial badge) shared across top navbar, desktop sidebar, and mobile drawer.
    ///
    /// # Arguments
    ///
    /// - `&str` - Single-character brand initial text.
    /// - `Option<&ImageBuffer>` - Optional explicit raster brand logo image override.
    /// - `ThemeTokens` - Active design tokens.
    /// - `Option<&str>` - Optional interactive accessibility label when mounted as a button emblem in the top navbar.
    ///
    /// # Returns
    ///
    /// - `(NodeId, Option<NodeId>)` - Mounted brand logo badge root handle and optional fallback initial text node.
    fn mount_brand_logo(
        brand_initial: &str,
        custom_logo: Option<&ImageBuffer>,
        tokens: ThemeTokens,
        interactive_a11y: Option<&str>,
    ) -> (NodeId, Option<NodeId>) {
        let p: ThemePalette = tokens.get_palette();
        let g: ThemeGeometry = tokens.get_geometry();
        let badge_r: f32 = g.get_radius_md();
        let primary: SurfaceColors = p.surface(SurfaceRole::Primary);
        let is_euv_mark: bool = brand_initial.eq_ignore_ascii_case(SHELL_DEFAULT_INITIAL);
        let initial_owned: String = brand_initial.to_string();
        if let Some(a11y_lbl) = interactive_a11y {
            let lbl_owned: String = a11y_lbl.to_string();
            if let Some(logo_buf) = custom_logo.cloned() {
                let badge: NodeId = view! {
                    row {
                        style: {
                            width: Length::Px(SHELL_BRAND_BADGE_SIZE)
                            height: Length::Px(SHELL_BRAND_BADGE_SIZE)
                            flex_shrink: 0.0
                            radius: badge_r
                            background: p.get_background()
                            border: (g.get_border_width(), p.get_border())
                            justify: JustifyContent::Center
                            align: AlignItems::Center
                            overflow: Overflow::Hidden
                            cursor: CursorIcon::Pointer
                        }
                        role: A11yRole::Button
                        a11y_label: lbl_owned
                        image {
                            source: logo_buf
                            style: {
                                width: Length::Px(SHELL_BRAND_BADGE_SIZE)
                                height: Length::Px(SHELL_BRAND_BADGE_SIZE)
                            }
                        }
                    }
                };
                (badge, None)
            } else if is_euv_mark {
                let paint_emblem = move |bounds: Rect, dl: &mut DisplayList| {
                    Self::draw_euv_brand_emblem(bounds, dl);
                };
                let badge: NodeId = view! {
                    row {
                        style: {
                            width: Length::Px(SHELL_BRAND_BADGE_SIZE)
                            height: Length::Px(SHELL_BRAND_BADGE_SIZE)
                            flex_shrink: 0.0
                            radius: badge_r
                            background: p.get_background()
                            border: (g.get_border_width(), p.get_border())
                            justify: JustifyContent::Center
                            align: AlignItems::Center
                            overflow: Overflow::Hidden
                            cursor: CursorIcon::Pointer
                        }
                        role: A11yRole::Button
                        a11y_label: lbl_owned
                        canvas {
                            style: {
                                width: Length::Px(SHELL_BRAND_BADGE_SIZE)
                                height: Length::Px(SHELL_BRAND_BADGE_SIZE)
                            }
                            caching: CanvasCaching::RetainedStatic
                            painter: paint_emblem
                        }
                    }
                };
                (badge, None)
            } else {
                let mut txt_id: NodeId = NodeId::default();
                let badge: NodeId = view! {
                    row {
                        style: {
                            width: Length::Px(SHELL_BRAND_BADGE_SIZE)
                            height: Length::Px(SHELL_BRAND_BADGE_SIZE)
                            flex_shrink: 0.0
                            radius: badge_r
                            background: primary.get_bg()
                            border: (g.get_border_width(), primary.get_border())
                            overflow: Overflow::Hidden
                            justify: JustifyContent::Center
                            align: AlignItems::Center
                            cursor: CursorIcon::Pointer
                        }
                        role: A11yRole::Button
                        a11y_label: lbl_owned
                        text {
                            node_ref: txt_id
                            style: {
                                font_size: 13.0
                                font_weight: FontWeight::Bold
                                color: primary.get_fg()
                                text_align: TextAlign::Center
                                text_overflow: TextOverflow::Clip
                            }
                            { initial_owned }
                        }
                    }
                };
                (badge, Some(txt_id))
            }
        } else if let Some(logo_buf) = custom_logo.cloned() {
            let badge: NodeId = view! {
                row {
                    style: {
                        width: Length::Px(SHELL_BRAND_BADGE_SIZE)
                        height: Length::Px(SHELL_BRAND_BADGE_SIZE)
                        flex_shrink: 0.0
                        radius: badge_r
                        background: p.get_background()
                        border: (g.get_border_width(), p.get_border())
                        justify: JustifyContent::Center
                        align: AlignItems::Center
                        overflow: Overflow::Hidden
                    }
                    role: A11yRole::Group
                    a11y_label: SHELL_BRAND_A11Y_LABEL.to_string()
                    image {
                        source: logo_buf
                        style: {
                            width: Length::Px(SHELL_BRAND_BADGE_SIZE)
                            height: Length::Px(SHELL_BRAND_BADGE_SIZE)
                        }
                    }
                }
            };
            (badge, None)
        } else if is_euv_mark {
            let paint_emblem = move |bounds: Rect, dl: &mut DisplayList| {
                Self::draw_euv_brand_emblem(bounds, dl);
            };
            let badge: NodeId = view! {
                row {
                    style: {
                        width: Length::Px(SHELL_BRAND_BADGE_SIZE)
                        height: Length::Px(SHELL_BRAND_BADGE_SIZE)
                        flex_shrink: 0.0
                        radius: badge_r
                        background: p.get_background()
                        border: (g.get_border_width(), p.get_border())
                        justify: JustifyContent::Center
                        align: AlignItems::Center
                        overflow: Overflow::Hidden
                    }
                    role: A11yRole::Group
                    a11y_label: SHELL_BRAND_A11Y_LABEL.to_string()
                    canvas {
                        style: {
                            width: Length::Px(SHELL_BRAND_BADGE_SIZE)
                            height: Length::Px(SHELL_BRAND_BADGE_SIZE)
                        }
                        caching: CanvasCaching::RetainedStatic
                        painter: paint_emblem
                    }
                }
            };
            (badge, None)
        } else {
            let mut txt_id: NodeId = NodeId::default();
            let badge: NodeId = view! {
                row {
                    style: {
                        width: Length::Px(SHELL_BRAND_BADGE_SIZE)
                        height: Length::Px(SHELL_BRAND_BADGE_SIZE)
                        flex_shrink: 0.0
                        radius: badge_r
                        background: primary.get_bg()
                        border: (g.get_border_width(), primary.get_border())
                        overflow: Overflow::Hidden
                        justify: JustifyContent::Center
                        align: AlignItems::Center
                    }
                    role: A11yRole::Group
                    a11y_label: SHELL_BRAND_A11Y_LABEL.to_string()
                    text {
                        node_ref: txt_id
                        style: {
                            font_size: 13.0
                            font_weight: FontWeight::Bold
                            color: primary.get_fg()
                            text_align: TextAlign::Center
                            text_overflow: TextOverflow::Clip
                        }
                        { initial_owned }
                    }
                }
            };
            (badge, Some(txt_id))
        }
    }
}

/// Declarative `#[component]` implementation for `EuvAppShell`.
#[component]
/// Inherent implementation of [`EuvAppShell`].
impl EuvAppShell {
    /// Renders `EuvAppShell` into the ambient framework-managed `Context`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Component descriptor reference.
    ///
    /// # Returns
    ///
    /// - `NodeId` - Mounted root scene node handle.
    fn render(&self) -> NodeId {
        let mut ctx: Context = current_context();
        bind_fullscreen_context(&ctx);
        let tokens: ThemeTokens = self.get_tokens();
        let bp_sig: Signal<Breakpoint> = ctx.get_breakpoint();
        let vp_sig: Signal<Size> = ctx.get_viewport_size();
        let safe_sig: Signal<SafeAreaInsets> = ctx.get_safe_area();
        let gesture_sig: Signal<Option<GestureEvent>> = ctx.get_gesture();
        let swipe_drag_sig: Signal<f32> = ctx.get_swipe_drag_offset();
        let fps_sig: Signal<f32> = ctx.get_live_fps();
        let refresh_sig: Signal<f32> = ctx.get_display_refresh_rate();
        let app_state_sig: Signal<AppState> = ctx.get_app_state();
        let fs_active_sig: Signal<bool> = use_fullscreen_active();
        let ctx_fs_sig: Signal<bool> = ctx.immersive_fullscreen_signal();
        let overlay_count_sig: Signal<usize> = EuvOverlayStack::active_count_signal();
        let show_fps: bool = self.get_show_fps();
        let auto_hide_enabled: bool = self.get_auto_hide_chrome_on_scroll();
        let Self {
            brand,
            sidebar,
            main_content,
            route_signal,
            top_bar_actions,
            mobile_header_actions,
            sidebar_footer,
            breadcrumb,
            bottom_nav,
            swipe_routes,
            swipe_routes_enabled,
            show_fps_signal,
            theme,
            page_padding,
            auto_hide_chrome_signal,
            brand_url,
            on_brand_click,
            brand_logo,
            drawer_open,
            layout_mode,
            ..
        } = self;
        let sidebar: NodeId = *sidebar;
        let main_content: NodeId = *main_content;
        let route_signal: Option<Signal<String>> = *route_signal;
        let top_bar_actions: Option<NodeId> = *top_bar_actions;
        let mobile_header_actions: Option<NodeId> = *mobile_header_actions;
        let sidebar_footer: Option<NodeId> = *sidebar_footer;
        let breadcrumb: Option<Signal<String>> = *breadcrumb;
        let bottom_nav: Option<NodeId> = *bottom_nav;
        let page_padding: Option<Signal<Edges>> = *page_padding;
        let swipe_routes_enabled: Option<Signal<bool>> = *swipe_routes_enabled;
        let show_fps_signal: Option<Signal<bool>> = *show_fps_signal;
        let auto_hide_chrome_signal: Option<Signal<bool>> = *auto_hide_chrome_signal;
        let brand_url_opt: Option<String> = brand_url.clone();
        let on_brand_click_opt: Option<ShellBrandClickHandler> = on_brand_click.clone();
        let brand_logo_ref: Option<&ImageBuffer> = brand_logo.as_ref();
        let drawer_open_opt: Option<Signal<bool>> = *drawer_open;
        let layout_mode_opt: Option<Signal<EuvShellLayoutMode>> = *layout_mode;
        let brand_owned: String = brand.clone();
        let init_vp: Size = vp_sig.get_untracked();
        let init_mode: EuvShellLayoutMode =
            EuvShellLayoutMode::from_viewport_width(init_vp.get_width());
        let init_desktop: bool = init_mode.is_desktop();
        if let Some(mode_sig) = layout_mode_opt {
            let _: bool = mode_sig.set_if_changed(init_mode);
        }
        let auto_hide_capable: bool = auto_hide_enabled || auto_hide_chrome_signal.is_some();
        let mount_fps_pills: bool = show_fps || show_fps_signal.is_some();
        let init_show_fps: bool =
            show_fps_signal.map_or(show_fps, |sig: Signal<bool>| sig.get_untracked());
        let has_custom_brand_action: bool = on_brand_click_opt.is_some() || brand_url_opt.is_some();
        let swipe_routes_rc: Rc<[String]> = Rc::from(swipe_routes.as_slice());
        let theme_state_opt: Option<UiThemeState> = theme.clone();
        if let Some(theme_ref) = theme_state_opt.as_ref() {
            provide_theme(theme_ref.clone());
        }
        let init_tok: ThemeTokens = live_tokens_untracked(tokens);
        let p: ThemePalette = init_tok.get_palette();
        let g: ThemeGeometry = init_tok.get_geometry();
        let has_managed_outlet: bool = ctx.get_scene().with_read(
            |tree: &SceneTree| {
                tree.get_node(main_content)
                    .map(|n: &SceneNode| {
                        let lay: LayoutStyle = n.style_ref().get_layout();
                        matches!(n.get_kind(), NodeKind::View)
                            && lay.get_overflow() == Overflow::Hidden
                            && lay.get_height() == Length::Percent(100.0)
                    })
                    .unwrap_or(false)
            },
            false,
        );
        let has_bottom_nav: bool = bottom_nav.is_some();
        let dock_radius: f32 = g.get_radius_lg();
        let dock_host_pad: Edges = Edges::symmetric(CONTROL_INSET, CONTROL_INSET * 0.5);
        let init_vp_size: Size = vp_sig.get_untracked();
        let init_safe_insets: SafeAreaInsets = safe_sig.get_untracked();
        let init_chrome: ResolvedChromeLayout =
            EuvChromeLayoutPolicy::resolve(&ShellViewportMetrics::new(
                init_vp_size.get_width().max(CHROME_MIN_VIEWPORT_CLAMP),
                init_vp_size.get_height().max(CHROME_MIN_VIEWPORT_CLAMP),
                init_safe_insets,
                has_bottom_nav,
                false,
                false,
                bp_sig.get_untracked().is_compact(),
            ));
        let init_frameless_dock: bool = init_chrome.get_dock_frameless();
        let dock_frameless_cell: Rc<Cell<bool>> = Rc::new(Cell::new(init_frameless_dock));
        let dock_frameless_layout: Rc<Cell<bool>> = Rc::clone(&dock_frameless_cell);
        let dock_frameless_theme: Rc<Cell<bool>> = Rc::clone(&dock_frameless_cell);
        let brand_initial: String = brand
            .chars()
            .next()
            .map(|c: char| c.to_ascii_uppercase().to_string())
            .unwrap_or_else(|| SHELL_DEFAULT_INITIAL.to_string());
        let menu_open: Signal<bool> = drawer_open_opt.unwrap_or_else(|| Signal::new(false));
        if init_desktop {
            let _: bool = menu_open.set_if_changed(false);
        }
        let drawer_expanded: Signal<bool> = Signal::new(false);
        let chrome_hidden: Signal<bool> = Signal::new(false);
        let scroll_hide_state: Rc<Cell<ChromeScrollAutoHideState>> =
            Rc::new(Cell::new(ChromeScrollAutoHideState::default()));
        let hooked_scroll_nodes: Rc<RefCell<Vec<NodeId>>> = Rc::new(RefCell::new(Vec::new()));
        let drawer_drag_active: Rc<Cell<bool>> = Rc::new(Cell::new(false));
        let drawer_drag_start_x: Rc<Cell<f32>> = Rc::new(Cell::new(0.0));
        let drawer_drag_base_w: Rc<Cell<f32>> = Rc::new(Cell::new(248.0));
        let drawer_drag_moved: Rc<Cell<bool>> = Rc::new(Cell::new(false));
        let drawer_portal_left_cell: Rc<Cell<f32>> = Rc::new(Cell::new(0.0));
        let drawer_logo_anchor_cell: Rc<Cell<(f32, f32, f32, f32)>> =
            Rc::new(Cell::new((SPACE_SM, SPACE_SM, 0.0, 0.0)));
        let div_h: f32 = g.get_border_width().max(1.0);
        let mut top_chrome_inflow_slot: NodeId = NodeId::default();
        let mut top_chrome_portal: NodeId = NodeId::default();
        let mut top_bar_chrome: NodeId = NodeId::default();
        let mut top_bar: NodeId = NodeId::default();
        let mut top_bar_divider: NodeId = NodeId::default();
        let mut top_title_txt: NodeId = NodeId::default();
        let mut body_row: NodeId = NodeId::default();
        let mut nav_rail: NodeId = NodeId::default();
        let mut nav_divider: NodeId = NodeId::default();
        let mut content_column: NodeId = NodeId::default();
        let mut desktop_top_chrome: NodeId = NodeId::default();
        let mut desktop_top_bar: NodeId = NodeId::default();
        let mut desktop_top_divider: NodeId = NodeId::default();
        let mut desktop_brand_row: NodeId = NodeId::default();
        let mut desktop_brand_txt: NodeId = NodeId::default();
        let mut desktop_crumb_sep: NodeId = NodeId::default();
        let mut crumb_txt: NodeId = NodeId::default();
        let mut main_area: NodeId = NodeId::default();
        let mut bottom_bar_host: NodeId = NodeId::default();
        let mut drawer_portal: NodeId = NodeId::default();
        let mut drawer_panel: NodeId = NodeId::default();
        let mut drawer_scroll: NodeId = NodeId::default();
        let mut drawer_brand_txt: NodeId = NodeId::default();
        let mut drawer_grabber: NodeId = NodeId::default();
        let mut drawer_grabber_pill: NodeId = NodeId::default();
        let mut menu_btn_node: NodeId = NodeId::default();
        let mut top_brand_row: NodeId = NodeId::default();
        let mut menu_icon_node: NodeId = NodeId::default();
        let init_fps: f32 = fps_sig.get_untracked();
        let init_hz: f32 = refresh_sig.get_untracked().clamp(30.0, 480.0);
        let init_good_fps: f32 = (init_hz * 0.75).clamp(45.0, 90.0);
        let init_warn_fps: f32 = (init_hz * 0.45).clamp(24.0, 50.0);
        let init_dot_col: Color = if !init_fps.is_finite() || init_fps <= SHELL_FPS_ACTIVE_THRESHOLD
        {
            p.get_muted_foreground()
        } else if init_fps >= init_good_fps {
            p.get_success()
        } else if init_fps >= init_warn_fps {
            p.get_warning()
        } else {
            p.get_destructive()
        };
        let init_topbar_ctrl_fg: Color = p.surface(SurfaceRole::Background).get_fg();
        let init_fps_disp: Display = if init_show_fps {
            Display::Flex
        } else {
            Display::None
        };
        let mut mobile_fps_dot: Option<NodeId> = None;
        let mut mobile_fps_txt: Option<NodeId> = None;
        let mobile_fps_pill: Option<NodeId> = if mount_fps_pills {
            let mut dot_node: NodeId = NodeId::default();
            let mut txt_node: NodeId = NodeId::default();
            let fps_text_mob = move || -> String {
                let raw: f32 = fps_sig.get();
                if !raw.is_finite() || raw <= SHELL_FPS_ACTIVE_THRESHOLD {
                    SHELL_FPS_IDLE_LABEL.to_string()
                } else {
                    let v: f32 = raw.clamp(1.0, 999.0);
                    format!("{v:.0}")
                }
            };
            let pill: NodeId = view! {
                row {
                    style: {
                        display: init_fps_disp
                        min_width: Length::Px(48.0)
                        height: Length::Px(SHELL_TOPBAR_CONTROL_HEIGHT)
                        padding: Edges::symmetric(0.0, SPACE_SM)
                        radius: g.get_radius_md()
                        justify: JustifyContent::Center
                        align: AlignItems::Center
                        gap: SPACE_XS
                        background: p.get_background()
                        border: (g.get_border_width(), p.get_border())
                        overflow: Overflow::Hidden
                    }
                    role: A11yRole::Group
                    a11y_label: SHELL_FPS_A11Y_LABEL.to_string()
                    view {
                        node_ref: dot_node
                        style: {
                            width: Length::Px(6.0)
                            height: Length::Px(6.0)
                            radius: RADIUS_PILL
                            background: init_dot_col
                        }
                    }
                    text {
                        node_ref: txt_node
                        style: {
                            font_size: 11.0
                            font_family: FontFamily::Monospace
                            font_weight: FontWeight::Bold
                            color: init_topbar_ctrl_fg
                            text_align: TextAlign::Center
                            text_overflow: TextOverflow::Clip
                        }
                        { fps_text_mob }
                    }
                }
            };
            mobile_fps_dot = Some(dot_node);
            mobile_fps_txt = Some(txt_node);
            Some(pill)
        } else {
            None
        };
        let mut desktop_fps_dot: Option<NodeId> = None;
        let mut desktop_fps_txt: Option<NodeId> = None;
        let desktop_fps_pill: Option<NodeId> = if mount_fps_pills {
            let mut dot_node: NodeId = NodeId::default();
            let mut txt_node: NodeId = NodeId::default();
            let fps_text_desk = move || -> String {
                let raw: f32 = fps_sig.get();
                let hz: f32 = refresh_sig.get().clamp(30.0, 480.0);
                if !raw.is_finite() || raw <= SHELL_FPS_ACTIVE_THRESHOLD {
                    format!("{SHELL_FPS_IDLE_LABEL} · {hz:.0}Hz")
                } else {
                    let v: f32 = raw.clamp(1.0, 999.0);
                    format!("{v:.0} · {hz:.0}Hz")
                }
            };
            let pill: NodeId = view! {
                row {
                    style: {
                        display: init_fps_disp
                        min_width: Length::Px(84.0)
                        height: Length::Px(SHELL_TOPBAR_CONTROL_HEIGHT)
                        padding: Edges::symmetric(0.0, SPACE_SM)
                        radius: g.get_radius_md()
                        justify: JustifyContent::Center
                        align: AlignItems::Center
                        gap: SPACE_XS
                        background: p.get_background()
                        border: (g.get_border_width(), p.get_border())
                        overflow: Overflow::Hidden
                    }
                    role: A11yRole::Group
                    a11y_label: SHELL_FPS_A11Y_LABEL.to_string()
                    view {
                        node_ref: dot_node
                        style: {
                            width: Length::Px(6.0)
                            height: Length::Px(6.0)
                            radius: RADIUS_PILL
                            background: init_dot_col
                        }
                    }
                    text {
                        node_ref: txt_node
                        style: {
                            font_size: 11.0
                            font_family: FontFamily::Monospace
                            font_weight: FontWeight::Bold
                            color: init_topbar_ctrl_fg
                            text_align: TextAlign::Center
                            text_overflow: TextOverflow::Clip
                        }
                        { fps_text_desk }
                    }
                }
            };
            desktop_fps_dot = Some(dot_node);
            desktop_fps_txt = Some(txt_node);
            Some(pill)
        } else {
            None
        };
        let paint_menu_icon = move |bounds: Rect, dl: &mut DisplayList| {
            let live_p: ThemePalette = live_tokens_untracked(tokens).get_palette();
            draw_euv_icon(
                EuvIconName::Menu,
                bounds,
                dl,
                live_p.surface(SurfaceRole::Background).get_fg(),
            );
        };
        let on_toggle_menu_btn = move |_: &UiEvent| {
            let _: bool = menu_open.update(|v: &mut bool| *v = !*v);
        };
        let show_menu_btn: bool =
            !has_bottom_nav || (has_custom_brand_action && drawer_open_opt.is_none());
        let top_brand_cb: Option<ShellBrandClickHandler> = on_brand_click_opt.clone();
        let top_brand_url: Option<String> = brand_url_opt.clone();
        let on_top_brand_click = move |ev: &UiEvent| {
            if let Some(cb) = top_brand_cb.as_ref() {
                cb(ev);
            } else if let Some(url) = top_brand_url.as_ref() {
                let _: bool = dispatch_native_action(SHELL_OPEN_URL_ACTION, url.as_str(), "");
            } else {
                let _: bool = menu_open.update(|v: &mut bool| *v = !*v);
            }
        };
        let drawer_brand_cb: Option<ShellBrandClickHandler> = on_brand_click_opt.clone();
        let drawer_brand_url: Option<String> = brand_url_opt.clone();
        let on_drawer_brand_click = move |ev: &UiEvent| {
            if let Some(cb) = drawer_brand_cb.as_ref() {
                cb(ev);
            } else if let Some(url) = drawer_brand_url.as_ref() {
                let _: bool = dispatch_native_action(SHELL_OPEN_URL_ACTION, url.as_str(), "");
            } else {
                let _: bool = menu_open.set_if_changed(false);
            }
        };
        let desktop_brand_cb: Option<ShellBrandClickHandler> = on_brand_click_opt;
        let desktop_brand_url: Option<String> = brand_url_opt;
        let mut euv_brand_badges: Vec<NodeId> = Vec::with_capacity(3);
        let mut initial_brand_badges: Vec<(NodeId, NodeId)> = Vec::with_capacity(3);
        let top_brand_badge: Option<NodeId> = {
            let badge_a11y: &str = if show_menu_btn || has_custom_brand_action {
                SHELL_BRAND_A11Y_LABEL
            } else {
                SHELL_MENU_LABEL
            };
            let (badge_id, txt_opt): (NodeId, Option<NodeId>) =
                Self::mount_brand_logo(&brand_initial, brand_logo_ref, init_tok, Some(badge_a11y));
            if let Some(tid) = txt_opt {
                initial_brand_badges.push((badge_id, tid));
            } else {
                euv_brand_badges.push(badge_id);
            }
            Some(badge_id)
        };
        let (desktop_brand_badge, desktop_badge_txt_opt): (NodeId, Option<NodeId>) =
            Self::mount_brand_logo(&brand_initial, brand_logo_ref, init_tok, None);
        if let Some(tid) = desktop_badge_txt_opt {
            initial_brand_badges.push((desktop_brand_badge, tid));
        } else {
            euv_brand_badges.push(desktop_brand_badge);
        }
        let (drawer_brand_badge, drawer_badge_txt_opt): (NodeId, Option<NodeId>) =
            Self::mount_brand_logo(&brand_initial, brand_logo_ref, init_tok, None);
        if let Some(tid) = drawer_badge_txt_opt {
            initial_brand_badges.push((drawer_brand_badge, tid));
        } else {
            euv_brand_badges.push(drawer_brand_badge);
        }
        let sidebar_safe_spacer: NodeId = view! {
            view {
                style: {
                    display: Display::None
                    width: Length::Percent(100.0)
                    height: Length::Px(0.0)
                    flex_shrink: 0.0
                }
            }
        };
        let desktop_brand_cursor: CursorIcon = if has_custom_brand_action {
            CursorIcon::Pointer
        } else {
            CursorIcon::Default
        };
        let root: NodeId = view! {
            column {
                style: {
                    width: Length::Percent(100.0)
                    height: Length::Percent(100.0)
                    background: p.get_background()
                    overflow: Overflow::Hidden
                }
                column {
                    node_ref: top_chrome_inflow_slot
                    style: {
                        width: Length::Percent(100.0)
                        flex_shrink: 0.0
                        overflow: Overflow::Hidden
                    }
                    column {
                        node_ref: top_bar_chrome
                        style: {
                            display: if init_desktop { Display::None } else { Display::Flex }
                            width: Length::Percent(100.0)
                            flex_shrink: 0.0
                            overflow: Overflow::Hidden
                            z_index: Z_INDEX_CHROME
                        }
                        row {
                            node_ref: top_bar
                            style: {
                                width: Length::Percent(100.0)
                                height: Length::Px(MOBILE_HEADER_HEIGHT)
                                justify: JustifyContent::SpaceBetween
                                align: AlignItems::Center
                                gap: SPACE_XS
                                background: p.get_card()
                                overflow: Overflow::Hidden
                            }
                            row {
                                node_ref: top_brand_row
                                style: {
                                    flex_grow: 1.0
                                    flex_shrink: 1.0
                                    min_width: Length::Px(0.0)
                                    align: AlignItems::Center
                                    gap: SPACE_XS
                                    overflow: Overflow::Hidden
                                    cursor: CursorIcon::Pointer
                                }
                                on_click: on_top_brand_click
                                if let Some(badge_node) = top_brand_badge {
                                    { badge_node }
                                }
                                text {
                                    node_ref: top_title_txt
                                    style: {
                                        flex_grow: 1.0
                                        flex_shrink: 1.0
                                        min_width: Length::Px(0.0)
                                        font_size: 14.0
                                        font_weight: FontWeight::Bold
                                        color: p.get_foreground()
                                        overflow: Overflow::Hidden
                                        text_overflow: TextOverflow::Ellipsis
                                    }
                                    { brand.clone() }
                                }
                            }
                            row {
                                style: {
                                    flex_shrink: 0.0
                                    align: AlignItems::Center
                                    gap: SPACE_XS
                                }
                                if let Some(fps_node) = mobile_fps_pill {
                                    { fps_node }
                                }
                                if let Some(mob_act) = mobile_header_actions {
                                    { mob_act }
                                }
                                if show_menu_btn {
                                    row {
                                        node_ref: menu_btn_node
                                        style: {
                                            width: Length::Px(SHELL_TOPBAR_CONTROL_HEIGHT)
                                            height: Length::Px(SHELL_TOPBAR_CONTROL_HEIGHT)
                                            justify: JustifyContent::Center
                                            align: AlignItems::Center
                                            radius: g.get_radius_md()
                                            background: p.get_background()
                                            border: (g.get_border_width(), p.get_border())
                                            overflow: Overflow::Hidden
                                            cursor: CursorIcon::Pointer
                                        }
                                        role: A11yRole::Button
                                        a11y_label: SHELL_MENU_LABEL.to_string()
                                        on_click: on_toggle_menu_btn
                                        canvas {
                                            node_ref: menu_icon_node
                                            style: {
                                                width: Length::Px(15.0)
                                                height: Length::Px(15.0)
                                            }
                                            painter: paint_menu_icon
                                        }
                                    }
                                }
                            }
                        }
                        view {
                            node_ref: top_bar_divider
                            style: {
                                width: Length::Percent(100.0)
                                height: Length::Px(div_h)
                                background: p.get_border()
                            }
                        }
                    }
                    column {
                        node_ref: desktop_top_chrome
                        style: {
                            display: if init_desktop { Display::Flex } else { Display::None }
                            width: Length::Percent(100.0)
                            flex_shrink: 0.0
                            overflow: Overflow::Hidden
                            z_index: Z_INDEX_CHROME
                        }
                        row {
                            node_ref: desktop_top_bar
                            style: {
                                width: Length::Percent(100.0)
                                height: Length::Px(SHELL_DESKTOP_HEADER_HEIGHT)
                                justify: JustifyContent::SpaceBetween
                                align: AlignItems::Center
                                gap: SPACE_MD
                                padding: Edges::symmetric(0.0, SPACE_MD)
                                background: p.get_card()
                                overflow: Overflow::Hidden
                            }
                            row {
                                style: {
                                    flex_grow: 1.0
                                    flex_shrink: 1.0
                                    min_width: Length::Px(0.0)
                                    align: AlignItems::Center
                                    gap: SPACE_SM
                                    overflow: Overflow::Hidden
                                }
                                row {
                                    node_ref: desktop_brand_row
                                    style: {
                                        flex_shrink: 0.0
                                        align: AlignItems::Center
                                        gap: SPACE_SM
                                        cursor: desktop_brand_cursor
                                    }
                                    { desktop_brand_badge }
                                    text {
                                        node_ref: desktop_brand_txt
                                        style: {
                                            font_size: 15.0
                                            font_weight: FontWeight::Bold
                                            color: p.get_foreground()
                                        }
                                        { brand.clone() }
                                    }
                                }
                                text {
                                    node_ref: desktop_crumb_sep
                                    style: {
                                        display: Display::None
                                        flex_shrink: 0.0
                                        font_size: 13.0
                                        font_weight: FontWeight::Normal
                                        color: p.get_muted_foreground()
                                    }
                                    { SHELL_BREADCRUMB_SEP }
                                }
                                text {
                                    node_ref: crumb_txt
                                    style: {
                                        display: Display::None
                                        flex_grow: 1.0
                                        flex_shrink: 1.0
                                        min_width: Length::Px(0.0)
                                        font_size: 13.0
                                        font_weight: FontWeight::Medium
                                        color: p.get_muted_foreground()
                                        overflow: Overflow::Hidden
                                        text_overflow: TextOverflow::Ellipsis
                                    }
                                    { String::new() }
                                }
                            }
                            row {
                                style: {
                                    flex_shrink: 0.0
                                    align: AlignItems::Center
                                    gap: SPACE_SM
                                }
                                if let Some(fps_d) = desktop_fps_pill {
                                    { fps_d }
                                }
                                if let Some(actions_node) = top_bar_actions {
                                    { actions_node }
                                }
                            }
                        }
                        view {
                            node_ref: desktop_top_divider
                            style: {
                                width: Length::Percent(100.0)
                                height: Length::Px(div_h)
                                background: p.get_border()
                            }
                        }
                    }
                }
                row {
                    node_ref: body_row
                    style: {
                        flex_grow: 1.0
                        width: Length::Percent(100.0)
                        height: Length::Percent(100.0)
                        overflow: Overflow::Hidden
                    }
                    scroll {
                        node_ref: nav_rail
                        style: {
                            Style::default().column()
                            display: if init_desktop { Display::Flex } else { Display::None }
                            width: Length::Px(SHELL_DESKTOP_SIDEBAR_WIDTH)
                            height: Length::Percent(100.0)
                            min_height: Length::Px(0.0)
                            flex_shrink: 0.0
                            overflow: Overflow::Scroll
                            gap: SPACE_MD
                            background: p.get_card()
                            z_index: Z_INDEX_CHROME
                        }
                    }
                    view {
                        node_ref: nav_divider
                        style: {
                            display: if init_desktop { Display::Flex } else { Display::None }
                            width: Length::Px(div_h)
                            height: Length::Percent(100.0)
                            flex_shrink: 0.0
                            background: p.get_border()
                        }
                    }
                    column {
                        node_ref: content_column
                        style: {
                            flex_grow: 1.0
                            flex_shrink: 1.0
                            min_width: Length::Px(0.0)
                            height: Length::Percent(100.0)
                            overflow: Overflow::Hidden
                        }
                        scroll {
                            node_ref: main_area
                            style: {
                                Style::default().column()
                                flex_grow: 1.0
                                width: Length::Percent(100.0)
                                height: Length::Percent(100.0)
                                min_width: Length::Px(0.0)
                                align: AlignItems::Center
                                overflow: if has_managed_outlet { Overflow::Hidden } else { Overflow::Scroll }
                                gap: if has_managed_outlet { 0.0 } else { SPACE_LG }
                            }
                            { main_content }
                        }
                    }
                }
                portal {
                    node_ref: top_chrome_portal
                    style: {
                        Style::default().column()
                        display: Display::None
                        position: Position::Absolute
                        inset: (Some(0.0), Some(0.0), None, Some(0.0))
                        width: Length::Percent(100.0)
                        height: Length::Px(MOBILE_HEADER_HEIGHT + div_h)
                        overflow: Overflow::Hidden
                        z_index: Z_INDEX_CHROME - 1
                    }
                }
                row {
                    node_ref: bottom_bar_host
                    style: {
                        display: if has_bottom_nav && !init_desktop { Display::Flex } else { Display::None }
                        position: Position::Fixed
                        inset: (None, None, Some(SHELL_BOTTOM_NAV_FLOAT_COMPACT), Some(SHELL_BOTTOM_NAV_SIDE_MARGIN))
                        width: Length::Px(340.0)
                        height: Length::Px(SHELL_BOTTOM_NAV_HEIGHT)
                        padding: if init_frameless_dock { Edges::all(0.0) } else { dock_host_pad }
                        justify: JustifyContent::Center
                        align: AlignItems::Center
                        background: if init_frameless_dock { COLOR_TRANSPARENT } else { p.get_card().with_alpha(SHELL_BOTTOM_NAV_BG_ALPHA) }
                        border: if init_frameless_dock { (0.0, COLOR_TRANSPARENT) } else { (g.get_border_width(), p.get_border()) }
                        radius: if init_frameless_dock { 0.0 } else { dock_radius }
                        shadow: if init_frameless_dock { Shadow::default() } else { g.get_shadow_lg() }
                        overflow: Overflow::Hidden
                        stop_scroll_propagation: true
                        z_index: Z_INDEX_CHROME
                    }
                    if let Some(bn) = bottom_nav {
                        { bn }
                    }
                }
                portal {
                    node_ref: drawer_portal
                    style: {
                        Style::default().row()
                        display: Display::None
                        position: Position::Fixed
                        inset: (Some(0.0), Some(0.0), Some(0.0), Some(0.0))
                        width: Length::Percent(100.0)
                        height: Length::Percent(100.0)
                        justify: JustifyContent::Start
                        background: p.get_overlay()
                        overflow: Overflow::Hidden
                        stop_scroll_propagation: true
                        z_index: Z_INDEX_DRAWER
                    }
                    row {
                        node_ref: drawer_panel
                        style: {
                            width: Length::Px(248.0)
                            max_width: Length::Percent(92.0)
                            height: Length::Percent(100.0)
                            background: p.get_card()
                            border: (g.get_border_width(), p.get_border())
                            shadow: g.get_shadow_lg()
                            overflow: Overflow::Hidden
                        }
                        scroll {
                            node_ref: drawer_scroll
                            style: {
                                Style::default().column()
                                flex_grow: 1.0
                                flex_shrink: 1.0
                                min_width: Length::Px(0.0)
                                min_height: Length::Px(0.0)
                                height: Length::Percent(100.0)
                                overflow: Overflow::Scroll
                                gap: SPACE_SM
                                stop_scroll_propagation: true
                            }
                            row {
                                style: {
                                    width: Length::Percent(100.0)
                                    flex_shrink: 0.0
                                    align: AlignItems::Center
                                    gap: SPACE_SM
                                    padding: Edges::new(0.0, 0.0, SPACE_XS, 0.0)
                                    cursor: CursorIcon::Pointer
                                }
                                on_click: on_drawer_brand_click
                                { drawer_brand_badge }
                                text {
                                    node_ref: drawer_brand_txt
                                    style: {
                                        font_size: 14.5
                                        font_weight: FontWeight::Bold
                                        color: p.get_foreground()
                                    }
                                    { brand.clone() }
                                }
                            }
                        }
                        row {
                            node_ref: drawer_grabber
                            style: {
                                width: Length::Px(20.0)
                                height: Length::Percent(100.0)
                                flex_shrink: 0.0
                                justify: JustifyContent::Center
                                align: AlignItems::Center
                                cursor: CursorIcon::EwResize
                                stop_scroll_propagation: true
                                stop_event_propagation: true
                            }
                            view {
                                node_ref: drawer_grabber_pill
                                style: {
                                    width: Length::Px(4.0)
                                    height: Length::Px(46.0)
                                    radius: RADIUS_PILL
                                    background: p.get_muted_foreground().with_alpha(128)
                                }
                            }
                        }
                    }
                }
            }
        };
        if has_custom_brand_action {
            let brand_a11y: String = brand.clone();
            ctx.get_scene().with_write(
                |tree: &mut SceneTree| {
                    for target_row in [desktop_brand_row, top_brand_row].into_iter() {
                        if let Some(n) = tree.get_node_mut(target_row) {
                            let _: &mut SceneNode = n.set_a11y(Some(A11yProps::new(
                                A11yRole::Button,
                                brand_a11y.clone(),
                            )));
                        }
                    }
                },
                (),
            );
            ctx.on_click(desktop_brand_row, move |ev: &UiEvent| {
                if let Some(cb) = desktop_brand_cb.as_ref() {
                    cb(ev);
                } else if let Some(url) = desktop_brand_url.as_ref() {
                    let _: bool = dispatch_native_action(SHELL_OPEN_URL_ACTION, url.as_str(), "");
                }
            });
        }
        let scroll_observer: ChromeScrollObserver = ChromeScrollObserver::new(
            auto_hide_enabled,
            auto_hide_chrome_signal,
            ctx.get_scene().clone(),
            Rc::clone(&scroll_hide_state),
            ctx_fs_sig,
            menu_open,
            chrome_hidden,
        );
        if auto_hide_capable {
            let reveal_scroll_obs: ChromeScrollObserver = scroll_observer.clone();
            ctx.on_scroll(content_column, move |ev: &UiEvent| {
                reveal_scroll_obs.observe_unconsumed_up(ev);
            });
        }
        if !has_managed_outlet {
            let main_clamp_scene: SceneHandle = ctx.get_scene().clone();
            let main_scroll_obs: ChromeScrollObserver = scroll_observer.clone();
            ctx.on_scroll(main_area, move |ev: &UiEvent| {
                main_clamp_scene.with_write(
                    |tree: &mut SceneTree| {
                        if let Some(cur) = tree
                            .get_node(main_area)
                            .map(|n: &SceneNode| n.get_layout_box().get_scroll_offset())
                            && cur.get_x().abs() > 0.01
                        {
                            tree.set_scroll_offset(main_area, Point::new(0.0, cur.get_y()));
                        }
                    },
                    (),
                );
                main_scroll_obs.observe(main_area, ev);
            });
        } else if auto_hide_capable {
            Self::attach_outlet_scroll_observers(
                ctx.get_scene(),
                main_content,
                &hooked_scroll_nodes,
                &scroll_observer,
            );
            let scene_pe: SceneHandle = ctx.get_scene().clone();
            let hooked_pe: Rc<RefCell<Vec<NodeId>>> = Rc::clone(&hooked_scroll_nodes);
            let obs_pe: ChromeScrollObserver = scroll_observer.clone();
            ctx.on_pointer_enter(main_area, move |_: &UiEvent| {
                Self::attach_outlet_scroll_observers(&scene_pe, main_content, &hooked_pe, &obs_pe);
            });
        }
        let d_down_active: Rc<Cell<bool>> = drawer_drag_active.clone();
        let d_down_x: Rc<Cell<f32>> = drawer_drag_start_x.clone();
        let d_down_w: Rc<Cell<f32>> = drawer_drag_base_w.clone();
        let d_down_moved: Rc<Cell<bool>> = drawer_drag_moved.clone();
        let d_down_portal_left: Rc<Cell<f32>> = drawer_portal_left_cell.clone();
        let h_down: SceneHandle = ctx.get_scene().clone();
        ctx.on_pointer_down(drawer_grabber, move |ev: &UiEvent| {
            if let UiEventKind::PointerDown(pt) = ev.get_kind() {
                h_down.with_write(
                    |tree: &mut SceneTree| {
                        tree.cancel_subtree_transitions(drawer_panel);
                    },
                    (),
                );
                let vp_w: f32 = vp_sig.get_untracked().get_width().max(320.0);
                let portal_w: f32 = (vp_w - d_down_portal_left.get()).max(120.0);
                let def_w: f32 = (portal_w.max(224.0) * 0.68)
                    .clamp(224.0, 256.0)
                    .min(portal_w);
                let cur_w: f32 = h_down
                    .node_screen_bounds(drawer_panel)
                    .map(|r: Rect| r.get_width())
                    .filter(|w: &f32| *w > 40.0)
                    .unwrap_or(def_w);
                d_down_active.set(true);
                d_down_x.set(pt.get_x());
                d_down_w.set(cur_w);
                d_down_moved.set(false);
            }
        });
        let d_scrim_moved: Rc<Cell<bool>> = drawer_drag_moved.clone();
        ctx.on_pointer_down(drawer_portal, move |_: &UiEvent| {
            d_scrim_moved.set(false);
        });
        for target_node in [drawer_grabber, drawer_panel, drawer_portal].into_iter() {
            let h_move: SceneHandle = ctx.get_scene().clone();
            let da_move: Rc<Cell<bool>> = drawer_drag_active.clone();
            let sx_move: Rc<Cell<f32>> = drawer_drag_start_x.clone();
            let bw_move: Rc<Cell<f32>> = drawer_drag_base_w.clone();
            let dm_move: Rc<Cell<bool>> = drawer_drag_moved.clone();
            let pl_move: Rc<Cell<f32>> = drawer_portal_left_cell.clone();
            ctx.on_pointer_move(target_node, move |ev: &UiEvent| {
                if !da_move.get() {
                    return;
                }
                if let UiEventKind::PointerMove(pt) = ev.get_kind() {
                    let dx: f32 = pt.get_x() - sx_move.get();
                    if dx.abs() > 4.0 {
                        dm_move.set(true);
                    }
                    let vp_w: f32 = vp_sig.get_untracked().get_width().max(320.0);
                    let portal_w: f32 = (vp_w - pl_move.get()).max(120.0);
                    let avail_w: f32 = portal_w.max(224.0);
                    let def_w: f32 = (avail_w * 0.68).clamp(224.0, 256.0).min(portal_w);
                    let max_w: f32 = (avail_w * 0.88).clamp(def_w + 40.0, 380.0).min(portal_w);
                    let raw_w: f32 = bw_move.get() + dx;
                    let (next_w, tx): (f32, f32) = if raw_w >= def_w {
                        (raw_w.min(max_w), 0.0)
                    } else {
                        (def_w, (raw_w - def_w).min(0.0))
                    };
                    h_move.with_write(
                        |tree: &mut SceneTree| {
                            if let Some(n) = tree.get_node_mut(drawer_panel) {
                                let st: &mut Style = n.get_mut_style();
                                st.get_mut_layout().set_width(Length::Px(next_w));
                                st.get_mut_paint()
                                    .set_transform(Transform2D::new(tx, 0.0, 1.0, 1.0, 0.0));
                                let layout_dirty: u16 = DIRTY_LAYOUT | DIRTY_SUBTREE_LAYOUT;
                                tree.mark_dirty(drawer_panel, layout_dirty | DIRTY_PAINT);
                            }
                        },
                        (),
                    );
                }
            });
            let h_up: SceneHandle = ctx.get_scene().clone();
            let da_up: Rc<Cell<bool>> = drawer_drag_active.clone();
            let sx_up: Rc<Cell<f32>> = drawer_drag_start_x.clone();
            let pl_up: Rc<Cell<f32>> = drawer_portal_left_cell.clone();
            ctx.on_pointer_up(target_node, move |ev: &UiEvent| {
                if !da_up.replace(false) {
                    return;
                }
                let dx: f32 = match ev.get_kind() {
                    UiEventKind::PointerUp(pt) => pt.get_x() - sx_up.get(),
                    _ => 0.0,
                };
                let vp_w: f32 = vp_sig.get_untracked().get_width().max(320.0);
                let portal_w: f32 = (vp_w - pl_up.get()).max(120.0);
                let avail_w: f32 = portal_w.max(224.0);
                let def_w: f32 = (avail_w * 0.68).clamp(224.0, 256.0).min(portal_w);
                let max_w: f32 = (avail_w * 0.88).clamp(def_w + 40.0, 380.0).min(portal_w);
                let is_exp: bool = drawer_expanded.get_untracked();
                if dx < -52.0 {
                    if is_exp && dx > -140.0 {
                        let _: bool = drawer_expanded.set_if_changed(false);
                    } else {
                        let _: bool = menu_open.set_if_changed(false);
                        return;
                    }
                } else if dx > 40.0 {
                    let _: bool = drawer_expanded.set_if_changed(true);
                }
                let target_w: f32 = if drawer_expanded.get_untracked() {
                    max_w
                } else {
                    def_w
                };
                h_up.with_write(
                    |tree: &mut SceneTree| {
                        let cur_tx: f32 = tree
                            .get_node(drawer_panel)
                            .map(|n: &SceneNode| {
                                n.style_ref().get_paint().get_transform().get_translate_x()
                            })
                            .unwrap_or(0.0);
                        tree.cancel_subtree_transitions(drawer_panel);
                        if let Some(n) = tree.get_node_mut(drawer_panel) {
                            let st: &mut Style = n.get_mut_style();
                            st.get_mut_layout().set_width(Length::Px(target_w));
                            if cur_tx.abs() <= 0.5 {
                                st.get_mut_paint().set_transform(Transform2D::default());
                            }
                            let layout_dirty: u16 = DIRTY_LAYOUT | DIRTY_SUBTREE_LAYOUT;
                            tree.mark_dirty(drawer_panel, layout_dirty | DIRTY_PAINT);
                        }
                        if cur_tx.abs() > 0.5 {
                            tree.start_transition(
                                NodeTransition::slide_fade(
                                    drawer_panel,
                                    Point::new(cur_tx, 0.0),
                                    Point::default(),
                                    1.0,
                                    1.0,
                                    motion_duration(MOTION_EMPHASIZED_SECS),
                                    false,
                                )
                                .with_easing(MOTION_EASE_ENTER),
                            );
                        }
                    },
                    (),
                );
            });
            let h_cancel: SceneHandle = ctx.get_scene().clone();
            let da_cancel: Rc<Cell<bool>> = drawer_drag_active.clone();
            let dm_cancel: Rc<Cell<bool>> = drawer_drag_moved.clone();
            ctx.on_pointer_cancel(target_node, move |_: &UiEvent| {
                if !da_cancel.replace(false) {
                    return;
                }
                dm_cancel.set(false);
                h_cancel.with_write(
                    |tree: &mut SceneTree| {
                        if let Some(n) = tree.get_node_mut(drawer_panel) {
                            n.get_mut_style()
                                .get_mut_paint()
                                .set_transform(Transform2D::default());
                            tree.mark_dirty(drawer_panel, DIRTY_PAINT);
                        }
                    },
                    (),
                );
            });
        }
        let drawer_click_moved: Rc<Cell<bool>> = drawer_drag_moved.clone();
        ctx.on_click(drawer_portal, move |ev: &UiEvent| {
            if drawer_click_moved.replace(false) {
                return;
            }
            if ev.get_target() == drawer_portal {
                let _: bool = menu_open.set_if_changed(false);
            }
        });
        let handle: SceneHandle = ctx.get_scene().clone();
        let handle_layout: SceneHandle = handle.clone();
        let handle_crumb: SceneHandle = handle.clone();
        let handle_state: SceneHandle = handle.clone();
        let drawer_da_close: Rc<Cell<bool>> = drawer_drag_active.clone();
        let drawer_dm_close: Rc<Cell<bool>> = drawer_drag_moved.clone();
        let drawer_da_layout: Rc<Cell<bool>> = drawer_drag_active.clone();
        let drawer_dm_layout: Rc<Cell<bool>> = drawer_drag_moved.clone();
        let drawer_da_state: Rc<Cell<bool>> = drawer_drag_active;
        let drawer_dm_state: Rc<Cell<bool>> = drawer_drag_moved;
        let prev_open: Rc<Cell<bool>> = Rc::new(Cell::new(false));
        let (scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
            let _: Effect =
                EuvOverlayStack::bind_signal(menu_open, SHELL_DRAWER_OVERLAY_NAME, Z_INDEX_DRAWER);
            let _: Effect = Effect::new(move || {
                if app_state_sig.get() != AppState::Active && drawer_da_state.replace(false) {
                    drawer_dm_state.set(false);
                    handle_state.with_write(
                        |tree: &mut SceneTree| {
                            if let Some(n) = tree.get_node_mut(drawer_panel) {
                                n.get_mut_style()
                                    .get_mut_paint()
                                    .set_transform(Transform2D::default());
                                tree.mark_dirty(drawer_panel, DIRTY_PAINT);
                            }
                        },
                        (),
                    );
                }
            });
            if mobile_fps_dot.is_some() || desktop_fps_dot.is_some() {
                let handle_fps: SceneHandle = handle.clone();
                let prev_dot_col: Cell<Color> = Cell::new(init_dot_col);
                let _: Effect = Effect::new(move || {
                    let live_p: ThemePalette = use_live_tokens(tokens).get_palette();
                    let raw: f32 = fps_sig.get();
                    let target_hz: f32 = refresh_sig.get().clamp(30.0, 480.0);
                    let good_fps: f32 = (target_hz * 0.75).clamp(45.0, 90.0);
                    let warn_fps: f32 = (target_hz * 0.45).clamp(24.0, 50.0);
                    let dot_col: Color = if !raw.is_finite() || raw <= SHELL_FPS_ACTIVE_THRESHOLD {
                        live_p.get_muted_foreground()
                    } else if raw >= good_fps {
                        live_p.get_success()
                    } else if raw >= warn_fps {
                        live_p.get_warning()
                    } else {
                        live_p.get_destructive()
                    };
                    if prev_dot_col.replace(dot_col) == dot_col {
                        return;
                    }
                    handle_fps.with_write(
                        |tree: &mut SceneTree| {
                            if let Some(dot_id) = mobile_fps_dot
                                && let Some(n) = tree.get_node_mut(dot_id)
                            {
                                n.get_mut_style()
                                    .get_mut_paint()
                                    .set_background(Some(dot_col));
                                tree.mark_dirty(dot_id, DIRTY_PAINT);
                            }
                            if let Some(dot_id) = desktop_fps_dot
                                && let Some(n) = tree.get_node_mut(dot_id)
                            {
                                n.get_mut_style()
                                    .get_mut_paint()
                                    .set_background(Some(dot_col));
                                tree.mark_dirty(dot_id, DIRTY_PAINT);
                            }
                        },
                        (),
                    );
                });
            }
            if let Some(fps_vis_sig) = show_fps_signal {
                let handle_fps_vis: SceneHandle = handle.clone();
                let _: Effect = Effect::new(move || {
                    let next_disp: Display = if fps_vis_sig.get() {
                        Display::Flex
                    } else {
                        Display::None
                    };
                    handle_fps_vis.with_write(
                        |tree: &mut SceneTree| {
                            let dirty_l: u16 = DIRTY_LAYOUT | DIRTY_SUBTREE_LAYOUT;
                            let dirty_all: u16 = dirty_l | DIRTY_PAINT;
                            if let Some(pill_id) = mobile_fps_pill
                                && let Some(n) = tree.get_node_mut(pill_id)
                            {
                                n.get_mut_style().get_mut_layout().set_display(next_disp);
                                tree.mark_dirty(pill_id, dirty_all);
                                tree.mark_dirty(top_bar, dirty_all);
                            }
                            if let Some(pill_id) = desktop_fps_pill
                                && let Some(n) = tree.get_node_mut(pill_id)
                            {
                                n.get_mut_style().get_mut_layout().set_display(next_disp);
                                tree.mark_dirty(pill_id, dirty_all);
                                tree.mark_dirty(desktop_top_bar, dirty_all);
                            }
                        },
                        (),
                    );
                });
            }
            if let Some(crumb_sig) = breadcrumb {
                let scene_crumb_hook: SceneHandle = handle.clone();
                let hooked_for_crumb: Rc<RefCell<Vec<NodeId>>> = Rc::clone(&hooked_scroll_nodes);
                let obs_for_crumb: ChromeScrollObserver = scroll_observer.clone();
                let brand_for_crumb: String = brand_owned;
                let _: Effect = Effect::new(move || {
                    let full: String = crumb_sig.get();
                    if auto_hide_capable && has_managed_outlet {
                        Self::attach_outlet_scroll_observers(
                            &scene_crumb_hook,
                            main_content,
                            &hooked_for_crumb,
                            &obs_for_crumb,
                        );
                    }
                    let trimmed: &str = full.trim();
                    let mobile_text: String = if trimmed.is_empty() {
                        brand_for_crumb.clone()
                    } else if let Some((_, leaf)) = trimmed.rsplit_once(" / ") {
                        leaf.to_string()
                    } else {
                        trimmed.to_string()
                    };
                    let show_desktop_crumb: bool =
                        !trimmed.is_empty() && !trimmed.eq_ignore_ascii_case(&brand_for_crumb);
                    let desktop_crumb_disp: Display = if show_desktop_crumb {
                        Display::Flex
                    } else {
                        Display::None
                    };
                    let desktop_text: String = if show_desktop_crumb {
                        trimmed.to_string()
                    } else {
                        String::new()
                    };
                    handle_crumb.with_write(
                        |tree: &mut SceneTree| {
                            let dirty_l: u16 = DIRTY_LAYOUT | DIRTY_SUBTREE_LAYOUT;
                            let dirty_all: u16 = dirty_l | DIRTY_PAINT;
                            if let Some(n) = tree.get_node_mut(top_title_txt) {
                                n.set_kind(NodeKind::Text(mobile_text));
                                tree.mark_dirty(top_title_txt, dirty_all);
                            }
                            if let Some(n) = tree.get_node_mut(desktop_crumb_sep) {
                                n.get_mut_style()
                                    .get_mut_layout()
                                    .set_display(desktop_crumb_disp);
                                tree.mark_dirty(desktop_crumb_sep, dirty_all);
                            }
                            if let Some(n) = tree.get_node_mut(crumb_txt) {
                                n.get_mut_style()
                                    .get_mut_layout()
                                    .set_display(desktop_crumb_disp);
                                n.set_kind(NodeKind::Text(desktop_text));
                                tree.mark_dirty(crumb_txt, dirty_all);
                            }
                        },
                        (),
                    );
                });
            }
            let mut scratch_children: Vec<NodeId> = Vec::new();
            let prev_top_hidden: Rc<Cell<bool>> = Rc::new(Cell::new(false));
            let prev_dock_hidden: Rc<Cell<bool>> = Rc::new(Cell::new(false));
            let prev_fullscreen: Rc<Cell<bool>> = Rc::new(Cell::new(false));
            let prev_vp_size: Rc<Cell<Size>> = Rc::new(Cell::new(vp_sig.get_untracked()));
            let hooked_for_layout: Rc<RefCell<Vec<NodeId>>> = Rc::clone(&hooked_scroll_nodes);
            let scroll_obs_for_layout: ChromeScrollObserver = scroll_observer.clone();
            let hide_state_for_layout: Rc<Cell<ChromeScrollAutoHideState>> =
                Rc::clone(&scroll_hide_state);
            let drawer_portal_left_layout: Rc<Cell<f32>> = Rc::clone(&drawer_portal_left_cell);
            let drawer_logo_anchor_layout: Rc<Cell<(f32, f32, f32, f32)>> =
                Rc::clone(&drawer_logo_anchor_cell);
            let _: Effect = Effect::new(move || {
                let bp: Breakpoint = bp_sig.get();
                let vp: Size = vp_sig.get();
                let safe: SafeAreaInsets = safe_sig.get();
                let is_fullscreen: bool = fs_active_sig.get() || ctx_fs_sig.get();
                let was_fullscreen: bool = prev_fullscreen.replace(is_fullscreen);
                let exited_fullscreen: bool = was_fullscreen && !is_fullscreen;
                let auto_hide_active: bool = auto_hide_chrome_signal
                    .map_or(auto_hide_enabled, |sig: Signal<bool>| sig.get());
                let prev_vp: Size = prev_vp_size.replace(vp);
                let vp_resized: bool = (prev_vp.get_width() - vp.get_width()).abs() > 1.0
                    || (prev_vp.get_height() - vp.get_height()).abs() > 1.0;
                let reset_hide_for_fs: bool = is_fullscreen || exited_fullscreen;
                if !auto_hide_active {
                    let _: bool = chrome_hidden.set_if_changed(false);
                    hide_state_for_layout.set(ChromeScrollAutoHideState::default());
                } else if reset_hide_for_fs || vp_resized {
                    let was_hidden_now: bool = chrome_hidden.get_untracked();
                    let _: bool = chrome_hidden.set_if_changed(false);
                    let mut next_tracker: ChromeScrollAutoHideState =
                        ChromeScrollAutoHideState::default();
                    if vp_resized && was_hidden_now {
                        next_tracker.reset_with_suppression(2);
                    }
                    hide_state_for_layout.set(next_tracker);
                }
                let is_chrome_hidden: bool =
                    auto_hide_active && !is_fullscreen && chrome_hidden.get();
                if auto_hide_active && has_managed_outlet {
                    Self::attach_outlet_scroll_observers(
                        &handle_layout,
                        main_content,
                        &hooked_for_layout,
                        &scroll_obs_for_layout,
                    );
                }
                let vp_w: f32 = vp.get_width().max(CHROME_MIN_VIEWPORT_CLAMP);
                let vp_h: f32 = vp.get_height().max(CHROME_MIN_VIEWPORT_CLAMP);
                let shell_mode: EuvShellLayoutMode = EuvShellLayoutMode::from_viewport_width(vp_w);
                let is_desktop: bool = shell_mode.is_desktop();
                let is_mobile: bool = shell_mode.is_mobile();
                if let Some(mode_sig) = layout_mode_opt {
                    let _: bool = mode_sig.set_if_changed(shell_mode);
                }
                let chrome_metrics: ShellViewportMetrics = ShellViewportMetrics::new(
                    vp_w,
                    vp_h,
                    safe,
                    has_bottom_nav,
                    is_fullscreen,
                    is_chrome_hidden,
                    bp.is_compact(),
                );
                let chrome: ResolvedChromeLayout = EuvChromeLayoutPolicy::resolve(&chrome_metrics);
                let show_bottom_nav: bool = chrome.get_show_dock();
                let dock_frameless: bool = chrome.get_dock_frameless();
                dock_frameless_layout.set(dock_frameless);
                let overlay_top_bar: bool =
                    !is_fullscreen && auto_hide_active && chrome.get_top_bar_allow_auto_hide();
                let top_hidden: bool = overlay_top_bar && is_chrome_hidden;
                let dock_hidden: bool = is_chrome_hidden && chrome.get_dock_allow_auto_hide();
                let was_top_hidden: bool = prev_top_hidden.replace(top_hidden);
                let was_dock_hidden: bool = prev_dock_hidden.replace(dock_hidden);
                let top_toggled: bool = !vp_resized
                    && !is_fullscreen
                    && !exited_fullscreen
                    && was_top_hidden != top_hidden;
                let dock_toggled: bool = !vp_resized
                    && !is_fullscreen
                    && !exited_fullscreen
                    && was_dock_hidden != dock_hidden;
                let live_layout_tok: ThemeTokens = live_tokens_untracked(tokens);
                let top_inset: f32 = safe.get_top().max(0.0);
                let bottom_inset: f32 = safe.get_bottom().max(0.0);
                let left_inset: f32 = safe.get_left().max(0.0);
                let right_inset: f32 = safe.get_right().max(0.0);
                let mobile_bar_h: f32 = chrome.get_mobile_header_height();
                let mobile_bar_pad: Edges = chrome.get_mobile_header_padding();
                let desktop_corner_top: f32 = if top_inset <= 0.0 && mobile_bar_pad.get_top() > 0.0
                {
                    mobile_bar_pad.get_top()
                } else {
                    0.0
                };
                let desktop_bar_h: f32 = if chrome.get_top_bar_in_safe_area() {
                    mobile_bar_h
                } else if top_inset > 0.0 {
                    top_inset + SHELL_DESKTOP_HEADER_HEIGHT
                } else {
                    desktop_corner_top + SHELL_DESKTOP_HEADER_HEIGHT
                };
                let desktop_bar_pad: Edges = if chrome.get_top_bar_in_safe_area() {
                    mobile_bar_pad
                } else {
                    Edges::new(
                        if top_inset > 0.0 {
                            top_inset
                        } else {
                            desktop_corner_top
                        },
                        (SPACE_MD + right_inset).max(mobile_bar_pad.get_right()),
                        0.0,
                        (SPACE_MD + left_inset).max(mobile_bar_pad.get_left()),
                    )
                };
                let dock_w: f32 = chrome.get_dock_width();
                let dock_h: f32 = chrome.get_dock_height();
                let dock_left: f32 = chrome.get_dock_left();
                let dock_top: Option<f32> = chrome.get_dock_top();
                let dock_bottom: Option<f32> = chrome.get_dock_bottom();
                let dock_hide_dx: f32 = chrome.get_dock_hide_dx();
                let dock_hide_dy: f32 = chrome.get_dock_hide_dy();
                let base_stage_insets: Edges = chrome.get_route_stage_insets();
                let stage_top: f32 = if overlay_top_bar && !chrome.get_top_bar_in_safe_area() {
                    chrome.get_mobile_header_top_inset()
                } else {
                    base_stage_insets.get_top()
                };
                let route_stage_insets: Edges = Edges::new(
                    stage_top,
                    base_stage_insets.get_right(),
                    base_stage_insets.get_bottom(),
                    base_stage_insets.get_left(),
                );
                let active_top_h: f32 = if is_desktop {
                    desktop_bar_h
                } else {
                    mobile_bar_h
                };
                let body_h: f32 = if is_fullscreen || overlay_top_bar {
                    vp_h
                } else {
                    (vp_h - active_top_h - div_h).max(96.0)
                };
                let main_h: f32 =
                    (body_h - route_stage_insets.get_top() - route_stage_insets.get_bottom())
                        .max(64.0);
                if is_desktop || is_fullscreen {
                    let _: bool = menu_open.set_if_changed(false);
                    let _: bool = drawer_expanded.set_if_changed(false);
                    drawer_da_layout.set(false);
                    drawer_dm_layout.set(false);
                }
                let drawer_vp_w: f32 = vp.get_width().max(320.0);
                let drawer_vp_h: f32 = vp.get_height().max(240.0);
                let left_safe_rail_active: bool = show_bottom_nav
                    && chrome.get_dock_placement() == NavDockPlacement::LeftSafeRail;
                let drawer_portal_left: f32 = if left_safe_rail_active {
                    left_inset
                } else {
                    0.0
                };
                let drawer_portal_w: f32 = (drawer_vp_w - drawer_portal_left).max(120.0);
                drawer_portal_left_layout.set(drawer_portal_left);
                let drawer_avail_w: f32 = drawer_portal_w.max(224.0);
                let drawer_def_w: f32 = (drawer_avail_w * 0.68)
                    .clamp(224.0, 256.0)
                    .min(drawer_portal_w);
                let drawer_max_w: f32 = (drawer_avail_w * 0.88)
                    .clamp(drawer_def_w + 40.0, 380.0)
                    .min(drawer_portal_w);
                let drawer_target_w: f32 = if drawer_expanded.get() {
                    drawer_max_w
                } else {
                    drawer_def_w
                };
                let desktop_disp: Display = if is_fullscreen || is_mobile {
                    Display::None
                } else {
                    Display::Flex
                };
                let mut deferred_page_edges: Option<Edges> = None;
                handle_layout.with_write(
                    |tree: &mut SceneTree| {
                        let target_sidebar_parent: NodeId =
                            if is_mobile { drawer_scroll } else { nav_rail };
                        let cur_parent: Option<NodeId> =
                            tree.get_node(sidebar).and_then(SceneNode::parent_id);
                        let reparented_sidebar: bool = cur_parent != Some(target_sidebar_parent);
                        if reparented_sidebar {
                            tree.append_child(target_sidebar_parent, sidebar);
                        }
                        if let Some(sn) = tree.get_node_mut(sidebar) {
                            sn.get_mut_style().get_mut_layout().set_flex_shrink(0.0);
                        }
                        if let Some(footer_id) = sidebar_footer {
                            let cur_f: Option<NodeId> =
                                tree.get_node(footer_id).and_then(SceneNode::parent_id);
                            if cur_f != Some(target_sidebar_parent) || reparented_sidebar {
                                tree.append_child(target_sidebar_parent, footer_id);
                            }
                            if let Some(fn_node) = tree.get_node_mut(footer_id) {
                                fn_node
                                    .get_mut_style()
                                    .get_mut_layout()
                                    .set_flex_shrink(0.0);
                            }
                        }
                        let cur_sp: Option<NodeId> = tree
                            .get_node(sidebar_safe_spacer)
                            .and_then(SceneNode::parent_id);
                        if cur_sp != Some(target_sidebar_parent) || reparented_sidebar {
                            tree.append_child(target_sidebar_parent, sidebar_safe_spacer);
                        }
                        let dirty_l: u16 = DIRTY_LAYOUT | DIRTY_SUBTREE_LAYOUT;
                        let mask_all: u16 = dirty_l | DIRTY_PAINT;
                        if let Some(sp_n) = tree.get_node_mut(sidebar_safe_spacer) {
                            let sp_height: f32 = SPACE_LG + bottom_inset;
                            sp_n.get_mut_style()
                                .get_mut_layout()
                                .set_display(Display::Flex)
                                .set_height(Length::Px(sp_height))
                                .set_flex_shrink(0.0);
                            tree.mark_dirty(sidebar_safe_spacer, mask_all);
                        }
                        tree.mark_dirty(sidebar, mask_all);
                        scratch_children.clear();
                        if tree.get_node(sidebar).is_some() {
                            scratch_children.extend(tree.children_iter(sidebar));
                        }
                        for child_id in scratch_children.iter().copied() {
                            tree.mark_dirty(child_id, mask_all);
                        }
                        if let Some(n) = tree.get_node_mut(top_bar) {
                            n.get_mut_style()
                                .get_mut_layout()
                                .set_display(Display::Flex)
                                .set_height(Length::Px(mobile_bar_h))
                                .set_padding(mobile_bar_pad);
                            tree.mark_dirty(top_bar, mask_all);
                        }
                        if let Some(n) = tree.get_node_mut(top_bar_divider) {
                            let div_l: f32 = chrome.get_top_divider_left_inset();
                            let div_r: f32 = chrome.get_top_divider_right_inset();
                            n.get_mut_style()
                                .get_mut_layout()
                                .set_display(Display::Flex)
                                .set_width(Length::Px((vp_w - div_l - div_r).max(0.0)))
                                .set_margin(Edges::new(0.0, div_r, 0.0, div_l));
                            tree.mark_dirty(top_bar_divider, mask_all);
                        }
                        if let Some(n) = tree.get_node_mut(desktop_top_bar) {
                            n.get_mut_style()
                                .get_mut_layout()
                                .set_display(Display::Flex)
                                .set_height(Length::Px(desktop_bar_h))
                                .set_padding(desktop_bar_pad);
                            tree.mark_dirty(desktop_top_bar, mask_all);
                        }
                        if let Some(n) = tree.get_node_mut(desktop_top_divider) {
                            n.get_mut_style()
                                .get_mut_layout()
                                .set_display(Display::Flex);
                            tree.mark_dirty(desktop_top_divider, mask_all);
                        }
                        let target_top_host: NodeId = if overlay_top_bar {
                            top_chrome_portal
                        } else {
                            top_chrome_inflow_slot
                        };
                        for bar_chrome in [top_bar_chrome, desktop_top_chrome].into_iter() {
                            let cur_top_parent: Option<NodeId> =
                                tree.get_node(bar_chrome).and_then(SceneNode::parent_id);
                            if cur_top_parent != Some(target_top_host) {
                                tree.append_child(target_top_host, bar_chrome);
                            }
                        }
                        if let Some(n) = tree.get_node_mut(top_chrome_inflow_slot) {
                            n.get_mut_style().get_mut_layout().set_display(
                                if is_fullscreen || overlay_top_bar {
                                    Display::None
                                } else {
                                    Display::Flex
                                },
                            );
                            tree.mark_dirty(top_chrome_inflow_slot, mask_all);
                        }
                        if let Some(n) = tree.get_node_mut(top_chrome_portal) {
                            let st: &mut Style = n.get_mut_style();
                            st.get_mut_layout()
                                .set_display(if overlay_top_bar {
                                    Display::Flex
                                } else {
                                    Display::None
                                })
                                .set_width(Length::Px(vp_w))
                                .set_height(Length::Px(active_top_h + div_h));
                            st.get_mut_paint().set_pointer_events(
                                if overlay_top_bar && !top_hidden {
                                    PointerEvents::Auto
                                } else {
                                    PointerEvents::None
                                },
                            );
                            tree.mark_dirty(top_chrome_portal, mask_all);
                        }
                        let mobile_chrome_active: bool = !is_fullscreen && is_mobile;
                        Self::sync_top_chrome_bar(
                            tree,
                            top_bar_chrome,
                            mobile_chrome_active,
                            top_hidden,
                            top_toggled,
                            mobile_bar_h + div_h,
                        );
                        let desktop_chrome_active: bool = !is_fullscreen && is_desktop;
                        Self::sync_top_chrome_bar(
                            tree,
                            desktop_top_chrome,
                            desktop_chrome_active,
                            top_hidden,
                            top_toggled,
                            desktop_bar_h + div_h,
                        );
                        if let Some(n) = tree.get_node_mut(body_row) {
                            n.get_mut_style()
                                .get_mut_layout()
                                .set_height(Length::Px(body_h));
                            tree.mark_dirty(body_row, mask_all);
                        }
                        if let Some(n) = tree.get_node_mut(content_column) {
                            let st: &mut Style = n.get_mut_style();
                            st.get_mut_layout().set_height(Length::Px(body_h));
                            st.get_mut_paint()
                                .set_stop_scroll_propagation(is_chrome_hidden);
                            tree.mark_dirty(content_column, mask_all);
                        }
                        if let Some(n) = tree.get_node_mut(nav_divider) {
                            n.get_mut_style()
                                .get_mut_layout()
                                .set_display(desktop_disp)
                                .set_height(Length::Px(body_h));
                            tree.mark_dirty(nav_divider, mask_all);
                        }
                        if let Some(n) = tree.get_node_mut(nav_rail) {
                            let rail_top_pad: f32 = if overlay_top_bar {
                                SPACE_MD + desktop_bar_h + div_h
                            } else {
                                SPACE_MD
                            };
                            let rail_left_pad: f32 =
                                (SPACE_SM + left_inset).max(mobile_bar_pad.get_left());
                            n.get_mut_style()
                                .get_mut_layout()
                                .set_display(desktop_disp)
                                .set_width(Length::Px(SHELL_DESKTOP_SIDEBAR_WIDTH))
                                .set_height(Length::Px(body_h))
                                .set_padding(Edges::new(
                                    rail_top_pad,
                                    SPACE_SM,
                                    0.0,
                                    rail_left_pad,
                                ));
                            tree.mark_dirty(nav_rail, mask_all);
                        }
                        let main_pad: f32 = if is_desktop {
                            SPACE_MD
                        } else if bp.is_compact() {
                            SPACE_SM
                        } else {
                            SPACE_MD
                        };
                        let overlay_top_pad: f32 = if overlay_top_bar {
                            (active_top_h + div_h - route_stage_insets.get_top()).max(0.0)
                        } else {
                            0.0
                        };
                        let page_top_pad: f32 = main_pad + overlay_top_pad;
                        let main_bottom_pad: f32 = main_pad + chrome.get_content_extra_bottom_pad();
                        let page_edges: Edges =
                            Edges::new(page_top_pad, main_pad, main_bottom_pad, main_pad);
                        deferred_page_edges = Some(page_edges);
                        if let Some(cn) = tree.get_node_mut(content_column) {
                            cn.get_mut_style()
                                .get_mut_layout()
                                .set_padding(route_stage_insets)
                                .set_overflow(Overflow::Hidden);
                            tree.mark_dirty(content_column, mask_all);
                        }
                        if let Some(n) = tree.get_node_mut(main_area) {
                            let lay: &mut LayoutStyle = n.get_mut_style().get_mut_layout();
                            lay.set_height(Length::Px(main_h));
                            if has_managed_outlet {
                                lay.set_padding(Edges::all(0.0))
                                    .set_overflow(Overflow::Hidden)
                                    .set_row_gap(0.0)
                                    .set_column_gap(0.0);
                            } else {
                                let main_gap: f32 = if is_mobile && bp.is_compact() {
                                    SPACE_MD
                                } else {
                                    SPACE_LG
                                };
                                lay.set_padding(page_edges)
                                    .set_row_gap(main_gap)
                                    .set_column_gap(main_gap);
                            }
                            tree.mark_dirty(main_area, mask_all);
                        }
                        if has_managed_outlet && page_padding.is_none() {
                            scratch_children.clear();
                            if tree.get_node(main_content).is_some() {
                                scratch_children.extend(tree.children_iter(main_content));
                            }
                            for kid in scratch_children.iter().copied() {
                                if let Some(kn) = tree.get_node_mut(kid)
                                    && matches!(kn.get_kind(), NodeKind::ScrollView)
                                {
                                    kn.get_mut_style().get_mut_layout().set_padding(page_edges);
                                    tree.mark_dirty(kid, mask_all);
                                }
                            }
                        }
                        if !show_bottom_nav {
                            tree.cancel_subtree_transitions(bottom_bar_host);
                            if let Some(n) = tree.get_node_mut(bottom_bar_host) {
                                let st: &mut Style = n.get_mut_style();
                                st.get_mut_layout().set_display(Display::None);
                                st.get_mut_paint()
                                    .set_pointer_events(PointerEvents::None)
                                    .set_opacity(1.0)
                                    .set_transform(Transform2D::default());
                            }
                            tree.mark_dirty(bottom_bar_host, mask_all);
                        } else if dock_hidden {
                            if dock_toggled {
                                tree.cancel_subtree_transitions(bottom_bar_host);
                                if let Some(n) = tree.get_node_mut(bottom_bar_host) {
                                    let st: &mut Style = n.get_mut_style();
                                    st.get_mut_layout()
                                        .set_display(Display::Flex)
                                        .set_width(Length::Px(dock_w))
                                        .set_height(Length::Px(dock_h))
                                        .set_left(Some(dock_left))
                                        .set_bottom(dock_bottom)
                                        .set_right(None)
                                        .set_top(dock_top);
                                    Self::apply_dock_host_surface(
                                        st,
                                        dock_frameless,
                                        dock_host_pad,
                                        live_layout_tok,
                                    );
                                    st.get_mut_paint()
                                        .set_pointer_events(PointerEvents::None)
                                        .set_opacity(1.0)
                                        .set_transform(Transform2D::default());
                                }
                                tree.mark_dirty(bottom_bar_host, mask_all);
                                tree.start_transition(
                                    NodeTransition::slide_fade(
                                        bottom_bar_host,
                                        Point::new(0.0, 0.0),
                                        Point::new(dock_hide_dx, dock_hide_dy),
                                        1.0,
                                        0.0,
                                        motion_duration(MOTION_EMPHASIZED_SECS),
                                        true,
                                    )
                                    .with_easing(MOTION_EASE_EXIT),
                                );
                            } else {
                                tree.cancel_subtree_transitions(bottom_bar_host);
                                if let Some(n) = tree.get_node_mut(bottom_bar_host) {
                                    let st: &mut Style = n.get_mut_style();
                                    st.get_mut_layout()
                                        .set_display(Display::None)
                                        .set_width(Length::Px(dock_w))
                                        .set_height(Length::Px(dock_h))
                                        .set_left(Some(dock_left))
                                        .set_bottom(dock_bottom)
                                        .set_right(None)
                                        .set_top(dock_top);
                                    Self::apply_dock_host_surface(
                                        st,
                                        dock_frameless,
                                        dock_host_pad,
                                        live_layout_tok,
                                    );
                                    st.get_mut_paint()
                                        .set_pointer_events(PointerEvents::None)
                                        .set_opacity(0.0)
                                        .set_transform(Transform2D::new(
                                            dock_hide_dx,
                                            dock_hide_dy,
                                            1.0,
                                            1.0,
                                            0.0,
                                        ));
                                }
                                tree.mark_dirty(bottom_bar_host, mask_all);
                            }
                        } else {
                            tree.cancel_subtree_transitions(bottom_bar_host);
                            if let Some(n) = tree.get_node_mut(bottom_bar_host) {
                                let st: &mut Style = n.get_mut_style();
                                st.get_mut_layout()
                                    .set_display(Display::Flex)
                                    .set_width(Length::Px(dock_w))
                                    .set_height(Length::Px(dock_h))
                                    .set_left(Some(dock_left))
                                    .set_bottom(dock_bottom)
                                    .set_right(None)
                                    .set_top(dock_top);
                                Self::apply_dock_host_surface(
                                    st,
                                    dock_frameless,
                                    dock_host_pad,
                                    live_layout_tok,
                                );
                                st.get_mut_paint()
                                    .set_pointer_events(PointerEvents::Auto)
                                    .set_opacity(if dock_toggled { 0.0 } else { 1.0 })
                                    .set_transform(if dock_toggled {
                                        Transform2D::new(dock_hide_dx, dock_hide_dy, 1.0, 1.0, 0.0)
                                    } else {
                                        Transform2D::default()
                                    });
                            }
                            tree.mark_dirty(bottom_bar_host, mask_all);
                            if let Some(bn_node) = bottom_nav {
                                tree.mark_dirty(bn_node, mask_all);
                            }
                            if dock_toggled {
                                tree.start_transition(
                                    NodeTransition::slide_fade(
                                        bottom_bar_host,
                                        Point::new(dock_hide_dx, dock_hide_dy),
                                        Point::new(0.0, 0.0),
                                        0.0,
                                        1.0,
                                        motion_duration(MOTION_EMPHASIZED_SECS),
                                        false,
                                    )
                                    .with_easing(MOTION_EASE_ENTER),
                                );
                            }
                        }
                        if is_desktop || is_fullscreen {
                            tree.cancel_subtree_transitions(drawer_portal);
                            tree.cancel_subtree_transitions(drawer_panel);
                            if let Some(n) = tree.get_node_mut(drawer_portal) {
                                let st: &mut Style = n.get_mut_style();
                                st.get_mut_layout().set_display(Display::None);
                                st.get_mut_paint()
                                    .set_pointer_events(PointerEvents::None)
                                    .set_opacity(1.0)
                                    .set_transform(Transform2D::default());
                            }
                            if let Some(n) = tree.get_node_mut(drawer_panel) {
                                n.get_mut_style()
                                    .get_mut_paint()
                                    .set_opacity(1.0)
                                    .set_transform(Transform2D::default());
                            }
                            tree.mark_dirty(drawer_portal, mask_all);
                        }
                        if let Some(n) = tree.get_node_mut(drawer_portal) {
                            n.get_mut_style()
                                .get_mut_layout()
                                .set_left(Some(drawer_portal_left))
                                .set_right(Some(0.0))
                                .set_width(Length::Px(drawer_portal_w))
                                .set_height(Length::Px(drawer_vp_h))
                                .set_overflow(Overflow::Hidden);
                            tree.mark_dirty(drawer_portal, mask_all);
                        }
                        if let Some(n) = tree.get_node_mut(drawer_panel) {
                            n.get_mut_style()
                                .get_mut_layout()
                                .set_height(Length::Px(drawer_vp_h));
                            tree.mark_dirty(drawer_panel, mask_all);
                        }
                        if let Some(n) = tree.get_node_mut(drawer_scroll) {
                            let top_logo_x: f32 = mobile_bar_pad.get_left();
                            let top_bar_inner_h: f32 = (mobile_bar_h
                                - mobile_bar_pad.get_top()
                                - mobile_bar_pad.get_bottom())
                            .max(0.0);
                            let top_logo_y: f32 = mobile_bar_pad.get_top()
                                + ((top_bar_inner_h - SHELL_BRAND_BADGE_SIZE) * 0.5).max(0.0);
                            drawer_logo_anchor_layout.set((
                                top_logo_x,
                                top_logo_y,
                                drawer_portal_left,
                                bottom_inset,
                            ));
                            let drawer_bw: f32 = live_layout_tok.get_geometry().get_border_width();
                            let drawer_top_pad: f32 = (top_logo_y - drawer_bw).max(0.0);
                            let drawer_left_pad: f32 =
                                (top_logo_x - drawer_portal_left - drawer_bw).max(0.0);
                            n.get_mut_style()
                                .get_mut_layout()
                                .set_height(Length::Px(drawer_vp_h))
                                .set_padding(Edges::new(
                                    drawer_top_pad,
                                    SPACE_SM,
                                    SPACE_MD + bottom_inset,
                                    drawer_left_pad,
                                ));
                            tree.mark_dirty(drawer_scroll, mask_all);
                        }
                        let drawer_closing: bool = !menu_open.get_untracked()
                            && tree.get_node(drawer_portal).is_some_and(|n: &SceneNode| {
                                n.style_ref().get_layout().get_display() != Display::None
                            });
                        if !drawer_closing {
                            let drawer_w_len: Length = Length::Px(drawer_target_w);
                            let drawer_resized: bool =
                                if let Some(n) = tree.get_node_mut(drawer_panel) {
                                    let changed: bool =
                                        n.style_ref().get_layout().get_width() != drawer_w_len;
                                    n.get_mut_style().get_mut_layout().set_width(drawer_w_len);
                                    if changed {
                                        n.get_mut_style()
                                            .get_mut_paint()
                                            .set_transform(Transform2D::default());
                                    }
                                    tree.mark_dirty(drawer_panel, mask_all);
                                    changed
                                } else {
                                    false
                                };
                            if drawer_resized {
                                tree.cancel_subtree_transitions(drawer_panel);
                            }
                        }
                        tree.mark_dirty(root, mask_all);
                    },
                    (),
                );
                if let (Some(pad_sig), Some(edges)) = (page_padding, deferred_page_edges) {
                    let _: bool = pad_sig.set_if_changed(edges);
                }
                if is_fullscreen != was_fullscreen {
                    notify_frame_needed();
                }
            });
            let last_g_seq: Rc<Cell<u64>> = Rc::new(Cell::new(
                gesture_sig
                    .get_untracked()
                    .map(|ev: GestureEvent| ev.get_sequence())
                    .unwrap_or(0),
            ));
            let handle_swipe: SceneHandle = handle.clone();
            let drag_was_active: Rc<Cell<bool>> = Rc::new(Cell::new(false));
            let swipe_route_committed: Rc<Cell<bool>> = Rc::new(Cell::new(false));
            let swipe_route_committed_drag: Rc<Cell<bool>> = Rc::clone(&swipe_route_committed);
            let swipe_routes_drag: Rc<[String]> = Rc::clone(&swipe_routes_rc);
            let _: Effect = Effect::new(move || {
                let raw_dx: f32 = swipe_drag_sig.get();
                let app_state: AppState = app_state_sig.get();
                let is_fullscreen: bool = fs_active_sig.get() || ctx_fs_sig.get();
                let overlay_count: usize = overlay_count_sig.get();
                let swipe_enabled: bool =
                    swipe_routes_enabled.is_none_or(|sig: Signal<bool>| sig.get());
                if has_managed_outlet
                    || menu_open.get_untracked()
                    || overlay_count > 0
                    || is_fullscreen
                    || app_state != AppState::Active
                    || !swipe_enabled
                    || swipe_routes_drag.is_empty()
                {
                    if drag_was_active.replace(false) {
                        handle_swipe.with_write(
                            |tree: &mut SceneTree| {
                                tree.cancel_subtree_transitions(main_area);
                                if let Some(n) = tree.get_node_mut(main_area) {
                                    n.get_mut_style()
                                        .get_mut_paint()
                                        .set_transform(Transform2D::default());
                                    tree.mark_dirty(main_area, DIRTY_PAINT);
                                }
                            },
                            (),
                        );
                    }
                    return;
                }
                if raw_dx.abs() > 1.0 {
                    drag_was_active.set(true);
                    let damped_tx: f32 = (raw_dx * 0.36).clamp(-120.0, 120.0);
                    handle_swipe.with_write(
                        |tree: &mut SceneTree| {
                            tree.cancel_subtree_transitions(main_area);
                            if let Some(n) = tree.get_node_mut(main_area) {
                                n.get_mut_style()
                                    .get_mut_paint()
                                    .set_transform(Transform2D::new(damped_tx, 0.0, 1.0, 1.0, 0.0));
                                tree.mark_dirty(main_area, DIRTY_PAINT);
                            }
                        },
                        (),
                    );
                } else if drag_was_active.replace(false) {
                    if swipe_route_committed_drag.replace(false) {
                        handle_swipe.with_write(
                            |tree: &mut SceneTree| {
                                tree.cancel_subtree_transitions(main_area);
                                if let Some(n) = tree.get_node_mut(main_area) {
                                    n.get_mut_style()
                                        .get_mut_paint()
                                        .set_transform(Transform2D::default());
                                    tree.mark_dirty(main_area, DIRTY_PAINT);
                                }
                            },
                            (),
                        );
                    } else {
                        handle_swipe.with_write(
                            |tree: &mut SceneTree| {
                                let cur_tx: f32 = tree
                                    .get_node(main_area)
                                    .map(|n: &SceneNode| {
                                        n.style_ref().get_paint().get_transform().get_translate_x()
                                    })
                                    .unwrap_or(0.0);
                                if cur_tx.abs() > 0.5 {
                                    tree.start_transition(
                                        NodeTransition::slide_fade(
                                            main_area,
                                            Point::new(cur_tx, 0.0),
                                            Point::new(0.0, 0.0),
                                            1.0,
                                            1.0,
                                            motion_duration(MOTION_STANDARD_SECS),
                                            false,
                                        )
                                        .with_easing(MOTION_EASE_ENTER),
                                    );
                                }
                            },
                            (),
                        );
                    }
                }
            });
            let handle_swipe_reset: SceneHandle = handle.clone();
            let hide_state_for_gesture: Rc<Cell<ChromeScrollAutoHideState>> =
                Rc::clone(&scroll_hide_state);
            let _: Effect = Effect::new(move || {
                if let Some(ev) = gesture_sig.get() {
                    let seq: u64 = ev.get_sequence();
                    if seq != last_g_seq.replace(seq) {
                        if menu_open.get_untracked() {
                            if ev.get_kind() == GestureEventKind::SwipeLeft {
                                let _: bool = menu_open.set_if_changed(false);
                            }
                            return;
                        }
                        if EuvOverlayStack::active_count() > 0 || is_fullscreen_active() {
                            return;
                        }
                        let auto_hide_active: bool = auto_hide_chrome_signal
                            .map_or(auto_hide_enabled, |sig: Signal<bool>| sig.get_untracked());
                        if ev.get_kind() == GestureEventKind::SwipeDown
                            && auto_hide_active
                            && chrome_hidden.get_untracked()
                        {
                            hide_state_for_gesture.set(ChromeScrollAutoHideState::default());
                            let _: bool = chrome_hidden.set_if_changed(false);
                            return;
                        }
                        let is_mobile_now: bool = EuvShellLayoutMode::from_viewport_width(
                            vp_sig.get_untracked().get_width(),
                        )
                        .is_mobile();
                        let swipe_enabled: bool = swipe_routes_enabled
                            .is_none_or(|sig: Signal<bool>| sig.get_untracked());
                        let drawer_intent: bool =
                            ev.get_origin().get_x() <= 72.0 || ev.get_delta().get_x() >= 96.0;
                        if swipe_enabled
                            && !swipe_routes_rc.is_empty()
                            && let Some(route_sig) = route_signal
                        {
                            let cur_path: String = route_sig.get_untracked();
                            let cur_idx: usize = swipe_routes_rc
                                .iter()
                                .position(|r: &String| r.as_str() == cur_path.as_str())
                                .unwrap_or(0);
                            if ev.get_kind() == GestureEventKind::SwipeLeft
                                && cur_idx + 1 < swipe_routes_rc.len()
                            {
                                let next_path: String = swipe_routes_rc[cur_idx + 1].clone();
                                if route_sig.set_if_changed(next_path) {
                                    swipe_route_committed.set(true);
                                    handle_swipe_reset.with_write(
                                        |tree: &mut SceneTree| {
                                            tree.cancel_subtree_transitions(main_area);
                                            if let Some(n) = tree.get_node_mut(main_area) {
                                                n.get_mut_style()
                                                    .get_mut_paint()
                                                    .set_transform(Transform2D::default());
                                                tree.mark_dirty(main_area, DIRTY_PAINT);
                                            }
                                        },
                                        (),
                                    );
                                }
                            } else if ev.get_kind() == GestureEventKind::SwipeRight {
                                if cur_idx > 0 {
                                    let prev_path: String = swipe_routes_rc[cur_idx - 1].clone();
                                    if route_sig.set_if_changed(prev_path) {
                                        swipe_route_committed.set(true);
                                        handle_swipe_reset.with_write(
                                            |tree: &mut SceneTree| {
                                                tree.cancel_subtree_transitions(main_area);
                                                if let Some(n) = tree.get_node_mut(main_area) {
                                                    n.get_mut_style()
                                                        .get_mut_paint()
                                                        .set_transform(Transform2D::default());
                                                    tree.mark_dirty(main_area, DIRTY_PAINT);
                                                }
                                            },
                                            (),
                                        );
                                    }
                                } else if is_mobile_now && drawer_intent {
                                    let _: bool = menu_open.set_if_changed(true);
                                }
                            }
                        } else if is_mobile_now
                            && ev.get_kind() == GestureEventKind::SwipeRight
                            && drawer_intent
                        {
                            let _: bool = menu_open.set_if_changed(true);
                        }
                    }
                }
            });
            let applied_shell_tokens: Rc<Cell<ThemeTokens>> = Rc::new(Cell::new(init_tok));
            let handle_theme: SceneHandle = handle.clone();
            let drawer_logo_anchor_theme: Rc<Cell<(f32, f32, f32, f32)>> =
                Rc::clone(&drawer_logo_anchor_cell);
            let _: Effect = Effect::new(move || {
                let next_tok: ThemeTokens = match theme_state_opt.as_ref() {
                    Some(ts) => ts.get_tokens().get(),
                    None => use_live_tokens(tokens),
                };
                let prev_tok: ThemeTokens = applied_shell_tokens.replace(next_tok);
                if prev_tok == next_tok {
                    return;
                }
                let next_p: ThemePalette = next_tok.get_palette();
                let next_g: ThemeGeometry = next_tok.get_geometry();
                let next_bw: f32 = next_g.get_border_width();
                let next_div_h: f32 = next_bw.max(1.0);
                let next_rad_md: CornerRadius = CornerRadius::all(next_g.get_radius_md());
                let next_topbar_fg: Color = next_p.surface(SurfaceRole::Background).get_fg();
                let next_primary: SurfaceColors = next_p.surface(SurfaceRole::Primary);
                handle_theme.with_write(
                    |tree: &mut SceneTree| {
                        if let Some(n) = tree.get_node_mut(root) {
                            n.get_mut_style()
                                .get_mut_paint()
                                .set_background(Some(next_p.get_background()));
                            tree.mark_dirty(root, DIRTY_PAINT);
                        }
                        if let Some(n) = tree.get_node_mut(top_bar) {
                            n.get_mut_style()
                                .get_mut_paint()
                                .set_background(Some(next_p.get_card()));
                            tree.mark_dirty(top_bar, DIRTY_PAINT);
                        }
                        if let Some(n) = tree.get_node_mut(top_bar_divider) {
                            let st: &mut Style = n.get_mut_style();
                            st.get_mut_layout().set_height(Length::Px(next_div_h));
                            st.get_mut_paint().set_background(Some(next_p.get_border()));
                            tree.mark_dirty(top_bar_divider, DIRTY_LAYOUT | DIRTY_PAINT);
                        }
                        if let Some(n) = tree.get_node_mut(top_title_txt) {
                            n.get_mut_style()
                                .get_mut_text()
                                .set_color(next_p.get_foreground());
                            tree.mark_dirty(top_title_txt, DIRTY_PAINT);
                        }
                        if let Some(n) = tree.get_node_mut(desktop_top_bar) {
                            n.get_mut_style()
                                .get_mut_paint()
                                .set_background(Some(next_p.get_card()));
                            tree.mark_dirty(desktop_top_bar, DIRTY_PAINT);
                        }
                        if let Some(n) = tree.get_node_mut(desktop_top_divider) {
                            let st: &mut Style = n.get_mut_style();
                            st.get_mut_layout().set_height(Length::Px(next_div_h));
                            st.get_mut_paint().set_background(Some(next_p.get_border()));
                            tree.mark_dirty(desktop_top_divider, DIRTY_LAYOUT | DIRTY_PAINT);
                        }
                        if let Some(n) = tree.get_node_mut(desktop_brand_txt) {
                            n.get_mut_style()
                                .get_mut_text()
                                .set_color(next_p.get_foreground());
                            tree.mark_dirty(desktop_brand_txt, DIRTY_PAINT);
                        }
                        if let Some(n) = tree.get_node_mut(desktop_crumb_sep) {
                            n.get_mut_style()
                                .get_mut_text()
                                .set_color(next_p.get_muted_foreground());
                            tree.mark_dirty(desktop_crumb_sep, DIRTY_PAINT);
                        }
                        if let Some(n) = tree.get_node_mut(crumb_txt) {
                            n.get_mut_style()
                                .get_mut_text()
                                .set_color(next_p.get_muted_foreground());
                            tree.mark_dirty(crumb_txt, DIRTY_PAINT);
                        }
                        for (pill_opt, txt_opt) in [
                            (mobile_fps_pill, mobile_fps_txt),
                            (desktop_fps_pill, desktop_fps_txt),
                        ]
                        .into_iter()
                        {
                            if let Some(pill_id) = pill_opt
                                && let Some(n) = tree.get_node_mut(pill_id)
                            {
                                n.get_mut_style()
                                    .get_mut_paint()
                                    .set_background(Some(next_p.get_background()))
                                    .set_border(Border::new(next_bw, next_p.get_border()))
                                    .set_radius(next_rad_md);
                                tree.mark_dirty(pill_id, DIRTY_PAINT);
                            }
                            if let Some(txt_id) = txt_opt
                                && let Some(n) = tree.get_node_mut(txt_id)
                            {
                                n.get_mut_style().get_mut_text().set_color(next_topbar_fg);
                                tree.mark_dirty(txt_id, DIRTY_PAINT);
                            }
                        }
                        if show_menu_btn {
                            if let Some(n) = tree.get_node_mut(menu_btn_node) {
                                n.get_mut_style()
                                    .get_mut_paint()
                                    .set_background(Some(next_p.get_background()))
                                    .set_border(Border::new(next_bw, next_p.get_border()))
                                    .set_radius(next_rad_md);
                                tree.mark_dirty(menu_btn_node, DIRTY_PAINT);
                            }
                            if tree.get_node(menu_icon_node).is_some() {
                                tree.mark_dirty(menu_icon_node, DIRTY_PAINT);
                            }
                        }
                        for &badge_id in euv_brand_badges.iter() {
                            if let Some(n) = tree.get_node_mut(badge_id) {
                                n.get_mut_style()
                                    .get_mut_paint()
                                    .set_background(Some(next_p.get_background()))
                                    .set_border(Border::new(next_bw, next_p.get_border()))
                                    .set_radius(next_rad_md);
                                tree.mark_dirty(badge_id, DIRTY_PAINT);
                            }
                        }
                        for &(badge_id, txt_id) in initial_brand_badges.iter() {
                            if let Some(n) = tree.get_node_mut(badge_id) {
                                n.get_mut_style()
                                    .get_mut_paint()
                                    .set_background(Some(next_primary.get_bg()))
                                    .set_border(Border::new(next_bw, next_primary.get_border()))
                                    .set_radius(next_rad_md);
                                tree.mark_dirty(badge_id, DIRTY_PAINT);
                            }
                            if let Some(n) = tree.get_node_mut(txt_id) {
                                n.get_mut_style()
                                    .get_mut_text()
                                    .set_color(next_primary.get_fg());
                                tree.mark_dirty(txt_id, DIRTY_PAINT);
                            }
                        }
                        if let Some(n) = tree.get_node_mut(nav_rail) {
                            n.get_mut_style()
                                .get_mut_paint()
                                .set_background(Some(next_p.get_card()));
                            tree.mark_dirty(nav_rail, DIRTY_PAINT);
                        }
                        if let Some(n) = tree.get_node_mut(nav_divider) {
                            let st: &mut Style = n.get_mut_style();
                            st.get_mut_layout().set_width(Length::Px(next_div_h));
                            st.get_mut_paint().set_background(Some(next_p.get_border()));
                            tree.mark_dirty(nav_divider, DIRTY_LAYOUT | DIRTY_PAINT);
                        }
                        if let Some(n) = tree.get_node_mut(drawer_portal) {
                            n.get_mut_style()
                                .get_mut_paint()
                                .set_background(Some(next_p.get_overlay()));
                            tree.mark_dirty(drawer_portal, DIRTY_PAINT);
                        }
                        if let Some(n) = tree.get_node_mut(drawer_panel) {
                            n.get_mut_style()
                                .get_mut_paint()
                                .set_background(Some(next_p.get_card()))
                                .set_border(Border::new(next_bw, next_p.get_border()))
                                .set_shadow(Some(next_g.get_shadow_lg()));
                            tree.mark_dirty(drawer_panel, DIRTY_PAINT);
                        }
                        if let Some(n) = tree.get_node_mut(drawer_scroll) {
                            let (logo_x, logo_y, portal_l, bot_in): (f32, f32, f32, f32) =
                                drawer_logo_anchor_theme.get();
                            let d_top: f32 = (logo_y - next_bw).max(0.0);
                            let d_left: f32 = (logo_x - portal_l - next_bw).max(0.0);
                            n.get_mut_style().get_mut_layout().set_padding(Edges::new(
                                d_top,
                                SPACE_SM,
                                SPACE_MD + bot_in,
                                d_left,
                            ));
                            let dirty_l: u16 = DIRTY_LAYOUT | DIRTY_SUBTREE_LAYOUT;
                            tree.mark_dirty(drawer_scroll, dirty_l | DIRTY_PAINT);
                        }
                        if let Some(n) = tree.get_node_mut(drawer_brand_txt) {
                            n.get_mut_style()
                                .get_mut_text()
                                .set_color(next_p.get_foreground());
                            tree.mark_dirty(drawer_brand_txt, DIRTY_PAINT);
                        }
                        if let Some(n) = tree.get_node_mut(drawer_grabber_pill) {
                            n.get_mut_style().get_mut_paint().set_background(Some(
                                next_p.get_muted_foreground().with_alpha(128),
                            ));
                            tree.mark_dirty(drawer_grabber_pill, DIRTY_PAINT);
                        }
                        if has_bottom_nav && let Some(bn) = tree.get_node_mut(bottom_bar_host) {
                            Self::apply_dock_host_surface(
                                bn.get_mut_style(),
                                dock_frameless_theme.get(),
                                dock_host_pad,
                                next_tok,
                            );
                            tree.mark_dirty(bottom_bar_host, DIRTY_PAINT);
                        }
                        if let Some(actions_node) = top_bar_actions {
                            Self::mark_descendant_canvases_dirty(tree, actions_node);
                        }
                        if let Some(mob_act) = mobile_header_actions {
                            Self::mark_descendant_canvases_dirty(tree, mob_act);
                        }
                        if let Some(footer_id) = sidebar_footer {
                            remap_subtree_theme_in_place(tree, footer_id, prev_tok, next_tok);
                        }
                        if !has_managed_outlet {
                            remap_subtree_theme_in_place(tree, main_content, prev_tok, next_tok);
                        }
                    },
                    (),
                );
            });
            if let Some(route_sig) = route_signal {
                let prev_route: Rc<RefCell<String>> =
                    Rc::new(RefCell::new(route_sig.get_untracked()));
                let saved_scrolls: Rc<RefCell<HashMap<String, Point>>> =
                    Rc::new(RefCell::new(HashMap::new()));
                let handle_route_scroll: SceneHandle = handle.clone();
                let hooked_for_route: Rc<RefCell<Vec<NodeId>>> = Rc::clone(&hooked_scroll_nodes);
                let scroll_obs_for_route: ChromeScrollObserver = scroll_observer.clone();
                let hide_state_for_route: Rc<Cell<ChromeScrollAutoHideState>> =
                    Rc::clone(&scroll_hide_state);
                let _: Effect = Effect::new(move || {
                    let next_r: String = route_sig.get();
                    let prev_changed: Option<String> = prev_route.try_borrow_mut().ok().and_then(
                        |mut guard: RefMut<'_, String>| {
                            if *guard != next_r {
                                let old: String = guard.clone();
                                *guard = next_r.clone();
                                Some(old)
                            } else {
                                None
                            }
                        },
                    );
                    if let Some(old_r) = prev_changed {
                        let _: bool = menu_open.set_if_changed(false);
                        let auto_hide_active: bool = auto_hide_chrome_signal
                            .map_or(auto_hide_enabled, |sig: Signal<bool>| sig.get_untracked());
                        if auto_hide_active {
                            let mut next_tracker: ChromeScrollAutoHideState =
                                ChromeScrollAutoHideState::default();
                            if has_managed_outlet {
                                Self::attach_outlet_scroll_observers(
                                    &handle_route_scroll,
                                    main_content,
                                    &hooked_for_route,
                                    &scroll_obs_for_route,
                                );
                                let active_scroll_seed: Option<(NodeId, f32)> = handle_route_scroll
                                    .with_read(
                                        |tree: &SceneTree| {
                                            for kid in tree.children_iter(main_content) {
                                                if let Some(kn) = tree.get_node(kid)
                                                    && kn.get_alive()
                                                    && matches!(kn.get_kind(), NodeKind::ScrollView)
                                                    && kn.style_ref().get_layout().get_display()
                                                        != Display::None
                                                {
                                                    return Some((
                                                        kid,
                                                        kn.get_layout_box()
                                                            .get_scroll_offset()
                                                            .get_y(),
                                                    ));
                                                }
                                            }
                                            None
                                        },
                                        None,
                                    );
                                if let Some((active_node, seed_y)) = active_scroll_seed {
                                    next_tracker.reset(active_node, seed_y);
                                }
                            }
                            hide_state_for_route.set(next_tracker);
                        }
                        if !has_managed_outlet {
                            let mut restored_y: f32 = 0.0;
                            handle_route_scroll.with_write(
                                |tree: &mut SceneTree| {
                                    let cur_off: Point = tree
                                        .get_node(main_area)
                                        .map(|n: &SceneNode| n.get_layout_box().get_scroll_offset())
                                        .unwrap_or_default();
                                    let restore_off: Point = saved_scrolls
                                        .try_borrow_mut()
                                        .ok()
                                        .map(|mut map: RefMut<'_, HashMap<String, Point>>| {
                                            let _: Option<Point> = map.insert(old_r, cur_off);
                                            map.get(&next_r).copied().unwrap_or_default()
                                        })
                                        .unwrap_or_default();
                                    restored_y = restore_off.get_y();
                                    tree.set_scroll_offset(main_area, restore_off);
                                },
                                (),
                            );
                            if auto_hide_active {
                                let mut next_tracker: ChromeScrollAutoHideState =
                                    ChromeScrollAutoHideState::default();
                                next_tracker.reset(main_area, restored_y);
                                hide_state_for_route.set(next_tracker);
                            }
                        }
                    }
                });
            }
            Effect::new(move || {
                let is_open: bool = menu_open.get();
                let raw_vp_w: f32 = vp_sig.get_untracked().get_width();
                let is_desktop_now: bool =
                    EuvShellLayoutMode::from_viewport_width(raw_vp_w).is_desktop();
                if is_open
                    && (is_desktop_now || is_fullscreen_active() || ctx_fs_sig.get_untracked())
                {
                    prev_open.set(false);
                    let _: bool = menu_open.set_if_changed(false);
                    return;
                }
                let was_open: bool = prev_open.replace(is_open);
                if is_open == was_open {
                    return;
                }
                let vp_w: f32 = raw_vp_w.max(320.0);
                let vp_h: f32 = vp_sig.get_untracked().get_height().max(240.0);
                let portal_left: f32 = drawer_portal_left_cell.get();
                let portal_w: f32 = (vp_w - portal_left).max(120.0);
                let def_w: f32 = (portal_w.max(224.0) * 0.68)
                    .clamp(224.0, 256.0)
                    .min(portal_w);
                if is_open {
                    let auto_hide_active: bool = auto_hide_chrome_signal
                        .map_or(auto_hide_enabled, |sig: Signal<bool>| sig.get_untracked());
                    if auto_hide_active {
                        let _: bool = chrome_hidden.set_if_changed(false);
                    }
                    let _: bool = drawer_expanded.set_if_changed(false);
                    handle.with_write(
                        |tree: &mut SceneTree| {
                            let was_visible: bool =
                                tree.get_node(drawer_portal).is_some_and(|n: &SceneNode| {
                                    n.style_ref().get_layout().get_display() != Display::None
                                });
                            let start_opacity: f32 = if was_visible {
                                tree.get_node(drawer_portal)
                                    .map(|n: &SceneNode| {
                                        n.style_ref().get_paint().get_opacity().clamp(0.0, 1.0)
                                    })
                                    .unwrap_or(0.0)
                            } else {
                                0.0
                            };
                            let start_tx: f32 = if was_visible {
                                tree.get_node(drawer_panel)
                                    .map(|n: &SceneNode| {
                                        n.style_ref()
                                            .get_paint()
                                            .get_transform()
                                            .get_translate_x()
                                            .clamp(-def_w, 0.0)
                                    })
                                    .unwrap_or(-def_w)
                            } else {
                                -def_w
                            };
                            tree.cancel_subtree_transitions(drawer_portal);
                            tree.cancel_subtree_transitions(drawer_panel);
                            if let Some(n) = tree.get_node_mut(drawer_portal) {
                                let st: &mut Style = n.get_mut_style();
                                st.get_mut_layout()
                                    .set_display(Display::Flex)
                                    .set_left(Some(portal_left))
                                    .set_right(Some(0.0))
                                    .set_width(Length::Px(portal_w))
                                    .set_height(Length::Px(vp_h))
                                    .set_overflow(Overflow::Hidden);
                                st.get_mut_paint()
                                    .set_pointer_events(PointerEvents::Auto)
                                    .set_opacity(start_opacity)
                                    .set_transform(Transform2D::default());
                            }
                            let dirty_l: u16 = DIRTY_LAYOUT | DIRTY_SUBTREE_LAYOUT;
                            tree.mark_dirty(drawer_portal, dirty_l | DIRTY_PAINT);
                            if let Some(n) = tree.get_node_mut(drawer_panel) {
                                let st: &mut Style = n.get_mut_style();
                                st.get_mut_layout()
                                    .set_width(Length::Px(def_w))
                                    .set_height(Length::Px(vp_h));
                                st.get_mut_paint()
                                    .set_opacity(1.0)
                                    .set_transform(Transform2D::new(start_tx, 0.0, 1.0, 1.0, 0.0));
                                tree.mark_dirty(drawer_panel, dirty_l | DIRTY_PAINT);
                            }
                            if let Some(n) = tree.get_node_mut(drawer_scroll) {
                                n.get_mut_style()
                                    .get_mut_layout()
                                    .set_height(Length::Px(vp_h));
                                tree.mark_dirty(drawer_scroll, dirty_l | DIRTY_PAINT);
                            }
                            let cur_y: f32 = tree
                                .get_node(drawer_scroll)
                                .map(|n: &SceneNode| n.get_layout_box().get_scroll_offset().get_y())
                                .unwrap_or(0.0);
                            tree.set_scroll_offset(drawer_scroll, Point::new(0.0, cur_y));
                            drop(tree.update_focus(None));
                            tree.start_transition(
                                NodeTransition::fade(
                                    drawer_portal,
                                    start_opacity,
                                    1.0,
                                    motion_duration(MOTION_EMPHASIZED_SECS),
                                    false,
                                )
                                .with_easing(MOTION_EASE_ENTER),
                            );
                            tree.start_transition(
                                NodeTransition::slide_fade(
                                    drawer_panel,
                                    Point::new(start_tx, 0.0),
                                    Point::new(0.0, 0.0),
                                    1.0,
                                    1.0,
                                    motion_duration(MOTION_EMPHASIZED_SECS),
                                    false,
                                )
                                .with_easing(MOTION_EASE_ENTER),
                            );
                        },
                        (),
                    );
                } else {
                    drawer_da_close.set(false);
                    drawer_dm_close.set(false);
                    handle.with_write(
                        |tree: &mut SceneTree| {
                            let is_visible: bool =
                                tree.get_node(drawer_portal).is_some_and(|n: &SceneNode| {
                                    n.style_ref().get_layout().get_display() != Display::None
                                });
                            let cur_opacity: f32 = tree
                                .get_node(drawer_portal)
                                .map(|n: &SceneNode| {
                                    n.style_ref().get_paint().get_opacity().clamp(0.0, 1.0)
                                })
                                .unwrap_or(1.0);
                            let (cur_tx, panel_w): (f32, f32) = tree
                                .get_node(drawer_panel)
                                .map(|n: &SceneNode| {
                                    let tx: f32 =
                                        n.style_ref().get_paint().get_transform().get_translate_x();
                                    let layout_w: f32 = n.get_layout_box().get_bounds().get_width();
                                    let styled_w: f32 = match n.style_ref().get_layout().get_width()
                                    {
                                        Length::Px(px) if px > 40.0 => px,
                                        _ => def_w,
                                    };
                                    let w: f32 = if layout_w > 40.0 { layout_w } else { styled_w };
                                    (tx, w)
                                })
                                .unwrap_or((0.0, def_w));
                            tree.cancel_subtree_transitions(drawer_portal);
                            tree.cancel_subtree_transitions(drawer_panel);
                            let mut hover_stack: Vec<NodeId> = vec![drawer_portal];
                            while let Some(cur_id) = hover_stack.pop() {
                                if let Some(cur_n) = tree.get_node_mut(cur_id) {
                                    cur_n.get_mut_interaction().set_hovered(false);
                                    hover_stack.extend(tree.children_iter(cur_id));
                                }
                            }
                            if let Some(n) = tree.get_node_mut(drawer_portal) {
                                n.get_mut_style()
                                    .get_mut_paint()
                                    .set_pointer_events(PointerEvents::None);
                            }
                            if !is_visible {
                                if let Some(n) = tree.get_node_mut(drawer_portal) {
                                    let st: &mut Style = n.get_mut_style();
                                    st.get_mut_layout().set_display(Display::None);
                                    st.get_mut_paint()
                                        .set_opacity(1.0)
                                        .set_transform(Transform2D::default());
                                }
                                if let Some(n) = tree.get_node_mut(drawer_panel) {
                                    n.get_mut_style()
                                        .get_mut_paint()
                                        .set_opacity(1.0)
                                        .set_transform(Transform2D::default());
                                }
                                let dirty_l: u16 = DIRTY_LAYOUT | DIRTY_SUBTREE_LAYOUT;
                                tree.mark_dirty(drawer_portal, dirty_l | DIRTY_PAINT);
                                return;
                            }
                            tree.mark_dirty(drawer_portal, DIRTY_PAINT);
                            tree.start_transition(
                                NodeTransition::fade(
                                    drawer_portal,
                                    cur_opacity,
                                    0.0,
                                    motion_duration(MOTION_EMPHASIZED_SECS),
                                    true,
                                )
                                .with_easing(MOTION_EASE_EXIT),
                            );
                            tree.start_transition(
                                NodeTransition::slide_fade(
                                    drawer_panel,
                                    Point::new(cur_tx, 0.0),
                                    Point::new(-panel_w, 0.0),
                                    1.0,
                                    1.0,
                                    motion_duration(MOTION_EMPHASIZED_SECS),
                                    false,
                                )
                                .with_easing(MOTION_EASE_EXIT),
                            );
                        },
                        (),
                    );
                }
            })
        });
        ctx.get_scene().with_write(
            |tree: &mut SceneTree| {
                let mut owned_dots: Vec<NodeId> = Vec::with_capacity(2);
                if let Some(dot) = mobile_fps_dot {
                    owned_dots.push(dot);
                }
                if let Some(dot) = desktop_fps_dot {
                    owned_dots.push(dot);
                }
                if !owned_dots.is_empty() {
                    mark_theme_owned(tree, owned_dots.as_slice());
                }
                tree.attach_scope(root, scope);
            },
            (),
        );
        root
    }
}

/// Construction and mounting for `EuvDivider`.
impl EuvDivider {
    /// Creates a horizontal divider.
    ///
    /// # Arguments
    ///
    /// - `ThemeTokens` - Active design tokens.
    ///
    /// # Returns
    ///
    /// - `Self` - Horizontal divider.
    #[must_use]
    pub fn horizontal(tokens: ThemeTokens) -> Self {
        Self {
            vertical: false,
            tokens,
        }
    }

    /// Creates a vertical divider.
    ///
    /// # Arguments
    ///
    /// - `ThemeTokens` - Active design tokens.
    ///
    /// # Returns
    ///
    /// - `Self` - Vertical divider.
    #[must_use]
    pub fn vertical(tokens: ThemeTokens) -> Self {
        Self {
            vertical: true,
            tokens,
        }
    }
}

/// Declarative `#[component]` implementation for `EuvDivider`.
#[component]
/// Inherent implementation of [`EuvDivider`].
impl EuvDivider {
    /// Renders `EuvDivider` into the ambient framework-managed `Context`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Component descriptor reference.
    ///
    /// # Returns
    ///
    /// - `NodeId` - Mounted root scene node handle.
    fn render(&self) -> NodeId {
        let tok: ThemeTokens = live_tokens_untracked(self.get_tokens());
        let border_color: Color = tok.get_palette().get_border();
        let line_w: f32 = tok.get_geometry().get_border_width().max(1.0);
        let is_vert: bool = self.get_vertical();
        view! {
            view {
                style: {
                    width: if is_vert { Length::Px(line_w) } else { Length::Percent(100.0) }
                    height: if is_vert { Length::Percent(100.0) } else { Length::Px(line_w) }
                    background: border_color
                }
            }
        }
    }
}

/// Fluent section composition helpers for `EuvPage`.
impl EuvPage {
    /// Appends a section node below the page header.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source page wrapper.
    /// - `NodeId` - Mounted section node.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated page wrapper.
    #[must_use]
    pub fn section(mut self, node: NodeId) -> Self {
        self.get_mut_sections().push(node);
        self
    }

    /// Sets optional style overrides merged onto the root page container (default is full fluid width).
    ///
    /// # Arguments
    ///
    /// - `Self` - Source page wrapper.
    /// - `impl Into<Option<Style>>` - Style override or `None` for fluid width.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated page wrapper.
    #[must_use]
    pub fn style(mut self, style: impl Into<Option<Style>>) -> Self {
        self.set_style(style.into());
        self
    }
}

/// Declarative `#[component]` implementation for `EuvPage`.
#[component]
/// Inherent implementation of [`EuvPage`].
impl EuvPage {
    /// Renders `EuvPage` into the ambient framework-managed `Context`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Component descriptor reference.
    ///
    /// # Returns
    ///
    /// - `NodeId` - Mounted root scene node handle.
    fn render(&self) -> NodeId {
        let mut ctx: Context = current_context();
        let tokens: ThemeTokens = live_tokens_untracked(self.get_tokens());
        let opt_style: Option<Style> = self.get_style();
        let Self {
            title,
            subtitle,
            sections,
            ..
        } = self;
        let mut page_style: Style = Style::default();
        page_style
            .get_mut_layout()
            .set_flex_direction(FlexDirection::Column)
            .set_width(Length::Percent(100.0))
            .set_row_gap(SPACE_LG)
            .set_column_gap(SPACE_LG);
        if let Some(ov) = opt_style {
            let ov_lay: LayoutStyle = ov.get_layout();
            let def_lay: LayoutStyle = LayoutStyle::default();
            let dst_lay: &mut LayoutStyle = page_style.get_mut_layout();
            if ov_lay.get_width() != def_lay.get_width() {
                dst_lay.set_width(ov_lay.get_width());
            }
            if ov_lay.get_height() != def_lay.get_height() {
                dst_lay.set_height(ov_lay.get_height());
            }
            if ov_lay.get_min_width() != def_lay.get_min_width() {
                dst_lay.set_min_width(ov_lay.get_min_width());
            }
            if ov_lay.get_max_width() != def_lay.get_max_width() {
                dst_lay.set_max_width(ov_lay.get_max_width());
            }
            if ov_lay.get_min_height() != def_lay.get_min_height() {
                dst_lay.set_min_height(ov_lay.get_min_height());
            }
            if ov_lay.get_max_height() != def_lay.get_max_height() {
                dst_lay.set_max_height(ov_lay.get_max_height());
            }
            if ov_lay.get_padding() != def_lay.get_padding() {
                dst_lay.set_padding(ov_lay.get_padding());
            }
            if ov_lay.get_margin() != def_lay.get_margin() {
                dst_lay.set_margin(ov_lay.get_margin());
            }
            if ov_lay.get_row_gap() != def_lay.get_row_gap() {
                dst_lay.set_row_gap(ov_lay.get_row_gap());
            }
            if ov_lay.get_column_gap() != def_lay.get_column_gap() {
                dst_lay.set_column_gap(ov_lay.get_column_gap());
            }
            let ov_paint: PaintStyle = ov.get_paint();
            if let Some(bg) = ov_paint.background_color() {
                page_style.get_mut_paint().set_background(Some(bg));
            }
            let ov_text: TextStyle = ov.get_text();
            if ov_text.get_text_select() != TextStyle::default().get_text_select() {
                page_style
                    .get_mut_text()
                    .set_text_select(Some(ov_text.get_text_select()));
            }
        }
        let root: NodeId = view! {
            column {
                style: page_style
                EuvHeader {
                    title: title.clone()
                    subtitle: subtitle.clone()
                    tokens: tokens
                }
            }
        };
        if !sections.is_empty() {
            ctx.append_many(root, sections.as_slice());
        }
        root
    }
}

/// Fluent child composition helpers for `EuvActionRow`.
impl EuvActionRow {
    /// Appends a control node to the wrapping horizontal action bar.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source action row.
    /// - `NodeId` - Mounted control node.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated action row.
    #[must_use]
    pub fn child(mut self, node: NodeId) -> Self {
        self.get_mut_children().push(node);
        self
    }
}

/// Declarative `#[component]` implementation for `EuvActionRow`.
#[component]
/// Inherent implementation of [`EuvActionRow`].
impl EuvActionRow {
    /// Renders `EuvActionRow` into the ambient framework-managed `Context`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Component descriptor reference.
    ///
    /// # Returns
    ///
    /// - `NodeId` - Mounted root scene node handle.
    fn render(&self) -> NodeId {
        let mut ctx: Context = current_context();
        let Self { children } = self;
        let root: NodeId = view! {
            row {
                style: {
                    width: Length::Percent(100.0)
                    flex_wrap: FlexWrap::Wrap
                    align: AlignItems::Center
                    gap: SPACE_SM
                }
            }
        };
        if !children.is_empty() {
            ctx.get_scene().with_write(
                |tree: &mut SceneTree| {
                    for cid in children.iter().copied() {
                        let (label_len, is_switch_like): (usize, bool) = tree
                            .get_node(cid)
                            .map(|n: &SceneNode| {
                                let direct: usize = match n.get_kind() {
                                    NodeKind::Text(t) => t.chars().count(),
                                    _ => 0,
                                };
                                let child_max: usize = tree
                                    .children_iter(cid)
                                    .filter_map(|sub: NodeId| tree.get_node(sub))
                                    .map(|sub_n: &SceneNode| match sub_n.get_kind() {
                                        NodeKind::Text(t) => t.chars().count(),
                                        _ => 0,
                                    })
                                    .max()
                                    .unwrap_or(0);
                                let switch_like: bool = tree.child_count(cid) > 1
                                    || matches!(
                                        n.a11y_props().map(|a: A11yProps| a.get_role()),
                                        Some(A11yRole::Switch | A11yRole::Checkbox)
                                    );
                                (direct.max(child_max), switch_like)
                            })
                            .unwrap_or((0, false));
                        if let Some(n) = tree.get_node_mut(cid) {
                            let lay: &mut LayoutStyle = n.get_mut_style().get_mut_layout();
                            let fixed_w: bool = !matches!(lay.get_width(), Length::Auto);
                            if !fixed_w {
                                lay.set_flex_grow(1.0).set_flex_shrink(1.0);
                                if matches!(lay.get_min_width(), Length::Auto) {
                                    let min_w: f32 = if is_switch_like {
                                        ACTION_ROW_SWITCH_MIN_WIDTH
                                    } else {
                                        ((label_len as f32) * 7.2 + 24.0).clamp(
                                            ACTION_ROW_MIN_BTN_WIDTH,
                                            ACTION_ROW_MAX_BTN_WIDTH,
                                        )
                                    };
                                    lay.set_min_width(Length::Px(min_w));
                                }
                            }
                        }
                    }
                },
                (),
            );
            ctx.append_many(root, children.as_slice());
        }
        root
    }
}

/// Fluent card composition helpers for `EuvStatGrid`.
impl EuvStatGrid {
    /// Appends a KPI stat card node to the responsive grid.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source stat grid.
    /// - `NodeId` - Mounted stat card node.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated stat grid.
    #[must_use]
    pub fn card(mut self, node: NodeId) -> Self {
        self.get_mut_cards().push(node);
        self
    }
}

/// Declarative `#[component]` implementation for `EuvStatGrid`.
#[component]
/// Inherent implementation of [`EuvStatGrid`].
impl EuvStatGrid {
    /// Renders `EuvStatGrid` into the ambient framework-managed `Context`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Component descriptor reference.
    ///
    /// # Returns
    ///
    /// - `NodeId` - Mounted root scene node handle.
    fn render(&self) -> NodeId {
        let mut ctx: Context = current_context();
        let bp_sig: Signal<Breakpoint> = ctx.get_breakpoint();
        let Self { cards } = self;
        let max_cols: u16 = (cards.len() as u16).clamp(1, 3);
        let init_cols: u16 = match bp_sig.get_untracked() {
            Breakpoint::Compact => 1,
            Breakpoint::Medium => max_cols.min(2),
            Breakpoint::Expanded => max_cols,
        };
        let root: NodeId = view! {
            grid {
                style: {
                    columns: init_cols
                    width: Length::Percent(100.0)
                    gap: SPACE_MD
                }
            }
        };
        if !cards.is_empty() {
            ctx.append_many(root, cards.as_slice());
        }
        let handle: SceneHandle = ctx.get_scene().clone();
        let (scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
            Effect::new(move || {
                let cols: u16 = match bp_sig.get() {
                    Breakpoint::Compact => 1,
                    Breakpoint::Medium => max_cols.min(2),
                    Breakpoint::Expanded => max_cols,
                };
                handle.with_write(
                    |tree: &mut SceneTree| {
                        let changed: bool = if let Some(n) = tree.get_node_mut(root) {
                            if n.style_ref().get_layout().get_grid_columns() != cols {
                                n.get_mut_style().get_mut_layout().set_grid_columns(cols);
                                true
                            } else {
                                false
                            }
                        } else {
                            false
                        };
                        if changed {
                            let dirty_l: u16 = DIRTY_LAYOUT | DIRTY_SUBTREE_LAYOUT;
                            tree.mark_dirty(root, dirty_l | DIRTY_PAINT);
                        }
                    },
                    (),
                );
            })
        });
        ctx.get_scene().with_write(
            |tree: &mut SceneTree| {
                tree.attach_scope(root, scope);
            },
            (),
        );
        root
    }
}
