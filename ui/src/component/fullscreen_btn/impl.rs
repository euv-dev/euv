use super::*;

/// Default enter-fullscreen icon button descriptor.
impl Default for EuvFullscreenButton {
    /// Creates an `Enter`-mode `EuvFullscreenButton` with default theme tokens.
    ///
    /// # Returns
    ///
    /// - `Self` - Default fullscreen button descriptor.
    fn default() -> Self {
        Self {
            mode: EuvFullscreenButtonMode::Enter,
            fullscreen: None,
            reactive_mode: false,
            hide_when_fullscreen: None,
            a11y_label: None,
            a11y_hint: None,
            tokens: ThemeTokens::default(),
            style: None,
            on_click: None,
            parts: EuvPartStyles::default(),
        }
    }
}

/// Constructors, fluent builders, and low-level `SceneTree` mounting for `EuvFullscreenButton`.
impl EuvFullscreenButton {
    /// Creates an icon-only Enter Fullscreen button (`EuvFullscreenButtonMode::Enter`).
    ///
    /// # Arguments
    ///
    /// - `ThemeTokens` - Fallback theme token bundle.
    ///
    /// # Returns
    ///
    /// - `Self` - Configured enter-fullscreen button descriptor.
    #[must_use]
    pub fn enter(tokens: ThemeTokens) -> Self {
        let mut btn: Self = Self::default();
        let _: &mut Self = btn
            .set_mode(EuvFullscreenButtonMode::Enter)
            .set_tokens(tokens);
        btn
    }

    /// Creates an icon-only Exit Fullscreen button (`EuvFullscreenButtonMode::Exit`).
    ///
    /// # Arguments
    ///
    /// - `ThemeTokens` - Fallback theme token bundle.
    ///
    /// # Returns
    ///
    /// - `Self` - Configured exit-fullscreen button descriptor.
    #[must_use]
    pub fn exit(tokens: ThemeTokens) -> Self {
        let mut btn: Self = Self::default();
        let _: &mut Self = btn
            .set_mode(EuvFullscreenButtonMode::Exit)
            .set_tokens(tokens);
        btn
    }

    /// Creates a reactive icon-only fullscreen toggle button tracking `fullscreen_sig` (`Enter` when `false`, `Exit` when `true`).
    ///
    /// # Arguments
    ///
    /// - `Signal<bool>` - Reactive fullscreen active state signal.
    /// - `ThemeTokens` - Fallback theme token bundle.
    ///
    /// # Returns
    ///
    /// - `Self` - Configured reactive toggle button descriptor.
    #[must_use]
    pub fn toggle(fullscreen_sig: Signal<bool>, tokens: ThemeTokens) -> Self {
        let mut btn: Self = Self::default();
        let _: &mut Self = btn
            .set_fullscreen(Some(fullscreen_sig))
            .set_reactive_mode(true)
            .set_tokens(tokens);
        btn
    }

    /// Sets the static visual mode (`Enter` or `Exit`) fluently.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source fullscreen button descriptor.
    /// - `EuvFullscreenButtonMode` - Desired visual mode.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated fullscreen button descriptor.
    #[must_use]
    pub fn mode(mut self, mode: EuvFullscreenButtonMode) -> Self {
        let _: &mut Self = self.set_mode(mode);
        self
    }

    /// Binds a controlled fullscreen signal updated automatically on click and `Escape`/`Back` dismissal.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source fullscreen button descriptor.
    /// - `Signal<bool>` - Controlled fullscreen active signal.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated fullscreen button descriptor.
    #[must_use]
    pub fn fullscreen_sig(mut self, fullscreen_sig: Signal<bool>) -> Self {
        let _: &mut Self = self.set_fullscreen(Some(fullscreen_sig));
        self
    }

    /// Enables or disables automatic reactive switching between `Enter` and `Exit` modes based on `fullscreen_sig`.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source fullscreen button descriptor.
    /// - `bool` - Enables reactive mode toggling when `true`.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated fullscreen button descriptor.
    #[must_use]
    pub fn reactive_mode(mut self, enabled: bool) -> Self {
        let _: &mut Self = self.set_reactive_mode(enabled);
        self
    }

    /// Hides the button (`Display::None`) automatically whenever `fullscreen_sig` is `true`.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source fullscreen button descriptor.
    /// - `Signal<bool>` - Fullscreen signal controlling visibility.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated fullscreen button descriptor.
    #[must_use]
    pub fn hide_when_fullscreen(mut self, fullscreen_sig: Signal<bool>) -> Self {
        let _: &mut Self = self.set_hide_when_fullscreen(Some(fullscreen_sig));
        self
    }

    /// Sets a custom accessible label overriding `"Fullscreen"` / `"Exit Fullscreen"`.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source fullscreen button descriptor.
    /// - `LabelStr` - Accessible label string.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated fullscreen button descriptor.
    #[must_use]
    pub fn a11y_label<LabelStr>(mut self, label: LabelStr) -> Self
    where
        LabelStr: Into<String>,
    {
        let _: &mut Self = self.set_a11y_label(Some(label.into()));
        self
    }

    /// Sets an accessibility hint or test identifier attached to `A11yProps`.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source fullscreen button descriptor.
    /// - `HintStr` - Accessibility hint string.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated fullscreen button descriptor.
    #[must_use]
    pub fn a11y_hint<HintStr>(mut self, hint: HintStr) -> Self
    where
        HintStr: Into<String>,
    {
        let _: &mut Self = self.set_a11y_hint(Some(hint.into()));
        self
    }

    /// Registers a click callback closure invoked when clicked or keyboard-activated.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source fullscreen button descriptor.
    /// - `CallbackFn` - Click event callback closure.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated fullscreen button descriptor.
    #[must_use]
    pub fn on_click<CallbackFn>(mut self, handler: CallbackFn) -> Self
    where
        CallbackFn: FnMut(&Event) + 'static,
    {
        let _: &mut Self = self.set_on_click(Some(Rc::new(RefCell::new(handler))));
        self
    }

    /// Registers a pre-wrapped shared `EventHandler` click callback.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source fullscreen button descriptor.
    /// - `EventHandler` - Shared click handler handle.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated fullscreen button descriptor.
    #[must_use]
    pub(crate) fn on_click_handler(mut self, handler: EventHandler) -> Self {
        let _: &mut Self = self.set_on_click(Some(handler));
        self
    }

    /// Resolves the effective `EuvFullscreenButtonMode` without subscribing to reactive signals.
    ///
    /// # Arguments
    ///
    /// - `EuvFullscreenButtonMode` - Configured static mode.
    /// - `Option<Signal<bool>>` - Optional fullscreen signal.
    /// - `bool` - Whether reactive mode switching is enabled.
    ///
    /// # Returns
    ///
    /// - `EuvFullscreenButtonMode` - Effective mode snapshot.
    #[must_use]
    fn resolve_mode_untracked(
        static_mode: EuvFullscreenButtonMode,
        fullscreen: Option<Signal<bool>>,
        reactive_mode: bool,
    ) -> EuvFullscreenButtonMode {
        if reactive_mode && let Some(fs_sig) = fullscreen {
            if fs_sig.get_untracked() {
                EuvFullscreenButtonMode::Exit
            } else {
                EuvFullscreenButtonMode::Enter
            }
        } else {
            static_mode
        }
    }

    /// Builds `A11yProps` for `mode` with optional label and hint overrides.
    ///
    /// # Arguments
    ///
    /// - `EuvFullscreenButtonMode` - Effective visual mode.
    /// - `Option<&str>` - Optional custom accessible label override.
    /// - `Option<&str>` - Optional accessibility hint override.
    ///
    /// # Returns
    ///
    /// - `A11yProps` - Configured button accessibility metadata.
    #[must_use]
    fn build_a11y_props(
        mode: EuvFullscreenButtonMode,
        custom_label: Option<&str>,
        custom_hint: Option<&str>,
    ) -> A11yProps {
        let label_str: &str = custom_label.unwrap_or_else(|| fullscreen_button_default_label(mode));
        let mut props: A11yProps = A11yProps::new(A11yRole::Button, label_str.to_string());
        if let Some(hint_str) = custom_hint {
            let _: &mut A11yProps = props.set_hint(hint_str.to_string());
        }
        props
    }

    /// Mounts the unified icon-only fullscreen button directly inside an already-borrowed `SceneTree`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Component descriptor.
    /// - `&mut SceneTree` - Mutable borrowed scene tree.
    /// - `SceneHandle` - Scene handle used by reactive hover, press, mode, and theme updates.
    ///
    /// # Returns
    ///
    /// - `NodeId` - Mounted root button node handle containing strictly one icon `Canvas` child and zero `Text` children.
    pub(crate) fn mount_in_tree(&self, tree: &mut SceneTree, scene: SceneHandle) -> NodeId {
        let base_tokens: ThemeTokens = self.get_tokens();
        let static_mode: EuvFullscreenButtonMode = self.get_mode();
        let reactive_mode: bool = self.get_reactive_mode();
        let parts: &EuvPartStyles = self.get_parts();
        let style_override: Option<Style> = parts.root_override(self.get_style());
        let icon_ov: Option<Style> = parts.get(EuvUiPart::Icon);
        let Self {
            fullscreen,
            hide_when_fullscreen,
            a11y_label,
            a11y_hint,
            on_click,
            ..
        } = self;
        let fs_opt: Option<Signal<bool>> = *fullscreen;
        let hide_opt: Option<Signal<bool>> = *hide_when_fullscreen;
        let custom_label_rc: Option<Rc<str>> = a11y_label.as_deref().map(Rc::from);
        let custom_hint_rc: Option<Rc<str>> = a11y_hint.as_deref().map(Rc::from);
        let user_click_opt: Option<EventHandler> = on_click.as_ref().map(Rc::clone);
        let init_tok: ThemeTokens = live_tokens_untracked(base_tokens);
        let init_mode: EuvFullscreenButtonMode =
            Self::resolve_mode_untracked(static_mode, fs_opt, reactive_mode);
        let init_hidden: bool = hide_opt.is_some_and(|sig: Signal<bool>| sig.get_untracked());
        let mut init_style: Style = fullscreen_button_base_style(init_tok, init_mode, false, false)
            .with_overrides(style_override);
        if init_hidden {
            let _: &mut LayoutStyle = init_style.get_mut_layout().set_display(Display::None);
        }
        let init_hover_paint: PaintStyle =
            fullscreen_button_base_style(init_tok, init_mode, true, false)
                .with_overrides(style_override)
                .get_paint();
        let btn_node: NodeId = tree.create_view(init_style);
        let canvas_style: Style = style! {
            Width::Size(Length::Number(FULLSCREEN_BTN_ICON_SIZE))
            Height::Size(Length::Number(FULLSCREEN_BTN_ICON_SIZE))
            Flex::Shrink(FlexFactor::None)
        }
        .with_overrides(icon_ov);
        let paint_icon: CanvasDrawCallback = Rc::new(RefCell::new(
            move |bounds: Rect, display_list: &mut DisplayList| {
                let live_p: ThemePalette = live_tokens_untracked(base_tokens).get_palette();
                let active_mode: EuvFullscreenButtonMode =
                    Self::resolve_mode_untracked(static_mode, fs_opt, reactive_mode);
                let surface: SurfaceColors =
                    resolve_fullscreen_button_surface(live_p, active_mode, false, false);
                let mut fg: Color = surface.get_fg();
                if let Some(ov) = icon_ov
                    && ov.get_text().get_color() != TextStyle::default().get_color()
                {
                    fg = ov.get_text().get_color();
                }
                match active_mode {
                    EuvFullscreenButtonMode::Enter => {
                        draw_fullscreen_expand_icon(bounds, display_list, fg);
                    }
                    EuvFullscreenButtonMode::Exit => {
                        draw_fullscreen_close_icon(bounds, display_list, fg);
                    }
                }
            },
        ));
        let icon_canvas: NodeId = tree.create_canvas_with_caching(
            canvas_style,
            CanvasCaching::RetainedStatic,
            paint_icon,
        );
        tree.append_child(btn_node, icon_canvas);
        let exit_label_node: Option<NodeId> =
            if matches!(init_mode, EuvFullscreenButtonMode::Exit) || reactive_mode {
                let init_exit_surf: SurfaceColors = resolve_fullscreen_button_surface(
                    init_tok.get_palette(),
                    EuvFullscreenButtonMode::Exit,
                    false,
                    false,
                );
                let mut lbl_st: Style = style! {
                    Flex::Shrink(FlexFactor::None)
                    Text::Size(Length::Number(13.0))
                    Text::Weight(FontWeight::SemiBold)
                    Text::Color(init_exit_surf.get_fg())
                    Text::Overflow(TextOverflow::Clip)
                    Text::SelectMode(TextSelectMode::None)
                };
                if matches!(init_mode, EuvFullscreenButtonMode::Enter) {
                    let _: &mut LayoutStyle = lbl_st.get_mut_layout().set_display(Display::None);
                }
                let lbl_id: NodeId = tree.create_text(FULLSCREEN_EXIT_BTN_TEXT.to_string(), lbl_st);
                tree.append_child(btn_node, lbl_id);
                Some(lbl_id)
            } else {
                None
            };
        let hovered_sig: Signal<bool> = Signal::new(false);
        let pressed_sig: Signal<bool> = Signal::new(false);
        let click_action: EventHandler = {
            let user_cb: Option<EventHandler> = user_click_opt.as_ref().map(Rc::clone);
            Rc::new(RefCell::new(move |ui_event: &Event| {
                if let Some(fs_sig) = fs_opt {
                    let next_open: bool = if reactive_mode {
                        !fs_sig.get_untracked()
                    } else {
                        matches!(static_mode, EuvFullscreenButtonMode::Enter)
                    };
                    let _: bool = fs_sig.set_if_changed(next_open);
                }
                if let Some(handler_rc) = user_cb.as_ref()
                    && let Ok(mut guard) = handler_rc.try_borrow_mut()
                {
                    guard(ui_event);
                }
            }))
        };
        let enter_handler: EventHandler = Rc::new(RefCell::new(move |_: &Event| {
            let _: bool = hovered_sig.set_if_changed(true);
        }));
        let leave_handler: EventHandler = Rc::new(RefCell::new(move |_: &Event| {
            let _: bool = hovered_sig.set_if_changed(false);
            let _: bool = pressed_sig.set_if_changed(false);
        }));
        let down_handler: EventHandler = Rc::new(RefCell::new(move |_: &Event| {
            let _: bool = pressed_sig.set_if_changed(true);
        }));
        let up_handler: EventHandler = Rc::new(RefCell::new(move |_: &Event| {
            let _: bool = pressed_sig.set_if_changed(false);
        }));
        let cancel_handler: EventHandler = Rc::new(RefCell::new(move |_: &Event| {
            let _: bool = hovered_sig.set_if_changed(false);
            let _: bool = pressed_sig.set_if_changed(false);
        }));
        let key_user_ref: Option<EventHandler> = user_click_opt;
        let key_handler: EventHandler = Rc::new(RefCell::new(move |ui_event: &Event| {
            let EventKind::KeyDown(code, _) = ui_event.get_kind() else {
                return;
            };
            if matches!(code, KeyCode::Escape | KeyCode::Back) {
                if let Some(fs_sig) = fs_opt {
                    if fs_sig.get_untracked() {
                        let _: bool = fs_sig.set_if_changed(false);
                    }
                } else if matches!(static_mode, EuvFullscreenButtonMode::Exit)
                    && let Some(handler_rc) = key_user_ref.as_ref()
                    && let Ok(mut guard) = handler_rc.try_borrow_mut()
                {
                    guard(ui_event);
                }
            }
        }));
        let init_a11y: A11yProps = Self::build_a11y_props(
            init_mode,
            custom_label_rc.as_deref(),
            custom_hint_rc.as_deref(),
        );
        if let Some(node) = tree.get_node_mut(btn_node) {
            let _: &mut SceneNode = node.set_a11y(Some(init_a11y));
            let _: &mut SceneNode = node.set_hover_style(Some(init_hover_paint));
            let _: &mut InteractionState = node.get_mut_interaction().set_focusable(true);
            let _: &mut EventHandlers = node
                .get_mut_handlers()
                .set_on_click(Some(click_action))
                .set_on_pointer_enter(Some(enter_handler))
                .set_on_pointer_leave(Some(leave_handler))
                .set_on_pointer_down(Some(down_handler))
                .set_on_pointer_up(Some(up_handler))
                .set_on_pointer_cancel(Some(cancel_handler))
                .set_on_key_down(Some(key_handler));
        }
        let first_run: Cell<bool> = Cell::new(true);
        let prev_theme_key: Cell<ThemeKey> = Cell::new(init_tok.key());
        let prev_mode_cell: Cell<EuvFullscreenButtonMode> = Cell::new(init_mode);
        let prev_hidden_cell: Cell<bool> = Cell::new(init_hidden);
        let label_for_eff: Option<Rc<str>> = custom_label_rc;
        let hint_for_eff: Option<Rc<str>> = custom_hint_rc;
        let (scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
            Effect::new(move || {
                let live_tok: ThemeTokens = use_live_tokens(base_tokens);
                let fs_is_open_opt: Option<bool> = fs_opt.map(|sig: Signal<bool>| sig.get());
                let active_mode: EuvFullscreenButtonMode =
                    if reactive_mode && let Some(is_open) = fs_is_open_opt {
                        if is_open {
                            EuvFullscreenButtonMode::Exit
                        } else {
                            EuvFullscreenButtonMode::Enter
                        }
                    } else {
                        static_mode
                    };
                let is_hidden: bool = hide_opt.is_some_and(|sig: Signal<bool>| sig.get());
                let exit_closed: bool = matches!(active_mode, EuvFullscreenButtonMode::Exit)
                    && fs_is_open_opt == Some(false);
                if is_hidden || exit_closed {
                    let _: bool = hovered_sig.set_if_changed(false);
                    let _: bool = pressed_sig.set_if_changed(false);
                }
                let is_hovered: bool = hovered_sig.get();
                let is_pressed: bool = pressed_sig.get();
                if first_run.replace(false) {
                    return;
                }
                let next_key: ThemeKey = live_tok.key();
                let theme_changed: bool = prev_theme_key.replace(next_key) != next_key;
                let mode_changed: bool = prev_mode_cell.replace(active_mode) != active_mode;
                let hidden_changed: bool = prev_hidden_cell.replace(is_hidden) != is_hidden;
                let live_p: ThemePalette = live_tok.get_palette();
                let live_g: ThemeGeometry = live_tok.get_geometry();
                let next_style: Style =
                    fullscreen_button_base_style(live_tok, active_mode, is_hovered, is_pressed)
                        .with_overrides(style_override);
                let next_hover_paint: PaintStyle =
                    fullscreen_button_base_style(live_tok, active_mode, true, false)
                        .with_overrides(style_override)
                        .get_paint();
                let next_a11y: Option<A11yProps> = if mode_changed {
                    Some(Self::build_a11y_props(
                        active_mode,
                        label_for_eff.as_deref(),
                        hint_for_eff.as_deref(),
                    ))
                } else {
                    None
                };
                let next_surface: SurfaceColors =
                    resolve_fullscreen_button_surface(live_p, active_mode, is_hovered, is_pressed);
                let _: ThemeGeometry = live_g;
                scene.with_write(
                    |scene_tree: &mut SceneTree| {
                        if let Some(node) = scene_tree.get_node_mut(btn_node) {
                            let st: &mut Style = node.get_mut_style();
                            let next_paint: PaintStyle = next_style.get_paint();
                            *st.get_mut_paint() = next_paint;
                            if theme_changed || mode_changed {
                                let next_layout: LayoutStyle = next_style.get_layout();
                                *st.get_mut_layout() = next_layout;
                            }
                            if hidden_changed || is_hidden {
                                let next_display: Display = if is_hidden {
                                    Display::None
                                } else {
                                    Display::Flex
                                };
                                let _: &mut LayoutStyle =
                                    st.get_mut_layout().set_display(next_display);
                            }
                            let _: &mut SceneNode = node.set_hover_style(Some(next_hover_paint));
                            if let Some(props) = next_a11y {
                                let _: &mut SceneNode = node.set_a11y(Some(props));
                            }
                            let layout_dirty: bool = theme_changed || hidden_changed;
                            let dirty_flags: u16 = if layout_dirty || mode_changed {
                                DIRTY_LAYOUT | DIRTY_PAINT
                            } else {
                                DIRTY_PAINT
                            };
                            scene_tree.mark_dirty(btn_node, dirty_flags);
                        }
                        if let Some(lbl_id) = exit_label_node
                            && (theme_changed || mode_changed)
                            && let Some(lbl_node) = scene_tree.get_node_mut(lbl_id)
                        {
                            let next_lbl_display: Display = match active_mode {
                                EuvFullscreenButtonMode::Enter => Display::None,
                                EuvFullscreenButtonMode::Exit => Display::Flex,
                            };
                            let lbl_st: &mut Style = lbl_node.get_mut_style();
                            let _: &mut LayoutStyle =
                                lbl_st.get_mut_layout().set_display(next_lbl_display);
                            let _: &mut TextStyle =
                                lbl_st.get_mut_text().set_color(next_surface.get_fg());
                            scene_tree.mark_dirty(lbl_id, DIRTY_LAYOUT | DIRTY_PAINT);
                        }
                        if theme_changed || mode_changed {
                            scene_tree.mark_dirty(icon_canvas, DIRTY_PAINT);
                        }
                    },
                    (),
                );
            })
        });
        if let Some(lbl_id) = exit_label_node {
            mark_theme_owned(tree, &[btn_node, icon_canvas, lbl_id]);
        } else {
            mark_theme_owned(tree, &[btn_node, icon_canvas]);
        }
        tree.attach_scope(btn_node, scope);
        btn_node
    }
}

/// Component rendering implementation for [`EuvFullscreenButton`].
impl EuvFullscreenButton {
    /// Renders `EuvFullscreenButton` into the ambient framework-managed `Context`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Component descriptor reference.
    ///
    /// # Returns
    ///
    /// - `NodeId` - Mounted icon-only fullscreen button root handle.
    pub fn render(&self) -> NodeId {
        let ctx: Context = Context::current();
        let scene: SceneHandle = ctx.get_scene().clone();
        ctx.get_scene().with_write(
            |tree: &mut SceneTree| self.mount_in_tree(tree, scene),
            NodeId::default(),
        )
    }
}

/// Static associated API wrappers on `EuvFullscreenButton`.
impl EuvFullscreenButton {
    /// Renders the canonical `EuvEChart` outward diagonal expand vector icon inside `bounds` with safe `[3.5..20.5]` inset margins.
    ///
    /// # Arguments
    ///
    /// - `Rect` - Target logical canvas bounding box.
    /// - `&mut DisplayList` - Destination draw command list.
    /// - `Color` - Foreground stroke and bracket fill color.
    pub fn draw_expand_icon(bounds: Rect, display_list: &mut DisplayList, color: Color) {
        draw_fullscreen_expand_icon(bounds, display_list, color)
    }

    /// Renders the canonical `EuvEChart` inward diagonal collapse vector icon inside `bounds` with safe `[3.5..20.5]` inset margins.
    ///
    /// # Arguments
    ///
    /// - `Rect` - Target logical canvas bounding box.
    /// - `&mut DisplayList` - Destination draw command list.
    /// - `Color` - Foreground stroke and bracket fill color.
    pub fn draw_collapse_icon(bounds: Rect, display_list: &mut DisplayList, color: Color) {
        draw_fullscreen_collapse_icon(bounds, display_list, color)
    }

    /// Renders a crisp, optically centered vector close (`✕`) icon inside `bounds` for prominent fullscreen exit pill buttons.
    ///
    /// # Arguments
    ///
    /// - `Rect` - Target logical canvas bounding box.
    /// - `&mut DisplayList` - Destination draw command list.
    /// - `Color` - Foreground stroke color.
    pub fn draw_close_icon(bounds: Rect, display_list: &mut DisplayList, color: Color) {
        draw_fullscreen_close_icon(bounds, display_list, color)
    }

    /// Renders either the expand or collapse fullscreen vector icon selected by `mode`.
    ///
    /// # Arguments
    ///
    /// - `EuvFullscreenButtonMode` - Active fullscreen button mode (`Enter` or `Exit`).
    /// - `Rect` - Target logical canvas bounding box.
    /// - `&mut DisplayList` - Destination draw command list.
    /// - `Color` - Foreground icon color.
    pub fn draw_icon(
        mode: EuvFullscreenButtonMode,
        bounds: Rect,
        display_list: &mut DisplayList,
        color: Color,
    ) {
        draw_fullscreen_icon(mode, bounds, display_list, color)
    }

    /// Resolves unified hover-invariant surface colors for `EuvFullscreenButton` across all 34 `(DesignScheme, ThemeMode)` pairs.
    ///
    /// # Arguments
    ///
    /// - `ThemePalette` - Live theme palette.
    /// - `EuvFullscreenButtonMode` - Active fullscreen button mode (`Enter` or `Exit`).
    /// - `bool` - Whether the pointer is hovering the button.
    /// - `bool` - Whether the pointer is pressing the button.
    ///
    /// # Returns
    ///
    /// - `SurfaceColors` - Paired `(bg, fg, border)` with `>= 4.5:1` contrast and strictly hover-invariant `fg` and `border`.
    #[must_use]
    pub fn resolve_surface(
        palette: ThemePalette,
        mode: EuvFullscreenButtonMode,
        hovered: bool,
        pressed: bool,
    ) -> SurfaceColors {
        resolve_fullscreen_button_surface(palette, mode, hovered, pressed)
    }

    /// Resolves the default accessible label for `mode`.
    ///
    /// # Arguments
    ///
    /// - `EuvFullscreenButtonMode` - Active fullscreen button mode.
    ///
    /// # Returns
    ///
    /// - `&'static str` - `"Fullscreen"` for `Enter`, `"Exit Fullscreen"` for `Exit`.
    #[must_use]
    pub const fn default_label(mode: EuvFullscreenButtonMode) -> &'static str {
        fullscreen_button_default_label(mode)
    }

    /// Builds the canonical square icon-only `Style` shared by every fullscreen enter and exit button.
    ///
    /// # Arguments
    ///
    /// - `ThemeTokens` - Live theme tokens.
    /// - `EuvFullscreenButtonMode` - Active fullscreen button mode.
    /// - `bool` - Whether the pointer is hovering the button.
    /// - `bool` - Whether the pointer is pressing the button.
    ///
    /// # Returns
    ///
    /// - `Style` - Canonical `EuvEChart`-aligned square button style.
    #[must_use]
    pub fn base_style(
        tokens: ThemeTokens,
        mode: EuvFullscreenButtonMode,
        hovered: bool,
        pressed: bool,
    ) -> Style {
        fullscreen_button_base_style(tokens, mode, hovered, pressed)
    }

    /// Resolves safe-area-compliant `(top, right)` corner insets for floating fullscreen exit buttons.
    ///
    /// # Arguments
    ///
    /// - `Size` - Live logical viewport dimensions.
    /// - `SafeAreaInsets` - Hardware safe-area insets reported by the host OS.
    ///
    /// # Returns
    ///
    /// - `(f32, f32)` - Tuple `(top_inset, right_inset)` in logical pixels.
    #[must_use]
    pub fn resolve_corner_insets(viewport: Size, safe_area: SafeAreaInsets) -> (f32, f32) {
        resolve_fullscreen_corner_insets(viewport, safe_area)
    }

    /// Resolves the canonical header/toolbar strip surface shared by CodeBlock, Mermaid, ECharts, Table, and fullscreen modals across all 34 themes.
    ///
    /// # Arguments
    ///
    /// - `ThemePalette` - Live theme palette.
    ///
    /// # Returns
    ///
    /// - `SurfaceColors` - Paired `(bg, fg, border)` with `>= 4.5:1` contrast.
    #[must_use]
    pub fn resolve_toolbar_header_surface(palette: ThemePalette) -> SurfaceColors {
        resolve_toolbar_header_surface(palette)
    }

    /// Resolves the canonical hover-invariant surface for any toolbar button sharing a row with `EuvFullscreenButton`.
    ///
    /// # Arguments
    ///
    /// - `ThemePalette` - Live theme palette.
    /// - `bool` - Whether the pointer is hovering the button.
    /// - `bool` - Whether the pointer is actively pressing the button.
    ///
    /// # Returns
    ///
    /// - `SurfaceColors` - Paired `(bg, fg, border)` strictly matching `EuvFullscreenButton`.
    #[must_use]
    pub fn resolve_toolbar_action_surface(
        palette: ThemePalette,
        hovered: bool,
        pressed: bool,
    ) -> SurfaceColors {
        resolve_toolbar_action_surface(palette, hovered, pressed)
    }

    /// Resolves a WCAG AA contrast-safe success icon foreground color (`Check`) across resting, hovered, and pressed toolbar action surfaces.
    ///
    /// # Arguments
    ///
    /// - `ThemePalette` - Live theme palette.
    ///
    /// # Returns
    ///
    /// - `Color` - Success icon foreground color achieving `>= CONTRAST_MIN_TEXT` across all toolbar button states.
    #[must_use]
    pub fn resolve_toolbar_success_icon_color(palette: ThemePalette) -> Color {
        resolve_toolbar_success_icon_color(palette)
    }

    /// Builds a canonical non-interactive metadata pill style (`RUST`, `12 L`, `FLOWCHART`) harmonizing with `EuvFullscreenButton` in the same toolbar row.
    ///
    /// # Arguments
    ///
    /// - `ThemeTokens` - Live theme tokens.
    ///
    /// # Returns
    ///
    /// - `Style` - Height- and border-matched toolbar badge style.
    #[must_use]
    pub fn toolbar_action_badge_style(tokens: ThemeTokens) -> Style {
        toolbar_action_badge_style(tokens)
    }

    /// Builds a canonical interactive text or pill toolbar button style (`-`, `100%`, `+`) matching `EuvFullscreenButton` pixel-for-pixel across all 34 themes.
    ///
    /// # Arguments
    ///
    /// - `ThemeTokens` - Live theme tokens.
    /// - `bool` - When `true`, enforces square `control_sm x control_sm` dimensions; otherwise sizes to content with horizontal padding.
    /// - `bool` - Whether the pointer is hovering the button.
    /// - `bool` - Whether the pointer is pressing the button.
    ///
    /// # Returns
    ///
    /// - `Style` - Canonical interactive toolbar button style.
    #[must_use]
    pub fn toolbar_action_button_style(
        tokens: ThemeTokens,
        square: bool,
        hovered: bool,
        pressed: bool,
    ) -> Style {
        toolbar_action_button_style(tokens, square, hovered, pressed)
    }

    /// Mounts a reactive hover/press/theme-aware toolbar label button (`-`, `100%`, `+`) strictly matching `EuvFullscreenButton` colors across all 34 themes.
    ///
    /// # Arguments
    ///
    /// - `ThemeTokens` - Base theme tokens.
    /// - `LabelStr` - Initial button text label.
    /// - `&'static str` - Accessible button label.
    /// - `(bool, bool)` - Tuple `(monospace_font, square_size)`.
    /// - `CallbackFn` - Click event callback closure.
    ///
    /// # Returns
    ///
    /// - `(NodeId, NodeId)` - Mounted `(button_root_node, label_text_node)` handles.
    pub fn mount_toolbar_label_button<LabelStr, CallbackFn>(
        tokens: ThemeTokens,
        label: LabelStr,
        a11y_label: &'static str,
        layout_flags: (bool, bool),
        on_click: CallbackFn,
    ) -> (NodeId, NodeId)
    where
        LabelStr: Into<String>,
        CallbackFn: FnMut(&Event) + 'static,
    {
        mount_toolbar_label_button(tokens, label, a11y_label, layout_flags, on_click)
    }

    /// Mounts a reactive hover/press/theme-aware square icon-only toolbar button directly inside an already-borrowed `SceneTree`, matching `EuvFullscreenButton` geometry, corner radius, shadow, icon box, and `OutlineSurface` colors across all 34 themes.
    ///
    /// # Arguments
    ///
    /// - `&mut SceneTree` - Mutable borrowed scene tree.
    /// - `SceneHandle` - Scene handle used by reactive hover, press, and live theme updates.
    /// - `ThemeTokens` - Base theme tokens.
    /// - `LabelStr` - Initial accessible button label.
    /// - `EventHandler` - Shared click event handler.
    /// - `PaintFn` - Vector icon canvas draw callback.
    ///
    /// # Returns
    ///
    /// - `(NodeId, NodeId)` - Mounted `(button_root_node, icon_canvas_node)` handles.
    pub fn mount_toolbar_icon_button_in_tree<LabelStr, PaintFn>(
        tree: &mut SceneTree,
        scene: SceneHandle,
        base_tokens: ThemeTokens,
        a11y_label: LabelStr,
        on_click: EventHandler,
        paint_icon: PaintFn,
    ) -> (NodeId, NodeId)
    where
        LabelStr: Into<String>,
        PaintFn: FnMut(Rect, &mut DisplayList) + 'static,
    {
        mount_toolbar_icon_button_in_tree(
            tree,
            scene,
            base_tokens,
            a11y_label,
            on_click,
            paint_icon,
        )
    }

    /// Mounts a reactive hover/press/theme-aware square icon-only toolbar button into the ambient `Context`, matching `EuvFullscreenButton` across all 34 themes.
    ///
    /// # Arguments
    ///
    /// - `ThemeTokens` - Base theme tokens.
    /// - `LabelStr` - Initial accessible button label.
    /// - `ClickFn` - Click event callback closure.
    /// - `PaintFn` - Vector icon canvas draw callback.
    ///
    /// # Returns
    ///
    /// - `(NodeId, NodeId)` - Mounted `(button_root_node, icon_canvas_node)` handles.
    pub fn mount_toolbar_icon_button<LabelStr, ClickFn, PaintFn>(
        tokens: ThemeTokens,
        a11y_label: LabelStr,
        on_click: ClickFn,
        paint_icon: PaintFn,
    ) -> (NodeId, NodeId)
    where
        LabelStr: Into<String>,
        ClickFn: FnMut(&Event) + 'static,
        PaintFn: FnMut(Rect, &mut DisplayList) + 'static,
    {
        mount_toolbar_icon_button(tokens, a11y_label, on_click, paint_icon)
    }

    /// Synchronizes toolbar header chrome (`header`, `title`, `divider`, and `(badge, label)` pills) to `tokens` inside an already-borrowed `SceneTree`.
    ///
    /// # Arguments
    ///
    /// - `&mut SceneTree` - Mutable borrowed scene tree.
    /// - `ThemeTokens` - Live theme tokens.
    /// - `(NodeId, NodeId, NodeId)` - Tuple `(header_node, title_text_node, divider_node)`.
    /// - `&[(NodeId, NodeId)]` - Slice of `(badge_container_node, badge_text_node)` pairs sharing `toolbar_action_badge_style`.
    pub fn sync_toolbar_header_theme(
        tree: &mut SceneTree,
        tokens: ThemeTokens,
        chrome_nodes: (NodeId, NodeId, NodeId),
        badge_pairs: &[(NodeId, NodeId)],
    ) {
        sync_toolbar_header_theme(tree, tokens, chrome_nodes, badge_pairs)
    }

    /// Starts the unified smooth monotonic enter transition (`opacity 0 -> 1`, `scale 0.96 -> 1.0`, `MOTION_EASE_ENTER`) on a fullscreen portal without disturbing descendant transitions.
    ///
    /// # Arguments
    ///
    /// - `&mut SceneTree` - Mutable scene tree.
    /// - `NodeId` - Fullscreen portal node handle already set to `Display::Flex`.
    pub fn animate_portal_enter(tree: &mut SceneTree, portal: NodeId) {
        animate_fullscreen_portal_enter(tree, portal)
    }

    /// Starts the unified smooth monotonic exit transition (`opacity cur -> 0`, `scale cur -> 0.96`, `MOTION_EASE_EXIT`, `hide_on_complete = true`) on a fullscreen portal and releases pointer hit-testing immediately.
    ///
    /// # Arguments
    ///
    /// - `&Context` - Active framework context used for deferred post-exit child cleanup.
    /// - `NodeId` - Fullscreen portal node handle.
    /// - `bool` - When `true`, clears portal children after the exit transition finishes if the portal remains hidden.
    pub fn animate_portal_exit(ctx: &Context, portal: NodeId, clear_children_on_complete: bool) {
        animate_fullscreen_portal_exit(ctx, portal, clear_children_on_complete)
    }

    /// Schedules (or reschedules) the unified 1.8s copy-feedback auto-reset timer, cancelling any prior pending reset stored in `timer_slot`.
    ///
    /// # Arguments
    ///
    /// - `&Context` - Active framework context owning the cross-platform timeout queue.
    /// - `&Rc<Cell<u64>>` - Mutable slot tracking the most recent scheduled timer ID.
    /// - `ResetFn` - One-shot closure restoring the copy button to its idle icon/label/a11y state.
    pub fn schedule_copy_feedback_reset<ResetFn>(
        ctx: &Context,
        timer_slot: &Rc<Cell<u64>>,
        on_reset: ResetFn,
    ) where
        ResetFn: FnOnce() + 'static,
    {
        schedule_copy_feedback_reset(ctx, timer_slot, on_reset)
    }

    /// Builds a relative-positioned inline game or 3D viewport frame style that anchors overlaid corner `EuvFullscreenButton` controls inside the frame across all 34 themes.
    ///
    /// # Arguments
    ///
    /// - `ThemeTokens` - Active design tokens supplying border and corner radius geometry.
    /// - `f32` - Desired logical viewport frame height in pixels.
    ///
    /// # Returns
    ///
    /// - `Style` - Relative-positioned clipped container style for inline game and 3D viewports.
    #[must_use]
    pub fn game_viewport_frame_style(tokens: ThemeTokens, height_px: f32) -> Style {
        game_viewport_frame_style(tokens, height_px)
    }
}
