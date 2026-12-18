use super::*;

/// Fluent configuration builders for `EuvInput`.
impl EuvInput {
    /// Enables or disables password masking fluently.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source input.
    /// - `bool` - Whether characters are masked.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated input.
    #[must_use]
    pub fn password(mut self, password: bool) -> Self {
        self.set_password(password);
        self
    }

    /// Enables or disables interaction fluently.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source input.
    /// - `bool` - Whether editing is disabled.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated input.
    #[must_use]
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.set_disabled(disabled);
        self
    }

    /// Removes outer chrome so the input embeds cleanly inside `EuvInputGroup`.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source input.
    /// - `bool` - Whether borderless embedding is active.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated input.
    #[must_use]
    pub fn borderless(mut self, borderless: bool) -> Self {
        self.set_borderless(borderless);
        self
    }

    /// Configures the control height, typography, and horizontal padding preset fluently.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source input.
    /// - `EuvInputSize` - Desired input scale preset (`Sm`, `Md`, or `Lg`).
    ///
    /// # Returns
    ///
    /// - `Self` - Updated input.
    #[must_use]
    pub fn size(mut self, size: EuvInputSize) -> Self {
        self.set_size(size);
        self
    }

    /// Applies optional custom style overrides merged onto the resolved input style.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source input.
    /// - `Style` - Custom style override layer.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated input.
    #[must_use]
    pub fn style(mut self, style: Style) -> Self {
        self.set_style(Some(style));
        self
    }

    /// Attaches an inline trailing action node (such as a submit or clear button) inside the input row.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source input.
    /// - `NodeId` - Mounted trailing action node placed to the right of the editable text area.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated input.
    #[must_use]
    pub fn trailing(mut self, node: NodeId) -> Self {
        self.set_trailing(Some(node));
        self
    }

    /// Appends one inline trailing action node to the input's right-side action slot.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source input.
    /// - `NodeId` - Mounted trailing action node placed to the right of the editable text area.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated input.
    #[must_use]
    pub fn trailing_action(mut self, node: NodeId) -> Self {
        self.get_mut_trailing_actions().push(node);
        self
    }

    /// Replaces the input's right-side inline action slot with an ordered list of mounted action nodes.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source input.
    /// - `Vec<NodeId>` - Ordered trailing action nodes rendered on the same row as the editable text area.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated input.
    #[must_use]
    pub fn trailing_actions(mut self, nodes: Vec<NodeId>) -> Self {
        self.set_trailing_actions(nodes);
        self
    }
}

/// Component rendering implementation for [`EuvInput`].
impl EuvInput {
    /// Renders `EuvInput` into the ambient framework-managed `Context`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Component descriptor reference.
    ///
    /// # Returns
    ///
    /// - `NodeId` - Mounted root scene node handle.
    pub fn render(&self) -> NodeId {
        let ctx: Context = Context::current();
        let base_tokens: ThemeTokens = self.get_tokens();
        let init_tok: ThemeTokens = live_tokens_untracked(base_tokens);
        let theme_palette: ThemePalette = init_tok.get_palette();
        let theme_geometry: ThemeGeometry = init_tok.get_geometry();
        let sig: Signal<String> = self.get_value();
        let password: bool = self.get_password();
        let Self { placeholder, .. } = self;
        let placeholder_owned: String = placeholder.clone();
        let raw_initial: String = sig.get_untracked();
        let initial: String =
            if password && !placeholder_owned.is_empty() && raw_initial == placeholder_owned {
                let _: bool = sig.set_if_changed(String::new());
                String::new()
            } else {
                raw_initial
            };
        let caret: usize = initial.len();
        let initial_a11y: String = if password {
            String::new()
        } else {
            initial.clone()
        };
        let disabled: bool = self.get_disabled();
        let borderless: bool = self.get_borderless();
        let input_size: EuvInputSize = self.get_size();
        let mut trailing_nodes: Vec<NodeId> = Vec::new();
        if let Some(primary_trailing) = self.get_trailing() {
            trailing_nodes.push(primary_trailing);
        }
        trailing_nodes.extend(self.get_trailing_actions().iter().copied());
        let has_trailing: bool = !trailing_nodes.is_empty();
        let a11y_label: String = placeholder_owned.clone();
        let surface_role: SurfaceRole = if disabled {
            SurfaceRole::Muted
        } else {
            SurfaceRole::Card
        };
        let input_surface: SurfaceColors = theme_palette.surface(surface_role);
        let (ctrl_h, pad_x, font_sz): (f32, f32, f32) = match input_size {
            EuvInputSize::Sm => (
                theme_geometry.get_control_sm(),
                SPACE_SM,
                (theme_geometry.get_font_body() - 1.5).max(12.0),
            ),
            EuvInputSize::Md => (
                theme_geometry.get_control_md(),
                SPACE_MD,
                theme_geometry.get_font_body(),
            ),
            EuvInputSize::Lg => (
                theme_geometry.get_control_lg(),
                SPACE_LG,
                (theme_geometry.get_font_body() + 1.0).max(15.0),
            ),
        };
        let mut style: Style = Style::default();
        style
            .get_mut_layout()
            .set_width(Length::Percent(100.0))
            .set_min_width(Length::Number(0.0))
            .set_height(Length::Number(ctrl_h))
            .set_padding(Edges::symmetric(0.0, pad_x))
            .set_overflow(Overflow::Hidden);
        style
            .get_mut_text()
            .set_color(input_surface.get_fg())
            .set_font_size(font_sz)
            .set_line_height(1.4);
        if disabled {
            style.get_mut_paint().set_opacity(0.6);
        }
        if borderless {
            style
                .get_mut_paint()
                .set_background(Some(COLOR_TRANSPARENT))
                .set_focus_ring(None);
        } else {
            style
                .get_mut_paint()
                .set_background(Some(input_surface.get_bg()))
                .set_border(Border::new(
                    theme_geometry.get_border_width(),
                    input_surface.get_border(),
                ))
                .set_radius(CornerRadius::all(theme_geometry.get_radius_md().max(0.0)))
                .set_focus_ring(Some(Border::new(
                    theme_geometry.get_ring_width(),
                    theme_palette.get_ring(),
                )));
        }
        let style: Style = style.with_overrides(self.get_style());
        let on_input_change = move |ui_event: &Event| {
            if let EventKind::Change(val) = ui_event.get_kind() {
                let _: bool = sig.set_if_changed(val.clone());
            }
        };
        if !password && !has_trailing {
            let node: NodeId = view! {
                input {
                    style: style
                    value: initial.clone()
                    placeholder: placeholder_owned
                    caret: caret
                    password: false
                    multiline: false
                    disabled: disabled
                    focusable: !disabled
                    role: A11yRole::TextInput
                    a11y_label: a11y_label.clone()
                    a11y_value: initial_a11y
                    a11y_disabled: disabled
                    on_change: on_input_change
                }
            };
            attach_input_context_menu(node, base_tokens);
            let handle: SceneHandle = ctx.get_scene().clone();
            let prev_key: Cell<ThemeKey> = Cell::new(init_tok.key());
            let a11y_fallback: Rc<str> = Rc::from(a11y_label.as_str());
            let (scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
                Effect::new(move || {
                    let next_val: String = sig.get();
                    let live_tok: ThemeTokens = use_live_tokens(base_tokens);
                    let theme_changed: bool = prev_key.replace(live_tok.key()) != live_tok.key();
                    let fallback_label: Rc<str> = a11y_fallback.clone();
                    handle.mutate(move |tree: &mut SceneTree| {
                        let mut changed: bool = false;
                        if let Some(item_count) = tree.get_node_mut(node) {
                            if let NodeKind::Input(input_state) = item_count.get_mut_kind()
                                && input_state.get_value() != &next_val
                            {
                                let len: usize = next_val.len();
                                input_state.set_value(next_val.clone());
                                input_state.set_caret(len);
                                changed = true;
                            }
                            if theme_changed {
                                let live_p: ThemePalette = live_tok.get_palette();
                                let live_g: ThemeGeometry = live_tok.get_geometry();
                                let surf: SurfaceColors = live_p.surface(surface_role);
                                let computed_style: &mut Style = item_count.get_mut_style();
                                computed_style.get_mut_text().set_color(surf.get_fg());
                                if !borderless {
                                    computed_style
                                        .get_mut_paint()
                                        .set_background(Some(surf.get_bg()))
                                        .set_border(Border::new(
                                            live_g.get_border_width(),
                                            surf.get_border(),
                                        ))
                                        .set_focus_ring(Some(Border::new(
                                            live_g.get_ring_width(),
                                            live_p.get_ring(),
                                        )));
                                } else {
                                    computed_style.get_mut_paint().set_focus_ring(None);
                                }
                                changed = true;
                            }
                            if let Some(a11y) = item_count.get_mut_a11y().as_mut() {
                                a11y.set_value(next_val.clone());
                                a11y.set_disabled(disabled);
                            } else {
                                let mut next_a11y: A11yProps =
                                    A11yProps::new(A11yRole::TextInput, fallback_label.to_string());
                                next_a11y.set_value(next_val.clone());
                                next_a11y.set_disabled(disabled);
                                item_count.set_a11y(Some(next_a11y));
                            }
                        }
                        if changed {
                            tree.mark_dirty(node, DIRTY_PAINT);
                        }
                    });
                })
            });
            ctx.get_scene().mutate(move |tree: &mut SceneTree| {
                mark_theme_owned(tree, &[node]);
                tree.attach_scope(node, scope);
            });
            return node;
        }
        let revealed_sig: Signal<bool> = Signal::new(false);
        let mut wrapper_style: Style = style;
        wrapper_style
            .get_mut_layout()
            .set_flex_direction(FlexDirection::Row)
            .set_align_items(AlignItems::Center)
            .set_min_width(Length::Number(0.0))
            .set_padding(Edges::all(0.0))
            .set_overflow(Overflow::Hidden);
        wrapper_style.get_mut_paint().set_focus_ring(None);
        let right_text_gap: f32 = if has_trailing { SPACE_SM } else { SPACE_XS };
        let mut inner_style: Style = Style::default();
        inner_style
            .get_mut_layout()
            .set_flex_grow(1.0)
            .set_flex_shrink(1.0)
            .set_flex_basis(Length::Number(0.0))
            .set_min_width(Length::Number(0.0))
            .set_height(Length::Percent(100.0))
            .set_padding(Edges::new(0.0, right_text_gap, 0.0, pad_x))
            .set_overflow(Overflow::Hidden);
        inner_style.set_text(style.get_text());
        inner_style
            .get_mut_paint()
            .set_background(Some(COLOR_TRANSPARENT))
            .set_focus_ring(None);
        let input_node: NodeId = view! {
            input {
                style: inner_style
                value: initial.clone()
                placeholder: placeholder_owned
                caret: caret
                password: password
                multiline: false
                disabled: disabled
                focusable: !disabled
                role: A11yRole::TextInput
                a11y_label: a11y_label.clone()
                a11y_value: initial_a11y.clone()
                a11y_disabled: disabled
                on_change: on_input_change
            }
        };
        attach_input_context_menu(input_node, base_tokens);
        let btn_hover_bg: Color = theme_palette
            .interaction_colors(InteractionRole::GhostSurface, false, true, false)
            .get_bg();
        let password_controls: Option<(NodeId, NodeId)> = if password {
            let btn_w: f32 = ctrl_h.clamp(32.0, 44.0);
            let mut toggle_style: Style = style! {
                Width::Size(Length::Number(btn_w))
                Height::Size(Length::Percent(100.0))
                Flex::Shrink(FlexFactor::None)
                Flex::AlignItems(AlignItems::Center)
                Flex::JustifyContent(JustifyContent::Center)
                Paint::Radius(Length::Number(theme_geometry.get_radius_sm().max(0.0)))
                Paint::Background(COLOR_TRANSPARENT)
                Interact::StopEvent(Toggle::On)
            };
            if !disabled {
                toggle_style.get_mut_paint().set_cursor(CursorIcon::Pointer);
            }
            let icon_style: Style = style! {
                Width::Size(Length::Number(PASSWORD_TOGGLE_ICON_PX))
                Height::Size(Length::Number(PASSWORD_TOGGLE_ICON_PX))
            };
            let paint_eye = move |bounds: Rect, display_list: &mut DisplayList| {
                let live_tok: ThemeTokens = live_tokens_untracked(base_tokens);
                let stroke_col: Color = live_tok.get_palette().get_muted_foreground();
                let is_shown: bool = revealed_sig.get_untracked();
                paint_password_eye_icon(bounds, display_list, stroke_col, is_shown);
            };
            let on_toggle_click = move |_: &Event| {
                if !disabled {
                    let next_show: bool = !revealed_sig.get_untracked();
                    let _: bool = revealed_sig.set_if_changed(next_show);
                }
            };
            let toggle_icon: NodeId = view! {
                canvas {
                    style: icon_style
                    painter: paint_eye
                }
            };
            let toggle_btn: NodeId = view! {
                row {
                    style: toggle_style
                    role: A11yRole::Button
                    a11y_label: PASSWORD_TOGGLE_A11Y_SHOW.to_string()
                    a11y_disabled: disabled
                    focusable: false
                    on_click: on_toggle_click
                    { toggle_icon }
                }
            };
            Some((toggle_btn, toggle_icon))
        } else {
            None
        };
        let trailing_slot: Option<NodeId> = if has_trailing {
            let inner_btn_h: f32 = (ctrl_h - 2.0 * CONTROL_INSET).max(24.0);
            let slot_radius: f32 =
                concentric_radius(theme_geometry.get_radius_md().max(0.0), CONTROL_INSET);
            let slot_style: Style = style! {
                Height::Size(Length::Percent(100.0))
                Flex::Direction(FlexDirection::Row)
                Flex::AlignItems(AlignItems::Center)
                Flex::Shrink(FlexFactor::None)
                Space::Gap(Length::Number(CONTROL_INSET))
                Space::Padding(Edges::new(0.0, CONTROL_INSET, 0.0, 0.0))
                Interact::StopEvent(Toggle::On)
            };
            let slot_node: NodeId = view! {
                row {
                    style: slot_style
                }
            };
            let nodes_to_mount: Vec<NodeId> = trailing_nodes.clone();
            ctx.get_scene().mutate(move |tree: &mut SceneTree| {
                for action_id in nodes_to_mount {
                    if let Some(action_node) = tree.get_node_mut(action_id) {
                        let lay: &mut LayoutStyle = action_node.get_mut_style().get_mut_layout();
                        let _: &mut LayoutStyle = lay
                            .set_flex_shrink(0.0)
                            .set_max_height(Length::Number(inner_btn_h));
                        if let Length::Number(explicit_h) = lay.get_height() {
                            let _: &mut LayoutStyle =
                                lay.set_height(Length::Number(explicit_h.min(inner_btn_h)));
                        }
                        if let Length::Number(explicit_min_h) = lay.get_min_height() {
                            let _: &mut LayoutStyle =
                                lay.set_min_height(Length::Number(explicit_min_h.min(inner_btn_h)));
                        }
                        let paint: &mut PaintStyle = action_node.get_mut_style().get_mut_paint();
                        let cur_r: f32 = paint.get_radius().get_top_left();
                        if (0.01..RADIUS_PILL * 0.5).contains(&cur_r) {
                            let _: &mut PaintStyle =
                                paint.set_radius(CornerRadius::all(slot_radius));
                        }
                        if let Some(hov) = action_node.get_mut_hover_style().as_mut() {
                            let hov_r: f32 = hov.get_radius().get_top_left();
                            if (0.01..RADIUS_PILL * 0.5).contains(&hov_r) {
                                let _: &mut PaintStyle =
                                    hov.set_radius(CornerRadius::all(slot_radius));
                            }
                        }
                        tree.mark_dirty(action_id, DIRTY_LAYOUT | DIRTY_PAINT);
                    }
                    tree.append_child(slot_node, action_id);
                }
            });
            Some(slot_node)
        } else {
            None
        };
        let root_node: NodeId = view! {
            row {
                style: wrapper_style
                role: A11yRole::Group
                a11y_label: a11y_label.clone()
                a11y_value: initial_a11y
                a11y_disabled: disabled
                { input_node }
            }
        };
        if let Some((toggle_btn, _)) = password_controls {
            let mut mount_ctx: Context = ctx.clone();
            mount_ctx.append(root_node, toggle_btn);
        }
        if let Some(slot_node) = trailing_slot {
            let mut mount_ctx: Context = ctx.clone();
            mount_ctx.append(root_node, slot_node);
        }
        let handle: SceneHandle = ctx.get_scene().clone();
        let trailing_for_theme: Vec<NodeId> = trailing_nodes.clone();
        let prev_key: Cell<ThemeKey> = Cell::new(init_tok.key());
        let a11y_fallback: Rc<str> = Rc::from(a11y_label.as_str());
        let (scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
            Effect::new(move || {
                let next_val: String = sig.get();
                let is_revealed: bool = if password { revealed_sig.get() } else { true };
                let live_tok: ThemeTokens = use_live_tokens(base_tokens);
                let theme_changed: bool = prev_key.replace(live_tok.key()) != live_tok.key();
                let fallback_label: Rc<str> = a11y_fallback.clone();
                let next_a11y_val: String = if password {
                    String::new()
                } else {
                    next_val.clone()
                };
                let trailing_ids: Vec<NodeId> = trailing_for_theme.clone();
                handle.mutate(move |tree: &mut SceneTree| {
                    let mut input_changed: bool = false;
                    let mut root_changed: bool = false;
                    let live_p: ThemePalette = live_tok.get_palette();
                    let live_g: ThemeGeometry = live_tok.get_geometry();
                    let surf: SurfaceColors = live_p.surface(surface_role);
                    if let Some(in_node) = tree.get_node_mut(input_node) {
                        if let NodeKind::Input(input_state) = in_node.get_mut_kind() {
                            if input_state.get_value() != &next_val {
                                let len: usize = next_val.len();
                                input_state.set_value(next_val.clone());
                                input_state.set_caret(len);
                                input_changed = true;
                            }
                            if password {
                                let want_masked: bool = !is_revealed;
                                if input_state.get_password() != want_masked {
                                    input_state.set_password(want_masked);
                                    input_changed = true;
                                }
                            }
                        }
                        if theme_changed {
                            in_node
                                .get_mut_style()
                                .get_mut_text()
                                .set_color(surf.get_fg());
                            input_changed = true;
                        }
                        if let Some(a11y) = in_node.get_mut_a11y().as_mut() {
                            a11y.set_value(next_a11y_val.clone());
                            a11y.set_disabled(disabled);
                        } else {
                            let mut next_a11y: A11yProps =
                                A11yProps::new(A11yRole::TextInput, fallback_label.to_string());
                            next_a11y.set_value(next_a11y_val.clone());
                            next_a11y.set_disabled(disabled);
                            in_node.set_a11y(Some(next_a11y));
                        }
                    }
                    if let Some(wrap_node) = tree.get_node_mut(root_node) {
                        if theme_changed {
                            if !borderless {
                                wrap_node
                                    .get_mut_style()
                                    .get_mut_paint()
                                    .set_background(Some(surf.get_bg()))
                                    .set_radius(CornerRadius::all(live_g.get_radius_md()))
                                    .set_border(Border::new(
                                        live_g.get_border_width(),
                                        surf.get_border(),
                                    ));
                            }
                            root_changed = true;
                        }
                        if let Some(a11y) = wrap_node.get_mut_a11y().as_mut() {
                            a11y.set_value(next_a11y_val);
                            a11y.set_disabled(disabled);
                        }
                    }
                    if theme_changed && !trailing_ids.is_empty() {
                        let live_slot_r: f32 =
                            concentric_radius(live_g.get_radius_md().max(0.0), CONTROL_INSET);
                        for action_id in trailing_ids.iter().copied() {
                            if let Some(action_node) = tree.get_node_mut(action_id) {
                                let paint: &mut PaintStyle =
                                    action_node.get_mut_style().get_mut_paint();
                                let cur_r: f32 = paint.get_radius().get_top_left();
                                if (0.01..RADIUS_PILL * 0.5).contains(&cur_r) {
                                    let _: &mut PaintStyle =
                                        paint.set_radius(CornerRadius::all(live_slot_r));
                                }
                                if let Some(hov) = action_node.get_mut_hover_style().as_mut() {
                                    let hov_r: f32 = hov.get_radius().get_top_left();
                                    if (0.01..RADIUS_PILL * 0.5).contains(&hov_r) {
                                        let _: &mut PaintStyle =
                                            hov.set_radius(CornerRadius::all(live_slot_r));
                                    }
                                }
                                tree.mark_dirty(action_id, DIRTY_PAINT);
                            }
                        }
                    }
                    if let Some((toggle_btn, toggle_icon)) = password_controls {
                        if let Some(btn_node) = tree.get_node_mut(toggle_btn) {
                            if !disabled {
                                let hov_bg: Color = live_p
                                    .interaction_colors(
                                        InteractionRole::GhostSurface,
                                        false,
                                        true,
                                        false,
                                    )
                                    .get_bg();
                                let mut hov_paint: PaintStyle = btn_node.get_style().get_paint();
                                let _: &mut PaintStyle = hov_paint.set_background(Some(hov_bg));
                                let _: &mut SceneNode = btn_node.set_hover_style(Some(hov_paint));
                            }
                            if let Some(a11y) = btn_node.get_mut_a11y().as_mut() {
                                a11y.set_label(if is_revealed {
                                    PASSWORD_TOGGLE_A11Y_HIDE.to_string()
                                } else {
                                    PASSWORD_TOGGLE_A11Y_SHOW.to_string()
                                });
                            }
                        }
                        tree.mark_dirty(toggle_icon, DIRTY_PAINT);
                    }
                    if input_changed {
                        tree.mark_dirty(input_node, DIRTY_PAINT);
                    }
                    if root_changed {
                        tree.mark_dirty(root_node, DIRTY_PAINT);
                    }
                });
            })
        });
        ctx.get_scene().mutate(move |tree: &mut SceneTree| {
            let mut owned_nodes: Vec<NodeId> = vec![root_node, input_node];
            if let Some((toggle_btn, toggle_icon)) = password_controls {
                if let Some(btn_node) = tree.get_node_mut(toggle_btn)
                    && !disabled
                {
                    let mut hov_paint: PaintStyle = btn_node.get_style().get_paint();
                    let _: &mut PaintStyle = hov_paint.set_background(Some(btn_hover_bg));
                    let _: &mut SceneNode = btn_node.set_hover_style(Some(hov_paint));
                }
                owned_nodes.push(toggle_btn);
                owned_nodes.push(toggle_icon);
            }
            mark_theme_owned(tree, owned_nodes.as_slice());
            tree.attach_scope(root_node, scope);
        });
        root_node
    }
}

/// Fluent configuration builders for `EuvField`.
impl EuvField {
    /// Sets a validation error caption rendered beneath the field control.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source field.
    /// - `TextValue` - Error message text.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated field.
    #[must_use]
    pub fn error<TextValue>(mut self, error: TextValue) -> Self
    where
        TextValue: Into<String>,
    {
        self.set_error(error.into());
        self
    }

    /// Binds a reactive validation error signal rendered beneath the field control.
    ///
    /// When the signal holds `None` or an empty string the error caption collapses cleanly.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source field.
    /// - `Signal<Option<String>>` - Reactive optional validation error signal.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated field.
    #[must_use]
    pub fn error_signal(mut self, error_signal: Signal<Option<String>>) -> Self {
        self.set_error_signal(Some(error_signal));
        self
    }
}

/// Component rendering implementation for [`EuvField`].
impl EuvField {
    /// Renders `EuvField` into the ambient framework-managed `Context`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Component descriptor reference.
    ///
    /// # Returns
    ///
    /// - `NodeId` - Mounted root scene node handle.
    pub fn render(&self) -> NodeId {
        let base_tokens: ThemeTokens = self.get_tokens();
        let control: NodeId = self.get_control();
        let error_signal_opt: Option<Signal<Option<String>>> = self.get_error_signal();
        let Self { label, error, .. } = self;
        let column_style: Style = style! {
            Width::Size(Length::Percent(100.0))
            Space::Gap(Length::Number(SPACE_XS))
        };
        let label_style = move || -> Style {
            let live_palette: ThemePalette = use_live_tokens(base_tokens).get_palette();
            style! {
                Text::Size(Length::Number(13.0))
                Text::Weight(FontWeight::Medium)
                Text::Color(live_palette.get_foreground())
            }
        };
        if let Some(error_sig) = error_signal_opt {
            let err_style = move || -> Style {
                let live_palette: ThemePalette = use_live_tokens(base_tokens).get_palette();
                let visible: bool = error_sig
                    .get()
                    .is_some_and(|message: String| !message.trim().is_empty());
                let err_fg: Color = live_palette.readable_foreground_with(
                    live_palette.get_destructive(),
                    live_palette.get_card(),
                );
                style! {
                    Layout::Display(if visible {
                        Display::Flex
                        } else {
                            Display::None
                    })
                    Width::Size(Length::Percent(100.0))
                    Text::Size(Length::Number(12.0))
                    Text::Color(err_fg)
                }
            };
            let err_text = move || -> String { error_sig.get().unwrap_or_default() };
            return view! {
                column {
                    style: column_style
                    text {
                        bind_style: label_style
                        { label.clone() }
                    }
                    { control }
                    text {
                        bind_style: err_style
                        { err_text }
                    }
                }
            };
        }
        let error_style = move || -> Style {
            let live_palette: ThemePalette = use_live_tokens(base_tokens).get_palette();
            style! {
                Text::Size(Length::Number(12.0))
                Text::Color(live_palette.readable_foreground_with(
                    live_palette.get_destructive(),
                    live_palette.get_card(),
                ))
            }
        };
        view! {
            column {
                style: column_style
                text {
                    bind_style: label_style
                    { label.clone() }
                }
                { control }
                if !error.is_empty() {
                    text {
                        bind_style: error_style
                        { error.clone() }
                    }
                }
            }
        }
    }
}

/// Component rendering implementation for [`EuvSwitch`].
impl EuvSwitch {
    /// Renders `EuvSwitch` into the ambient framework-managed `Context`.
    ///
    /// The pill track and circular thumb use `RADIUS_PILL` with a uniform `2px` inset on all four sides, and their
    /// state-dependent colors are owned by a reactive `Effect` tracking both `checked` and the live ambient theme, so
    /// toggling after a theme switch never reverts to stale colors.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Component descriptor reference.
    ///
    /// # Returns
    ///
    /// - `NodeId` - Mounted root scene node handle.
    pub fn render(&self) -> NodeId {
        let ctx: Context = Context::current();
        let base_tokens: ThemeTokens = self.get_tokens();
        let init_tok: ThemeTokens = live_tokens_untracked(base_tokens);
        let theme_palette: ThemePalette = init_tok.get_palette();
        let theme_geometry: ThemeGeometry = init_tok.get_geometry();
        let checked: Signal<bool> = self.get_checked();
        let Self { label, .. } = self;
        let label_owned: String = label.clone();
        let a11y_label: String = label_owned.clone();
        let init_on: bool = checked.get_untracked();
        let (init_track, init_thumb): (Color, Color) = Self::state_colors(theme_palette, init_on);
        let mut track: NodeId = NodeId::default();
        let mut thumb: NodeId = NodeId::default();
        let mut label_node: NodeId = NodeId::default();
        let on_toggle = move |_: &Event| {
            let _: bool = checked.set(!checked.get_untracked());
        };
        let has_label: bool = !label_owned.trim().is_empty();
        let row_quaternary_style: Style = style! {
            Flex::AlignItems(AlignItems::Center)
            Space::Padding(if has_label {
                Edges::symmetric(SPACE_XS, SPACE_SM)
                } else {
                    Edges::all(SPACE_XS)
            })
            Paint::Radius(Length::Number(theme_geometry.get_radius_sm()))
            if has_label { Space::Gap(Length::Number(SPACE_SM)) } else { Space::Gap(Length::Number(0.0)) }
            Interact::Cursor(CursorIcon::Pointer)
        };
        let row_fifth_style: Style = style! {
            Width::Size(Length::Number(SWITCH_TRACK_WIDTH))
            Height::Size(Length::Number(SWITCH_TRACK_HEIGHT))
            Flex::Shrink(FlexFactor::None)
            Space::Padding(Edges::all(SWITCH_TRACK_INSET))
            Flex::AlignItems(AlignItems::Center)
            Flex::JustifyContent(if init_on { JustifyContent::End } else { JustifyContent::Start })
            Paint::Radius(Length::Number(RADIUS_PILL))
            Paint::Background(init_track)
        };
        let view_style: Style = style! {
            Width::Size(Length::Number(SWITCH_THUMB_SIZE))
            Height::Size(Length::Number(SWITCH_THUMB_SIZE))
            Paint::Radius(Length::Number(RADIUS_PILL))
            Paint::Background(init_thumb)
            Paint::Shadow(theme_geometry.get_shadow_xs())
        };
        let text_tertiary_style: Style = style! {
            Layout::Display(if has_label { Display::Flex } else { Display::None })
            Flex::Shrink(FlexFactor::One)
            Width::Min(Length::Number(0.0))
            Text::Size(Length::Number(13.5))
            Text::Weight(FontWeight::Medium)
            Text::Color(theme_palette.get_foreground())
        };
        let row: NodeId = view! {
            row {
                style: row_quaternary_style
                on_click: on_toggle
                row {
                    node_ref: track
                    style: row_fifth_style
                    view {
                        node_ref: thumb
                        style: view_style
                    }
                }
                text {
                    node_ref: label_node
                    style: text_tertiary_style
                    { label_owned }
                }
            }
        };
        let handle: SceneHandle = ctx.get_scene().clone();
        let prev_state: Cell<(bool, ThemeKey)> = Cell::new((init_on, init_tok.key()));
        let a11y_fallback: Rc<str> = Rc::from(a11y_label.as_str());
        let (scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
            Effect::new(move || {
                let is_on: bool = checked.get();
                let tok: ThemeTokens = use_live_tokens(base_tokens);
                let (prev_on, prev_key): (bool, ThemeKey) = prev_state.replace((is_on, tok.key()));
                if prev_on == is_on && prev_key == tok.key() {
                    return;
                }
                let live_p: ThemePalette = tok.get_palette();
                let (track_bg, thumb_bg): (Color, Color) = Self::state_colors(live_p, is_on);
                let thumb_shadow: Shadow = tok.get_geometry().get_shadow_xs();
                let theme_changed: bool = prev_key != tok.key();
                let fallback_label: Rc<str> = a11y_fallback.clone();
                handle.mutate(move |tree: &mut SceneTree| {
                    if let Some(item_count) = tree.get_node_mut(track) {
                        let computed_style: &mut Style = item_count.get_mut_style();
                        computed_style
                            .get_mut_layout()
                            .set_justify_content(if is_on {
                                JustifyContent::End
                            } else {
                                JustifyContent::Start
                            });
                        computed_style
                            .get_mut_paint()
                            .set_background(Some(track_bg));
                        let dirty: u16 = if prev_on == is_on {
                            DIRTY_PAINT
                        } else {
                            let layout_dirty: u16 = DIRTY_LAYOUT | DIRTY_SUBTREE_LAYOUT;
                            layout_dirty | DIRTY_PAINT
                        };
                        tree.mark_dirty(track, dirty);
                    }
                    if let Some(node_entry) = tree.get_node_mut(thumb) {
                        node_entry
                            .get_mut_style()
                            .get_mut_paint()
                            .set_background(Some(thumb_bg))
                            .set_shadow(Some(thumb_shadow));
                        tree.mark_dirty(thumb, DIRTY_PAINT);
                    }
                    if theme_changed && let Some(normal_vec) = tree.get_node_mut(label_node) {
                        normal_vec
                            .get_mut_style()
                            .get_mut_text()
                            .set_color(live_p.get_foreground());
                        tree.mark_dirty(label_node, DIRTY_PAINT);
                    }
                    if let Some(total_len) = tree.get_node_mut(row) {
                        if theme_changed {
                            let hover_bg: Color = live_p
                                .interaction_colors(
                                    InteractionRole::GhostSurface,
                                    false,
                                    true,
                                    false,
                                )
                                .get_bg();
                            let mut hover_paint: PaintStyle = total_len.style_ref().get_paint();
                            let _: &mut PaintStyle = hover_paint.set_background(Some(hover_bg));
                            let _: &mut SceneNode = total_len.set_hover_style(Some(hover_paint));
                        }
                        if let Some(a11y) = total_len.get_mut_a11y().as_mut() {
                            a11y.set_checked(Some(is_on));
                        } else {
                            let mut a11y: A11yProps =
                                A11yProps::new(A11yRole::Switch, fallback_label.to_string());
                            a11y.set_checked(Some(is_on));
                            total_len.set_a11y(Some(a11y));
                        }
                    }
                });
            })
        });
        let init_hover_bg: Color = theme_palette
            .interaction_colors(InteractionRole::GhostSurface, false, true, false)
            .get_bg();
        ctx.get_scene().mutate(move |tree: &mut SceneTree| {
            if let Some(item_count_primary) = tree.get_node_mut(row) {
                let mut a11y: A11yProps = A11yProps::new(A11yRole::Switch, a11y_label);
                a11y.set_checked(Some(init_on));
                item_count_primary.set_a11y(Some(a11y));
                let mut hover_paint: PaintStyle = item_count_primary.style_ref().get_paint();
                let _: &mut PaintStyle = hover_paint.set_background(Some(init_hover_bg));
                let _: &mut SceneNode = item_count_primary.set_hover_style(Some(hover_paint));
            }
            mark_theme_owned(tree, &[row, track, thumb, label_node]);
            tree.attach_scope(track, scope);
        });
        row
    }
}

/// State-dependent palette helpers for `EuvSwitch`.
impl EuvSwitch {
    /// Resolves `(track, thumb)` fill colors for the given checked state.
    ///
    /// # Arguments
    ///
    /// - `ThemePalette` - Live theme palette.
    /// - `bool` - Whether the switch is on.
    ///
    /// # Returns
    ///
    /// - `(Color, Color)` - Track and thumb fill colors.
    #[must_use]
    pub fn state_colors(palette: ThemePalette, is_on: bool) -> (Color, Color) {
        if is_on {
            (palette.get_primary(), palette.get_primary_foreground())
        } else {
            (palette.get_switch_track_off(), palette.get_switch_thumb())
        }
    }
}

/// Component rendering implementation for [`EuvCheckbox`].
impl EuvCheckbox {
    /// Renders `EuvCheckbox` into the ambient framework-managed `Context`.
    ///
    /// The indicator box is a rounded square (`radius_sm`, never circular) whose fill, border, and check-mark colors
    /// are owned by a reactive `Effect` tracking both `checked` and the live ambient theme.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Component descriptor reference.
    ///
    /// # Returns
    ///
    /// - `NodeId` - Mounted root scene node handle.
    pub fn render(&self) -> NodeId {
        let ctx: Context = Context::current();
        let base_tokens: ThemeTokens = self.get_tokens();
        let init_tok: ThemeTokens = live_tokens_untracked(base_tokens);
        let theme_palette: ThemePalette = init_tok.get_palette();
        let theme_geometry: ThemeGeometry = init_tok.get_geometry();
        let checked: Signal<bool> = self.get_checked();
        let Self { label, .. } = self;
        let label_owned: String = label.clone();
        let a11y_label: String = label_owned.clone();
        let init_on: bool = checked.get_untracked();
        let init_bg: Color = Self::box_fill(theme_palette, init_on);
        let box_radius: f32 = Self::box_radius(theme_geometry);
        let mut indicator: NodeId = NodeId::default();
        let mut mark: NodeId = NodeId::default();
        let mut label_node: NodeId = NodeId::default();
        let on_toggle = move |_: &Event| {
            let _: bool = checked.set(!checked.get_untracked());
        };
        let paint_check = move |bounds: Rect, display_list: &mut DisplayList| {
            if checked.get_untracked() {
                let check_fg: Color = live_tokens_untracked(base_tokens)
                    .get_palette()
                    .surface(SurfaceRole::Primary)
                    .get_fg();
                let x0: f32 = bounds.get_x() + 1.5;
                let y0: f32 = bounds.get_y() + 6.0;
                let xm: f32 = bounds.get_x() + 4.8;
                let ym: f32 = bounds.get_y() + 9.5;
                let x1: f32 = bounds.get_x() + 10.5;
                let y1: f32 = bounds.get_y() + 2.5;
                display_list.push(DrawCommand::Line {
                    from: Point::new(x0, y0),
                    to: Point::new(xm, ym),
                    color: check_fg,
                    width: 2.0,
                });
                display_list.push(DrawCommand::Line {
                    from: Point::new(xm, ym),
                    to: Point::new(x1, y1),
                    color: check_fg,
                    width: 2.0,
                });
            }
        };
        let has_label: bool = !label_owned.trim().is_empty();
        let row_secondary_style: Style = style! {
            Flex::AlignItems(AlignItems::Center)
            Space::Padding(if has_label {
                Edges::symmetric(SPACE_XS, SPACE_SM)
                } else {
                    Edges::all(SPACE_XS)
            })
            Paint::Radius(Length::Number(theme_geometry.get_radius_sm()))
            if has_label { Space::Gap(Length::Number(SPACE_SM)) } else { Space::Gap(Length::Number(0.0)) }
            Interact::Cursor(CursorIcon::Pointer)
        };
        let row_tertiary_style: Style = style! {
            Flex::JustifyContent(JustifyContent::Center)
            Flex::AlignItems(AlignItems::Center)
            Width::Size(Length::Number(CHECKBOX_BOX_SIZE))
            Height::Size(Length::Number(CHECKBOX_BOX_SIZE))
            Flex::Shrink(FlexFactor::None)
            Paint::Background(init_bg)
            Paint::Border(Border::new(theme_geometry.get_border_width(), theme_palette.get_primary()))
            Paint::Radius(Length::Number(box_radius))
        };
        let canvas_style: Style = style! {
            Width::Size(Length::Number(12.0))
            Height::Size(Length::Number(12.0))
        };
        let text_secondary_style: Style = style! {
            Layout::Display(if has_label { Display::Flex } else { Display::None })
            Flex::Shrink(FlexFactor::One)
            Width::Min(Length::Number(0.0))
            Text::Size(Length::Number(13.5))
            Text::Weight(FontWeight::Medium)
            Text::Color(theme_palette.get_foreground())
        };
        let row: NodeId = view! {
            row {
                style: row_secondary_style
                on_click: on_toggle
                row {
                    node_ref: indicator
                    style: row_tertiary_style
                    canvas {
                        node_ref: mark
                        style: canvas_style
                        painter: paint_check
                    }
                }
                text {
                    node_ref: label_node
                    style: text_secondary_style
                    { label_owned }
                }
            }
        };
        let handle: SceneHandle = ctx.get_scene().clone();
        let prev_state: Cell<(bool, ThemeKey)> = Cell::new((init_on, init_tok.key()));
        let a11y_fallback: Rc<str> = Rc::from(a11y_label.as_str());
        let (scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
            Effect::new(move || {
                let is_on: bool = checked.get();
                let tok: ThemeTokens = use_live_tokens(base_tokens);
                let (prev_on, prev_key): (bool, ThemeKey) = prev_state.replace((is_on, tok.key()));
                if prev_on == is_on && prev_key == tok.key() {
                    return;
                }
                let live_p: ThemePalette = tok.get_palette();
                let live_g: ThemeGeometry = tok.get_geometry();
                let fill: Color = Self::box_fill(live_p, is_on);
                let theme_changed: bool = prev_key != tok.key();
                let fallback_label: Rc<str> = a11y_fallback.clone();
                handle.mutate(move |tree: &mut SceneTree| {
                    if let Some(item_count) = tree.get_node_mut(indicator) {
                        item_count
                            .get_mut_style()
                            .get_mut_paint()
                            .set_background(Some(fill))
                            .set_border(Border::new(
                                live_g.get_border_width(),
                                live_p.get_primary(),
                            ))
                            .set_radius(CornerRadius::all(Self::box_radius(live_g)));
                        tree.mark_dirty(indicator, DIRTY_PAINT);
                    }
                    tree.mark_dirty(mark, DIRTY_PAINT);
                    if theme_changed && let Some(node_entry) = tree.get_node_mut(label_node) {
                        node_entry
                            .get_mut_style()
                            .get_mut_text()
                            .set_color(live_p.get_foreground());
                        tree.mark_dirty(label_node, DIRTY_PAINT);
                    }
                    if let Some(normal_vec) = tree.get_node_mut(row) {
                        if theme_changed {
                            let hover_bg: Color = live_p
                                .interaction_colors(
                                    InteractionRole::GhostSurface,
                                    false,
                                    true,
                                    false,
                                )
                                .get_bg();
                            let mut hover_paint: PaintStyle = normal_vec.style_ref().get_paint();
                            let _: &mut PaintStyle = hover_paint.set_background(Some(hover_bg));
                            let _: &mut SceneNode = normal_vec.set_hover_style(Some(hover_paint));
                        }
                        if let Some(a11y) = normal_vec.get_mut_a11y().as_mut() {
                            a11y.set_checked(Some(is_on));
                        } else {
                            let mut a11y: A11yProps =
                                A11yProps::new(A11yRole::Checkbox, fallback_label.to_string());
                            a11y.set_checked(Some(is_on));
                            normal_vec.set_a11y(Some(a11y));
                        }
                    }
                });
            })
        });
        let init_hover_bg: Color = theme_palette
            .interaction_colors(InteractionRole::GhostSurface, false, true, false)
            .get_bg();
        ctx.get_scene().mutate(move |tree: &mut SceneTree| {
            if let Some(total_len) = tree.get_node_mut(row) {
                let mut a11y: A11yProps = A11yProps::new(A11yRole::Checkbox, a11y_label);
                a11y.set_checked(Some(init_on));
                total_len.set_a11y(Some(a11y));
                let mut hover_paint: PaintStyle = total_len.style_ref().get_paint();
                let _: &mut PaintStyle = hover_paint.set_background(Some(init_hover_bg));
                let _: &mut SceneNode = total_len.set_hover_style(Some(hover_paint));
            }
            mark_theme_owned(tree, &[row, indicator, mark, label_node]);
            tree.attach_scope(indicator, scope);
        });
        row
    }
}

/// State-dependent palette and geometry helpers for `EuvCheckbox`.
impl EuvCheckbox {
    /// Resolves the indicator box fill for the given checked state.
    ///
    /// # Arguments
    ///
    /// - `ThemePalette` - Live theme palette.
    /// - `bool` - Whether the checkbox is checked.
    ///
    /// # Returns
    ///
    /// - `Color` - Indicator fill color.
    #[must_use]
    pub fn box_fill(palette: ThemePalette, is_on: bool) -> Color {
        if is_on {
            palette.get_primary()
        } else {
            palette.get_card()
        }
    }

    /// Resolves the rounded-square indicator radius, capped so the box can never read as a circular radio.
    ///
    /// # Arguments
    ///
    /// - `ThemeGeometry` - Live theme geometry.
    ///
    /// # Returns
    ///
    /// - `f32` - Corner radius in logical pixels.
    #[must_use]
    pub fn box_radius(geometry: ThemeGeometry) -> f32 {
        geometry.get_radius_sm().clamp(2.0, CHECKBOX_MAX_RADIUS)
    }
}

/// Component rendering implementation for [`EuvSegmented`].
impl EuvSegmented {
    /// Renders `EuvSegmented` into the ambient framework-managed `Context`.
    ///
    /// The track uses a uniform `CONTROL_INSET` on all four sides equal to the inter-segment gap, and segment pills
    /// use the concentric radius `radius_lg - CONTROL_INSET`. Active segment paint is owned by a reactive `Effect`
    /// tracking both the selection and the live ambient theme.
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
        let theme_palette: ThemePalette = init_tok.get_palette();
        let theme_geometry: ThemeGeometry = init_tok.get_geometry();
        let selected: Signal<usize> = self.get_selected();
        let Self { options, .. } = self;
        let init_sel: usize = selected.get_untracked();
        let track_radius: f32 = theme_geometry.get_radius_lg();
        let segment_radius: f32 = concentric_radius(track_radius, CONTROL_INSET);
        let hovered_idx: Signal<Option<usize>> = Signal::new(None);
        let tab_pairs: Vec<(NodeId, NodeId)> = options
            .iter()
            .enumerate()
            .map(|(idx, opt): (usize, &String)| {
                let active: bool = init_sel == idx;
                let on_pick = move |_: &Event| {
                    let _: bool = selected.set_if_changed(idx);
                };
                let on_enter = move |_: &Event| {
                    let _: bool = hovered_idx.set_if_changed(Some(idx));
                };
                let on_leave = move |_: &Event| {
                    if hovered_idx.get_untracked() == Some(idx) {
                        let _: bool = hovered_idx.set_if_changed(None);
                    }
                };
                let init_surface: SurfaceColors = theme_palette.interaction_colors(
                    InteractionRole::SegmentedPill,
                    active,
                    false,
                    false,
                );
                let segment_pad_x: f32 = if options.len() >= 5 {
                    SPACE_XS
                } else {
                    SPACE_SM
                };
                let segment_font_size: f32 = if options.len() >= 6 { 11.5 } else { 13.0 };
                let mut tab_style: Style = style! {
                    Flex::Direction(FlexDirection::Row)
                    Flex::Grow(FlexFactor::One)
                    Flex::Shrink(FlexFactor::One)
                    Flex::Basis(Length::Number(0.0))
                    Width::Min(Length::Number(0.0))
                    Height::Size(Length::Number(theme_geometry.get_control_sm()))
                    Flex::JustifyContent(JustifyContent::Center)
                    Flex::AlignItems(AlignItems::Center)
                    Space::Padding(Edges::symmetric(0.0, segment_pad_x))
                    Layout::Overflow(Overflow::Hidden)
                    Paint::Radius(Length::Number(segment_radius))
                    Interact::Cursor(CursorIcon::Pointer)
                };
                Self::apply_segment_paint(tab_style.get_mut_paint(), init_tok, active, false);
                let mut label_id: NodeId = NodeId::default();
                let text_style: Style = style! {
                    Flex::Shrink(FlexFactor::One)
                    Width::Min(Length::Number(0.0))
                    Width::Max(Length::Percent(100.0))
                    Text::Size(Length::Number(segment_font_size))
                    Text::Weight(if active {
                        FontWeight::SemiBold
                        } else {
                            FontWeight::Medium
                    })
                    Text::Color(init_surface.get_fg())
                    Text::Align(TextAlign::Center)
                    Text::Overflow(TextOverflow::Ellipsis)
                    Layout::Overflow(Overflow::Hidden)
                };
                let tab_id: NodeId = view! {
                    row {
                        style: tab_style
                        role: A11yRole::Tab
                        a11y_label: opt.clone()
                        on_click: on_pick
                        on_pointer_enter: on_enter
                        on_pointer_leave: on_leave
                        text {
                            node_ref: label_id
                            style: text_style
                            { opt.clone() }
                        }
                    }
                };
                (tab_id, label_id)
            })
            .collect();
        let tab_nodes: Vec<NodeId> = tab_pairs
            .iter()
            .map(|&(tab_id, _): &(NodeId, NodeId)| tab_id)
            .collect();
        let row_style: Style = style! {
            Flex::Wrap(FlexWrap::NoWrap)
            Width::Size(Length::Percent(100.0))
            Space::Padding(Edges::all(CONTROL_INSET))
            Space::Gap(Length::Number(CONTROL_INSET))
            Layout::Overflow(Overflow::Hidden)
            Paint::Background(theme_palette.get_muted())
            Paint::Radius(Length::Number(track_radius))
        };
        let root: NodeId = view! {
            row {
                style: row_style
                role: A11yRole::TabList
            }
        };
        if !tab_nodes.is_empty() {
            ctx.append_many(root, tab_nodes.as_slice());
        }
        let handle: SceneHandle = ctx.get_scene().clone();
        let app_state_sig: Signal<AppState> = ctx.get_app_state();
        let mut owned_nodes: Vec<NodeId> = Vec::with_capacity(1 + tab_pairs.len() * 2);
        owned_nodes.push(root);
        for &(tab_id, label_id) in tab_pairs.iter() {
            owned_nodes.push(tab_id);
            owned_nodes.push(label_id);
        }
        let init_pairs: Vec<(NodeId, NodeId)> = tab_pairs.clone();
        let shared_pairs: Rc<[(NodeId, NodeId)]> = Rc::from(tab_pairs);
        let prev_state: Cell<(usize, Option<usize>, ThemeKey)> =
            Cell::new((init_sel, None, init_tok.key()));
        let (scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
            let _: Effect = Effect::new(move || {
                if app_state_sig.get() != AppState::Active {
                    let _: bool = hovered_idx.set_if_changed(None);
                }
            });
            Effect::new(move || {
                let next_sel: usize = selected.get();
                let next_hov: Option<usize> = hovered_idx.get();
                let tok: ThemeTokens = use_live_tokens(base_tokens);
                let (old_sel, old_hov, old_key): (usize, Option<usize>, ThemeKey) =
                    prev_state.replace((next_sel, next_hov, tok.key()));
                if old_sel == next_sel && old_hov == next_hov && old_key == tok.key() {
                    return;
                }
                let live_p: ThemePalette = tok.get_palette();
                let selection_changed: bool = old_sel != next_sel;
                let theme_changed: bool = old_key != tok.key();
                let pairs_ref: Rc<[(NodeId, NodeId)]> = shared_pairs.clone();
                handle.mutate(move |tree: &mut SceneTree| {
                    if theme_changed && let Some(node_ref) = tree.get_node_mut(root) {
                        let _: &mut PaintStyle = node_ref
                            .get_mut_style()
                            .get_mut_paint()
                            .set_background(Some(live_p.get_muted()));
                        tree.mark_dirty(root, DIRTY_PAINT);
                    }
                    for (idx, &(tab, label_id)) in pairs_ref.iter().enumerate() {
                        let is_active: bool = idx == next_sel;
                        let is_hovered: bool = next_hov == Some(idx);
                        let seg_surface: SurfaceColors = live_p.interaction_colors(
                            InteractionRole::SegmentedPill,
                            is_active,
                            is_hovered,
                            false,
                        );
                        if selection_changed && !is_active {
                            tree.cancel_node_transitions(tab);
                        }
                        if let Some(node_ref) = tree.get_node_mut(tab) {
                            let tab_paint: &mut PaintStyle =
                                node_ref.get_mut_style().get_mut_paint();
                            Self::apply_segment_paint(tab_paint, tok, is_active, is_hovered);
                            if selection_changed && !is_active {
                                let _: &mut PaintStyle = tab_paint
                                    .set_opacity(1.0)
                                    .set_transform(Transform2D::default());
                            }
                            let _: &mut SceneNode =
                                node_ref.set_hover_style(Self::segment_hover_paint(tok, is_active));
                            if let Some(a11y) = node_ref.get_mut_a11y().as_mut() {
                                let _: &mut A11yProps = a11y.set_checked(Some(is_active));
                            }
                            tree.mark_dirty(tab, DIRTY_PAINT);
                        }
                        if let Some(label_node) = tree.get_node_mut(label_id) {
                            let _: &mut TextStyle = label_node
                                .get_mut_style()
                                .get_mut_text()
                                .set_color(seg_surface.get_fg())
                                .set_weight(if is_active {
                                    FontWeight::SemiBold
                                } else {
                                    FontWeight::Medium
                                });
                            tree.mark_dirty(label_id, DIRTY_PAINT);
                        }
                    }
                    if theme_changed && !selection_changed {
                        start_theme_surface_transition(tree, root);
                    }
                    if selection_changed
                        && tree.is_node_visible(root)
                        && let Some(&(active_tab, _)) = pairs_ref.get(next_sel)
                    {
                        let fallback_dir: f32 = if next_sel > old_sel {
                            -SEGMENTED_PILL_SLIDE_OFFSET_PX
                        } else {
                            SEGMENTED_PILL_SLIDE_OFFSET_PX
                        };
                        let slide_from_x: f32 =
                            match (
                                pairs_ref.get(old_sel).and_then(
                                    |&(old_tab, _): &(NodeId, NodeId)| tree.get_node(old_tab),
                                ),
                                tree.get_node(active_tab),
                            ) {
                                (Some(old_node), Some(new_node)) => {
                                    let old_b: Rect = old_node.get_layout_box().get_bounds();
                                    let new_b: Rect = new_node.get_layout_box().get_bounds();
                                    let delta_x: f32 = old_b.get_x() - new_b.get_x();
                                    if old_b.get_width() > 1.0
                                        && new_b.get_width() > 1.0
                                        && delta_x.abs() > 0.5
                                    {
                                        delta_x
                                    } else {
                                        fallback_dir
                                    }
                                }
                                _ => fallback_dir,
                            };
                        tree.start_transition(segmented_pill_transition(active_tab, slide_from_x));
                    }
                });
            })
        });
        ctx.get_scene().mutate(move |tree: &mut SceneTree| {
            for (idx, &(tab, _)) in init_pairs.iter().enumerate() {
                let is_active: bool = idx == init_sel;
                if let Some(node_ref) = tree.get_node_mut(tab) {
                    let _: &mut SceneNode =
                        node_ref.set_hover_style(Self::segment_hover_paint(init_tok, is_active));
                    if let Some(a11y) = node_ref.get_mut_a11y().as_mut() {
                        let _: &mut A11yProps = a11y.set_checked(Some(is_active));
                    }
                }
            }
            mark_theme_owned(tree, owned_nodes.as_slice());
            tree.attach_scope(root, scope);
        });
        root
    }
}

/// Theme-aware paint helpers for `EuvSegmented`.
impl EuvSegmented {
    /// Writes active / hovered / inactive segment fill, border, and elevation for `tokens` onto `paint`.
    ///
    /// # Arguments
    ///
    /// - `&mut PaintStyle` - Segment paint to update.
    /// - `ThemeTokens` - Live theme tokens.
    /// - `bool` - Whether the segment is selected.
    /// - `bool` - Whether the segment is hovered.
    pub fn apply_segment_paint(
        paint: &mut PaintStyle,
        tokens: ThemeTokens,
        active: bool,
        hovered: bool,
    ) {
        let palette: ThemePalette = tokens.get_palette();
        let geometry: ThemeGeometry = tokens.get_geometry();
        let surface: SurfaceColors =
            palette.interaction_colors(InteractionRole::SegmentedPill, active, hovered, false);
        let _: &mut PaintStyle = paint
            .set_background(Some(surface.get_bg()))
            .set_border(Border::new(
                geometry.get_border_width(),
                surface.get_border(),
            ))
            .set_shadow(if active {
                Some(geometry.get_shadow_xs())
            } else {
                None
            });
    }

    /// Returns the subtle hover paint applied to inactive segments (preserving the uniform `CONTROL_INSET` gap next to the active pill).
    ///
    /// # Arguments
    ///
    /// - `ThemeTokens` - Live theme tokens.
    /// - `bool` - Whether the segment is currently active.
    ///
    /// # Returns
    ///
    /// - `Option<PaintStyle>` - Accent hover surface for inactive segments, `None` for the active segment.
    #[must_use]
    pub fn segment_hover_paint(tokens: ThemeTokens, active: bool) -> Option<PaintStyle> {
        if active {
            return None;
        }
        let palette: ThemePalette = tokens.get_palette();
        let geometry: ThemeGeometry = tokens.get_geometry();
        let segment_radius: f32 = concentric_radius(geometry.get_radius_lg(), CONTROL_INSET);
        let surface: SurfaceColors =
            palette.interaction_colors(InteractionRole::SegmentedPill, false, true, false);
        let mut hover_paint: PaintStyle = PaintStyle::default();
        let _: &mut PaintStyle = hover_paint
            .set_background(Some(surface.get_bg()))
            .set_radius(CornerRadius::all(segment_radius))
            .set_cursor(CursorIcon::Pointer);
        Some(hover_paint)
    }
}
