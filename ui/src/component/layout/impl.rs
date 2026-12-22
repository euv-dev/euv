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

    /// Re-anchors scroll auto-hide tracking onto `node` at `scroll_y` after a route transition while absorbing `suppress_ticks` residual momentum samples.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable tracker state.
    /// - `NodeId` - Active destination scroll container node handle.
    /// - `f32` - Destination vertical scroll offset in logical pixels.
    /// - `u8` - Number of residual downward inertia samples to absorb.
    pub(crate) fn reset_for_route_reveal(
        &mut self,
        node: NodeId,
        scroll_y: f32,
        suppress_ticks: u8,
    ) {
        self.set_active_scroll_node(node);
        self.set_has_sample(node != NodeId::default());
        self.set_last_scroll_y(scroll_y.max(0.0));
        self.set_accum_delta_y(0.0);
        self.set_suppress_hide_ticks(suppress_ticks);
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
            return if currently_hidden { Some(false) } else { None };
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
    /// - `&Event` - Dispatched scroll event payload.
    pub(crate) fn observe_unconsumed_up(&self, ui_event: &Event) {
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
        let event_dy: f32 = match ui_event.get_kind() {
            EventKind::Scroll(delta) => delta.get_y(),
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
    /// - `&Event` - Dispatched scroll event payload.
    pub(crate) fn observe(&self, scroll_node: NodeId, ui_event: &Event) {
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
        let event_dy: f32 = match ui_event.get_kind() {
            EventKind::Scroll(delta) => delta.get_y(),
            _ => 0.0,
        };
        let (visible, scroll_y, max_scroll_y): (bool, f32, f32) = self.get_scene().with_read(
            |tree: &SceneTree| {
                tree.get_node(scroll_node)
                    .map(|scene_node: &SceneNode| {
                        let vis: bool =
                            scene_node.get_alive() && tree.is_node_interactive(scroll_node);
                        let view_h: f32 = scene_node
                            .layout_box_ref()
                            .get_content_bounds()
                            .get_height()
                            .max(0.0);
                        let total_h: f32 = scene_node
                            .virtual_scroll_metrics()
                            .map(|(_, vh): (f32, f32)| vh)
                            .unwrap_or_else(|| {
                                scene_node.layout_box_ref().get_content_size().get_height()
                            });
                        let max_y: f32 = if total_h.is_finite() && view_h.is_finite() {
                            (total_h - view_h).max(0.0)
                        } else {
                            0.0
                        };
                        (
                            vis,
                            scene_node.layout_box_ref().get_scroll_offset().get_y(),
                            max_y,
                        )
                    })
                    .unwrap_or((false, 0.0, 0.0))
            },
            (false, 0.0, 0.0),
        );
        if !visible {
            return;
        }
        let currently_hidden: bool = self.get_chrome_hidden().get_untracked();
        let mut tracker: ChromeScrollAutoHideState = self.get_state().get();
        let next_opt: Option<bool> =
            tracker.on_scroll(scroll_node, scroll_y, event_dy, currently_hidden);
        self.get_state().set(tracker);
        if let Some(next_hidden) = next_opt {
            if next_hidden && max_scroll_y < SHELL_AUTO_HIDE_MIN_OVERFLOW_Y {
                return;
            }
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

    /// Binds a reactive list of `(label, route)` breadcrumb segments rendered as clickable links in the desktop top header bar.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source app shell.
    /// - `Signal<Vec<(String, String)>>` - Reactive ordered `(label, target_route)` breadcrumb trail.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated app shell.
    #[must_use]
    pub fn breadcrumb_trail(mut self, trail: Signal<Vec<(String, String)>>) -> Self {
        self.set_breadcrumb_trail(Some(trail));
        self
    }

    /// Registers a callback invoked with the clicked segment's target route when an interactive top-bar breadcrumb item is activated.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source app shell.
    /// - `CallbackFn` - Route navigation handler invoked with the selected breadcrumb route.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated app shell.
    #[must_use]
    pub fn on_breadcrumb_click<CallbackFn>(mut self, handler: CallbackFn) -> Self
    where
        CallbackFn: Fn(&str) + 'static,
    {
        self.set_on_breadcrumb_click(Some(Rc::new(handler)));
        self
    }

    /// Controls whether the built-in mobile header hamburger menu button is shown (`true` by default when no bottom nav is present).
    ///
    /// # Arguments
    ///
    /// - `Self` - Source app shell.
    /// - `bool` - Pass `false` when `mobile_header_actions` already provides the drawer toggle button.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated app shell.
    #[must_use]
    pub fn show_mobile_menu_button(mut self, show: bool) -> Self {
        self.set_hide_mobile_menu_button(!show);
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

    /// Binds an external reactive signal synchronized with the shell's scroll-driven chrome auto-hide state (`true` while mobile top/bottom chrome is hidden).
    ///
    /// # Arguments
    ///
    /// - `Self` - Source app shell.
    /// - `Signal<bool>` - Reactive output signal updated whenever chrome auto-hide state changes.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated app shell.
    #[must_use]
    pub fn chrome_hidden_signal(mut self, hidden: Signal<bool>) -> Self {
        self.set_chrome_hidden_signal(Some(hidden));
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
    /// - `CallbackFn` - Click callback invoked when the brand emblem or title is clicked.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated app shell.
    #[must_use]
    pub fn on_brand_click<CallbackFn>(mut self, handler: CallbackFn) -> Self
    where
        CallbackFn: Fn(&Event) + 'static,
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

    /// Binds a reactive toggle showing or hiding the Desktop left sidebar rail and its vertical divider cleanly per route.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source app shell.
    /// - `Signal<bool>` - Reactive sidebar visibility signal (`false` hides the desktop sidebar and divider).
    ///
    /// # Returns
    ///
    /// - `Self` - Updated app shell.
    #[must_use]
    pub fn sidebar_visible(mut self, visible: Signal<bool>) -> Self {
        self.set_sidebar_visible(Some(visible));
        self
    }

    /// Resolves unified bottom padding for both the desktop `nav_rail` and mobile `drawer_scroll` containers.
    ///
    /// Preserves a compact `SIDEBAR_BOTTOM_SPACER_PX` (`8.0px`) margin on rectangular viewports while respecting
    /// `bottom_inset` without double-stacking extra padding on top of hardware safe areas.
    ///
    /// # Arguments
    ///
    /// - `f32` - Active bottom safe-area inset in logical pixels.
    ///
    /// # Returns
    ///
    /// - `f32` - Bottom clearance in logical pixels below the last sidebar item.
    #[must_use]
    pub(crate) fn resolve_sidebar_bottom_padding(bottom_inset: f32) -> f32 {
        bottom_inset.max(0.0).max(SIDEBAR_BOTTOM_SPACER_PX)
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
                .set_shadow(None);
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
            tree.cancel_node_transitions(chrome_node);
            let mut changed: bool = false;
            if let Some(node_mut) = tree.get_node_mut(chrome_node) {
                let st: &mut Style = node_mut.get_mut_style();
                let was_hidden: bool = st.get_layout().get_display() == Display::None
                    && st.get_paint().get_pointer_events() == PointerEvents::None;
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
                changed = !was_hidden;
            }
            if changed {
                tree.mark_dirty(chrome_node, mask_all);
            }
            return;
        }
        if hidden {
            if toggled {
                tree.cancel_node_transitions(chrome_node);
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
                tree.cancel_node_transitions(chrome_node);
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
        tree.cancel_node_transitions(chrome_node);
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
                Some(item_count) if item_count.get_alive() => {
                    matches!(item_count.get_kind(), NodeKind::Canvas(_))
                }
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
    /// - `&WeakSceneHandle` - Shared scene handle.
    /// - `NodeId` - Managed router outlet host node handle.
    /// - `&Rc<RefCell<Vec<NodeId>>>` - Deduplication registry of already-hooked scroll wrappers.
    /// - `&ChromeScrollObserver` - Shared scroll observer handle.
    fn attach_outlet_scroll_observers(
        scene: &WeakSceneHandle,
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
                        && tree.get_node(kid).is_some_and(|scene_node: &SceneNode| {
                            matches!(scene_node.get_kind(), NodeKind::ScrollView)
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
                        .map(|node_entry: &SceneNode| {
                            matches!(node_entry.get_kind(), NodeKind::ScrollView)
                        })
                        .unwrap_or(false);
                    if !is_scroll {
                        continue;
                    }
                    if let Some(wn) = tree.get_node_mut(kid) {
                        let prev_handler: Option<EventHandler> = wn
                            .get_handlers()
                            .handler_for(&EventKind::Scroll(Point::default()));
                        let obs_c: ChromeScrollObserver = observer.clone();
                        let wrapped: EventHandler =
                            Rc::new(RefCell::new(move |ui_event: &Event| {
                                if let Some(prev) = prev_handler.as_ref()
                                    && let Ok(mut factor_val) = prev.try_borrow_mut()
                                {
                                    factor_val(ui_event);
                                }
                                obs_c.observe(kid, ui_event);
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
    fn draw_euv_brand_emblem(bounds: Rect, display_list: &mut DisplayList) {
        let pos_x: f32 = bounds.get_x();
        let pos_y: f32 = bounds.get_y();
        let width_val: f32 = bounds.get_width().max(1.0);
        let height_val: f32 = bounds.get_height().max(1.0);
        let source_val: f32 = width_val.min(height_val);
        let rect: Rect = Rect::new(
            pos_x + (width_val - source_val) * 0.5,
            pos_y + (height_val - source_val) * 0.5,
            source_val,
            source_val,
        );
        display_list.push(DrawCommand::Image {
            rect,
            buffer: euv_brand_logo_image(),
            radius: CornerRadius::default(),
            opacity: 1.0,
        });
    }

    /// Mounts the unified `SHELL_BRAND_BADGE_SIZE x SHELL_BRAND_BADGE_SIZE` non-interactive brand emblem child inside a padded interactive brand row.
    ///
    /// # Arguments
    ///
    /// - `&str` - Fallback single-character brand initial (`"E"` renders the vector Euv emblem).
    /// - `Option<&ImageBuffer>` - Optional custom raster brand logo override.
    /// - `ThemeTokens` - Active resolved design tokens.
    ///
    /// # Returns
    ///
    /// - `(NodeId, Option<NodeId>)` - Mounted brand logo badge root handle and optional fallback initial text node.
    fn mount_brand_logo(
        brand_initial: &str,
        custom_logo: Option<&ImageBuffer>,
        tokens: ThemeTokens,
    ) -> (NodeId, Option<NodeId>) {
        let palette: ThemePalette = tokens.get_palette();
        let geometry: ThemeGeometry = tokens.get_geometry();
        let badge_r: f32 = geometry.get_radius_md();
        let primary: SurfaceColors = palette.surface(SurfaceRole::Primary);
        let is_euv_mark: bool = brand_initial.eq_ignore_ascii_case(SHELL_DEFAULT_INITIAL);
        let initial_owned: String = brand_initial.to_string();
        if let Some(logo_buf) = custom_logo.cloned() {
            let row_nineteenth_style: Style = style! {
                Width::Size(Length::Number(SHELL_BRAND_BADGE_SIZE))
                Height::Size(Length::Number(SHELL_BRAND_BADGE_SIZE))
                Flex::Shrink(FlexFactor::None)
                Paint::Radius(Length::Number(badge_r))
                Paint::Background(palette.get_background())
                Paint::Border(Border::new(geometry.get_border_width(), palette.get_border()))
                Flex::JustifyContent(JustifyContent::Center)
                Flex::AlignItems(AlignItems::Center)
                Layout::Overflow(Overflow::Hidden)
            };
            let image_style: Style = style! {
                Width::Size(Length::Number(SHELL_BRAND_BADGE_SIZE))
                Height::Size(Length::Number(SHELL_BRAND_BADGE_SIZE))
            };
            let badge: NodeId = view! {
                row {
                    style: row_nineteenth_style
                    role: A11yRole::Group
                    a11y_label: SHELL_BRAND_A11Y_LABEL.to_string()
                    image {
                        source: logo_buf
                        style: image_style
                    }
                }
            };
            (badge, None)
        } else if is_euv_mark {
            let paint_emblem = move |bounds: Rect, draw_commands: &mut DisplayList| {
                Self::draw_euv_brand_emblem(bounds, draw_commands);
            };
            let row_eighteenth_style: Style = style! {
                Width::Size(Length::Number(SHELL_BRAND_BADGE_SIZE))
                Height::Size(Length::Number(SHELL_BRAND_BADGE_SIZE))
                Flex::Shrink(FlexFactor::None)
                Paint::Radius(Length::Number(badge_r))
                Paint::Background(palette.get_background())
                Paint::Border(Border::new(geometry.get_border_width(), palette.get_border()))
                Flex::JustifyContent(JustifyContent::Center)
                Flex::AlignItems(AlignItems::Center)
                Layout::Overflow(Overflow::Hidden)
            };
            let canvas_secondary_style: Style = style! {
                Width::Size(Length::Number(SHELL_BRAND_BADGE_SIZE))
                Height::Size(Length::Number(SHELL_BRAND_BADGE_SIZE))
            };
            let badge: NodeId = view! {
                row {
                    style: row_eighteenth_style
                    role: A11yRole::Group
                    a11y_label: SHELL_BRAND_A11Y_LABEL.to_string()
                    canvas {
                        style: canvas_secondary_style
                        caching: CanvasCaching::RetainedStatic
                        painter: paint_emblem
                    }
                }
            };
            (badge, None)
        } else {
            let mut txt_id: NodeId = NodeId::default();
            let row_seventeenth_style: Style = style! {
                Width::Size(Length::Number(SHELL_BRAND_BADGE_SIZE))
                Height::Size(Length::Number(SHELL_BRAND_BADGE_SIZE))
                Flex::Shrink(FlexFactor::None)
                Paint::Radius(Length::Number(badge_r))
                Paint::Background(primary.get_bg())
                Paint::Border(Border::new(geometry.get_border_width(), primary.get_border()))
                Layout::Overflow(Overflow::Hidden)
                Flex::JustifyContent(JustifyContent::Center)
                Flex::AlignItems(AlignItems::Center)
            };
            let text_eighth_style: Style = style! {
                Text::Size(Length::Number(13.0))
                Text::Weight(FontWeight::Bold)
                Text::Color(primary.get_fg())
                Text::Align(TextAlign::Center)
                Text::Overflow(TextOverflow::Clip)
            };
            let badge: NodeId = view! {
                row {
                    style: row_seventeenth_style
                    role: A11yRole::Group
                    a11y_label: SHELL_BRAND_A11Y_LABEL.to_string()
                    text {
                        node_ref: txt_id
                        style: text_eighth_style
                        { initial_owned }
                    }
                }
            };
            (badge, Some(txt_id))
        }
    }

    /// Synchronizes theme-aware `InteractionRole::GhostSurface` resting, hover, and pressed background fill on a brand row without mutating borders.
    ///
    /// # Arguments
    ///
    /// - `&mut SceneTree` - Active scene tree.
    /// - `NodeId` - Target brand row node (`top_brand_row`, `desktop_brand_row`, or `drawer_brand_row`).
    /// - `ThemeTokens` - Active resolved design tokens.
    /// - `bool` - Whether the brand row accepts pointer interaction.
    /// - `bool` - Whether the pointer currently hovers the brand row.
    /// - `bool` - Whether the pointer currently presses the brand row.
    /// - `bool` - Whether hover changes the brand row background fill.
    fn sync_brand_row_interaction_paint(
        tree: &mut SceneTree,
        node_id: NodeId,
        tokens: ThemeTokens,
        interactive: bool,
        hovered: bool,
        pressed: bool,
        allow_hover_bg: bool,
    ) {
        let palette: ThemePalette = tokens.get_palette();
        let radius: CornerRadius = CornerRadius::all(tokens.get_geometry().get_radius_md());
        if let Some(brand_node) = tree.get_node_mut(node_id) {
            let show_hover_bg: bool = hovered && interactive && allow_hover_bg;
            let show_press_bg: bool = pressed && interactive && allow_hover_bg;
            let active_colors: SurfaceColors = palette.interaction_colors(
                InteractionRole::GhostSurface,
                false,
                show_hover_bg,
                show_press_bg,
            );
            let bg_opt: Option<Color> = if show_hover_bg || show_press_bg {
                Some(active_colors.get_bg())
            } else {
                None
            };
            let _: &mut PaintStyle = brand_node
                .get_mut_style()
                .get_mut_paint()
                .set_radius(radius)
                .set_background(bg_opt)
                .set_disable_auto_interactive_tint(!allow_hover_bg);
            if interactive && allow_hover_bg {
                let hover_colors: SurfaceColors =
                    palette.interaction_colors(InteractionRole::GhostSurface, false, true, false);
                let mut hover_paint: PaintStyle = brand_node.style_ref().get_paint();
                hover_paint.set_background(Some(hover_colors.get_bg()));
                let _: &mut SceneNode = brand_node.set_hover_style(Some(hover_paint));
            } else {
                let _: &mut SceneNode = brand_node.set_hover_style(None);
            }
            tree.mark_dirty(node_id, DIRTY_PAINT);
        }
    }

    /// Binds hover and pressed `GhostSurface` background feedback onto an interactive brand row (`top_brand_row`, `desktop_brand_row`, or `drawer_brand_row`).
    ///
    /// # Arguments
    ///
    /// - `&mut Context` - Live component mount context.
    /// - `NodeId` - Brand row node handle.
    /// - `ThemeTokens` - Fallback base design tokens.
    /// - `bool` - Whether hover changes the brand row background fill.
    fn bind_brand_row_interaction(
        ctx: &mut Context,
        node_id: NodeId,
        base_tokens: ThemeTokens,
        allow_hover_bg: bool,
    ) {
        let hovered_state: Rc<Cell<bool>> = Rc::new(Cell::new(false));
        let pressed_state: Rc<Cell<bool>> = Rc::new(Cell::new(false));
        let init_tok: ThemeTokens = live_tokens_untracked(base_tokens);
        ctx.get_scene().with_write(
            |tree: &mut SceneTree| {
                Self::sync_brand_row_interaction_paint(
                    tree,
                    node_id,
                    init_tok,
                    true,
                    false,
                    false,
                    allow_hover_bg,
                );
            },
            (),
        );
        let scene_hover: WeakSceneHandle = ctx.get_scene().downgrade();
        let hov_h: Rc<Cell<bool>> = Rc::clone(&hovered_state);
        let prs_h: Rc<Cell<bool>> = Rc::clone(&pressed_state);
        ctx.on_hover(node_id, move |ui_event: &Event| {
            let next_hov: bool = match ui_event.get_kind() {
                EventKind::PointerEnter => true,
                EventKind::PointerLeave => {
                    prs_h.set(false);
                    false
                }
                _ => return,
            };
            hov_h.set(next_hov);
            let live_tok: ThemeTokens = live_tokens_untracked(base_tokens);
            let cur_prs: bool = prs_h.get();
            scene_hover.with_write(
                |tree: &mut SceneTree| {
                    Self::sync_brand_row_interaction_paint(
                        tree,
                        node_id,
                        live_tok,
                        true,
                        next_hov,
                        cur_prs,
                        allow_hover_bg,
                    );
                },
                (),
            );
        });
        let scene_down: WeakSceneHandle = ctx.get_scene().downgrade();
        let hov_d: Rc<Cell<bool>> = Rc::clone(&hovered_state);
        let prs_d: Rc<Cell<bool>> = Rc::clone(&pressed_state);
        ctx.on_pointer_down(node_id, move |_: &Event| {
            prs_d.set(true);
            let live_tok: ThemeTokens = live_tokens_untracked(base_tokens);
            let cur_hov: bool = hov_d.get();
            scene_down.with_write(
                |tree: &mut SceneTree| {
                    Self::sync_brand_row_interaction_paint(
                        tree,
                        node_id,
                        live_tok,
                        true,
                        cur_hov,
                        true,
                        allow_hover_bg,
                    );
                },
                (),
            );
        });
        let scene_up: WeakSceneHandle = ctx.get_scene().downgrade();
        let hov_u: Rc<Cell<bool>> = Rc::clone(&hovered_state);
        let prs_u: Rc<Cell<bool>> = Rc::clone(&pressed_state);
        ctx.on_pointer_up(node_id, move |_: &Event| {
            prs_u.set(false);
            let live_tok: ThemeTokens = live_tokens_untracked(base_tokens);
            let cur_hov: bool = hov_u.get();
            scene_up.with_write(
                |tree: &mut SceneTree| {
                    Self::sync_brand_row_interaction_paint(
                        tree,
                        node_id,
                        live_tok,
                        true,
                        cur_hov,
                        false,
                        allow_hover_bg,
                    );
                },
                (),
            );
        });
        let scene_cancel: WeakSceneHandle = ctx.get_scene().downgrade();
        let hov_c: Rc<Cell<bool>> = Rc::clone(&hovered_state);
        let prs_c: Rc<Cell<bool>> = Rc::clone(&pressed_state);
        ctx.on_pointer_cancel(node_id, move |_: &Event| {
            hov_c.set(false);
            prs_c.set(false);
            let live_tok: ThemeTokens = live_tokens_untracked(base_tokens);
            scene_cancel.with_write(
                |tree: &mut SceneTree| {
                    Self::sync_brand_row_interaction_paint(
                        tree,
                        node_id,
                        live_tok,
                        true,
                        false,
                        false,
                        allow_hover_bg,
                    );
                },
                (),
            );
        });
    }

    /// Finds the active visible `ScrollView` and its vertical offset inside an `EuvRouterOutlet` subtree or falls back to `main_area`.
    ///
    /// # Arguments
    ///
    /// - `&SceneHandle` - Active scene tree handle.
    /// - `bool` - Whether `main_content` hosts a managed `EuvRouterOutlet`.
    /// - `NodeId` - Outlet or content container handle.
    /// - `NodeId` - Shell fallback scroll container (`main_area`).
    ///
    /// # Returns
    ///
    /// - `(NodeId, f32)` - Active scroll node handle and its current vertical scroll offset.
    #[must_use]
    fn active_scroll_anchor(
        scene: &SceneHandle,
        has_managed_outlet: bool,
        main_content: NodeId,
        main_area: NodeId,
    ) -> (NodeId, f32) {
        scene.with_read(
            |tree: &SceneTree| {
                if has_managed_outlet {
                    for kid in tree.children_iter(main_content) {
                        if let Some(kn) = tree.get_node(kid)
                            && kn.get_alive()
                            && matches!(kn.get_kind(), NodeKind::ScrollView)
                            && tree.is_node_interactive(kid)
                        {
                            return (kid, kn.get_layout_box().get_scroll_offset().get_y());
                        }
                    }
                    return (NodeId::default(), 0.0);
                }
                let off_y: f32 = tree
                    .get_node(main_area)
                    .map(|node_ref: &SceneNode| {
                        node_ref.get_layout_box().get_scroll_offset().get_y()
                    })
                    .unwrap_or(0.0);
                (main_area, off_y)
            },
            (NodeId::default(), 0.0),
        )
    }

    /// Returns whether a horizontal swipe drag of `raw_dx` from `current_path` moves toward a valid adjacent route in `swipe_routes`.
    ///
    /// # Arguments
    ///
    /// - `&[String]` - Ordered horizontal swipe route paths.
    /// - `&str` - Active route path.
    /// - `f32` - Signed horizontal drag offset in logical pixels (`< 0.0` advances forward, `> 0.0` moves backward).
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when an adjacent route exists in the drag direction.
    #[must_use]
    fn has_adjacent_swipe_route(swipe_routes: &[String], current_path: &str, raw_dx: f32) -> bool {
        if raw_dx.abs() <= 1.0 || swipe_routes.is_empty() {
            return false;
        }
        let Some(cur_idx) = swipe_routes
            .iter()
            .position(|path: &String| path.as_str() == current_path)
        else {
            return false;
        };
        if raw_dx < 0.0 {
            swipe_routes
                .get(cur_idx + 1)
                .is_some_and(|path: &String| !path.is_empty())
        } else {
            cur_idx > 0
                && swipe_routes
                    .get(cur_idx - 1)
                    .is_some_and(|path: &String| !path.is_empty())
        }
    }
}

/// Synchronous chrome pre-reveal and outlet scroll-observer synchronization helpers for `ShellChromePreRevealTargets`.
impl ShellChromePreRevealTargets {
    /// Returns whether `node_id` is currently hidden, off-screen, partially transparent, non-interactive, or running a node transition.
    ///
    /// # Arguments
    ///
    /// - `&SceneTree` - Retained scene tree reference.
    /// - `NodeId` - Target chrome container node handle.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when the node must be synchronously snapped to settled visible state.
    #[must_use]
    fn node_needs_reveal_sync(tree: &SceneTree, node_id: NodeId) -> bool {
        let has_transition: bool = tree
            .get_transitions()
            .iter()
            .any(|transition: &NodeTransition| transition.get_node() == node_id);
        if has_transition {
            return true;
        }
        tree.get_node(node_id).is_some_and(|node: &SceneNode| {
            let lay: LayoutStyle = node.style_ref().get_layout();
            let paint: PaintStyle = node.style_ref().get_paint();
            lay.get_display() != Display::Flex
                || paint.get_pointer_events() != PointerEvents::Auto
                || (paint.get_opacity() - 1.0).abs() > 0.001
                || paint.get_transform() != Transform2D::default()
        })
    }

    /// Synchronously reveals top and bottom navigation chrome BEFORE a detected route transition constructs or presents the destination page.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Shell chrome pre-reveal targets handle.
    /// - `bool` - Whether an open mobile drawer should be closed as part of this route switch.
    pub(crate) fn pre_reveal_for_route_switch(&self, close_drawer: bool) {
        Context::request_cancel_scroll_inertia();
        if close_drawer {
            let _: bool = self.get_menu_open().set_if_changed(false);
        }
        let is_fullscreen: bool =
            self.get_fs_active_sig().get_untracked() || self.get_ctx_fs_sig().get_untracked();
        if is_fullscreen {
            self.get_scroll_hide_state()
                .set(ChromeScrollAutoHideState::default());
            return;
        }
        let auto_hide_active: bool = self
            .get_auto_hide_chrome_signal()
            .map_or(self.get_auto_hide_enabled(), |sig: Signal<bool>| {
                sig.get_untracked()
            });
        let was_chrome_hidden: bool = self.get_chrome_hidden().get_untracked();
        let was_top_hidden: bool = self.get_prev_top_hidden().replace(false);
        let was_dock_hidden: bool = self.get_prev_dock_hidden().replace(false);
        let any_top_or_chrome_hidden: bool = was_chrome_hidden || was_top_hidden;
        let mut revealed_any: bool = any_top_or_chrome_hidden || was_dock_hidden;
        let suppress_ticks: u8 = if revealed_any {
            SHELL_ROUTE_REVEAL_SUPPRESS_TICKS
        } else {
            // Repeated shell and router hooks must preserve route-reveal suppression.
            self.get_scroll_hide_state().get().get_suppress_hide_ticks()
        };
        let mut next_tracker: ChromeScrollAutoHideState = ChromeScrollAutoHideState::default();
        next_tracker.reset_with_suppression(suppress_ticks);
        self.get_scroll_hide_state().set(next_tracker);
        if !auto_hide_active && !revealed_any {
            return;
        }
        let box_size: Size = self.get_vp_sig().get_untracked();
        let safe: SafeAreaInsets = self.get_safe_sig().get_untracked();
        let is_keyboard_visible: bool = self.get_keyboard_vis_sig().get_untracked();
        let breakpoint_tier: Breakpoint = self.get_bp_sig().get_untracked();
        let vp_w: f32 = box_size.get_width().max(CHROME_MIN_VIEWPORT_CLAMP);
        let vp_h: f32 = box_size.get_height().max(CHROME_MIN_VIEWPORT_CLAMP);
        let shell_mode: EuvShellLayoutMode = EuvShellLayoutMode::from_viewport_width(vp_w);
        let is_desktop: bool = shell_mode.is_desktop();
        let is_mobile: bool = shell_mode.is_mobile();
        let chrome_metrics: ShellViewportMetrics = ShellViewportMetrics::new(
            vp_w,
            vp_h,
            safe,
            self.get_has_bottom_nav(),
            false,
            false,
            breakpoint_tier.is_compact(),
        );
        let chrome: ResolvedChromeLayout =
            EuvChromeLayoutPolicy::resolve_for_platform(&chrome_metrics, self.get_host_platform());
        let show_bottom_nav: bool = chrome.get_show_dock() && !is_keyboard_visible;
        let overlay_top_bar: bool = auto_hide_active && chrome.get_top_bar_allow_auto_hide();
        let top_inset: f32 = safe.get_top().max(0.0);
        let mobile_bar_h: f32 = chrome.get_mobile_header_height();
        let mobile_bar_pad: Edges = chrome.get_mobile_header_padding();
        let desktop_corner_top: f32 = if top_inset <= 0.0 && mobile_bar_pad.get_top() > 0.0 {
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
        let active_top_h: f32 = if is_desktop {
            desktop_bar_h
        } else {
            mobile_bar_h
        };
        let active_top_node: NodeId = if is_desktop {
            self.get_desktop_top_chrome()
        } else {
            self.get_top_bar_chrome()
        };
        let top_chrome_portal: NodeId = self.get_top_chrome_portal();
        let top_bar_chrome: NodeId = self.get_top_bar_chrome();
        let desktop_top_chrome: NodeId = self.get_desktop_top_chrome();
        let bottom_bar_host: NodeId = self.get_bottom_bar_host();
        let bottom_nav: Option<NodeId> = self.get_bottom_nav();
        let content_column: NodeId = self.get_content_column();
        let div_h: f32 = self.get_div_h();
        let dock_host_pad: Edges = self.get_dock_host_pad();
        let live_tok: ThemeTokens = live_tokens_untracked(self.get_tokens());
        self.get_handle().with_write(
            |tree: &mut SceneTree| {
                let dirty_l: u16 = DIRTY_LAYOUT | DIRTY_SUBTREE_LAYOUT;
                let mask_all: u16 = dirty_l | DIRTY_PAINT;
                let portal_needs_sync: bool = overlay_top_bar
                    && tree
                        .get_node(top_chrome_portal)
                        .is_some_and(|node: &SceneNode| {
                            node.style_ref().get_layout().get_display() != Display::Flex
                                || node.style_ref().get_paint().get_pointer_events()
                                    != PointerEvents::Auto
                        });
                let top_needs_sync: bool = Self::node_needs_reveal_sync(tree, active_top_node);
                let dock_needs_sync: bool =
                    show_bottom_nav && Self::node_needs_reveal_sync(tree, bottom_bar_host);
                if portal_needs_sync && let Some(portal_node) = tree.get_node_mut(top_chrome_portal)
                {
                    let portal_st: &mut Style = portal_node.get_mut_style();
                    portal_st
                        .get_mut_layout()
                        .set_display(Display::Flex)
                        .set_width(Length::Number(vp_w))
                        .set_height(Length::Number(active_top_h + div_h));
                    portal_st
                        .get_mut_paint()
                        .set_pointer_events(PointerEvents::Auto);
                    tree.mark_dirty(top_chrome_portal, mask_all);
                    revealed_any = true;
                }
                if top_needs_sync || was_top_hidden {
                    EuvAppShell::sync_top_chrome_bar(
                        tree,
                        top_bar_chrome,
                        is_mobile,
                        false,
                        false,
                        mobile_bar_h + div_h,
                    );
                    EuvAppShell::sync_top_chrome_bar(
                        tree,
                        desktop_top_chrome,
                        is_desktop,
                        false,
                        false,
                        desktop_bar_h + div_h,
                    );
                    revealed_any = true;
                }
                if dock_needs_sync || (show_bottom_nav && was_dock_hidden) {
                    tree.cancel_node_transitions(bottom_bar_host);
                    if let Some(dock_node) = tree.get_node_mut(bottom_bar_host) {
                        let dock_bottom_opt: Option<f32> = chrome.get_dock_bottom();
                        let dock_top_opt: Option<f32> = chrome.get_dock_top();
                        let dock_st: &mut Style = dock_node.get_mut_style();
                        dock_st
                            .get_mut_layout()
                            .set_display(Display::Flex)
                            .set_width(Length::Number(chrome.get_dock_width()))
                            .set_height(Length::Number(chrome.get_dock_height()))
                            .set_left(Some(chrome.get_dock_left()))
                            .set_bottom(dock_bottom_opt)
                            .set_right(None)
                            .set_top(dock_top_opt);
                        EuvAppShell::apply_dock_host_surface(
                            dock_st,
                            chrome.get_dock_frameless(),
                            dock_host_pad,
                            live_tok,
                        );
                        dock_st
                            .get_mut_paint()
                            .set_pointer_events(PointerEvents::Auto)
                            .set_opacity(1.0)
                            .set_transform(Transform2D::default());
                    }
                    tree.mark_dirty(bottom_bar_host, mask_all);
                    if let Some(bn_node) = bottom_nav {
                        tree.mark_dirty(bn_node, mask_all);
                    }
                    revealed_any = true;
                }
                if let Some(col_node) = tree.get_node_mut(content_column)
                    && col_node
                        .style_ref()
                        .get_paint()
                        .get_stop_scroll_propagation()
                {
                    col_node
                        .get_mut_style()
                        .get_mut_paint()
                        .set_stop_scroll_propagation(false);
                    tree.mark_dirty(content_column, DIRTY_PAINT);
                    revealed_any = true;
                }
            },
            (),
        );
        let _: bool = self.get_chrome_hidden().set_if_changed(false);
        if revealed_any {
            Context::notify_frame_needed();
        }
    }

    /// Attaches scroll auto-hide observers onto newly mounted outlet scroll views and re-anchors scroll tracking onto the active destination page with downward suppression.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Shell chrome pre-reveal targets handle.
    pub(crate) fn sync_outlet_scroll_observers(&self) {
        if !self.get_has_managed_outlet() {
            return;
        }
        let auto_hide_active: bool = self
            .get_auto_hide_chrome_signal()
            .map_or(self.get_auto_hide_enabled(), |sig: Signal<bool>| {
                sig.get_untracked()
            });
        if !auto_hide_active {
            return;
        }
        EuvAppShell::attach_outlet_scroll_observers(
            &self.get_handle().downgrade(),
            self.get_main_content(),
            self.get_hooked_scroll_nodes(),
            self.get_scroll_observer(),
        );
        let prev_suppress: u8 = self.get_scroll_hide_state().get().get_suppress_hide_ticks();
        let (active_node, seed_y): (NodeId, f32) = EuvAppShell::active_scroll_anchor(
            self.get_handle(),
            true,
            self.get_main_content(),
            self.get_main_area(),
        );
        let mut next_tracker: ChromeScrollAutoHideState = ChromeScrollAutoHideState::default();
        if active_node != NodeId::default() {
            let suppress_ticks: u8 = if seed_y > SHELL_AUTO_HIDE_TOP_REVEAL_Y {
                prev_suppress
            } else {
                0
            };
            next_tracker.reset_for_route_reveal(active_node, seed_y, suppress_ticks);
        } else {
            next_tracker.reset_with_suppression(prev_suppress);
        }
        self.get_scroll_hide_state().set(next_tracker);
    }
}

/// Component rendering implementation for [`EuvAppShell`].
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
    pub fn render(&self) -> NodeId {
        let mut ctx: Context = Context::current();
        bind_fullscreen_context(&ctx);
        let tokens: ThemeTokens = self.get_tokens();
        let bp_sig: Signal<Breakpoint> = ctx.get_breakpoint();
        let vp_sig: Signal<Size> = ctx.get_viewport_size();
        let safe_sig: Signal<SafeAreaInsets> = ctx.get_safe_area();
        let gesture_sig: Signal<Option<GestureEvent>> = ctx.get_gesture();
        let swipe_drag_sig: Signal<f32> = ctx.get_swipe_drag_offset();
        let fps_sig: Signal<f32> = ctx.get_live_fps();
        let refresh_sig: Signal<f32> = ctx.get_display_refresh_rate();
        let idle_sig: Signal<bool> = ctx.get_is_idle();
        let app_state_sig: Signal<AppState> = ctx.get_app_state();
        let keyboard_vis_sig: Signal<bool> = ctx.get_keyboard_visible();
        let fs_active_sig: Signal<bool> = EuvFullscreenContext::use_active();
        let ctx_fs_sig: Signal<bool> = ctx.immersive_fullscreen_signal();
        let overlay_count_sig: Signal<usize> = EuvOverlayStack::active_count_signal();
        let show_fps: bool = self.get_show_fps();
        let auto_hide_enabled: bool = self.get_auto_hide_chrome_on_scroll();
        let hide_mobile_menu_btn: bool = self.get_hide_mobile_menu_button();
        let Self {
            brand,
            sidebar,
            main_content,
            route_signal,
            top_bar_actions,
            mobile_header_actions,
            sidebar_footer,
            breadcrumb,
            breadcrumb_trail,
            on_breadcrumb_click,
            bottom_nav,
            swipe_routes,
            swipe_routes_enabled,
            show_fps_signal,
            theme,
            page_padding,
            auto_hide_chrome_signal,
            chrome_hidden_signal,
            brand_url,
            on_brand_click,
            brand_logo,
            drawer_open,
            layout_mode,
            sidebar_visible,
            ..
        } = self;
        let sidebar: NodeId = *sidebar;
        let main_content: NodeId = *main_content;
        let route_signal: Option<Signal<String>> = *route_signal;
        let top_bar_actions: Option<NodeId> = *top_bar_actions;
        let mobile_header_actions: Option<NodeId> = *mobile_header_actions;
        let sidebar_footer: Option<NodeId> = *sidebar_footer;
        let breadcrumb: Option<Signal<String>> = *breadcrumb;
        let breadcrumb_trail: Option<Signal<Vec<(String, String)>>> = *breadcrumb_trail;
        let on_breadcrumb_click_opt: Option<ShellBreadcrumbClickHandler> =
            on_breadcrumb_click.clone();
        let has_interactive_trail: bool = breadcrumb_trail.is_some();
        let bottom_nav: Option<NodeId> = *bottom_nav;
        let page_padding: Option<Signal<Edges>> = *page_padding;
        let swipe_routes_enabled: Option<Signal<bool>> = *swipe_routes_enabled;
        let show_fps_signal: Option<Signal<bool>> = *show_fps_signal;
        let auto_hide_chrome_signal: Option<Signal<bool>> = *auto_hide_chrome_signal;
        let chrome_hidden_signal_opt: Option<Signal<bool>> = *chrome_hidden_signal;
        let brand_url_opt: Option<String> = brand_url.clone();
        let on_brand_click_opt: Option<ShellBrandClickHandler> = on_brand_click.clone();
        let brand_logo_ref: Option<&ImageBuffer> = brand_logo.as_ref();
        let drawer_open_opt: Option<Signal<bool>> = *drawer_open;
        let layout_mode_opt: Option<Signal<EuvShellLayoutMode>> = *layout_mode;
        let sidebar_visible_opt: Option<Signal<bool>> = *sidebar_visible;
        let init_sidebar_visible: bool =
            sidebar_visible_opt.is_none_or(|sig: Signal<bool>| sig.get_untracked());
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
        let palette: ThemePalette = init_tok.get_palette();
        let geometry: ThemeGeometry = init_tok.get_geometry();
        let has_managed_outlet: bool = ctx.get_scene().with_read(
            |tree: &SceneTree| {
                tree.get_node(main_content)
                    .map(|scene_node: &SceneNode| {
                        let lay: LayoutStyle = scene_node.style_ref().get_layout();
                        matches!(scene_node.get_kind(), NodeKind::View)
                            && lay.get_overflow() == Overflow::Hidden
                            && lay.get_height() == Length::Percent(100.0)
                    })
                    .unwrap_or(false)
            },
            false,
        );
        let has_bottom_nav: bool = bottom_nav.is_some();
        let dock_radius: f32 = geometry.get_radius_lg();
        let dock_host_pad: Edges = Edges::symmetric(CONTROL_INSET, CONTROL_INSET * 0.5);
        let host_platform: PlatformKind = ctx.get_platform();
        let init_vp_size: Size = vp_sig.get_untracked();
        let init_safe_insets: SafeAreaInsets = safe_sig.get_untracked();
        let init_chrome: ResolvedChromeLayout = EuvChromeLayoutPolicy::resolve_for_platform(
            &ShellViewportMetrics::new(
                init_vp_size.get_width().max(CHROME_MIN_VIEWPORT_CLAMP),
                init_vp_size.get_height().max(CHROME_MIN_VIEWPORT_CLAMP),
                init_safe_insets,
                has_bottom_nav,
                false,
                false,
                bp_sig.get_untracked().is_compact(),
            ),
            host_platform,
        );
        let init_frameless_dock: bool = init_chrome.get_dock_frameless();
        let dock_frameless_cell: Rc<Cell<bool>> = Rc::new(Cell::new(init_frameless_dock));
        let dock_frameless_layout: Rc<Cell<bool>> = Rc::clone(&dock_frameless_cell);
        let dock_frameless_theme: Rc<Cell<bool>> = Rc::clone(&dock_frameless_cell);
        let brand_initial: String = brand
            .chars()
            .next()
            .map(|char_value: char| char_value.to_ascii_uppercase().to_string())
            .unwrap_or_else(|| SHELL_DEFAULT_INITIAL.to_string());
        let menu_open: Signal<bool> = drawer_open_opt.unwrap_or_else(|| Signal::new(false));
        if init_desktop {
            let _: bool = menu_open.set_if_changed(false);
        }
        let drawer_expanded: Signal<bool> = Signal::new(false);
        let chrome_hidden: Signal<bool> =
            chrome_hidden_signal_opt.unwrap_or_else(|| Signal::new(false));
        let _: bool = chrome_hidden.set_if_changed(false);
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
        let div_h: f32 = geometry.get_border_width().max(1.0);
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
        let mut desktop_top_left_group: NodeId = NodeId::default();
        let mut desktop_top_divider: NodeId = NodeId::default();
        let mut desktop_brand_row: NodeId = NodeId::default();
        let mut desktop_brand_txt: NodeId = NodeId::default();
        let mut desktop_crumb_sep: NodeId = NodeId::default();
        let mut crumb_txt: NodeId = NodeId::default();
        let mut crumb_trail_row: NodeId = NodeId::default();
        let mut main_area: NodeId = NodeId::default();
        let mut side_rail_divider: NodeId = NodeId::default();
        let mut bottom_bar_host: NodeId = NodeId::default();
        let mut drawer_portal: NodeId = NodeId::default();
        let mut drawer_panel: NodeId = NodeId::default();
        let mut drawer_scroll: NodeId = NodeId::default();
        let mut drawer_brand_row: NodeId = NodeId::default();
        let mut drawer_brand_txt: NodeId = NodeId::default();
        let mut drawer_grabber: NodeId = NodeId::default();
        let mut drawer_grabber_pill: NodeId = NodeId::default();
        let mut menu_btn_node: NodeId = NodeId::default();
        let mut top_brand_row: NodeId = NodeId::default();
        let mut menu_icon_node: NodeId = NodeId::default();
        let init_idle: bool = idle_sig.get_untracked();
        let init_fps_bucket: u16 = resolve_shell_fps_bucket(0, fps_sig.get_untracked(), init_idle);
        let init_hz_bucket: u16 = resolve_shell_hz_bucket(0, refresh_sig.get_untracked());
        let fps_bucket_sig: Signal<u16> = Signal::new(init_fps_bucket);
        let hz_bucket_sig: Signal<u16> = Signal::new(init_hz_bucket);
        let init_hz: f32 = init_hz_bucket as f32;
        let init_good_fps: f32 = (init_hz * 0.75).clamp(45.0, 90.0);
        let init_warn_fps: f32 = (init_hz * 0.45).clamp(24.0, 50.0);
        let init_dot_col: Color = if init_fps_bucket == 0 {
            palette.get_muted_foreground()
        } else if (init_fps_bucket as f32) >= init_good_fps {
            palette.get_success()
        } else if (init_fps_bucket as f32) >= init_warn_fps {
            palette.get_warning()
        } else {
            palette.get_destructive()
        };
        let init_topbar_ctrl_fg: Color = palette.surface(SurfaceRole::Background).get_fg();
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
                let fps_bucket: u16 = fps_bucket_sig.get();
                format_shell_fps_mobile_label(fps_bucket)
            };
            let row_sixteenth_style: Style = style! {
                Layout::Display(init_fps_disp)
                Width::Min(Length::Number(48.0))
                Height::Size(Length::Number(SHELL_TOPBAR_CONTROL_HEIGHT))
                Space::Padding(Edges::symmetric(0.0, SPACE_SM))
                Paint::Radius(Length::Number(geometry.get_radius_md()))
                Flex::JustifyContent(JustifyContent::Center)
                Flex::AlignItems(AlignItems::Center)
                Space::Gap(Length::Number(SPACE_XS))
                Paint::Background(palette.get_background())
                Paint::Border(Border::new(geometry.get_border_width(), palette.get_border()))
                Layout::Overflow(Overflow::Hidden)
            };
            let view_seventh_style: Style = style! {
                Width::Size(Length::Number(6.0))
                Height::Size(Length::Number(6.0))
                Paint::Radius(Length::Number(RADIUS_PILL))
                Paint::Background(init_dot_col)
            };
            let text_seventh_style: Style = style! {
                Text::Size(Length::Number(11.0))
                Text::Family(FontFamily::Monospace)
                Text::Weight(FontWeight::Bold)
                Text::Color(init_topbar_ctrl_fg)
                Text::Align(TextAlign::Center)
                Text::Overflow(TextOverflow::Clip)
            };
            let pill: NodeId = view! {
                row {
                    style: row_sixteenth_style
                    role: A11yRole::Group
                    a11y_label: SHELL_FPS_A11Y_LABEL.to_string()
                    view {
                        node_ref: dot_node
                        style: view_seventh_style
                    }
                    text {
                        node_ref: txt_node
                        style: text_seventh_style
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
                format_shell_fps_desktop_label(fps_bucket_sig.get(), hz_bucket_sig.get())
            };
            let row_fifteenth_style: Style = style! {
                Layout::Display(init_fps_disp)
                Width::Min(Length::Number(84.0))
                Height::Size(Length::Number(SHELL_TOPBAR_CONTROL_HEIGHT))
                Space::Padding(Edges::symmetric(0.0, SPACE_SM))
                Paint::Radius(Length::Number(geometry.get_radius_md()))
                Flex::JustifyContent(JustifyContent::Center)
                Flex::AlignItems(AlignItems::Center)
                Space::Gap(Length::Number(SPACE_XS))
                Paint::Background(palette.get_background())
                Paint::Border(Border::new(geometry.get_border_width(), palette.get_border()))
                Layout::Overflow(Overflow::Hidden)
            };
            let view_sixth_style: Style = style! {
                Width::Size(Length::Number(6.0))
                Height::Size(Length::Number(6.0))
                Paint::Radius(Length::Number(RADIUS_PILL))
                Paint::Background(init_dot_col)
            };
            let text_sixth_style: Style = style! {
                Text::Size(Length::Number(11.0))
                Text::Family(FontFamily::Monospace)
                Text::Weight(FontWeight::Bold)
                Text::Color(init_topbar_ctrl_fg)
                Text::Align(TextAlign::Center)
                Text::Overflow(TextOverflow::Clip)
            };
            let pill: NodeId = view! {
                row {
                    style: row_fifteenth_style
                    role: A11yRole::Group
                    a11y_label: SHELL_FPS_A11Y_LABEL.to_string()
                    view {
                        node_ref: dot_node
                        style: view_sixth_style
                    }
                    text {
                        node_ref: txt_node
                        style: text_sixth_style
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
        let paint_menu_icon = move |bounds: Rect, display_list: &mut DisplayList| {
            let live_p: ThemePalette = live_tokens_untracked(tokens).get_palette();
            draw_euv_icon(
                EuvIconName::Menu,
                bounds,
                display_list,
                live_p.surface(SurfaceRole::Background).get_fg(),
            );
        };
        let on_toggle_menu_btn = move |_: &Event| {
            let _: bool = menu_open.set(!menu_open.get_untracked());
        };
        let show_menu_btn: bool = !hide_mobile_menu_btn
            && (!has_bottom_nav || (has_custom_brand_action && drawer_open_opt.is_none()));
        let top_brand_cb: Option<ShellBrandClickHandler> = on_brand_click_opt.clone();
        let top_brand_url: Option<String> = brand_url_opt.clone();
        let on_top_brand_click = move |ui_event: &Event| {
            if let Some(callback_fn) = top_brand_cb.as_ref() {
                callback_fn(ui_event);
            } else if let Some(url) = top_brand_url.as_ref() {
                let _: bool = SystemCapabilities::dispatch_native_action(
                    SHELL_OPEN_URL_ACTION,
                    url.as_str(),
                    "",
                );
            } else {
                let _: bool = menu_open.set(!menu_open.get_untracked());
            }
        };
        let drawer_brand_cb: Option<ShellBrandClickHandler> = on_brand_click_opt.clone();
        let drawer_brand_url: Option<String> = brand_url_opt.clone();
        let on_drawer_brand_click = move |interaction_event: &Event| {
            if let Some(handler_cb) = drawer_brand_cb.as_ref() {
                handler_cb(interaction_event);
            } else if let Some(url) = drawer_brand_url.as_ref() {
                let _: bool = SystemCapabilities::dispatch_native_action(
                    SHELL_OPEN_URL_ACTION,
                    url.as_str(),
                    "",
                );
            } else {
                let _: bool = menu_open.set_if_changed(false);
            }
        };
        let desktop_brand_cb: Option<ShellBrandClickHandler> = on_brand_click_opt;
        let desktop_brand_url: Option<String> = brand_url_opt;
        let mut euv_brand_badges: Vec<NodeId> = Vec::with_capacity(3);
        let mut initial_brand_badges: Vec<(NodeId, NodeId)> = Vec::with_capacity(3);
        let top_brand_badge: Option<NodeId> = {
            let (badge_id, txt_opt): (NodeId, Option<NodeId>) =
                Self::mount_brand_logo(&brand_initial, brand_logo_ref, init_tok);
            if let Some(tid) = txt_opt {
                initial_brand_badges.push((badge_id, tid));
            } else {
                euv_brand_badges.push(badge_id);
            }
            Some(badge_id)
        };
        let (desktop_brand_badge, desktop_badge_txt_opt): (NodeId, Option<NodeId>) =
            Self::mount_brand_logo(&brand_initial, brand_logo_ref, init_tok);
        if let Some(tid) = desktop_badge_txt_opt {
            initial_brand_badges.push((desktop_brand_badge, tid));
        } else {
            euv_brand_badges.push(desktop_brand_badge);
        }
        let (drawer_brand_badge, drawer_badge_txt_opt): (NodeId, Option<NodeId>) =
            Self::mount_brand_logo(&brand_initial, brand_logo_ref, init_tok);
        if let Some(tid) = drawer_badge_txt_opt {
            initial_brand_badges.push((drawer_brand_badge, tid));
        } else {
            euv_brand_badges.push(drawer_brand_badge);
        }
        let desktop_brand_cursor: CursorIcon = if has_custom_brand_action {
            CursorIcon::Pointer
        } else {
            CursorIcon::Default
        };
        let column_style: Style = style! {
            Width::Size(Length::Percent(100.0))
            Height::Size(Length::Percent(100.0))
            Paint::Background(palette.get_background())
            Layout::Overflow(Overflow::Hidden)
        };
        let column_secondary_style: Style = style! {
            Layout::Display(if init_desktop { Display::None } else { Display::Flex })
            Layout::Position(if init_desktop { Position::Relative } else { Position::Absolute })
            Space::Inset(Inset::new(Some(0.0), Some(0.0), None, Some(0.0)))
            Width::Size(Length::Percent(100.0))
            Flex::Shrink(FlexFactor::None)
            Layout::Overflow(Overflow::Hidden)
            Layout::ZIndex(ZIndex::Layer(Z_INDEX_CHROME))
        };
        let is_mobile_host: bool = host_platform.is_mobile_or_tablet();
        let row_secondary_style: Style = style! {
            Width::Size(Length::Percent(100.0))
            Height::Size(Length::Number(MOBILE_HEADER_HEIGHT))
            Flex::JustifyContent(JustifyContent::SpaceBetween)
            Flex::AlignItems(AlignItems::Center)
            Space::Gap(Length::Number(SPACE_XS))
            Paint::Background(palette.get_card())
            Layout::Overflow(Overflow::Hidden)
        }
        .disable_auto_interactive_tint(!is_mobile_host);
        let row_tertiary_style: Style = style! {
            Flex::Grow(FlexFactor::None)
            Flex::Shrink(FlexFactor::One)
            Width::Min(Length::Number(0.0))
            Height::Size(Length::Number(SHELL_BRAND_TARGET_HEIGHT))
            Space::Padding(Edges::symmetric(SHELL_BRAND_PAD_V, SHELL_BRAND_PAD_H))
            Paint::Radius(Length::Number(geometry.get_radius_md()))
            Flex::JustifyContent(JustifyContent::Center)
            Flex::AlignItems(AlignItems::Center)
            Space::Gap(Length::Number(SPACE_SM))
            Layout::Overflow(Overflow::Hidden)
            Interact::Cursor(CursorIcon::Pointer)
        }
        .disable_auto_interactive_tint(!is_mobile_host);
        let text_style: Style = style! {
            Flex::Grow(FlexFactor::None)
            Flex::Shrink(FlexFactor::One)
            Width::Min(Length::Number(0.0))
            Text::Size(Length::Number(14.0))
            Text::Weight(FontWeight::Bold)
            Text::Color(palette.get_foreground())
            Layout::Overflow(Overflow::Hidden)
            Text::Overflow(TextOverflow::Ellipsis)
        };
        let row_quaternary_style: Style = style! {
            Flex::Shrink(FlexFactor::None)
            Flex::AlignItems(AlignItems::Center)
            Space::Gap(Length::Number(SPACE_XS))
        };
        let row_fifth_style: Style = style! {
            Width::Size(Length::Number(SHELL_TOPBAR_CONTROL_HEIGHT))
            Height::Size(Length::Number(SHELL_TOPBAR_CONTROL_HEIGHT))
            Flex::JustifyContent(JustifyContent::Center)
            Flex::AlignItems(AlignItems::Center)
            Paint::Radius(Length::Number(geometry.get_radius_md()))
            Paint::Background(palette.get_background())
            Paint::Border(Border::new(geometry.get_border_width(), palette.get_border()))
            Layout::Overflow(Overflow::Hidden)
            Interact::Cursor(CursorIcon::Pointer)
        }
        .disable_auto_interactive_tint(!is_mobile_host);
        let canvas_style: Style = style! {
            Width::Size(Length::Number(15.0))
            Height::Size(Length::Number(15.0))
        };
        let view_secondary_style: Style = style! {
            Width::Size(Length::Percent(100.0))
            Height::Size(Length::Number(div_h))
            Paint::Background(palette.get_border())
        };
        let column_tertiary_style: Style = style! {
            Layout::Display(if init_desktop { Display::Flex } else { Display::None })
            Layout::Position(if init_desktop { Position::Absolute } else { Position::Relative })
            Space::Inset(Inset::new(Some(0.0), Some(0.0), None, Some(0.0)))
            Width::Size(Length::Percent(100.0))
            Flex::Shrink(FlexFactor::None)
            Layout::Overflow(Overflow::Hidden)
            Layout::ZIndex(ZIndex::Layer(Z_INDEX_CHROME))
        };
        let row_sixth_style: Style = style! {
            Width::Size(Length::Percent(100.0))
            Height::Size(Length::Number(SHELL_DESKTOP_HEADER_HEIGHT))
            Flex::JustifyContent(JustifyContent::SpaceBetween)
            Flex::AlignItems(AlignItems::Center)
            Space::Gap(Length::Number(SPACE_MD))
            Space::Padding(Edges::symmetric(0.0, SPACE_MD))
            Paint::Background(palette.get_card())
            Layout::Overflow(Overflow::Hidden)
        }
        .disable_auto_interactive_tint(true);
        let row_seventh_style: Style = style! {
            Flex::Grow(FlexFactor::One)
            Flex::Shrink(FlexFactor::One)
            Width::Min(Length::Number(0.0))
            Flex::AlignItems(AlignItems::Center)
            Space::Gap(Length::Number(SPACE_SM))
            Layout::Overflow(Overflow::Hidden)
        };
        let row_eighth_style: Style = style! {
            Flex::Shrink(FlexFactor::None)
            Height::Size(Length::Number(SHELL_BRAND_TARGET_HEIGHT))
            Space::Padding(Edges::symmetric(SHELL_BRAND_PAD_V, SHELL_BRAND_PAD_H))
            Paint::Radius(Length::Number(geometry.get_radius_md()))
            Flex::JustifyContent(JustifyContent::Center)
            Flex::AlignItems(AlignItems::Center)
            Space::Gap(Length::Number(SPACE_SM))
            Layout::Overflow(Overflow::Hidden)
            Interact::Cursor(desktop_brand_cursor)
        }
        .disable_auto_interactive_tint(true);
        let text_secondary_style: Style = style! {
            Text::Size(Length::Number(15.0))
            Text::Weight(FontWeight::Bold)
            Text::Color(palette.get_foreground())
        };
        let text_tertiary_style: Style = style! {
            Layout::Display(Display::None)
            Flex::Shrink(FlexFactor::None)
            Text::Size(Length::Number(13.0))
            Text::Weight(FontWeight::Normal)
            Text::Color(palette.get_muted_foreground())
        };
        let text_quaternary_style: Style = style! {
            Layout::Display(Display::None)
            Flex::Grow(FlexFactor::One)
            Flex::Shrink(FlexFactor::One)
            Width::Min(Length::Number(0.0))
            Text::Size(Length::Number(13.0))
            Text::Weight(FontWeight::Medium)
            Text::Color(palette.get_muted_foreground())
            Layout::Overflow(Overflow::Hidden)
            Text::Overflow(TextOverflow::Ellipsis)
        };
        let crumb_trail_row_style: Style = style! {
            Layout::Display(Display::None)
            Flex::Direction(FlexDirection::Row)
            Flex::Grow(FlexFactor::One)
            Flex::Shrink(FlexFactor::One)
            Width::Min(Length::Number(0.0))
            Flex::AlignItems(AlignItems::Center)
            Space::Gap(Length::Number(2.0))
            Layout::Overflow(Overflow::Hidden)
        };
        let row_ninth_style: Style = style! {
            Flex::Shrink(FlexFactor::None)
            Flex::AlignItems(AlignItems::Center)
            Space::Gap(Length::Number(SPACE_SM))
        };
        let row_tenth_style: Style = style! {
            Flex::Grow(FlexFactor::One)
            Width::Size(Length::Percent(100.0))
            Height::Size(Length::Percent(100.0))
            Space::Padding(Edges::all(0.0))
            Layout::Overflow(Overflow::Hidden)
        };
        let scroll_style: Style = style! {
            Flex::Direction(FlexDirection::Column)
            Layout::Display(if init_desktop && init_sidebar_visible { Display::Flex } else { Display::None })
            Width::Size(Length::Number(SHELL_DESKTOP_SIDEBAR_WIDTH))
            Height::Size(Length::Percent(100.0))
            Height::Min(Length::Number(0.0))
            Flex::Shrink(FlexFactor::None)
            Layout::Overflow(Overflow::Scroll)
            Space::Gap(Length::Number(SPACE_MD))
            Paint::Background(palette.get_card())
            Layout::ZIndex(ZIndex::Layer(Z_INDEX_CHROME))
        };
        let view_tertiary_style: Style = style! {
            Layout::Display(if init_desktop && init_sidebar_visible { Display::Flex } else { Display::None })
            Width::Size(Length::Number(div_h))
            Height::Size(Length::Percent(100.0))
            Flex::Shrink(FlexFactor::None)
            Paint::Background(palette.get_border())
            Layout::ZIndex(ZIndex::Layer(Z_INDEX_CHROME))
        };
        let column_quaternary_style: Style = style! {
            Flex::Grow(FlexFactor::One)
            Flex::Shrink(FlexFactor::One)
            Width::Min(Length::Number(0.0))
            Height::Size(Length::Percent(100.0))
            Layout::Overflow(Overflow::Hidden)
        };
        let scroll_secondary_style: Style = style! {
            Flex::Direction(FlexDirection::Column)
            Flex::Grow(FlexFactor::One)
            Width::Size(Length::Percent(100.0))
            Height::Size(Length::Percent(100.0))
            Width::Min(Length::Number(0.0))
            Flex::AlignItems(AlignItems::Center)
            Layout::Overflow(if has_managed_outlet { Overflow::Hidden } else { Overflow::Scroll })
            Space::Gap(Length::Number(if has_managed_outlet { 0.0 } else { SPACE_LG }))
        };
        let top_chrome_inflow_slot_style: Style = style! {
            Width::Size(Length::Percent(100.0))
            Flex::Shrink(FlexFactor::None)
            Layout::Overflow(Overflow::Hidden)
            Layout::ZIndex(ZIndex::Layer(Z_INDEX_CHROME - 1))
        };
        let top_chrome_portal_style: Style = style! {
            Flex::Direction(FlexDirection::Column)
            Layout::Display(Display::None)
            Layout::Position(Position::Absolute)
            Space::Inset(Inset::new(Some(0.0), Some(0.0), None, Some(0.0)))
            Width::Size(Length::Percent(100.0))
            Height::Size(Length::Number(MOBILE_HEADER_HEIGHT + div_h))
            Layout::Overflow(Overflow::Hidden)
            Interact::PointerEvents(PointerEvents::None)
            Layout::ZIndex(ZIndex::Layer(Z_INDEX_CHROME - 1))
        };
        let row_eleventh_style: Style = style! {
            Layout::Display(if has_bottom_nav && !init_desktop { Display::Flex } else { Display::None })
            Layout::Position(Position::Fixed)
            Space::Inset(Inset::new(None, None, Some(SHELL_BOTTOM_NAV_FLOAT_COMPACT), Some(SHELL_BOTTOM_NAV_SIDE_MARGIN)))
            Width::Size(Length::Number(340.0))
            Height::Size(Length::Number(SHELL_BOTTOM_NAV_HEIGHT))
            Space::Padding(if init_frameless_dock { Edges::all(0.0) } else { dock_host_pad })
            Flex::JustifyContent(JustifyContent::Center)
            Flex::AlignItems(AlignItems::Center)
            Paint::Background(if init_frameless_dock { COLOR_TRANSPARENT } else { palette.get_card().with_alpha(SHELL_BOTTOM_NAV_BG_ALPHA) })
            Paint::Border(Border::new(if init_frameless_dock { 0.0 } else { geometry.get_border_width() }, if init_frameless_dock { COLOR_TRANSPARENT } else { palette.get_border() }))
            Paint::Radius(Length::Number(if init_frameless_dock { 0.0 } else { dock_radius }))
            Layout::Overflow(Overflow::Hidden)
            Interact::PointerEvents(if has_bottom_nav && !init_desktop { PointerEvents::Auto } else { PointerEvents::None })
            Interact::StopScroll(Toggle::On)
            Layout::ZIndex(ZIndex::Layer(Z_INDEX_CHROME))
        };
        let portal_style: Style = style! {
            Flex::Direction(FlexDirection::Row)
            Layout::Display(Display::None)
            Layout::Position(Position::Fixed)
            Space::Inset(Inset::new(Some(0.0), Some(0.0), Some(0.0), Some(0.0)))
            Width::Size(Length::Percent(100.0))
            Height::Size(Length::Percent(100.0))
            Flex::JustifyContent(JustifyContent::Start)
            Paint::Background(palette.get_overlay())
            Layout::Overflow(Overflow::Hidden)
            Interact::PointerEvents(PointerEvents::None)
            Interact::StopScroll(Toggle::On)
            Layout::ZIndex(ZIndex::Layer(Z_INDEX_DRAWER))
        };
        let row_twelfth_style: Style = style! {
            Width::Size(Length::Number(248.0))
            Width::Max(Length::Percent(92.0))
            Height::Size(Length::Percent(100.0))
            Paint::Background(palette.get_card())
            Paint::Border(Border::new(geometry.get_border_width(), palette.get_border()))
            Layout::Overflow(Overflow::Hidden)
        };
        let scroll_tertiary_style: Style = style! {
            Flex::Direction(FlexDirection::Column)
            Flex::Grow(FlexFactor::One)
            Flex::Shrink(FlexFactor::One)
            Width::Min(Length::Number(0.0))
            Height::Min(Length::Number(0.0))
            Height::Size(Length::Percent(100.0))
            Layout::Overflow(Overflow::Scroll)
            Space::Gap(Length::Number(SPACE_SM))
            Interact::StopScroll(Toggle::On)
        };
        let row_thirteenth_style: Style = style! {
            Flex::AlignSelf(AlignSelf::Start)
            Height::Size(Length::Number(SHELL_BRAND_TARGET_HEIGHT))
            Flex::Shrink(FlexFactor::None)
            Flex::JustifyContent(JustifyContent::Center)
            Flex::AlignItems(AlignItems::Center)
            Space::Gap(Length::Number(SPACE_SM))
            Space::Padding(Edges::symmetric(SHELL_BRAND_PAD_V, SHELL_BRAND_PAD_H))
            Paint::Radius(Length::Number(geometry.get_radius_md()))
            Layout::Overflow(Overflow::Hidden)
            Interact::Cursor(CursorIcon::Pointer)
        };
        let text_fifth_style: Style = style! {
            Text::Size(Length::Number(14.5))
            Text::Weight(FontWeight::Bold)
            Text::Color(palette.get_foreground())
        };
        let row_fourteenth_style: Style = style! {
            Width::Size(Length::Number(20.0))
            Height::Size(Length::Percent(100.0))
            Flex::Shrink(FlexFactor::None)
            Flex::JustifyContent(JustifyContent::Center)
            Flex::AlignItems(AlignItems::Center)
            Interact::Cursor(CursorIcon::EwResize)
            Interact::StopScroll(Toggle::On)
            Interact::StopEvent(Toggle::On)
        };
        let view_quaternary_style: Style = style! {
            Width::Size(Length::Number(4.0))
            Height::Size(Length::Number(46.0))
            Paint::Radius(Length::Number(RADIUS_PILL))
            Paint::Background(palette.get_muted_foreground().with_alpha(128))
        };
        let side_rail_divider_style: Style = style! {
            Layout::Display(Display::None)
            Layout::Position(Position::Fixed)
            Space::Inset(Inset::new(Some(0.0), None, None, Some(0.0)))
            Width::Size(Length::Number(div_h))
            Height::Size(Length::Percent(100.0))
            Paint::Background(palette.get_border())
            Interact::PointerEvents(PointerEvents::None)
            Layout::ZIndex(ZIndex::Layer(Z_INDEX_CHROME))
        };
        let root: NodeId = view! {
            column {
                style: column_style
                column {
                    node_ref: top_chrome_inflow_slot
                    style: top_chrome_inflow_slot_style
                    column {
                        node_ref: top_bar_chrome
                        style: column_secondary_style
                        row {
                            node_ref: top_bar
                            style: row_secondary_style
                            row {
                                node_ref: top_brand_row
                                style: row_tertiary_style
                                on_click: on_top_brand_click
                                if let Some(badge_node) = top_brand_badge {
                                    { badge_node }
                                }
                                text {
                                    node_ref: top_title_txt
                                    style: text_style
                                    { brand.clone() }
                                }
                            }
                            row {
                                style: row_quaternary_style
                                if let Some(fps_node) = mobile_fps_pill {
                                    { fps_node }
                                }
                                if let Some(mob_act) = mobile_header_actions {
                                    { mob_act }
                                }
                                if show_menu_btn {
                                    row {
                                        node_ref: menu_btn_node
                                        style: row_fifth_style
                                        role: A11yRole::Button
                                        a11y_label: SHELL_MENU_LABEL.to_string()
                                        on_click: on_toggle_menu_btn
                                        canvas {
                                            node_ref: menu_icon_node
                                            caching: CanvasCaching::RetainedStatic
                                            style: canvas_style
                                            painter: paint_menu_icon
                                        }
                                    }
                                }
                            }
                        }
                        view {
                            node_ref: top_bar_divider
                            style: view_secondary_style
                        }
                    }
                    column {
                        node_ref: desktop_top_chrome
                        style: column_tertiary_style
                        row {
                            node_ref: desktop_top_bar
                            style: row_sixth_style
                            row {
                                node_ref: desktop_top_left_group
                                style: row_seventh_style
                                row {
                                    node_ref: desktop_brand_row
                                    style: row_eighth_style
                                    { desktop_brand_badge }
                                    text {
                                        node_ref: desktop_brand_txt
                                        style: text_secondary_style
                                        { brand.clone() }
                                    }
                                }
                                text {
                                    node_ref: desktop_crumb_sep
                                    style: text_tertiary_style
                                    { SHELL_BREADCRUMB_SEP }
                                }
                                text {
                                    node_ref: crumb_txt
                                    style: text_quaternary_style
                                    { String::new() }
                                }
                                row {
                                    node_ref: crumb_trail_row
                                    style: crumb_trail_row_style
                                }
                            }
                            row {
                                style: row_ninth_style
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
                            style: view_secondary_style
                        }
                    }
                }
                row {
                    node_ref: body_row
                    style: row_tenth_style
                    scroll {
                        node_ref: nav_rail
                        style: scroll_style
                    }
                    view {
                        node_ref: nav_divider
                        style: view_tertiary_style
                    }
                    column {
                        node_ref: content_column
                        style: column_quaternary_style
                        scroll {
                            node_ref: main_area
                            style: scroll_secondary_style
                            { main_content }
                        }
                    }
                }
                portal {
                    node_ref: top_chrome_portal
                    style: top_chrome_portal_style
                }
                view {
                    node_ref: side_rail_divider
                    style: side_rail_divider_style
                }
                row {
                    node_ref: bottom_bar_host
                    style: row_eleventh_style
                    if let Some(bn) = bottom_nav {
                        { bn }
                    }
                }
                portal {
                    node_ref: drawer_portal
                    style: portal_style
                    row {
                        node_ref: drawer_panel
                        style: row_twelfth_style
                        scroll {
                            node_ref: drawer_scroll
                            style: scroll_tertiary_style
                            row {
                                node_ref: drawer_brand_row
                                style: row_thirteenth_style
                                on_click: on_drawer_brand_click
                                { drawer_brand_badge }
                                text {
                                    node_ref: drawer_brand_txt
                                    style: text_fifth_style
                                    { brand.clone() }
                                }
                            }
                        }
                        row {
                            node_ref: drawer_grabber
                            style: row_fourteenth_style
                            view {
                                node_ref: drawer_grabber_pill
                                style: view_quaternary_style
                            }
                        }
                    }
                }
            }
        };
        Self::bind_brand_row_interaction(&mut ctx, top_brand_row, tokens, is_mobile_host);
        Self::bind_brand_row_interaction(&mut ctx, drawer_brand_row, tokens, true);
        let last_header_click: Rc<Cell<Option<(u64, Point)>>> = Rc::new(Cell::new(None));
        let header_dbl_ctx: Context = ctx.clone();
        let header_bar_node: NodeId = desktop_top_bar;
        let header_left_node: NodeId = desktop_top_left_group;
        let header_crumb_node: NodeId = crumb_txt;
        let header_sep_node: NodeId = desktop_crumb_sep;
        ctx.on_click(desktop_top_bar, move |click_event: &Event| {
            let target_node: NodeId = click_event.get_target();
            let is_header_surface: bool = target_node == header_bar_node
                || target_node == header_left_node
                || target_node == header_crumb_node
                || target_node == header_sep_node;
            if !is_header_surface {
                last_header_click.set(None);
                return;
            }
            let click_pt: Point = match click_event.get_kind() {
                EventKind::Click(point_val) => *point_val,
                _ => Point::default(),
            };
            let now_ms: u64 = header_dbl_ctx.elapsed_ms();
            let is_dbl: bool =
                last_header_click
                    .get()
                    .is_some_and(|(prev_ms, prev_pt): (u64, Point)| {
                        now_ms.saturating_sub(prev_ms) <= SHELL_HEADER_DBLCLICK_MS
                            && (click_pt.get_x() - prev_pt.get_x())
                                .hypot(click_pt.get_y() - prev_pt.get_y())
                                <= SHELL_HEADER_DBLCLICK_DIST_PX
                    });
            if is_dbl {
                last_header_click.set(None);
                Context::request_toggle_window_maximize();
            } else {
                last_header_click.set(Some((now_ms, click_pt)));
            }
        });
        if has_custom_brand_action {
            Self::bind_brand_row_interaction(&mut ctx, desktop_brand_row, tokens, false);
            let brand_a11y: String = brand.clone();
            ctx.get_scene().with_write(
                |tree: &mut SceneTree| {
                    for target_row in [desktop_brand_row, top_brand_row].into_iter() {
                        if let Some(item_count) = tree.get_node_mut(target_row) {
                            let _: &mut SceneNode = item_count.set_a11y(Some(A11yProps::new(
                                A11yRole::Button,
                                brand_a11y.clone(),
                            )));
                        }
                    }
                },
                (),
            );
            ctx.on_click(desktop_brand_row, move |event_payload: &Event| {
                if let Some(callback_fn_primary) = desktop_brand_cb.as_ref() {
                    callback_fn_primary(event_payload);
                } else if let Some(url) = desktop_brand_url.as_ref() {
                    let _: bool = SystemCapabilities::dispatch_native_action(
                        SHELL_OPEN_URL_ACTION,
                        url.as_str(),
                        "",
                    );
                }
            });
        } else if !show_menu_btn {
            ctx.get_scene().with_write(
                |tree: &mut SceneTree| {
                    if let Some(item_count) = tree.get_node_mut(top_brand_row) {
                        let _: &mut SceneNode = item_count.set_a11y(Some(A11yProps::new(
                            A11yRole::Button,
                            SHELL_MENU_LABEL.to_string(),
                        )));
                    }
                },
                (),
            );
        }
        let scroll_observer: ChromeScrollObserver = ChromeScrollObserver::new(
            auto_hide_enabled,
            auto_hide_chrome_signal,
            ctx.get_scene().downgrade(),
            Rc::clone(&scroll_hide_state),
            ctx_fs_sig,
            menu_open,
            chrome_hidden,
        );
        if auto_hide_capable {
            let reveal_scroll_obs: ChromeScrollObserver = scroll_observer.clone();
            ctx.on_scroll(content_column, move |dispatched_event: &Event| {
                reveal_scroll_obs.observe_unconsumed_up(dispatched_event);
            });
        }
        if !has_managed_outlet {
            let main_clamp_scene: WeakSceneHandle = ctx.get_scene().downgrade();
            let main_scroll_obs: ChromeScrollObserver = scroll_observer.clone();
            ctx.on_scroll(main_area, move |event_item: &Event| {
                main_clamp_scene.with_write(
                    |tree: &mut SceneTree| {
                        if let Some(cur) = tree.get_node(main_area).map(|node_entry: &SceneNode| {
                            node_entry.get_layout_box().get_scroll_offset()
                        }) && cur.get_x().abs() > 0.01
                        {
                            tree.set_scroll_offset(main_area, Point::new(0.0, cur.get_y()));
                        }
                    },
                    (),
                );
                main_scroll_obs.observe(main_area, event_item);
            });
        } else if auto_hide_capable {
            Self::attach_outlet_scroll_observers(
                &ctx.get_scene().downgrade(),
                main_content,
                &hooked_scroll_nodes,
                &scroll_observer,
            );
            let scene_pe: WeakSceneHandle = ctx.get_scene().downgrade();
            let hooked_pe: Rc<RefCell<Vec<NodeId>>> = Rc::clone(&hooked_scroll_nodes);
            let obs_pe: ChromeScrollObserver = scroll_observer.clone();
            ctx.on_pointer_enter(main_area, move |_: &Event| {
                Self::attach_outlet_scroll_observers(&scene_pe, main_content, &hooked_pe, &obs_pe);
            });
        }
        let d_down_active: Rc<Cell<bool>> = drawer_drag_active.clone();
        let d_down_x: Rc<Cell<f32>> = drawer_drag_start_x.clone();
        let d_down_w: Rc<Cell<f32>> = drawer_drag_base_w.clone();
        let d_down_moved: Rc<Cell<bool>> = drawer_drag_moved.clone();
        let d_down_portal_left: Rc<Cell<f32>> = drawer_portal_left_cell.clone();
        let h_down: WeakSceneHandle = ctx.get_scene().downgrade();
        ctx.on_pointer_down(drawer_grabber, move |ui_event_primary: &Event| {
            if let EventKind::PointerDown(sample_point) = ui_event_primary.get_kind() {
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
                    .map(|rect_bounds: Rect| rect_bounds.get_width())
                    .filter(|width_val: &f32| *width_val > 40.0)
                    .unwrap_or(def_w);
                d_down_active.set(true);
                d_down_x.set(sample_point.get_x());
                d_down_w.set(cur_w);
                d_down_moved.set(false);
            }
        });
        let d_scrim_moved: Rc<Cell<bool>> = drawer_drag_moved.clone();
        ctx.on_pointer_down(drawer_portal, move |_: &Event| {
            d_scrim_moved.set(false);
        });
        for target_node in [drawer_grabber, drawer_panel, drawer_portal].into_iter() {
            let h_move: WeakSceneHandle = ctx.get_scene().downgrade();
            let da_move: Rc<Cell<bool>> = drawer_drag_active.clone();
            let sx_move: Rc<Cell<f32>> = drawer_drag_start_x.clone();
            let bw_move: Rc<Cell<f32>> = drawer_drag_base_w.clone();
            let dm_move: Rc<Cell<bool>> = drawer_drag_moved.clone();
            let pl_move: Rc<Cell<f32>> = drawer_portal_left_cell.clone();
            ctx.on_pointer_move(target_node, move |ui_event_secondary: &Event| {
                if !da_move.get() {
                    return;
                }
                if let EventKind::PointerMove(target_point) = ui_event_secondary.get_kind() {
                    let dx: f32 = target_point.get_x() - sx_move.get();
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
                            if let Some(normal_vec) = tree.get_node_mut(drawer_panel) {
                                let computed_style: &mut Style = normal_vec.get_mut_style();
                                computed_style
                                    .get_mut_layout()
                                    .set_width(Length::Number(next_w));
                                computed_style
                                    .get_mut_paint()
                                    .set_transform(Transform2D::new(tx, 0.0, 1.0, 1.0, 0.0));
                                let layout_dirty: u16 = DIRTY_LAYOUT | DIRTY_SUBTREE_LAYOUT;
                                tree.mark_dirty(drawer_panel, layout_dirty | DIRTY_PAINT);
                            }
                        },
                        (),
                    );
                }
            });
            let h_up: WeakSceneHandle = ctx.get_scene().downgrade();
            let da_up: Rc<Cell<bool>> = drawer_drag_active.clone();
            let sx_up: Rc<Cell<f32>> = drawer_drag_start_x.clone();
            let pl_up: Rc<Cell<f32>> = drawer_portal_left_cell.clone();
            ctx.on_pointer_up(target_node, move |ui_event_next: &Event| {
                if !da_up.replace(false) {
                    return;
                }
                let dx: f32 = match ui_event_next.get_kind() {
                    EventKind::PointerUp(vertex_point) => vertex_point.get_x() - sx_up.get(),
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
                            .map(|total_len: &SceneNode| {
                                total_len
                                    .style_ref()
                                    .get_paint()
                                    .get_transform()
                                    .get_translate_x()
                            })
                            .unwrap_or(0.0);
                        tree.cancel_subtree_transitions(drawer_panel);
                        if let Some(item_count_primary) = tree.get_node_mut(drawer_panel) {
                            let element_style: &mut Style = item_count_primary.get_mut_style();
                            element_style
                                .get_mut_layout()
                                .set_width(Length::Number(target_w));
                            if cur_tx.abs() <= 0.5 {
                                element_style
                                    .get_mut_paint()
                                    .set_transform(Transform2D::default());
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
            let h_cancel: WeakSceneHandle = ctx.get_scene().downgrade();
            let da_cancel: Rc<Cell<bool>> = drawer_drag_active.clone();
            let dm_cancel: Rc<Cell<bool>> = drawer_drag_moved.clone();
            ctx.on_pointer_cancel(target_node, move |_: &Event| {
                if !da_cancel.replace(false) {
                    return;
                }
                dm_cancel.set(false);
                h_cancel.with_write(
                    |tree: &mut SceneTree| {
                        if let Some(item_count_secondary) = tree.get_node_mut(drawer_panel) {
                            item_count_secondary
                                .get_mut_style()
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
        ctx.on_click(drawer_portal, move |ui_event_alt: &Event| {
            if drawer_click_moved.replace(false) {
                return;
            }
            if ui_event_alt.get_target() == drawer_portal {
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
        let prev_top_hidden: Rc<Cell<bool>> = Rc::new(Cell::new(false));
        let prev_dock_hidden: Rc<Cell<bool>> = Rc::new(Cell::new(false));
        let pre_reveal_targets: ShellChromePreRevealTargets = ShellChromePreRevealTargets {
            handle: handle.clone(),
            host_platform,
            bp_sig,
            vp_sig,
            safe_sig,
            keyboard_vis_sig,
            fs_active_sig,
            ctx_fs_sig,
            auto_hide_enabled,
            auto_hide_chrome_signal,
            chrome_hidden,
            menu_open,
            has_bottom_nav,
            bottom_nav,
            top_chrome_portal,
            top_bar_chrome,
            desktop_top_chrome,
            bottom_bar_host,
            content_column,
            has_managed_outlet,
            main_content,
            main_area,
            div_h,
            dock_host_pad,
            tokens,
            prev_top_hidden: Rc::clone(&prev_top_hidden),
            prev_dock_hidden: Rc::clone(&prev_dock_hidden),
            scroll_hide_state: Rc::clone(&scroll_hide_state),
            hooked_scroll_nodes: Rc::clone(&hooked_scroll_nodes),
            scroll_observer: scroll_observer.clone(),
        };
        let (scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
            let pre_reveal_hook: ShellChromePreRevealTargets = pre_reveal_targets.clone();
            let scroll_sync_hook: ShellChromePreRevealTargets = pre_reveal_targets.clone();
            let chrome_hook_id: u64 = register_shell_chrome_hooks(
                chrome_hidden,
                move |close_drawer: bool| {
                    pre_reveal_hook.pre_reveal_for_route_switch(close_drawer);
                },
                move || {
                    scroll_sync_hook.sync_outlet_scroll_observers();
                },
            );
            ReactiveRuntime::on_cleanup(move || {
                unregister_shell_chrome_hooks(chrome_hook_id);
            });
            let _: Effect =
                EuvOverlayStack::bind_signal(menu_open, SHELL_DRAWER_OVERLAY_NAME, Z_INDEX_DRAWER);
            let _: Effect = Effect::new(move || {
                if app_state_sig.get() != AppState::Active && drawer_da_state.replace(false) {
                    drawer_dm_state.set(false);
                    handle_state.with_write(
                        |tree: &mut SceneTree| {
                            if let Some(item_count_next) = tree.get_node_mut(drawer_panel) {
                                item_count_next
                                    .get_mut_style()
                                    .get_mut_paint()
                                    .set_transform(Transform2D::default());
                                tree.mark_dirty(drawer_panel, DIRTY_PAINT);
                            }
                        },
                        (),
                    );
                }
            });
            if mount_fps_pills {
                let _: Effect = Effect::new(move || {
                    let visible_now: bool =
                        show_fps_signal.map_or(show_fps, |sig: Signal<bool>| sig.get());
                    if !visible_now {
                        return;
                    }
                    let is_idle_now: bool = idle_sig.get();
                    if is_idle_now {
                        let _: bool = fps_bucket_sig.set_if_changed(0);
                        return;
                    }
                    let raw_fps: f32 = fps_sig.get();
                    let raw_hz: f32 = refresh_sig.get();
                    let prev_fps: u16 = fps_bucket_sig.get_untracked();
                    let next_fps: u16 = resolve_shell_fps_bucket(prev_fps, raw_fps, false);
                    let _: bool = fps_bucket_sig.set_if_changed(next_fps);
                    let prev_hz: u16 = hz_bucket_sig.get_untracked();
                    let next_hz: u16 = resolve_shell_hz_bucket(prev_hz, raw_hz);
                    let _: bool = hz_bucket_sig.set_if_changed(next_hz);
                });
            }
            if mobile_fps_dot.is_some() || desktop_fps_dot.is_some() {
                let handle_fps: SceneHandle = handle.clone();
                let prev_dot_col: Cell<Color> = Cell::new(init_dot_col);
                let _: Effect = Effect::new(move || {
                    let live_p: ThemePalette = use_live_tokens(tokens).get_palette();
                    let fps_bucket: u16 = fps_bucket_sig.get();
                    let target_hz: f32 = hz_bucket_sig.get() as f32;
                    let good_fps: f32 = (target_hz * 0.75).clamp(45.0, 90.0);
                    let warn_fps: f32 = (target_hz * 0.45).clamp(24.0, 50.0);
                    let dot_col: Color = if fps_bucket == 0 {
                        live_p.get_muted_foreground()
                    } else if (fps_bucket as f32) >= good_fps {
                        live_p.get_success()
                    } else if (fps_bucket as f32) >= warn_fps {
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
                                && let Some(item_count_alt) = tree.get_node_mut(dot_id)
                            {
                                item_count_alt
                                    .get_mut_style()
                                    .get_mut_paint()
                                    .set_background(Some(dot_col));
                                tree.mark_dirty(dot_id, DIRTY_PAINT);
                            }
                            if let Some(dot_id) = desktop_fps_dot
                                && let Some(item_count_inner) = tree.get_node_mut(dot_id)
                            {
                                item_count_inner
                                    .get_mut_style()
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
                                && let Some(item_count_local) = tree.get_node_mut(pill_id)
                            {
                                item_count_local
                                    .get_mut_style()
                                    .get_mut_layout()
                                    .set_display(next_disp);
                                tree.mark_dirty(pill_id, dirty_all);
                                tree.mark_dirty(top_bar, dirty_all);
                            }
                            if let Some(pill_id) = desktop_fps_pill
                                && let Some(item_count_cur) = tree.get_node_mut(pill_id)
                            {
                                item_count_cur
                                    .get_mut_style()
                                    .get_mut_layout()
                                    .set_display(next_disp);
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
                let pre_reveal_crumb: ShellChromePreRevealTargets = pre_reveal_targets.clone();
                let prev_crumb: Rc<RefCell<Option<String>>> = Rc::new(RefCell::new(None));
                let brand_for_crumb: String = brand_owned;
                let _: Effect = Effect::new(move || {
                    let full: String = crumb_sig.get();
                    let crumb_changed: bool = prev_crumb
                        .try_borrow_mut()
                        .ok()
                        .map(
                            |mut guard: RefMut<'_, Option<String>>| match guard.as_ref() {
                                None => {
                                    *guard = Some(full.clone());
                                    false
                                }
                                Some(prev) if prev == &full => false,
                                Some(_) => {
                                    *guard = Some(full.clone());
                                    true
                                }
                            },
                        )
                        .unwrap_or(false);
                    if crumb_changed {
                        pre_reveal_crumb.pre_reveal_for_route_switch(true);
                        pre_reveal_crumb.sync_outlet_scroll_observers();
                    } else if auto_hide_capable && has_managed_outlet {
                        Self::attach_outlet_scroll_observers(
                            &scene_crumb_hook.downgrade(),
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
                    let show_desktop_crumb: bool = !has_interactive_trail
                        && !trimmed.is_empty()
                        && !trimmed.eq_ignore_ascii_case(&brand_for_crumb);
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
                            if let Some(item_count_slot) = tree.get_node_mut(top_title_txt) {
                                item_count_slot.set_kind(NodeKind::Text(mobile_text));
                                tree.mark_dirty(top_title_txt, dirty_all);
                            }
                            if !has_interactive_trail {
                                if let Some(item_count_2) = tree.get_node_mut(desktop_crumb_sep) {
                                    item_count_2
                                        .get_mut_style()
                                        .get_mut_layout()
                                        .set_display(desktop_crumb_disp);
                                    tree.mark_dirty(desktop_crumb_sep, dirty_all);
                                }
                                if let Some(item_count_3) = tree.get_node_mut(crumb_txt) {
                                    item_count_3
                                        .get_mut_style()
                                        .get_mut_layout()
                                        .set_display(desktop_crumb_disp);
                                    item_count_3.set_kind(NodeKind::Text(desktop_text));
                                    tree.mark_dirty(crumb_txt, dirty_all);
                                }
                            }
                        },
                        (),
                    );
                });
            }
            if let Some(trail_sig) = breadcrumb_trail {
                let trail_ctx: Context = ctx.clone();
                let trail_scene: SceneHandle = handle.clone();
                let trail_click_cb: Option<ShellBreadcrumbClickHandler> =
                    on_breadcrumb_click_opt.clone();
                let _: Effect = Effect::new(move || {
                    let segments: Vec<(String, String)> = trail_sig.get();
                    let live_tok: ThemeTokens = use_live_tokens(tokens);
                    let live_p: ThemePalette = live_tok.get_palette();
                    let live_g: ThemeGeometry = live_tok.get_geometry();
                    let show_trail: bool = !segments.is_empty();
                    let trail_disp: Display = if show_trail {
                        Display::Flex
                    } else {
                        Display::None
                    };
                    let old_kids: Vec<NodeId> = trail_scene.with_read(
                        |tree: &SceneTree| tree.children_vec(crumb_trail_row),
                        Vec::new(),
                    );
                    for kid in old_kids.into_iter() {
                        trail_scene.remove_and_dispose_child(crumb_trail_row, kid);
                    }
                    let mut new_kids: Vec<NodeId> = Vec::with_capacity(segments.len() * 2);
                    if show_trail {
                        let last_idx: usize = segments.len().saturating_sub(1);
                        let muted_fg: Color = live_p.get_muted_foreground();
                        let active_fg: Color = live_p.get_foreground();
                        let seg_radius: f32 = live_g.get_radius_sm();
                        for (idx, (label, target_route)) in segments.into_iter().enumerate() {
                            if idx > 0 {
                                let sep_node: NodeId = Context::with(trail_ctx.clone(), || {
                                    let sep_st: Style = style! {
                                        Flex::Shrink(FlexFactor::None)
                                        Space::Padding(Edges::symmetric(0.0, 2.0))
                                        Text::Size(Length::Number(12.0))
                                        Text::Color(muted_fg)
                                    };
                                    view! {
                                        text {
                                            style: sep_st
                                            { SHELL_BREADCRUMB_SEP }
                                        }
                                    }
                                });
                                new_kids.push(sep_node);
                            }
                            let is_last: bool = idx == last_idx;
                            let clickable: bool =
                                !target_route.trim().is_empty() && trail_click_cb.is_some();
                            let cb_item: Option<ShellBreadcrumbClickHandler> =
                                trail_click_cb.clone();
                            let route_owned: String = target_route;
                            let on_pick = move |_: &Event| {
                                if let Some(cb) = cb_item.as_ref() {
                                    cb(route_owned.as_str());
                                }
                            };
                            let seg_row: NodeId = Context::with(trail_ctx.clone(), || {
                                let row_st: Style = style! {
                                    Flex::Direction(FlexDirection::Row)
                                    Height::Size(Length::Number(26.0))
                                    Flex::Shrink(if is_last { FlexFactor::One } else { FlexFactor::None })
                                    Width::Min(Length::Number(0.0))
                                    Flex::AlignItems(AlignItems::Center)
                                    Space::Padding(Edges::symmetric(0.0, 6.0))
                                    Paint::Radius(Length::Number(seg_radius))
                                    Paint::Background(COLOR_TRANSPARENT)
                                    Layout::Overflow(Overflow::Hidden)
                                    Interact::Cursor(if clickable { CursorIcon::Pointer } else { CursorIcon::Default })
                                }
                                .disable_auto_interactive_tint(true);
                                let lbl_st: Style = style! {
                                    Flex::Shrink(FlexFactor::One)
                                    Width::Min(Length::Number(0.0))
                                    Flex::AlignSelf(AlignSelf::Center)
                                    Text::Size(Length::Number(13.0))
                                    Text::Weight(if is_last { FontWeight::SemiBold } else { FontWeight::Normal })
                                    Text::Color(if is_last { active_fg } else { muted_fg })
                                    Layout::Overflow(Overflow::Hidden)
                                    Text::Overflow(TextOverflow::Ellipsis)
                                };
                                let seg_node: NodeId = view! {
                                    row {
                                        style: row_st
                                        role: if clickable { A11yRole::Link } else { A11yRole::Group }
                                        a11y_label: label.clone()
                                        text {
                                            style: lbl_st
                                            { label }
                                        }
                                    }
                                };
                                if clickable {
                                    let mut seg_ctx: Context = Context::current();
                                    seg_ctx.on_click(seg_node, on_pick);
                                }
                                seg_node
                            });
                            new_kids.push(seg_row);
                        }
                    }
                    trail_scene.with_write(
                        |tree: &mut SceneTree| {
                            let dirty_l: u16 = DIRTY_LAYOUT | DIRTY_SUBTREE_LAYOUT;
                            let dirty_all: u16 = dirty_l | DIRTY_PAINT;
                            if let Some(sep_node) = tree.get_node_mut(desktop_crumb_sep) {
                                sep_node
                                    .get_mut_style()
                                    .get_mut_layout()
                                    .set_display(trail_disp);
                                tree.mark_dirty(desktop_crumb_sep, dirty_all);
                            }
                            if let Some(trail_node) = tree.get_node_mut(crumb_trail_row) {
                                trail_node
                                    .get_mut_style()
                                    .get_mut_layout()
                                    .set_display(trail_disp);
                            }
                            for kid in new_kids.into_iter() {
                                tree.append_child(crumb_trail_row, kid);
                            }
                            tree.mark_dirty(crumb_trail_row, dirty_all);
                            tree.mark_dirty(desktop_top_bar, dirty_all);
                        },
                        (),
                    );
                });
            }
            let mut scratch_children: Vec<NodeId> = Vec::new();
            let prev_fullscreen: Rc<Cell<bool>> = Rc::new(Cell::new(false));
            let prev_vp_size: Rc<Cell<Size>> = Rc::new(Cell::new(vp_sig.get_untracked()));
            let hooked_for_layout: Rc<RefCell<Vec<NodeId>>> = Rc::clone(&hooked_scroll_nodes);
            let scroll_obs_for_layout: ChromeScrollObserver = scroll_observer.clone();
            let hide_state_for_layout: Rc<Cell<ChromeScrollAutoHideState>> =
                Rc::clone(&scroll_hide_state);
            let drawer_portal_left_layout: Rc<Cell<f32>> = Rc::clone(&drawer_portal_left_cell);
            let drawer_logo_anchor_layout: Rc<Cell<(f32, f32, f32, f32)>> =
                Rc::clone(&drawer_logo_anchor_cell);
            let prev_structural_key: Rc<Cell<Option<ShellStructuralLayoutKey>>> =
                Rc::new(Cell::new(None));
            let _: Effect = Effect::new(move || {
                let breakpoint_tier: Breakpoint = bp_sig.get();
                let box_size: Size = vp_sig.get();
                let safe: SafeAreaInsets = safe_sig.get();
                let is_keyboard_visible: bool = keyboard_vis_sig.get();
                let is_fullscreen: bool = fs_active_sig.get() || ctx_fs_sig.get();
                let was_fullscreen: bool = prev_fullscreen.replace(is_fullscreen);
                let exited_fullscreen: bool = was_fullscreen && !is_fullscreen;
                let auto_hide_active: bool = auto_hide_chrome_signal
                    .map_or(auto_hide_enabled, |sig: Signal<bool>| sig.get());
                let prev_vp: Size = prev_vp_size.replace(box_size);
                let vp_resized: bool = (prev_vp.get_width() - box_size.get_width()).abs() > 1.0
                    || (prev_vp.get_height() - box_size.get_height()).abs() > 1.0;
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
                        &handle_layout.downgrade(),
                        main_content,
                        &hooked_for_layout,
                        &scroll_obs_for_layout,
                    );
                }
                let vp_w: f32 = box_size.get_width().max(CHROME_MIN_VIEWPORT_CLAMP);
                let vp_h: f32 = box_size.get_height().max(CHROME_MIN_VIEWPORT_CLAMP);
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
                    breakpoint_tier.is_compact(),
                );
                let chrome: ResolvedChromeLayout =
                    EuvChromeLayoutPolicy::resolve_for_platform(&chrome_metrics, host_platform);
                let show_bottom_nav: bool = chrome.get_show_dock() && !is_keyboard_visible;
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
                if !overlay_top_bar && (top_toggled || dock_toggled) {
                    let mut toggled_tracker: ChromeScrollAutoHideState =
                        hide_state_for_layout.get();
                    toggled_tracker.reset_with_suppression(2);
                    hide_state_for_layout.set(toggled_tracker);
                }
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
                let route_stage_insets: Edges = chrome.get_route_stage_insets();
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
                let drawer_vp_w: f32 = box_size.get_width().max(320.0);
                let drawer_vp_h: f32 = box_size.get_height().max(240.0);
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
                let is_drawer_expanded: bool = drawer_expanded.get();
                let drawer_target_w: f32 = if is_drawer_expanded {
                    drawer_max_w
                } else {
                    drawer_def_w
                };
                let show_desktop_sidebar: bool = !is_fullscreen
                    && !is_mobile
                    && sidebar_visible_opt.is_none_or(|sig: Signal<bool>| sig.get());
                let structural_key: ShellStructuralLayoutKey = (
                    breakpoint_tier,
                    box_size.get_width().to_bits(),
                    box_size.get_height().to_bits(),
                    safe.get_top().to_bits(),
                    safe.get_right().to_bits(),
                    safe.get_bottom().to_bits(),
                    safe.get_left().to_bits(),
                    is_keyboard_visible,
                    is_fullscreen,
                    auto_hide_active,
                    is_drawer_expanded,
                    show_desktop_sidebar,
                );
                let chrome_only_toggle: bool =
                    prev_structural_key.replace(Some(structural_key)) == Some(structural_key);
                let desktop_disp: Display = if show_desktop_sidebar {
                    Display::Flex
                } else {
                    Display::None
                };
                let mut deferred_page_edges: Option<Edges> = None;
                handle_layout.with_write(
                    |tree: &mut SceneTree| {
                        let dirty_l: u16 = DIRTY_LAYOUT | DIRTY_SUBTREE_LAYOUT;
                        let mask_all: u16 = dirty_l | DIRTY_PAINT;
                        if !chrome_only_toggle {
                            let target_sidebar_parent: NodeId =
                                if is_mobile { drawer_scroll } else { nav_rail };
                            let cur_parent: Option<NodeId> =
                                tree.get_node(sidebar).and_then(SceneNode::parent_id);
                            let reparented_sidebar: bool =
                                cur_parent != Some(target_sidebar_parent);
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
                            tree.mark_dirty(sidebar, mask_all);
                            scratch_children.clear();
                            if tree.get_node(sidebar).is_some() {
                                scratch_children.extend(tree.children_iter(sidebar));
                            }
                            for child_id in scratch_children.iter().copied() {
                                tree.mark_dirty(child_id, mask_all);
                            }
                            if let Some(item_count_4) = tree.get_node_mut(top_bar) {
                                item_count_4
                                    .get_mut_style()
                                    .get_mut_layout()
                                    .set_display(Display::Flex)
                                    .set_height(Length::Number(mobile_bar_h))
                                    .set_padding(mobile_bar_pad);
                                tree.mark_dirty(top_bar, mask_all);
                            }
                            if let Some(item_count_5) = tree.get_node_mut(top_bar_divider) {
                                let div_l: f32 = chrome.get_top_divider_left_inset();
                                let div_r: f32 = chrome.get_top_divider_right_inset();
                                item_count_5
                                    .get_mut_style()
                                    .get_mut_layout()
                                    .set_display(Display::Flex)
                                    .set_width(Length::Number((vp_w - div_l - div_r).max(0.0)))
                                    .set_margin(Edges::new(0.0, div_r, 0.0, div_l));
                                tree.mark_dirty(top_bar_divider, mask_all);
                            }
                            if let Some(item_count_6) = tree.get_node_mut(desktop_top_bar) {
                                item_count_6
                                    .get_mut_style()
                                    .get_mut_layout()
                                    .set_display(Display::Flex)
                                    .set_height(Length::Number(desktop_bar_h))
                                    .set_padding(desktop_bar_pad);
                                tree.mark_dirty(desktop_top_bar, mask_all);
                            }
                            if let Some(item_count_7) = tree.get_node_mut(desktop_top_divider) {
                                item_count_7
                                    .get_mut_style()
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
                            if let Some(inflow_node) = tree.get_node_mut(top_chrome_inflow_slot) {
                                inflow_node.get_mut_style().get_mut_layout().set_display(
                                    if is_fullscreen || overlay_top_bar {
                                        Display::None
                                    } else {
                                        Display::Flex
                                    },
                                );
                                tree.mark_dirty(top_chrome_inflow_slot, mask_all);
                            }
                        }
                        if !chrome_only_toggle || top_toggled {
                            if let Some(portal_node) = tree.get_node_mut(top_chrome_portal) {
                                let portal_st: &mut Style = portal_node.get_mut_style();
                                let show_top_portal: bool =
                                    overlay_top_bar && (!top_hidden || top_toggled);
                                let was_portal_hidden: bool = portal_st.get_layout().get_display()
                                    == Display::None
                                    && portal_st.get_paint().get_pointer_events()
                                        == PointerEvents::None;
                                if show_top_portal {
                                    portal_st
                                        .get_mut_layout()
                                        .set_display(Display::Flex)
                                        .set_width(Length::Number(vp_w))
                                        .set_height(Length::Number(active_top_h + div_h));
                                    portal_st
                                        .get_mut_paint()
                                        .set_pointer_events(if !top_hidden {
                                            PointerEvents::Auto
                                        } else {
                                            PointerEvents::None
                                        });
                                    tree.mark_dirty(top_chrome_portal, mask_all);
                                } else if !was_portal_hidden {
                                    portal_st
                                        .get_mut_layout()
                                        .set_display(Display::None)
                                        .set_width(Length::Number(0.0))
                                        .set_height(Length::Number(0.0));
                                    portal_st
                                        .get_mut_paint()
                                        .set_pointer_events(PointerEvents::None);
                                    tree.mark_dirty(top_chrome_portal, mask_all);
                                }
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
                        }
                        if chrome_only_toggle {
                            if let Some(item_count_17) = tree.get_node_mut(content_column) {
                                let computed_style_inner: &mut Style =
                                    item_count_17.get_mut_style();
                                if computed_style_inner
                                    .get_paint()
                                    .get_stop_scroll_propagation()
                                    != is_chrome_hidden
                                {
                                    computed_style_inner
                                        .get_mut_paint()
                                        .set_stop_scroll_propagation(is_chrome_hidden);
                                }
                            }
                        } else {
                            if let Some(item_count_16) = tree.get_node_mut(body_row) {
                                item_count_16
                                    .get_mut_style()
                                    .get_mut_layout()
                                    .set_height(Length::Number(body_h));
                                tree.mark_dirty(body_row, mask_all);
                            }
                            if let Some(item_count_17) = tree.get_node_mut(content_column) {
                                let computed_style_inner: &mut Style =
                                    item_count_17.get_mut_style();
                                computed_style_inner
                                    .get_mut_layout()
                                    .set_height(Length::Number(body_h));
                                computed_style_inner
                                    .get_mut_paint()
                                    .set_stop_scroll_propagation(is_chrome_hidden);
                                tree.mark_dirty(content_column, mask_all);
                            }
                            if let Some(item_count_18) = tree.get_node_mut(nav_divider) {
                                item_count_18
                                    .get_mut_style()
                                    .get_mut_layout()
                                    .set_display(desktop_disp)
                                    .set_margin(Edges::all(0.0))
                                    .set_height(Length::Number(body_h));
                                tree.mark_dirty(nav_divider, mask_all);
                            }
                            if let Some(item_count_19) = tree.get_node_mut(nav_rail) {
                                let rail_top_pad: f32 = if overlay_top_bar {
                                    SPACE_MD + desktop_bar_h + div_h
                                } else {
                                    SPACE_MD
                                };
                                let rail_left_pad: f32 =
                                    (SPACE_SM + left_inset).max(mobile_bar_pad.get_left());
                                let rail_bottom_pad: f32 =
                                    Self::resolve_sidebar_bottom_padding(bottom_inset);
                                item_count_19
                                    .get_mut_style()
                                    .get_mut_layout()
                                    .set_display(desktop_disp)
                                    .set_width(Length::Number(SHELL_DESKTOP_SIDEBAR_WIDTH))
                                    .set_margin(Edges::all(0.0))
                                    .set_height(Length::Number(body_h))
                                    .set_padding(Edges::new(
                                        rail_top_pad,
                                        SPACE_SM,
                                        rail_bottom_pad,
                                        rail_left_pad,
                                    ));
                                tree.mark_dirty(nav_rail, mask_all);
                            }
                            let main_pad: f32 = if is_desktop {
                                SPACE_MD
                            } else if breakpoint_tier.is_compact() {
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
                            let main_bottom_pad: f32 =
                                main_pad + chrome.get_content_extra_bottom_pad();
                            let extra_stage_left: f32 = if show_desktop_sidebar || is_fullscreen {
                                0.0
                            } else {
                                (left_inset - route_stage_insets.get_left()).max(0.0)
                            };
                            let extra_stage_right: f32 = if is_fullscreen {
                                0.0
                            } else {
                                (right_inset - route_stage_insets.get_right()).max(0.0)
                            };
                            let page_edges: Edges = Edges::new(
                                page_top_pad,
                                main_pad + extra_stage_right,
                                main_bottom_pad,
                                main_pad + extra_stage_left,
                            );
                            deferred_page_edges = Some(page_edges);
                            if let Some(cn) = tree.get_node_mut(content_column) {
                                cn.get_mut_style()
                                    .get_mut_layout()
                                    .set_padding(route_stage_insets)
                                    .set_overflow(Overflow::Hidden);
                                tree.mark_dirty(content_column, mask_all);
                            }
                            if let Some(item_count_20) = tree.get_node_mut(main_area) {
                                let lay: &mut LayoutStyle =
                                    item_count_20.get_mut_style().get_mut_layout();
                                lay.set_height(Length::Number(main_h));
                                if has_managed_outlet {
                                    lay.set_padding(Edges::all(0.0))
                                        .set_overflow(Overflow::Hidden)
                                        .set_row_gap(0.0)
                                        .set_column_gap(0.0);
                                } else {
                                    let main_gap: f32 = if is_mobile && breakpoint_tier.is_compact()
                                    {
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
                            let dock_placement: NavDockPlacement = chrome.get_dock_placement();
                            if let Some(side_div_node) = tree.get_node_mut(side_rail_divider) {
                                let div_st: &mut Style = side_div_node.get_mut_style();
                                let side_div_left: Option<f32> = if !is_fullscreen {
                                    match dock_placement {
                                        NavDockPlacement::RightSafeRail => {
                                            Some((vp_w - right_inset).max(0.0))
                                        }
                                        NavDockPlacement::LeftSafeRail => {
                                            Some((left_inset - div_h).max(0.0))
                                        }
                                        _ => None,
                                    }
                                } else {
                                    None
                                };
                                if let Some(div_x) = side_div_left {
                                    div_st
                                        .get_mut_layout()
                                        .set_display(Display::Flex)
                                        .set_left(Some(div_x))
                                        .set_top(Some(0.0))
                                        .set_width(Length::Number(div_h))
                                        .set_height(Length::Number(vp_h));
                                    div_st.get_mut_paint().set_background(Some(
                                        live_layout_tok.get_palette().get_border(),
                                    ));
                                } else {
                                    div_st.get_mut_layout().set_display(Display::None);
                                }
                                tree.mark_dirty(side_rail_divider, mask_all);
                            }
                        }
                        if !chrome_only_toggle || dock_toggled {
                            if !show_bottom_nav {
                                tree.cancel_node_transitions(bottom_bar_host);
                                let mut dock_changed: bool = false;
                                if let Some(item_count_21) = tree.get_node_mut(bottom_bar_host) {
                                    let computed_style_local: &mut Style =
                                        item_count_21.get_mut_style();
                                    let was_hidden: bool = computed_style_local
                                        .get_layout()
                                        .get_display()
                                        == Display::None
                                        && computed_style_local.get_paint().get_pointer_events()
                                            == PointerEvents::None;
                                    computed_style_local
                                        .get_mut_layout()
                                        .set_display(Display::None);
                                    computed_style_local
                                        .get_mut_paint()
                                        .set_pointer_events(PointerEvents::None)
                                        .set_opacity(1.0)
                                        .set_transform(Transform2D::default());
                                    dock_changed = !was_hidden;
                                }
                                if dock_changed {
                                    tree.mark_dirty(bottom_bar_host, mask_all);
                                }
                            } else if dock_hidden {
                                if dock_toggled {
                                    tree.cancel_node_transitions(bottom_bar_host);
                                    if let Some(item_count_22) = tree.get_node_mut(bottom_bar_host)
                                    {
                                        let computed_style_cur: &mut Style =
                                            item_count_22.get_mut_style();
                                        computed_style_cur
                                            .get_mut_layout()
                                            .set_display(Display::Flex)
                                            .set_width(Length::Number(dock_w))
                                            .set_height(Length::Number(dock_h))
                                            .set_left(Some(dock_left))
                                            .set_bottom(dock_bottom)
                                            .set_right(None)
                                            .set_top(dock_top);
                                        Self::apply_dock_host_surface(
                                            computed_style_cur,
                                            dock_frameless,
                                            dock_host_pad,
                                            live_layout_tok,
                                        );
                                        computed_style_cur
                                            .get_mut_paint()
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
                                    tree.cancel_node_transitions(bottom_bar_host);
                                    let mut dock_changed: bool = false;
                                    if let Some(item_count_23) = tree.get_node_mut(bottom_bar_host)
                                    {
                                        let computed_style_slot: &mut Style =
                                            item_count_23.get_mut_style();
                                        let was_hidden: bool = computed_style_slot
                                            .get_layout()
                                            .get_display()
                                            == Display::None
                                            && computed_style_slot.get_paint().get_pointer_events()
                                                == PointerEvents::None;
                                        computed_style_slot
                                            .get_mut_layout()
                                            .set_display(Display::None)
                                            .set_width(Length::Number(dock_w))
                                            .set_height(Length::Number(dock_h))
                                            .set_left(Some(dock_left))
                                            .set_bottom(dock_bottom)
                                            .set_right(None)
                                            .set_top(dock_top);
                                        Self::apply_dock_host_surface(
                                            computed_style_slot,
                                            dock_frameless,
                                            dock_host_pad,
                                            live_layout_tok,
                                        );
                                        computed_style_slot
                                            .get_mut_paint()
                                            .set_pointer_events(PointerEvents::None)
                                            .set_opacity(0.0)
                                            .set_transform(Transform2D::new(
                                                dock_hide_dx,
                                                dock_hide_dy,
                                                1.0,
                                                1.0,
                                                0.0,
                                            ));
                                        dock_changed = !was_hidden;
                                    }
                                    if dock_changed {
                                        tree.mark_dirty(bottom_bar_host, mask_all);
                                    }
                                }
                            } else {
                                tree.cancel_node_transitions(bottom_bar_host);
                                if let Some(item_count_24) = tree.get_node_mut(bottom_bar_host) {
                                    let computed_style_2: &mut Style =
                                        item_count_24.get_mut_style();
                                    computed_style_2
                                        .get_mut_layout()
                                        .set_display(Display::Flex)
                                        .set_width(Length::Number(dock_w))
                                        .set_height(Length::Number(dock_h))
                                        .set_left(Some(dock_left))
                                        .set_bottom(dock_bottom)
                                        .set_right(None)
                                        .set_top(dock_top);
                                    Self::apply_dock_host_surface(
                                        computed_style_2,
                                        dock_frameless,
                                        dock_host_pad,
                                        live_layout_tok,
                                    );
                                    computed_style_2
                                        .get_mut_paint()
                                        .set_pointer_events(PointerEvents::Auto)
                                        .set_opacity(if dock_toggled { 0.0 } else { 1.0 })
                                        .set_transform(if dock_toggled {
                                            Transform2D::new(
                                                dock_hide_dx,
                                                dock_hide_dy,
                                                1.0,
                                                1.0,
                                                0.0,
                                            )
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
                        }
                        if !chrome_only_toggle {
                            let top_logo_x: f32 = mobile_bar_pad.get_left() + SHELL_BRAND_PAD_H;
                            let top_bar_inner_h: f32 = (mobile_bar_h
                                - mobile_bar_pad.get_top()
                                - mobile_bar_pad.get_bottom())
                            .max(0.0);
                            let top_brand_pad_v: f32 = ((top_bar_inner_h - SHELL_BRAND_BADGE_SIZE)
                                * 0.5)
                                .clamp(0.0, SHELL_BRAND_PAD_V);
                            if let Some(brand_row_node) = tree.get_node_mut(top_brand_row) {
                                brand_row_node
                                    .get_mut_style()
                                    .get_mut_layout()
                                    .set_height(Length::Number(
                                        SHELL_BRAND_BADGE_SIZE + top_brand_pad_v * 2.0,
                                    ))
                                    .set_padding(Edges::symmetric(
                                        top_brand_pad_v,
                                        SHELL_BRAND_PAD_H,
                                    ));
                                tree.mark_dirty(top_brand_row, mask_all);
                            }
                            let top_logo_y: f32 = mobile_bar_pad.get_top()
                                + ((top_bar_inner_h - SHELL_BRAND_BADGE_SIZE) * 0.5).max(0.0);
                            drawer_logo_anchor_layout.set((
                                top_logo_x,
                                top_logo_y,
                                drawer_portal_left,
                                bottom_inset,
                            ));
                            let drawer_open_now: bool = menu_open.get_untracked();
                            let drawer_visible_now: bool = tree
                                .get_node(drawer_portal)
                                .is_some_and(|scene_node_primary: &SceneNode| {
                                    scene_node_primary.style_ref().get_layout().get_display()
                                        != Display::None
                                });
                            let drawer_dirty_needed: bool = !(is_desktop || is_fullscreen)
                                && (drawer_open_now || drawer_visible_now);
                            if is_desktop || is_fullscreen {
                                tree.cancel_subtree_transitions(drawer_portal);
                                tree.cancel_subtree_transitions(drawer_panel);
                                let mut drawer_changed: bool = false;
                                if let Some(item_count_25) = tree.get_node_mut(drawer_portal) {
                                    let computed_style_3: &mut Style =
                                        item_count_25.get_mut_style();
                                    let was_hidden: bool =
                                        computed_style_3.get_layout().get_display()
                                            == Display::None
                                            && computed_style_3.get_paint().get_pointer_events()
                                                == PointerEvents::None;
                                    computed_style_3.get_mut_layout().set_display(Display::None);
                                    computed_style_3
                                        .get_mut_paint()
                                        .set_pointer_events(PointerEvents::None)
                                        .set_opacity(1.0)
                                        .set_transform(Transform2D::default());
                                    drawer_changed = !was_hidden;
                                }
                                if let Some(item_count_26) = tree.get_node_mut(drawer_panel) {
                                    item_count_26
                                        .get_mut_style()
                                        .get_mut_paint()
                                        .set_opacity(1.0)
                                        .set_transform(Transform2D::default());
                                }
                                if drawer_changed {
                                    tree.mark_dirty(drawer_portal, mask_all);
                                }
                            }
                            if let Some(item_count_27) = tree.get_node_mut(drawer_portal) {
                                item_count_27
                                    .get_mut_style()
                                    .get_mut_layout()
                                    .set_left(Some(drawer_portal_left))
                                    .set_right(Some(0.0))
                                    .set_width(Length::Number(drawer_portal_w))
                                    .set_height(Length::Number(drawer_vp_h))
                                    .set_overflow(Overflow::Hidden);
                                if drawer_dirty_needed {
                                    tree.mark_dirty(drawer_portal, mask_all);
                                }
                            }
                            if let Some(item_count_28) = tree.get_node_mut(drawer_panel) {
                                item_count_28
                                    .get_mut_style()
                                    .get_mut_layout()
                                    .set_height(Length::Number(drawer_vp_h));
                                if drawer_dirty_needed {
                                    tree.mark_dirty(drawer_panel, mask_all);
                                }
                            }
                            if let Some(item_count_29) = tree.get_node_mut(drawer_scroll) {
                                let drawer_bw: f32 =
                                    live_layout_tok.get_geometry().get_border_width();
                                let drawer_inner_h: f32 = (drawer_vp_h - drawer_bw * 2.0).max(0.0);
                                let drawer_top_pad: f32 =
                                    (top_logo_y - drawer_bw - SHELL_BRAND_PAD_V).max(0.0);
                                let drawer_left_pad: f32 = (top_logo_x
                                    - drawer_portal_left
                                    - drawer_bw
                                    - SHELL_BRAND_PAD_H)
                                    .max(0.0);
                                let drawer_bottom_pad: f32 =
                                    (Self::resolve_sidebar_bottom_padding(bottom_inset)
                                        - drawer_bw)
                                        .max(0.0);
                                item_count_29
                                    .get_mut_style()
                                    .get_mut_layout()
                                    .set_height(Length::Number(drawer_inner_h))
                                    .set_padding(Edges::new(
                                        drawer_top_pad,
                                        SPACE_SM,
                                        drawer_bottom_pad,
                                        drawer_left_pad,
                                    ));
                                if drawer_dirty_needed {
                                    tree.mark_dirty(drawer_scroll, mask_all);
                                }
                            }
                            let drawer_closing: bool = !drawer_open_now && drawer_visible_now;
                            if !drawer_closing {
                                let drawer_w_len: Length = Length::Number(drawer_target_w);
                                let drawer_resized: bool =
                                    if let Some(item_count_30) = tree.get_node_mut(drawer_panel) {
                                        let changed: bool =
                                            item_count_30.style_ref().get_layout().get_width()
                                                != drawer_w_len;
                                        item_count_30
                                            .get_mut_style()
                                            .get_mut_layout()
                                            .set_width(drawer_w_len);
                                        if changed {
                                            item_count_30
                                                .get_mut_style()
                                                .get_mut_paint()
                                                .set_transform(Transform2D::default());
                                        }
                                        if drawer_dirty_needed {
                                            tree.mark_dirty(drawer_panel, mask_all);
                                        }
                                        changed
                                    } else {
                                        false
                                    };
                                if drawer_resized && drawer_dirty_needed {
                                    tree.cancel_subtree_transitions(drawer_panel);
                                }
                            }
                            tree.mark_dirty(root, mask_all);
                        }
                    },
                    (),
                );
                if let (Some(pad_sig), Some(edges)) = (page_padding, deferred_page_edges) {
                    let _: bool = pad_sig.set_if_changed(edges);
                }
                if is_fullscreen != was_fullscreen {
                    Context::notify_frame_needed();
                }
            });
            let last_g_seq: Rc<Cell<u64>> = Rc::new(Cell::new(
                gesture_sig
                    .get_untracked()
                    .map(|ui_event_inner: GestureEvent| ui_event_inner.get_sequence())
                    .unwrap_or(0),
            ));
            let handle_swipe: SceneHandle = handle.clone();
            let drag_was_active: Rc<Cell<bool>> = Rc::new(Cell::new(false));
            let drag_pre_revealed: Rc<Cell<bool>> = Rc::new(Cell::new(false));
            let swipe_route_committed: Rc<Cell<bool>> = Rc::new(Cell::new(false));
            let swipe_route_committed_drag: Rc<Cell<bool>> = Rc::clone(&swipe_route_committed);
            let swipe_routes_drag: Rc<[String]> = Rc::clone(&swipe_routes_rc);
            let pre_reveal_drag: ShellChromePreRevealTargets = pre_reveal_targets.clone();
            let _: Effect = Effect::new(move || {
                let raw_dx: f32 = swipe_drag_sig.get();
                let app_state: AppState = app_state_sig.get();
                let is_fullscreen: bool = fs_active_sig.get() || ctx_fs_sig.get();
                let overlay_count: usize = overlay_count_sig.get();
                let swipe_enabled: bool =
                    swipe_routes_enabled.is_none_or(|sig: Signal<bool>| sig.get());
                let drag_eligible: bool = !menu_open.get_untracked()
                    && overlay_count == 0
                    && !is_fullscreen
                    && app_state == AppState::Active
                    && swipe_enabled
                    && !swipe_routes_drag.is_empty();
                if drag_eligible && raw_dx.abs() > 1.0 {
                    let has_adjacent: bool =
                        route_signal.is_some_and(|route_sig: Signal<String>| {
                            let cur_path: String = route_sig.get_untracked();
                            Self::has_adjacent_swipe_route(&swipe_routes_drag, &cur_path, raw_dx)
                        });
                    if has_adjacent {
                        if !drag_pre_revealed.replace(true) {
                            pre_reveal_drag.pre_reveal_for_route_switch(false);
                        }
                    } else {
                        drag_pre_revealed.set(false);
                    }
                } else {
                    drag_pre_revealed.set(false);
                }
                if has_managed_outlet || !drag_eligible {
                    if drag_was_active.replace(false) {
                        handle_swipe.with_write(
                            |tree: &mut SceneTree| {
                                tree.cancel_subtree_transitions(main_area);
                                if let Some(item_count_31) = tree.get_node_mut(main_area) {
                                    item_count_31
                                        .get_mut_style()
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
                            if let Some(item_count_32) = tree.get_node_mut(main_area) {
                                item_count_32
                                    .get_mut_style()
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
                                if let Some(item_count_33) = tree.get_node_mut(main_area) {
                                    item_count_33
                                        .get_mut_style()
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
                                    .map(|scene_node_secondary: &SceneNode| {
                                        scene_node_secondary
                                            .style_ref()
                                            .get_paint()
                                            .get_transform()
                                            .get_translate_x()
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
            let pre_reveal_gesture: ShellChromePreRevealTargets = pre_reveal_targets.clone();
            let _: Effect = Effect::new(move || {
                if let Some(ui_event_local) = gesture_sig.get() {
                    let seq: u64 = ui_event_local.get_sequence();
                    if seq != last_g_seq.replace(seq) {
                        if menu_open.get_untracked() {
                            if ui_event_local.get_kind() == GestureEventKind::SwipeLeft {
                                let _: bool = menu_open.set_if_changed(false);
                            }
                            return;
                        }
                        if EuvOverlayStack::active_count() > 0 || is_fullscreen_active() {
                            return;
                        }
                        let auto_hide_active: bool = auto_hide_chrome_signal
                            .map_or(auto_hide_enabled, |sig: Signal<bool>| sig.get_untracked());
                        if ui_event_local.get_kind() == GestureEventKind::SwipeDown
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
                        let drawer_intent: bool = ui_event_local.get_origin().get_x() <= 72.0
                            || ui_event_local.get_delta().get_x() >= 96.0;
                        if swipe_enabled
                            && !swipe_routes_rc.is_empty()
                            && let Some(route_sig) = route_signal
                        {
                            let cur_path: String = route_sig.get_untracked();
                            let cur_idx_opt: Option<usize> =
                                swipe_routes_rc.iter().position(|text_value: &String| {
                                    text_value.as_str() == cur_path.as_str()
                                });
                            if let Some(cur_idx) = cur_idx_opt
                                && ui_event_local.get_kind() == GestureEventKind::SwipeLeft
                                && let Some(next_path) = swipe_routes_rc
                                    .get(cur_idx + 1)
                                    .filter(|path: &&String| !path.is_empty())
                                    .cloned()
                            {
                                if cur_path.as_str() != next_path.as_str() {
                                    pre_reveal_gesture.pre_reveal_for_route_switch(true);
                                }
                                if route_sig.set_if_changed(next_path) {
                                    swipe_route_committed.set(true);
                                    handle_swipe_reset.with_write(
                                        |tree: &mut SceneTree| {
                                            tree.cancel_subtree_transitions(main_area);
                                            if let Some(item_count_34) =
                                                tree.get_node_mut(main_area)
                                            {
                                                item_count_34
                                                    .get_mut_style()
                                                    .get_mut_paint()
                                                    .set_transform(Transform2D::default());
                                                tree.mark_dirty(main_area, DIRTY_PAINT);
                                            }
                                        },
                                        (),
                                    );
                                }
                            } else if ui_event_local.get_kind() == GestureEventKind::SwipeRight {
                                if let Some(cur_idx) = cur_idx_opt
                                    && let Some(prev_path) =
                                        cur_idx.checked_sub(1).and_then(|prev_idx: usize| {
                                            swipe_routes_rc
                                                .get(prev_idx)
                                                .filter(|path: &&String| !path.is_empty())
                                                .cloned()
                                        })
                                {
                                    if cur_path.as_str() != prev_path.as_str() {
                                        pre_reveal_gesture.pre_reveal_for_route_switch(true);
                                    }
                                    if route_sig.set_if_changed(prev_path) {
                                        swipe_route_committed.set(true);
                                        handle_swipe_reset.with_write(
                                            |tree: &mut SceneTree| {
                                                tree.cancel_subtree_transitions(main_area);
                                                if let Some(item_count_35) =
                                                    tree.get_node_mut(main_area)
                                                {
                                                    item_count_35
                                                        .get_mut_style()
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
                            && ui_event_local.get_kind() == GestureEventKind::SwipeRight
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
                    Some(timestamp_val) => timestamp_val.get_tokens().get(),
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
                        if let Some(item_count_36) = tree.get_node_mut(root) {
                            item_count_36
                                .get_mut_style()
                                .get_mut_paint()
                                .set_background(Some(next_p.get_background()));
                            tree.mark_dirty(root, DIRTY_PAINT);
                        }
                        if let Some(item_count_37) = tree.get_node_mut(top_bar) {
                            item_count_37
                                .get_mut_style()
                                .get_mut_paint()
                                .set_background(Some(next_p.get_card()));
                            tree.mark_dirty(top_bar, DIRTY_PAINT);
                        }
                        if let Some(item_count_38) = tree.get_node_mut(top_bar_divider) {
                            let computed_style_4: &mut Style = item_count_38.get_mut_style();
                            computed_style_4
                                .get_mut_layout()
                                .set_height(Length::Number(next_div_h));
                            computed_style_4
                                .get_mut_paint()
                                .set_background(Some(next_p.get_border()));
                            tree.mark_dirty(top_bar_divider, DIRTY_LAYOUT | DIRTY_PAINT);
                        }
                        if let Some(item_count_39) = tree.get_node_mut(top_title_txt) {
                            item_count_39
                                .get_mut_style()
                                .get_mut_text()
                                .set_color(next_p.get_foreground());
                            tree.mark_dirty(top_title_txt, DIRTY_PAINT);
                        }
                        if let Some(item_count_40) = tree.get_node_mut(desktop_top_bar) {
                            item_count_40
                                .get_mut_style()
                                .get_mut_paint()
                                .set_background(Some(next_p.get_card()));
                            tree.mark_dirty(desktop_top_bar, DIRTY_PAINT);
                        }
                        if let Some(item_count_41) = tree.get_node_mut(desktop_top_divider) {
                            let computed_style_5: &mut Style = item_count_41.get_mut_style();
                            computed_style_5
                                .get_mut_layout()
                                .set_height(Length::Number(next_div_h));
                            computed_style_5
                                .get_mut_paint()
                                .set_background(Some(next_p.get_border()));
                            tree.mark_dirty(desktop_top_divider, DIRTY_LAYOUT | DIRTY_PAINT);
                        }
                        if let Some(item_count_42) = tree.get_node_mut(desktop_brand_txt) {
                            item_count_42
                                .get_mut_style()
                                .get_mut_text()
                                .set_color(next_p.get_foreground());
                            tree.mark_dirty(desktop_brand_txt, DIRTY_PAINT);
                        }
                        if let Some(item_count_43) = tree.get_node_mut(desktop_crumb_sep) {
                            item_count_43
                                .get_mut_style()
                                .get_mut_text()
                                .set_color(next_p.get_muted_foreground());
                            tree.mark_dirty(desktop_crumb_sep, DIRTY_PAINT);
                        }
                        if let Some(item_count_44) = tree.get_node_mut(crumb_txt) {
                            item_count_44
                                .get_mut_style()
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
                                && let Some(item_count_45) = tree.get_node_mut(pill_id)
                            {
                                item_count_45
                                    .get_mut_style()
                                    .get_mut_paint()
                                    .set_background(Some(next_p.get_background()))
                                    .set_border(Border::new(next_bw, next_p.get_border()))
                                    .set_radius(next_rad_md);
                                tree.mark_dirty(pill_id, DIRTY_PAINT);
                            }
                            if let Some(txt_id) = txt_opt
                                && let Some(item_count_46) = tree.get_node_mut(txt_id)
                            {
                                item_count_46
                                    .get_mut_style()
                                    .get_mut_text()
                                    .set_color(next_topbar_fg);
                                tree.mark_dirty(txt_id, DIRTY_PAINT);
                            }
                        }
                        if show_menu_btn {
                            if let Some(item_count_47) = tree.get_node_mut(menu_btn_node) {
                                item_count_47
                                    .get_mut_style()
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
                            if let Some(item_count_48) = tree.get_node_mut(badge_id) {
                                item_count_48
                                    .get_mut_style()
                                    .get_mut_paint()
                                    .set_background(Some(next_p.get_background()))
                                    .set_border(Border::new(next_bw, next_p.get_border()))
                                    .set_radius(next_rad_md);
                                tree.mark_dirty(badge_id, DIRTY_PAINT);
                            }
                        }
                        for &(badge_id, txt_id) in initial_brand_badges.iter() {
                            if let Some(item_count_49) = tree.get_node_mut(badge_id) {
                                item_count_49
                                    .get_mut_style()
                                    .get_mut_paint()
                                    .set_background(Some(next_primary.get_bg()))
                                    .set_border(Border::new(next_bw, next_primary.get_border()))
                                    .set_radius(next_rad_md);
                                tree.mark_dirty(badge_id, DIRTY_PAINT);
                            }
                            if let Some(item_count_50) = tree.get_node_mut(txt_id) {
                                item_count_50
                                    .get_mut_style()
                                    .get_mut_text()
                                    .set_color(next_primary.get_fg());
                                tree.mark_dirty(txt_id, DIRTY_PAINT);
                            }
                        }
                        if let Some(item_count_51) = tree.get_node_mut(nav_rail) {
                            item_count_51
                                .get_mut_style()
                                .get_mut_paint()
                                .set_background(Some(next_p.get_card()));
                            tree.mark_dirty(nav_rail, DIRTY_PAINT);
                        }
                        if let Some(item_count_52) = tree.get_node_mut(nav_divider) {
                            let computed_style_6: &mut Style = item_count_52.get_mut_style();
                            computed_style_6
                                .get_mut_layout()
                                .set_width(Length::Number(next_div_h));
                            computed_style_6
                                .get_mut_paint()
                                .set_background(Some(next_p.get_border()));
                            tree.mark_dirty(nav_divider, DIRTY_LAYOUT | DIRTY_PAINT);
                        }
                        if let Some(side_div_theme) = tree.get_node_mut(side_rail_divider) {
                            let side_div_st: &mut Style = side_div_theme.get_mut_style();
                            side_div_st
                                .get_mut_layout()
                                .set_width(Length::Number(next_div_h));
                            side_div_st
                                .get_mut_paint()
                                .set_background(Some(next_p.get_border()));
                            tree.mark_dirty(side_rail_divider, DIRTY_LAYOUT | DIRTY_PAINT);
                        }
                        if let Some(item_count_53) = tree.get_node_mut(drawer_portal) {
                            item_count_53
                                .get_mut_style()
                                .get_mut_paint()
                                .set_background(Some(next_p.get_overlay()));
                            tree.mark_dirty(drawer_portal, DIRTY_PAINT);
                        }
                        if let Some(item_count_54) = tree.get_node_mut(drawer_panel) {
                            item_count_54
                                .get_mut_style()
                                .get_mut_paint()
                                .set_background(Some(next_p.get_card()))
                                .set_border(Border::new(next_bw, next_p.get_border()));
                            tree.mark_dirty(drawer_panel, DIRTY_PAINT);
                        }
                        if let Some(drawer_scroll_node) = tree.get_node_mut(drawer_scroll) {
                            let (logo_x, logo_y, portal_l, bot_in): (f32, f32, f32, f32) =
                                drawer_logo_anchor_theme.get();
                            let d_top: f32 = (logo_y - next_bw - SHELL_BRAND_PAD_V).max(0.0);
                            let d_left: f32 =
                                (logo_x - portal_l - next_bw - SHELL_BRAND_PAD_H).max(0.0);
                            let d_bottom: f32 =
                                (Self::resolve_sidebar_bottom_padding(bot_in) - next_bw).max(0.0);
                            drawer_scroll_node
                                .get_mut_style()
                                .get_mut_layout()
                                .set_padding(Edges::new(d_top, SPACE_SM, d_bottom, d_left));
                            let dirty_l: u16 = DIRTY_LAYOUT | DIRTY_SUBTREE_LAYOUT;
                            tree.mark_dirty(drawer_scroll, dirty_l | DIRTY_PAINT);
                        }
                        for (brand_row_id, brand_row_interactive, allow_hover_bg) in [
                            (top_brand_row, true, is_mobile_host),
                            (desktop_brand_row, has_custom_brand_action, false),
                            (drawer_brand_row, true, true),
                        ]
                        .into_iter()
                        {
                            let (is_hov, is_prs): (bool, bool) = tree
                                .get_node(brand_row_id)
                                .map(|brand_row_n: &SceneNode| {
                                    let inter: InteractionState = brand_row_n.get_interaction();
                                    (inter.get_hovered(), inter.get_pressed())
                                })
                                .unwrap_or((false, false));
                            Self::sync_brand_row_interaction_paint(
                                tree,
                                brand_row_id,
                                next_tok,
                                brand_row_interactive,
                                is_hov,
                                is_prs,
                                allow_hover_bg,
                            );
                        }
                        if let Some(item_count_55) = tree.get_node_mut(drawer_brand_txt) {
                            item_count_55
                                .get_mut_style()
                                .get_mut_text()
                                .set_color(next_p.get_foreground());
                            tree.mark_dirty(drawer_brand_txt, DIRTY_PAINT);
                        }
                        if let Some(item_count_56) = tree.get_node_mut(drawer_grabber_pill) {
                            item_count_56
                                .get_mut_style()
                                .get_mut_paint()
                                .set_background(Some(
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
            let reveal_epoch_sig: Signal<u64> =
                EuvFullscreenContext::use_shell_chrome_reveal_epoch();
            let last_reveal_epoch: Cell<u64> = Cell::new(reveal_epoch_sig.get_untracked());
            let pre_reveal_epoch: ShellChromePreRevealTargets = pre_reveal_targets.clone();
            let _: Effect = Effect::new(move || {
                let next_epoch: u64 = reveal_epoch_sig.get();
                if last_reveal_epoch.replace(next_epoch) != next_epoch {
                    pre_reveal_epoch.pre_reveal_for_route_switch(true);
                    pre_reveal_epoch.sync_outlet_scroll_observers();
                }
            });
            if let Some(route_sig) = route_signal {
                let prev_route: Rc<RefCell<String>> =
                    Rc::new(RefCell::new(route_sig.get_untracked()));
                let saved_scrolls: Rc<RefCell<HashMap<String, Point>>> =
                    Rc::new(RefCell::new(HashMap::new()));
                let handle_route_scroll: SceneHandle = handle.clone();
                let hide_state_for_route: Rc<Cell<ChromeScrollAutoHideState>> =
                    Rc::clone(&scroll_hide_state);
                let pre_reveal_route: ShellChromePreRevealTargets = pre_reveal_targets;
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
                        pre_reveal_route.pre_reveal_for_route_switch(true);
                        if !has_managed_outlet {
                            let mut restored_y: f32 = 0.0;
                            handle_route_scroll.with_write(
                                |tree: &mut SceneTree| {
                                    let cur_off: Point = tree
                                        .get_node(main_area)
                                        .map(|scene_node_next: &SceneNode| {
                                            scene_node_next.get_layout_box().get_scroll_offset()
                                        })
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
                            let prev_suppress: u8 =
                                hide_state_for_route.get().get_suppress_hide_ticks();
                            let suppress_ticks: u8 = if restored_y > SHELL_AUTO_HIDE_TOP_REVEAL_Y {
                                prev_suppress
                            } else {
                                0
                            };
                            let mut next_tracker: ChromeScrollAutoHideState =
                                ChromeScrollAutoHideState::default();
                            next_tracker.reset_for_route_reveal(
                                main_area,
                                restored_y,
                                suppress_ticks,
                            );
                            hide_state_for_route.set(next_tracker);
                            Context::notify_frame_needed();
                        } else {
                            pre_reveal_route.sync_outlet_scroll_observers();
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
                            let was_visible: bool = tree.get_node(drawer_portal).is_some_and(
                                |scene_node_alt: &SceneNode| {
                                    scene_node_alt.style_ref().get_layout().get_display()
                                        != Display::None
                                },
                            );
                            let start_opacity: f32 = if was_visible {
                                tree.get_node(drawer_portal)
                                    .map(|scene_node_inner: &SceneNode| {
                                        scene_node_inner
                                            .style_ref()
                                            .get_paint()
                                            .get_opacity()
                                            .clamp(0.0, 1.0)
                                    })
                                    .unwrap_or(0.0)
                            } else {
                                0.0
                            };
                            let start_tx: f32 = if was_visible {
                                tree.get_node(drawer_panel)
                                    .map(|scene_node_local: &SceneNode| {
                                        scene_node_local
                                            .style_ref()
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
                            if let Some(item_count_57) = tree.get_node_mut(drawer_portal) {
                                let computed_style_7: &mut Style = item_count_57.get_mut_style();
                                computed_style_7
                                    .get_mut_layout()
                                    .set_display(Display::Flex)
                                    .set_left(Some(portal_left))
                                    .set_right(Some(0.0))
                                    .set_width(Length::Number(portal_w))
                                    .set_height(Length::Number(vp_h))
                                    .set_overflow(Overflow::Hidden);
                                computed_style_7
                                    .get_mut_paint()
                                    .set_pointer_events(PointerEvents::Auto)
                                    .set_opacity(start_opacity)
                                    .set_transform(Transform2D::default());
                            }
                            let dirty_l: u16 = DIRTY_LAYOUT | DIRTY_SUBTREE_LAYOUT;
                            tree.mark_dirty(drawer_portal, dirty_l | DIRTY_PAINT);
                            if let Some(item_count_58) = tree.get_node_mut(drawer_panel) {
                                let computed_style_8: &mut Style = item_count_58.get_mut_style();
                                computed_style_8
                                    .get_mut_layout()
                                    .set_width(Length::Number(def_w))
                                    .set_height(Length::Number(vp_h));
                                computed_style_8
                                    .get_mut_paint()
                                    .set_opacity(1.0)
                                    .set_transform(Transform2D::new(start_tx, 0.0, 1.0, 1.0, 0.0));
                                tree.mark_dirty(drawer_panel, dirty_l | DIRTY_PAINT);
                            }
                            if let Some(item_count_59) = tree.get_node_mut(drawer_scroll) {
                                let (top_logo_x, top_logo_y, anchor_left, bot_in): (
                                    f32,
                                    f32,
                                    f32,
                                    f32,
                                ) = drawer_logo_anchor_cell.get();
                                let drawer_bw: f32 = live_tokens_untracked(tokens)
                                    .get_geometry()
                                    .get_border_width();
                                let drawer_inner_h: f32 = (vp_h - drawer_bw * 2.0).max(0.0);
                                let drawer_top_pad: f32 =
                                    (top_logo_y - drawer_bw - SHELL_BRAND_PAD_V).max(0.0);
                                let drawer_left_pad: f32 =
                                    (top_logo_x - anchor_left - drawer_bw - SHELL_BRAND_PAD_H)
                                        .max(0.0);
                                let drawer_bottom_pad: f32 =
                                    (Self::resolve_sidebar_bottom_padding(bot_in) - drawer_bw)
                                        .max(0.0);
                                item_count_59
                                    .get_mut_style()
                                    .get_mut_layout()
                                    .set_height(Length::Number(drawer_inner_h))
                                    .set_padding(Edges::new(
                                        drawer_top_pad,
                                        SPACE_SM,
                                        drawer_bottom_pad,
                                        drawer_left_pad,
                                    ));
                                tree.mark_dirty(drawer_scroll, dirty_l | DIRTY_PAINT);
                            }
                            let cur_y: f32 = tree
                                .get_node(drawer_scroll)
                                .map(|scene_node_cur: &SceneNode| {
                                    scene_node_cur.get_layout_box().get_scroll_offset().get_y()
                                })
                                .unwrap_or(0.0);
                            tree.set_scroll_offset(drawer_scroll, Point::new(0.0, cur_y));
                            let mut active_sidebar_row: Option<NodeId> = None;
                            let mut scan_stack: Vec<NodeId> = vec![sidebar];
                            while let Some(scan_id) = scan_stack.pop() {
                                if let Some(scan_node) = tree.get_node(scan_id)
                                    && scan_node.get_alive()
                                {
                                    if scan_node
                                        .a11y_props()
                                        .and_then(|a11y: A11yProps| a11y.checked_state())
                                        == Some(true)
                                    {
                                        active_sidebar_row = Some(scan_id);
                                        break;
                                    }
                                    scan_stack.extend(tree.children_iter(scan_id));
                                }
                            }
                            if let Some(active_row_id) = active_sidebar_row {
                                tree.request_scroll_into_view(active_row_id);
                            }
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
                            let is_visible: bool = tree.get_node(drawer_portal).is_some_and(
                                |scene_node_slot: &SceneNode| {
                                    scene_node_slot.style_ref().get_layout().get_display()
                                        != Display::None
                                },
                            );
                            let cur_opacity: f32 = tree
                                .get_node(drawer_portal)
                                .map(|scene_node_2: &SceneNode| {
                                    scene_node_2
                                        .style_ref()
                                        .get_paint()
                                        .get_opacity()
                                        .clamp(0.0, 1.0)
                                })
                                .unwrap_or(1.0);
                            let (cur_tx, panel_w): (f32, f32) = tree
                                .get_node(drawer_panel)
                                .map(|scene_node_3: &SceneNode| {
                                    let tx: f32 = scene_node_3
                                        .style_ref()
                                        .get_paint()
                                        .get_transform()
                                        .get_translate_x();
                                    let layout_w: f32 =
                                        scene_node_3.get_layout_box().get_bounds().get_width();
                                    let styled_w: f32 =
                                        match scene_node_3.style_ref().get_layout().get_width() {
                                            Length::Number(px) if px > 40.0 => px,
                                            _ => def_w,
                                        };
                                    let span_width: f32 =
                                        if layout_w > 40.0 { layout_w } else { styled_w };
                                    (tx, span_width)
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
                            if let Some(item_count_60) = tree.get_node_mut(drawer_portal) {
                                item_count_60
                                    .get_mut_style()
                                    .get_mut_paint()
                                    .set_pointer_events(PointerEvents::None);
                            }
                            if !is_visible {
                                if let Some(item_count_61) = tree.get_node_mut(drawer_portal) {
                                    let computed_style_9: &mut Style =
                                        item_count_61.get_mut_style();
                                    computed_style_9.get_mut_layout().set_display(Display::None);
                                    computed_style_9
                                        .get_mut_paint()
                                        .set_opacity(1.0)
                                        .set_transform(Transform2D::default());
                                }
                                if let Some(item_count_62) = tree.get_node_mut(drawer_panel) {
                                    item_count_62
                                        .get_mut_style()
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
                let mut owned_dots: Vec<NodeId> = Vec::with_capacity(3);
                owned_dots.push(side_rail_divider);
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

/// Component rendering implementation for [`EuvDivider`].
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
    pub fn render(&self) -> NodeId {
        let tok: ThemeTokens = live_tokens_untracked(self.get_tokens());
        let border_color: Color = tok.get_palette().get_border();
        let line_w: f32 = tok.get_geometry().get_border_width().max(1.0);
        let is_vert: bool = self.get_vertical();
        let view_style: Style = style! {
            Width::Size(if is_vert { Length::Number(line_w) } else { Length::Percent(100.0) })
            Height::Size(if is_vert { Length::Percent(100.0) } else { Length::Number(line_w) })
            Paint::Background(border_color)
        };
        view! {
            view {
                style: view_style
                role: A11yRole::Separator
                a11y_hidden: true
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

/// Component rendering implementation for [`EuvPage`].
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
    pub fn render(&self) -> NodeId {
        let mut ctx: Context = Context::current();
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
            .set_max_width(Length::Number(SHELL_CONTENT_MAX_WIDTH))
            .set_row_gap(SPACE_LG)
            .set_column_gap(SPACE_LG);
        if let Some(overflow_mode) = opt_style {
            let ov_lay: LayoutStyle = overflow_mode.get_layout();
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
            let ov_paint: PaintStyle = overflow_mode.get_paint();
            if let Some(bg) = ov_paint.background_color() {
                page_style.get_mut_paint().set_background(Some(bg));
            }
            let ov_text: TextStyle = overflow_mode.get_text();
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

/// Component rendering implementation for [`EuvActionRow`].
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
    pub fn render(&self) -> NodeId {
        let mut ctx: Context = Context::current();
        let bp_sig: Signal<Breakpoint> = ctx.get_breakpoint();
        let Self { children } = self;
        let row_style: Style = style! {
            Width::Size(Length::Percent(100.0))
            Width::Min(Length::Number(0.0))
            Flex::Wrap(FlexWrap::Wrap)
            Flex::AlignItems(AlignItems::Center)
            Space::Gap(Length::Number(SPACE_SM))
        };
        let root: NodeId = view! {
            row {
                style: row_style
            }
        };
        if !children.is_empty() {
            let init_max_per_row: u16 = match bp_sig.get_untracked() {
                Breakpoint::Compact => 2,
                Breakpoint::Medium => 4,
                Breakpoint::Expanded => 6,
            };
            ctx.get_scene().with_write(
                |tree: &mut SceneTree| {
                    let _: bool =
                        apply_balanced_row_basis(tree, children.as_slice(), init_max_per_row);
                },
                (),
            );
            ctx.append_many(root, children.as_slice());
            let handle: SceneHandle = ctx.get_scene().clone();
            let tracked_children: Vec<NodeId> = children.clone();
            let previous: Cell<u16> = Cell::new(init_max_per_row);
            let (scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
                Effect::new(move || {
                    let max_per_row: u16 = match bp_sig.get() {
                        Breakpoint::Compact => 2,
                        Breakpoint::Medium => 4,
                        Breakpoint::Expanded => 6,
                    };
                    if previous.replace(max_per_row) == max_per_row {
                        return;
                    }
                    handle.with_write(
                        |tree: &mut SceneTree| {
                            if apply_balanced_row_basis(
                                tree,
                                tracked_children.as_slice(),
                                max_per_row,
                            ) {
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

/// Component rendering implementation for [`EuvStatGrid`].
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
    pub fn render(&self) -> NodeId {
        let Self { cards } = self;
        EuvResponsiveGrid::new(ThemeTokens::default())
            .cols_compact(1)
            .cols_medium(2)
            .cols_expanded(4)
            .gap(SPACE_MD)
            .children(cards.clone())
            .render()
    }
}
