use super::*;

/// Styling and click handler helpers for `EuvButton`.
impl EuvButton {
    /// Attaches a click callback invoked when the button is activated.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source button.
    /// - `CallbackFn` - Click callback closure.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated button.
    #[must_use]
    pub fn on_click<CallbackFn>(mut self, callback: CallbackFn) -> Self
    where
        CallbackFn: FnMut(&Event) + 'static,
    {
        self.set_on_click(Some(Rc::new(RefCell::new(callback))));
        self
    }

    /// Sets the visual emphasis variant fluently.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source button.
    /// - `EuvButtonVariant` - Visual variant.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated button.
    #[must_use]
    pub fn variant(mut self, variant: EuvButtonVariant) -> Self {
        self.set_variant(variant);
        self
    }

    /// Sets the control size tier fluently.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source button.
    /// - `EuvButtonSize` - Unified control size.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated button.
    #[must_use]
    pub fn size(mut self, size: EuvButtonSize) -> Self {
        self.set_size(size);
        self
    }

    /// Applies the `Secondary` button variant fluently.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source button.
    ///
    /// # Returns
    ///
    /// - `Self` - Secondary button.
    #[must_use]
    pub fn secondary(self) -> Self {
        self.variant(EuvButtonVariant::Secondary)
    }

    /// Applies the `Outline` button variant fluently.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source button.
    ///
    /// # Returns
    ///
    /// - `Self` - Outline button.
    #[must_use]
    pub fn outline(self) -> Self {
        self.variant(EuvButtonVariant::Outline)
    }

    /// Applies the `Ghost` button variant fluently.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source button.
    ///
    /// # Returns
    ///
    /// - `Self` - Ghost button.
    #[must_use]
    pub fn ghost(self) -> Self {
        self.variant(EuvButtonVariant::Ghost)
    }

    /// Applies the `Destructive` button variant fluently.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source button.
    ///
    /// # Returns
    ///
    /// - `Self` - Destructive button.
    #[must_use]
    pub fn destructive(self) -> Self {
        self.variant(EuvButtonVariant::Destructive)
    }

    /// Applies the `Link` button variant fluently.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source button.
    ///
    /// # Returns
    ///
    /// - `Self` - Link button.
    #[must_use]
    pub fn link(self) -> Self {
        self.variant(EuvButtonVariant::Link)
    }

    /// Applies the `Small` unified control height fluently.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source button.
    ///
    /// # Returns
    ///
    /// - `Self` - Small button.
    #[must_use]
    pub fn small(self) -> Self {
        self.size(EuvButtonSize::Small)
    }

    /// Applies the `Large` unified control height fluently.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source button.
    ///
    /// # Returns
    ///
    /// - `Self` - Large button.
    #[must_use]
    pub fn large(self) -> Self {
        self.size(EuvButtonSize::Large)
    }

    /// Applies the square `Icon` control preset fluently.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source button.
    ///
    /// # Returns
    ///
    /// - `Self` - Icon button.
    #[must_use]
    pub fn icon(self) -> Self {
        self.size(EuvButtonSize::Icon)
    }

    /// Sets the disabled interaction state fluently.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source button.
    /// - `bool` - Whether the button is disabled.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated button.
    #[must_use]
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.set_disabled(disabled);
        self
    }

    /// Binds a reactive disabled flag fluently.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source button.
    /// - `Signal<bool>` - Reactive disabled state.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated button.
    #[must_use]
    pub fn disabled_signal(mut self, disabled_signal: Signal<bool>) -> Self {
        self.set_disabled_signal(Some(disabled_signal));
        self
    }

    /// Sets the loading interaction state fluently.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source button.
    /// - `bool` - Whether the button is loading.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated button.
    #[must_use]
    pub fn loading(mut self, loading: bool) -> Self {
        self.set_loading(loading);
        self
    }

    /// Binds a reactive loading flag fluently.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source button.
    /// - `Signal<bool>` - Reactive loading state.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated button.
    #[must_use]
    pub fn loading_signal(mut self, loading_signal: Signal<bool>) -> Self {
        self.set_loading_signal(Some(loading_signal));
        self
    }

    /// Enables or disables automatic flex stretching (`flex_grow: 1.0`) inside horizontal rows.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source button.
    /// - `bool` - Whether the button stretches to fill remaining row width.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated button.
    #[must_use]
    pub fn fill(mut self, enabled: bool) -> Self {
        self.set_fill(enabled);
        self
    }

    /// Resolves `(background, foreground, border_color)` for a button variant and interaction state using contrast-safe `SurfaceColors`.
    ///
    /// # Arguments
    ///
    /// - `EuvButtonVariant` - Visual emphasis variant.
    /// - `ThemePalette` - Live theme palette.
    /// - `bool` - Whether the button is hovered.
    /// - `bool` - Whether the button is actively pressed.
    ///
    /// # Returns
    ///
    /// - `(Option<Color>, Color, Option<Color>)` - Paired `(background, foreground, border_color)`.
    #[must_use]
    pub fn state_colors(
        variant: EuvButtonVariant,
        palette: ThemePalette,
        hovered: bool,
        pressed: bool,
    ) -> (Option<Color>, Color, Option<Color>) {
        let role: InteractionRole = match variant {
            EuvButtonVariant::Primary => InteractionRole::SolidPrimary,
            EuvButtonVariant::Secondary => InteractionRole::SecondarySurface,
            EuvButtonVariant::Destructive => InteractionRole::SolidDestructive,
            EuvButtonVariant::Outline => InteractionRole::OutlineSurface,
            EuvButtonVariant::Ghost => InteractionRole::GhostSurface,
            EuvButtonVariant::Link => InteractionRole::LinkSurface,
            EuvButtonVariant::Custom(colors) => InteractionRole::Custom(colors),
        };
        let surface: SurfaceColors = palette.interaction_colors(role, false, hovered, pressed);
        let bg_opt: Option<Color> = if surface.get_bg().get_alpha() == 0 {
            None
        } else {
            Some(surface.get_bg())
        };
        let border_opt: Option<Color> = match variant {
            EuvButtonVariant::Outline => Some(surface.get_border()),
            EuvButtonVariant::Custom(_) if surface.get_border().get_alpha() > 0 => {
                Some(surface.get_border())
            }
            _ => None,
        };
        (bg_opt, surface.get_fg(), border_opt)
    }

    /// Writes variant and interaction-state paint onto `paint` and returns the paired text color.
    ///
    /// # Arguments
    ///
    /// - `&mut PaintStyle` - Target button paint style.
    /// - `EuvButtonVariant` - Visual emphasis variant.
    /// - `ThemeTokens` - Live theme tokens.
    /// - `bool` - Whether the button is hovered.
    /// - `bool` - Whether the button is actively pressed.
    ///
    /// # Returns
    ///
    /// - `Color` - Contrast-paired foreground text color.
    pub fn apply_state_paint(
        paint: &mut PaintStyle,
        variant: EuvButtonVariant,
        tokens: ThemeTokens,
        hovered: bool,
        pressed: bool,
    ) -> Color {
        let theme_palette: ThemePalette = tokens.get_palette();
        let geometry: ThemeGeometry = tokens.get_geometry();
        let (bg, fg, border_col): (Option<Color>, Color, Option<Color>) =
            Self::state_colors(variant, theme_palette, hovered, pressed);
        let border: Border = match border_col {
            Some(col) => Border::new(geometry.get_border_width().max(0.0), col),
            None => Border::default(),
        };
        let _: &mut PaintStyle = paint
            .set_background(bg)
            .set_border(border)
            .set_shadow(None)
            .set_focus_ring(None);
        fg
    }

    /// Writes interaction paint while restoring explicitly customized paint fields.
    ///
    /// # Arguments
    ///
    /// - `&mut PaintStyle` - Target button paint style.
    /// - `EuvButtonVariant` - Visual emphasis variant.
    /// - `ThemeTokens` - Live theme tokens.
    /// - `bool` - Whether the button is hovered.
    /// - `bool` - Whether the button is actively pressed.
    /// - `Style` - Custom button style overrides.
    ///
    /// # Returns
    ///
    /// - `Color` - Contrast-paired foreground text color.
    fn apply_state_paint_with_overrides(
        paint: &mut PaintStyle,
        variant: EuvButtonVariant,
        tokens: ThemeTokens,
        hovered: bool,
        pressed: bool,
        overrides: Style,
    ) -> Color {
        let foreground: Color = Self::apply_state_paint(paint, variant, tokens, hovered, pressed);
        let custom_paint: PaintStyle = overrides.get_paint();
        let default_paint: PaintStyle = PaintStyle::default();
        if let Some(background) = custom_paint.background_color() {
            let _: &mut PaintStyle = paint.set_background(Some(background));
        }
        if custom_paint.get_border() != default_paint.get_border() {
            let _: &mut PaintStyle = paint.set_border(custom_paint.get_border());
        }
        if let Some(shadow) = custom_paint.box_shadow() {
            let _: &mut PaintStyle = paint.set_shadow(Some(shadow));
        }
        if let Some(focus_ring) = custom_paint.focus_ring_border() {
            let _: &mut PaintStyle = paint.set_focus_ring(Some(focus_ring));
        }
        foreground
    }

    /// Resolves the deterministic compiled `Style` for this button under `tokens`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Button configuration.
    /// - `ThemeTokens` - Active theme tokens.
    ///
    /// # Returns
    ///
    /// - `Style` - Compiled cross-platform style.
    #[must_use]
    pub fn resolved_style_with_tokens(&self, tokens: ThemeTokens) -> Style {
        let geometry: ThemeGeometry = tokens.get_geometry();
        let size: EuvButtonSize = self.get_size();
        let disabled: bool = self.get_disabled();
        let loading: bool = self.get_loading();
        let inactive: bool = disabled || loading;
        let variant: EuvButtonVariant = self.get_variant();
        let (height, min_w, pad_x, font_sz, radius): (f32, f32, f32, f32, f32) = match size {
            EuvButtonSize::Small => (
                geometry.get_control_sm(),
                0.0,
                SPACE_SM,
                12.0,
                geometry.get_radius_md(),
            ),
            EuvButtonSize::Default => (
                geometry.get_control_md(),
                0.0,
                SPACE_MD,
                13.0,
                geometry.get_radius_md(),
            ),
            EuvButtonSize::Large => (
                geometry.get_control_lg(),
                0.0,
                SPACE_XL,
                14.0,
                geometry.get_radius_md(),
            ),
            EuvButtonSize::Icon => (geometry.get_control_md(), 0.0, 0.0, 13.0, RADIUS_PILL),
            EuvButtonSize::Custom(metrics) => (
                metrics.get_height().max(1.0),
                metrics.get_min_width().max(0.0),
                metrics.get_padding_x().max(0.0),
                metrics.get_font_size().max(6.0),
                metrics.get_radius().max(0.0),
            ),
        };
        let mut style: Style = Style::default();
        let layout: &mut LayoutStyle = style.get_mut_layout();
        let _: &mut LayoutStyle = layout
            .set_flex_direction(FlexDirection::Row)
            .set_justify_content(JustifyContent::Center)
            .set_align_items(AlignItems::Center)
            .set_position(Position::Relative)
            .set_height(Length::Number(height))
            .set_padding(Edges::symmetric(0.0, pad_x))
            .set_overflow(Overflow::Hidden);
        if size == EuvButtonSize::Icon {
            let _: &mut LayoutStyle = layout.set_width(Length::Number(height));
        } else if self.get_fill() {
            let _: &mut LayoutStyle = layout
                .set_flex_grow(1.0)
                .set_flex_shrink(1.0)
                .set_flex_basis(Length::Number(0.0))
                .set_min_width(Length::Number(min_w.max(72.0)))
                .set_min_height(Length::Number(height));
        } else if variant == EuvButtonVariant::Link {
            let _: &mut LayoutStyle = layout
                .set_width(Length::FitContent)
                .set_max_width(Length::Percent(100.0))
                .set_flex_shrink(1.0);
            if min_w > 0.0 {
                let _: &mut LayoutStyle = layout.set_min_width(Length::Number(min_w));
            }
        } else {
            let _: &mut LayoutStyle = layout
                .set_max_width(Length::Percent(100.0))
                .set_flex_shrink(1.0);
            if min_w > 0.0 {
                let _: &mut LayoutStyle = layout.set_min_width(Length::Number(min_w));
            }
        }
        let paint: &mut PaintStyle = style.get_mut_paint();
        let _: &mut PaintStyle = paint
            .set_radius(CornerRadius::all(radius.max(0.0)))
            .set_cursor(if inactive {
                CursorIcon::NotAllowed
            } else {
                CursorIcon::Pointer
            });
        let text_col: Color = Self::apply_state_paint(paint, variant, tokens, false, false);
        if disabled {
            let _: &mut PaintStyle = paint.set_opacity(0.5);
        }
        let _: &mut TextStyle = style
            .get_mut_text()
            .set_font_size(font_sz)
            .set_weight(FontWeight::Medium)
            .set_color(text_col);
        self.get_parts().apply_root(style, self.get_style())
    }

    /// Resolves the deterministic compiled `Style` for this button.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Button configuration.
    ///
    /// # Returns
    ///
    /// - `Style` - Compiled cross-platform style.
    #[inline(always)]
    #[must_use]
    pub fn resolved_style(&self) -> Style {
        self.resolved_style_with_tokens(self.get_tokens())
    }
}

/// Component rendering implementation for [`EuvButton`].
impl EuvButton {
    /// Renders `EuvButton` into the ambient framework-managed `Context`.
    ///
    /// Variant backgrounds, borders, and paired foreground text colors are owned by a reactive `Effect` tracking
    /// hover, press, and the live ambient theme so every interactive state preserves `>= 4.5:1` contrast without
    /// stale colors after theme switches.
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
        let base_tokens: ThemeTokens = self.get_tokens();
        let init_tok: ThemeTokens = live_tokens_untracked(base_tokens);
        let variant: EuvButtonVariant = self.get_variant();
        let parts: &EuvPartStyles = self.get_parts();
        let root_ov_opt: Option<Style> = parts.root_override(self.get_style());
        let label_ov_opt: Option<Style> = EuvPartStyles::combine_optional(
            root_ov_opt.map(|st: Style| {
                let mut only_txt: Style = Style::default();
                let _: &mut Style = only_txt.set_text(st.get_text());
                only_txt
            }),
            EuvPartStyles::combine_optional(
                parts.get(EuvUiPart::Text),
                parts.get(EuvUiPart::Label),
            ),
        );
        let overrides: Style = root_ov_opt.unwrap_or_default();
        let mut style: Style = self.resolved_style_with_tokens(init_tok);
        let text_color: Color = style.get_text().get_color();
        let font_sz: f32 = style.get_text().get_font_size();
        let font_wt: FontWeight = style.get_text().get_weight();
        let static_disabled: bool = self.get_disabled();
        let static_loading: bool = self.get_loading();
        let Self {
            label,
            on_click,
            disabled_signal,
            loading_signal,
            ..
        } = self;
        let disabled_sig_opt: Option<Signal<bool>> = *disabled_signal;
        let loading_sig_opt: Option<Signal<bool>> = *loading_signal;
        let disabled: bool = disabled_sig_opt
            .map(|signal: Signal<bool>| signal.get_untracked())
            .unwrap_or(static_disabled);
        let loading: bool = loading_sig_opt
            .map(|signal: Signal<bool>| signal.get_untracked())
            .unwrap_or(static_loading);
        let inactive: bool = disabled || loading;
        let cursor: CursorIcon = if inactive {
            CursorIcon::NotAllowed
        } else {
            CursorIcon::Pointer
        };
        let opacity: f32 = if disabled {
            0.5
        } else if overrides.get_paint().get_opacity() != PaintStyle::default().get_opacity() {
            overrides.get_paint().get_opacity()
        } else {
            1.0
        };
        let _: &mut PaintStyle = style
            .get_mut_paint()
            .set_cursor(cursor)
            .set_opacity(opacity);
        let mut a11y: A11yProps = A11yProps::new(A11yRole::Button, label.clone());
        let _: &mut A11yProps = a11y.set_disabled(inactive);
        let handler_opt: Option<EventHandler> = on_click.as_ref().map(|callback: &EventHandler| {
            let callback: EventHandler = Rc::clone(callback);
            let handler: EventHandler = Rc::new(RefCell::new(move |event: &Event| {
                let disabled_now: bool = disabled_sig_opt
                    .map(|signal: Signal<bool>| signal.get_untracked())
                    .unwrap_or(static_disabled);
                let loading_now: bool = loading_sig_opt
                    .map(|signal: Signal<bool>| signal.get_untracked())
                    .unwrap_or(static_loading);
                if !disabled_now
                    && !loading_now
                    && let Ok(mut handler_fn) = callback.try_borrow_mut()
                {
                    handler_fn(event);
                }
            }));
            handler
        });
        let text_style: Style = style! {
            Flex::Shrink(FlexFactor::One)
            Width::Min(Length::Number(0.0))
            Width::Max(Length::Percent(100.0))
            Layout::Overflow(Overflow::Hidden)
            Text::Color(text_color)
            Text::Size(Length::Number(font_sz))
            Text::Weight(font_wt)
            Text::Align(TextAlign::Center)
            Text::Overflow(TextOverflow::Ellipsis)
        }
        .with_overrides(label_ov_opt);
        let mut label_style: Style = text_style;
        if loading {
            let _: &mut PaintStyle = label_style.get_mut_paint().set_opacity(0.0);
        }
        let loading_style: Style = style! {
            Layout::Display(if loading { Display::Flex } else { Display::None })
            Layout::Position(Position::Absolute)
            Space::Inset(Inset::new(Some(0.0), Some(0.0), Some(0.0), Some(0.0)))
            Flex::Direction(FlexDirection::Row)
            Flex::JustifyContent(JustifyContent::Center)
            Flex::AlignItems(AlignItems::Center)
            Space::Gap(Length::Number(BUTTON_LOADING_GAP))
            Interact::PointerEvents(PointerEvents::None)
        };
        let spinner_size: f32 = match self.get_size() {
            EuvButtonSize::Custom(metrics) if metrics.get_icon_size() > 0.0 => {
                metrics.get_icon_size()
            }
            _ => BUTTON_LOADING_SPINNER_SIZE,
        };
        let init_spinner_opt: Option<NodeId> = if loading {
            Some(EuvSpinner::new(spinner_size, base_tokens).mount())
        } else {
            None
        };
        let (btn_node, txt_node, init_loading_nodes): (
            NodeId,
            NodeId,
            Option<(NodeId, NodeId, NodeId)>,
        ) = ctx.get_scene().with_write(
            |tree: &mut SceneTree| {
                let btn_node: NodeId = tree.create_view(style);
                if let Some(node) = tree.get_node_mut(btn_node) {
                    let _: &mut SceneNode = node.set_a11y(Some(a11y));
                    if !inactive {
                        let _: &mut InteractionState =
                            node.get_mut_interaction().set_focusable(true);
                        if let Some(handler_rc) = handler_opt.clone() {
                            let _: &mut EventHandlers =
                                node.get_mut_handlers().set_on_click(Some(handler_rc));
                        }
                        let mut hover_paint: PaintStyle = style.get_paint();
                        let _: Color = Self::apply_state_paint_with_overrides(
                            &mut hover_paint,
                            variant,
                            init_tok,
                            true,
                            false,
                            overrides,
                        );
                        let _: &mut SceneNode = node.set_hover_style(Some(hover_paint));
                    }
                }
                let txt_node: NodeId = tree.create_text(label.clone(), label_style);
                tree.append_child(btn_node, txt_node);
                let loading_triple: Option<(NodeId, NodeId, NodeId)> =
                    init_spinner_opt.map(|spinner_node: NodeId| {
                        let loading_node: NodeId = tree.create_view(loading_style);
                        let loading_text: NodeId =
                            tree.create_text(BUTTON_LOADING_LABEL.to_string(), text_style);
                        tree.append_child(loading_node, spinner_node);
                        tree.append_child(loading_node, loading_text);
                        tree.append_child(btn_node, loading_node);
                        (loading_node, loading_text, spinner_node)
                    });
                (btn_node, txt_node, loading_triple)
            },
            (NodeId::default(), NodeId::default(), None),
        );
        let loading_nodes_cell: Cell<Option<(NodeId, NodeId, NodeId)>> =
            Cell::new(init_loading_nodes);
        let ctx_lazy_loading: Context = ctx.clone();
        let hovered_sig: Signal<bool> = Signal::new(false);
        let pressed_sig: Signal<bool> = Signal::new(false);
        ctx.on_hover(btn_node, move |ui_event: &Event| {
            let disabled_now: bool = disabled_sig_opt
                .map(|signal: Signal<bool>| signal.get_untracked())
                .unwrap_or(static_disabled);
            let loading_now: bool = loading_sig_opt
                .map(|signal: Signal<bool>| signal.get_untracked())
                .unwrap_or(static_loading);
            if disabled_now || loading_now {
                let _: bool = hovered_sig.set_if_changed(false);
                let _: bool = pressed_sig.set_if_changed(false);
                return;
            }
            match ui_event.get_kind() {
                EventKind::PointerEnter => {
                    let _: bool = hovered_sig.set_if_changed(true);
                }
                EventKind::PointerLeave => {
                    let _: bool = hovered_sig.set_if_changed(false);
                    let _: bool = pressed_sig.set_if_changed(false);
                }
                _ => {}
            }
        });
        ctx.on_pointer_down(btn_node, move |_: &Event| {
            let disabled_now: bool = disabled_sig_opt
                .map(|signal: Signal<bool>| signal.get_untracked())
                .unwrap_or(static_disabled);
            let loading_now: bool = loading_sig_opt
                .map(|signal: Signal<bool>| signal.get_untracked())
                .unwrap_or(static_loading);
            let _: bool = pressed_sig.set_if_changed(!disabled_now && !loading_now);
        });
        ctx.on_pointer_up(btn_node, move |_: &Event| {
            let _: bool = pressed_sig.set_if_changed(false);
        });
        ctx.on_pointer_cancel(btn_node, move |_: &Event| {
            let _: bool = hovered_sig.set_if_changed(false);
            let _: bool = pressed_sig.set_if_changed(false);
        });
        let handle: SceneHandle = ctx.get_scene().clone();
        let app_state_sig: Signal<AppState> = ctx.get_app_state();
        let prev_state: Cell<(bool, bool, bool, bool, ThemeKey)> =
            Cell::new((false, false, loading, disabled, init_tok.key()));
        let stashed_ext_click: RefCell<Option<EventHandler>> = RefCell::new(None);
        let (scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
            let _: Effect = Effect::new(move || {
                if app_state_sig.get() != AppState::Active {
                    let _: bool = hovered_sig.set_if_changed(false);
                    let _: bool = pressed_sig.set_if_changed(false);
                }
            });
            Effect::new(move || {
                let disabled_now: bool = disabled_sig_opt
                    .map(|signal: Signal<bool>| signal.get())
                    .unwrap_or(static_disabled);
                let loading_now: bool = loading_sig_opt
                    .map(|signal: Signal<bool>| signal.get())
                    .unwrap_or(static_loading);
                let inactive_now: bool = disabled_now || loading_now;
                let is_hovered: bool = !inactive_now && hovered_sig.get();
                let is_pressed: bool = !inactive_now && pressed_sig.get();
                let tok: ThemeTokens = use_live_tokens(base_tokens);
                let (old_h, old_p, old_loading, old_disabled, old_key): (
                    bool,
                    bool,
                    bool,
                    bool,
                    ThemeKey,
                ) = prev_state.replace((
                    is_hovered,
                    is_pressed,
                    loading_now,
                    disabled_now,
                    tok.key(),
                ));
                if old_h == is_hovered
                    && old_p == is_pressed
                    && old_loading == loading_now
                    && old_disabled == disabled_now
                    && old_key == tok.key()
                {
                    return;
                }
                if loading_now && loading_nodes_cell.get().is_none() {
                    let spinner_id: NodeId = Context::with(ctx_lazy_loading.clone(), || {
                        EuvSpinner::new(spinner_size, base_tokens).mount()
                    });
                    let created: (NodeId, NodeId, NodeId) = handle.with_write(
                        |tree: &mut SceneTree| {
                            let l_node: NodeId = tree.create_view(loading_style);
                            let l_txt: NodeId =
                                tree.create_text(BUTTON_LOADING_LABEL.to_string(), text_style);
                            tree.append_child(l_node, spinner_id);
                            tree.append_child(l_node, l_txt);
                            tree.append_child(btn_node, l_node);
                            mark_theme_owned(tree, &[l_node, l_txt, spinner_id]);
                            (l_node, l_txt, spinner_id)
                        },
                        (NodeId::default(), NodeId::default(), NodeId::default()),
                    );
                    loading_nodes_cell.set(Some(created));
                }
                let active_loading_nodes: Option<(NodeId, NodeId, NodeId)> =
                    loading_nodes_cell.get();
                handle.with_write(
                    |tree: &mut SceneTree| {
                        let mut fg_color: Color = text_color;
                        if let Some(node) = tree.get_node_mut(btn_node) {
                            let computed_style: &mut Style = node.get_mut_style();
                            fg_color = Self::apply_state_paint_with_overrides(
                                computed_style.get_mut_paint(),
                                variant,
                                tok,
                                is_hovered,
                                is_pressed,
                                overrides,
                            );
                            let _: &mut TextStyle =
                                computed_style.get_mut_text().set_color(fg_color);
                            let cursor: CursorIcon = if inactive_now {
                                CursorIcon::NotAllowed
                            } else {
                                CursorIcon::Pointer
                            };
                            let opacity: f32 = if disabled_now {
                                0.5
                            } else if overrides.get_paint().get_opacity()
                                != PaintStyle::default().get_opacity()
                            {
                                overrides.get_paint().get_opacity()
                            } else {
                                1.0
                            };
                            let _: &mut PaintStyle = computed_style
                                .get_mut_paint()
                                .set_cursor(cursor)
                                .set_opacity(opacity);
                            if !inactive_now {
                                let mut hover_paint: PaintStyle = computed_style.get_paint();
                                if !is_pressed {
                                    let _: Color = Self::apply_state_paint_with_overrides(
                                        &mut hover_paint,
                                        variant,
                                        tok,
                                        true,
                                        false,
                                        overrides,
                                    );
                                }
                                let _: &mut SceneNode = node.set_hover_style(Some(hover_paint));
                            } else {
                                let _: &mut SceneNode = node.set_hover_style(None);
                            }
                            let was_inactive: bool = old_disabled || old_loading;
                            if handler_opt.is_some() {
                                let _: &mut EventHandlers =
                                    node.get_mut_handlers().set_on_click(if inactive_now {
                                        None
                                    } else {
                                        handler_opt.clone()
                                    });
                            } else if inactive_now != was_inactive {
                                if inactive_now {
                                    let prev_click: Option<EventHandler> =
                                        node.get_mut_handlers().get_mut_on_click().take();
                                    if prev_click.is_some()
                                        && let Ok(mut guard) = stashed_ext_click.try_borrow_mut()
                                    {
                                        *guard = prev_click;
                                    }
                                } else if let Ok(mut guard) = stashed_ext_click.try_borrow_mut()
                                    && let Some(prev_click) = guard.take()
                                {
                                    let _: &mut EventHandlers =
                                        node.get_mut_handlers().set_on_click(Some(prev_click));
                                }
                            }
                            let _: &mut InteractionState =
                                node.get_mut_interaction().set_focusable(!inactive_now);
                            if let Some(mut props) = node.a11y_props() {
                                let _: &mut A11yProps = props.set_disabled(inactive_now);
                                let _: &mut SceneNode = node.set_a11y(Some(props));
                            }
                            let dirty_flags: u16 = if old_loading != loading_now {
                                DIRTY_PAINT | DIRTY_LAYOUT
                            } else {
                                DIRTY_PAINT
                            };
                            tree.mark_dirty(btn_node, dirty_flags);
                        }
                        if let Some(txt) = tree.get_node_mut(txt_node) {
                            let _: &mut TextStyle =
                                txt.get_mut_style().get_mut_text().set_color(fg_color);
                            EuvPartStyles::reapply_text_overrides(
                                txt.get_mut_style().get_mut_text(),
                                label_ov_opt,
                            );
                            let _: &mut PaintStyle = txt
                                .get_mut_style()
                                .get_mut_paint()
                                .set_opacity(if loading_now { 0.0 } else { 1.0 });
                            tree.mark_dirty(txt_node, DIRTY_PAINT);
                        }
                        if let Some((loading_node, loading_text_node, _)) = active_loading_nodes {
                            if let Some(loading) = tree.get_node_mut(loading_node) {
                                let display: Display = if loading_now {
                                    Display::Flex
                                } else {
                                    Display::None
                                };
                                let _: &mut LayoutStyle = loading
                                    .get_mut_style()
                                    .get_mut_layout()
                                    .set_display(display);
                                tree.mark_dirty(loading_node, DIRTY_LAYOUT | DIRTY_PAINT);
                            }
                            if let Some(loading_text) = tree.get_node_mut(loading_text_node) {
                                let _: &mut TextStyle = loading_text
                                    .get_mut_style()
                                    .get_mut_text()
                                    .set_color(fg_color);
                                EuvPartStyles::reapply_text_overrides(
                                    loading_text.get_mut_style().get_mut_text(),
                                    label_ov_opt,
                                );
                                tree.mark_dirty(loading_text_node, DIRTY_PAINT);
                            }
                        }
                    },
                    (),
                );
            })
        });
        ctx.get_scene().with_write(
            |tree: &mut SceneTree| {
                if let Some((loading_node, loading_text_node, spinner_node)) = init_loading_nodes {
                    mark_theme_owned(
                        tree,
                        &[
                            btn_node,
                            txt_node,
                            loading_node,
                            loading_text_node,
                            spinner_node,
                        ],
                    );
                } else {
                    mark_theme_owned(tree, &[btn_node, txt_node]);
                }
                tree.attach_scope(btn_node, scope);
            },
            (),
        );
        btn_node
    }
}
