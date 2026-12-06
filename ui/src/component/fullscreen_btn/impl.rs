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
        CallbackFn: FnMut(&UiEvent) + 'static,
    {
        let _: &mut Self = self.set_on_click(Some(Rc::new(RefCell::new(handler))));
        self
    }

    /// Registers a pre-wrapped shared `UiEventHandler` click callback.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source fullscreen button descriptor.
    /// - `UiEventHandler` - Shared click handler handle.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated fullscreen button descriptor.
    #[must_use]
    pub(crate) fn on_click_handler(mut self, handler: UiEventHandler) -> Self {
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
        let style_override: Option<Style> = self.get_style();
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
        let user_click_opt: Option<UiEventHandler> = on_click.as_ref().map(Rc::clone);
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
            Width(Length::Px(FULLSCREEN_BTN_ICON_SIZE))
            Height(Length::Px(FULLSCREEN_BTN_ICON_SIZE))
            FlexShrink(0.0)
        };
        let paint_icon: CanvasDrawCallback = Rc::new(RefCell::new(
            move |bounds: Rect, display_list: &mut DisplayList| {
                let live_p: ThemePalette = live_tokens_untracked(base_tokens).get_palette();
                let active_mode: EuvFullscreenButtonMode =
                    Self::resolve_mode_untracked(static_mode, fs_opt, reactive_mode);
                let surface: SurfaceColors =
                    resolve_fullscreen_button_surface(live_p, active_mode, false, false);
                draw_fullscreen_icon(active_mode, bounds, display_list, surface.get_fg());
            },
        ));
        let icon_canvas: NodeId = tree.create_canvas_with_caching(
            canvas_style,
            CanvasCaching::RetainedStatic,
            paint_icon,
        );
        tree.append_child(btn_node, icon_canvas);
        let hovered_sig: Signal<bool> = Signal::new(false);
        let pressed_sig: Signal<bool> = Signal::new(false);
        let click_action: UiEventHandler = {
            let user_cb: Option<UiEventHandler> = user_click_opt.as_ref().map(Rc::clone);
            Rc::new(RefCell::new(move |ui_event: &UiEvent| {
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
        let enter_handler: UiEventHandler = Rc::new(RefCell::new(move |_: &UiEvent| {
            let _: bool = hovered_sig.set_if_changed(true);
        }));
        let leave_handler: UiEventHandler = Rc::new(RefCell::new(move |_: &UiEvent| {
            let _: bool = hovered_sig.set_if_changed(false);
            let _: bool = pressed_sig.set_if_changed(false);
        }));
        let down_handler: UiEventHandler = Rc::new(RefCell::new(move |_: &UiEvent| {
            let _: bool = pressed_sig.set_if_changed(true);
        }));
        let up_handler: UiEventHandler = Rc::new(RefCell::new(move |_: &UiEvent| {
            let _: bool = pressed_sig.set_if_changed(false);
        }));
        let cancel_handler: UiEventHandler = Rc::new(RefCell::new(move |_: &UiEvent| {
            let _: bool = hovered_sig.set_if_changed(false);
            let _: bool = pressed_sig.set_if_changed(false);
        }));
        let key_user_ref: Option<UiEventHandler> = user_click_opt;
        let key_handler: UiEventHandler = Rc::new(RefCell::new(move |ui_event: &UiEvent| {
            let UiEventKind::KeyDown(code, _) = ui_event.get_kind() else {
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
                let next_surface: SurfaceColors =
                    resolve_fullscreen_button_surface(live_p, active_mode, is_hovered, is_pressed);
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
                scene.with_write(
                    |scene_tree: &mut SceneTree| {
                        if let Some(node) = scene_tree.get_node_mut(btn_node) {
                            let st: &mut Style = node.get_mut_style();
                            let _: &mut PaintStyle = st
                                .get_mut_paint()
                                .set_background(Some(next_surface.get_bg()))
                                .set_border(Border::new(
                                    live_g.get_border_width(),
                                    next_surface.get_border(),
                                ))
                                .set_shadow(Some(live_g.get_shadow_xs()))
                                .set_radius(CornerRadius::all(live_g.get_radius_sm()));
                            if theme_changed {
                                let btn_sz: f32 = live_g.get_control_sm();
                                let _: &mut LayoutStyle = st
                                    .get_mut_layout()
                                    .set_width(Length::Px(btn_sz))
                                    .set_height(Length::Px(btn_sz));
                            }
                            if hidden_changed {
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
                            let dirty_flags: u16 = if theme_changed || hidden_changed {
                                DIRTY_LAYOUT | DIRTY_PAINT
                            } else {
                                DIRTY_PAINT
                            };
                            scene_tree.mark_dirty(btn_node, dirty_flags);
                        }
                        if theme_changed || mode_changed {
                            scene_tree.mark_dirty(icon_canvas, DIRTY_PAINT);
                        }
                    },
                    (),
                );
            })
        });
        mark_theme_owned(tree, &[btn_node, icon_canvas]);
        tree.attach_scope(btn_node, scope);
        btn_node
    }
}

/// Declarative `#[component]` implementation for `EuvFullscreenButton`.
#[component]
/// Inherent implementation of [`EuvFullscreenButton`].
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
    fn render(&self) -> NodeId {
        let ctx: Context = current_context();
        let scene: SceneHandle = ctx.get_scene().clone();
        ctx.get_scene().with_write(
            |tree: &mut SceneTree| self.mount_in_tree(tree, scene),
            NodeId::default(),
        )
    }
}
