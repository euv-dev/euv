use super::*;

/// Component rendering implementation for [`EuvLabel`].
impl EuvLabel {
    /// Renders `EuvLabel` into the ambient framework-managed `Context`.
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
        let theme_palette: ThemePalette = tok.get_palette();
        let bg_surface: SurfaceColors = theme_palette.surface(SurfaceRole::Background);
        let required: bool = self.get_required();
        let Self { text, .. } = self;
        let parts: &EuvPartStyles = self.get_parts();
        let row_nineteenth_style: Style = parts.apply_root(
            style! {
                Flex::AlignItems(AlignItems::Center)
                Space::Gap(Length::Number(SPACE_XS))
            },
            self.get_style(),
        );
        let text_tenth_style: Style = parts.apply(
            EuvUiPart::Label,
            parts.apply(
                EuvUiPart::Text,
                style! {
                    Flex::Shrink(FlexFactor::One)
                    Width::Min(Length::Number(0.0))
                    Text::Size(Length::Number(13.0))
                    Text::Weight(FontWeight::Medium)
                    Text::Color(bg_surface.get_fg())
                },
            ),
        );
        let text_eleventh_style: Style = parts.apply(
            EuvUiPart::Indicator,
            style! {
                Flex::Shrink(FlexFactor::None)
                Text::Size(Length::Number(13.0))
                Text::Weight(FontWeight::Bold)
                Text::Color(theme_palette.get_destructive())
            },
        );
        view! {
            row {
                style: row_nineteenth_style
                text {
                    style: text_tenth_style
                    { text.clone() }
                }
                if required {
                    text {
                        style: text_eleventh_style
                        { STAR_FILLED }
                    }
                }
            }
        }
    }
}

/// Builder methods for `EuvForm`.
impl EuvForm {
    /// Appends a mounted field node to the form.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source form.
    /// - `NodeId` - Field node handle.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated form.
    #[must_use]
    pub fn field(mut self, node: NodeId) -> Self {
        self.get_mut_fields().push(node);
        self
    }
}

/// Component rendering implementation for [`EuvForm`].
impl EuvForm {
    /// Renders `EuvForm` into the ambient framework-managed `Context`.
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
        let Self { fields, .. } = self;
        let column_eighth_style: Style = self.get_parts().apply_root(
            style! {
                Width::Size(Length::Percent(100.0))
                Space::Gap(Length::Number(SPACE_MD))
            },
            self.get_style(),
        );
        let root: NodeId = view! {
            column {
                style: column_eighth_style
            }
        };
        if !fields.is_empty() {
            ctx.append_many(root, fields.as_slice());
        }
        root
    }
}

/// Fluent configuration builders for `EuvTextarea`.
impl EuvTextarea {
    /// Attaches an inline trailing action node inside the right side of the textarea box.
    ///
    /// # Arguments
    ///
    /// - `NodeId` - Mounted trailing action node placed to the right of the editable text area.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated textarea descriptor.
    #[must_use]
    pub fn trailing(mut self, node: NodeId) -> Self {
        let _: &mut Self = self.set_trailing(Some(node));
        self
    }

    /// Appends one inline trailing action node to the textarea's right-side action slot.
    ///
    /// # Arguments
    ///
    /// - `NodeId` - Mounted trailing action node placed to the right of the editable text area.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated textarea descriptor.
    #[must_use]
    pub fn trailing_action(mut self, node: NodeId) -> Self {
        self.get_mut_trailing_actions().push(node);
        self
    }

    /// Replaces the textarea's right-side inline action slot with an ordered list of mounted action nodes.
    ///
    /// # Arguments
    ///
    /// - `Vec<NodeId>` - Ordered trailing action nodes rendered on the right side of the editable text area.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated textarea descriptor.
    #[must_use]
    pub fn trailing_actions(mut self, nodes: Vec<NodeId>) -> Self {
        let _: &mut Self = self.set_trailing_actions(nodes);
        self
    }
}

/// Component rendering implementation for [`EuvTextarea`].
impl EuvTextarea {
    /// Renders `EuvTextarea` into the ambient framework-managed `Context`.
    ///
    /// # Returns
    ///
    /// - `NodeId` - Mounted root scene node handle.
    pub fn render(&self) -> NodeId {
        let mut ctx: Context = Context::current();
        let base_tokens: ThemeTokens = self.get_tokens();
        let tok: ThemeTokens = live_tokens_untracked(base_tokens);
        let theme_palette: ThemePalette = tok.get_palette();
        let geometry: ThemeGeometry = tok.get_geometry();
        let card_surface: SurfaceColors = theme_palette.surface(SurfaceRole::Card);
        let sig: Signal<String> = self.get_value();
        let initial: String = sig.get_untracked();
        let caret: usize = initial.len();
        let trailing_opt: Option<NodeId> = self.get_trailing();
        let trailing_nodes: Vec<NodeId> =
            collect_trailing_action_nodes(trailing_opt, self.get_trailing_actions().as_slice());
        let has_trailing: bool = !trailing_nodes.is_empty();
        let Self { placeholder, .. } = self;
        let placeholder_owned: String = placeholder.clone();
        let a11y_label: String = placeholder_owned.clone();
        let on_change_cb = move |ui_event: &Event| {
            if let EventKind::Change(val) = ui_event.get_kind() {
                let _: bool = sig.set_if_changed(val.clone());
            }
        };
        let parts: &EuvPartStyles = self.get_parts();
        let root_ov: Option<Style> = parts.root_override(self.get_style());
        let input_ov: Option<Style> = parts.get(EuvUiPart::Input);
        let combined_single_ov: Option<Style> = EuvPartStyles::combine_optional(input_ov, root_ov);
        let input_st: Style = style! {
            Width::Size(Length::Percent(100.0))
            Width::Min(Length::Number(0.0))
            Height::Size(Length::Number(96.0))
            Space::Padding(Edges::symmetric(SPACE_SM, SPACE_MD))
            Paint::Background(card_surface.get_bg())
            Paint::Border(Border::new(geometry.get_border_width(), card_surface.get_border()))
            Paint::FocusRing(Border::new(geometry.get_ring_width(), theme_palette.get_ring()))
            Paint::Radius(Length::Number(geometry.get_radius_md()))
            Layout::Overflow(Overflow::Scroll)
            Text::Color(card_surface.get_fg())
            Text::Size(Length::Number(geometry.get_font_body()))
            Text::LineHeight(LineHeight::Number(1.45))
        }
        .with_overrides(combined_single_ov);
        if !has_trailing {
            let node: NodeId = view! {
                input {
                    value: initial.clone()
                    placeholder: placeholder_owned
                    caret: caret
                    multiline: true
                    style: input_st
                    role: A11yRole::TextInput
                    a11y_label: a11y_label.clone()
                    a11y_value: initial
                    on_change: on_change_cb
                }
            };
            attach_input_context_menu(node, base_tokens);
            let handle: SceneHandle = ctx.get_scene().clone();
            let prev_key: Cell<ThemeKey> = Cell::new(tok.key());
            let (scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
                Effect::new(move || {
                    let next_val: String = sig.get();
                    let live_tok: ThemeTokens = use_live_tokens(base_tokens);
                    let theme_changed: bool = prev_key.replace(live_tok.key()) != live_tok.key();
                    handle.with_write(
                        |tree: &mut SceneTree| {
                            let mut changed: bool = false;
                            let mut text_changed: bool = false;
                            if let Some(item_count) = tree.get_node_mut(node) {
                                if let NodeKind::Input(input_state) = item_count.get_mut_kind()
                                    && input_state.get_value() != &next_val
                                {
                                    let _: &mut InputNodeState =
                                        input_state.set_value(next_val.clone());
                                    changed = true;
                                    text_changed = true;
                                }
                                if theme_changed {
                                    let live_palette: ThemePalette = live_tok.get_palette();
                                    let live_geo: ThemeGeometry = live_tok.get_geometry();
                                    let surf: SurfaceColors =
                                        live_palette.surface(SurfaceRole::Card);
                                    let computed_style: &mut Style = item_count.get_mut_style();
                                    let _: &mut TextStyle =
                                        computed_style.get_mut_text().set_color(surf.get_fg());
                                    let _: &mut PaintStyle = computed_style
                                        .get_mut_paint()
                                        .set_background(Some(surf.get_bg()))
                                        .set_border(Border::new(
                                            live_geo.get_border_width(),
                                            surf.get_border(),
                                        ))
                                        .set_focus_ring(Some(Border::new(
                                            live_geo.get_ring_width(),
                                            live_palette.get_ring(),
                                        )));
                                    EuvPartStyles::reapply_visual_overrides(
                                        computed_style,
                                        combined_single_ov,
                                    );
                                    changed = true;
                                }
                                if let Some(a11y) = item_count.get_mut_a11y().as_mut() {
                                    let _: &mut A11yProps = a11y.set_value(next_val);
                                } else {
                                    let mut next_a11y: A11yProps =
                                        A11yProps::new(A11yRole::TextInput, a11y_label.clone());
                                    let _: &mut A11yProps = next_a11y.set_value(next_val);
                                    let _: &mut SceneNode = item_count.set_a11y(Some(next_a11y));
                                }
                            }
                            if changed {
                                let dirty_mask: u16 = if text_changed {
                                    (DIRTY_LAYOUT | DIRTY_TEXT) | DIRTY_PAINT
                                } else {
                                    DIRTY_PAINT
                                };
                                tree.mark_dirty(node, dirty_mask);
                            }
                        },
                        (),
                    );
                })
            });
            ctx.get_scene().with_write(
                |tree: &mut SceneTree| {
                    mark_theme_owned(tree, &[node]);
                    tree.attach_scope(node, scope);
                },
                (),
            );
            return node;
        }
        let default_outer_r: f32 = geometry.get_radius_md().max(0.0);
        let raw_outer_r: f32 = input_st.get_paint().get_radius().get_top_left();
        let outer_radius: f32 = if raw_outer_r.is_finite() && raw_outer_r >= 0.0 {
            raw_outer_r
        } else {
            default_outer_r
        };
        let custom_outer_r: Option<f32> = if (outer_radius - default_outer_r).abs() > 0.01 {
            Some(outer_radius)
        } else {
            None
        };
        let mut wrapper_style: Style = input_st;
        let _: &mut LayoutStyle = wrapper_style
            .get_mut_layout()
            .set_flex_direction(FlexDirection::Row)
            .set_flex_wrap(FlexWrap::NoWrap)
            .set_align_items(AlignItems::Stretch)
            .set_min_width(Length::Number(0.0))
            .set_padding(Edges::all(0.0))
            .set_overflow(Overflow::Hidden);
        let _: &mut PaintStyle = wrapper_style.get_mut_paint().set_focus_ring(None);
        let mut inner_style: Style = Style::default();
        let _: &mut LayoutStyle = inner_style
            .get_mut_layout()
            .set_flex_grow(1.0)
            .set_flex_shrink(1.0)
            .set_flex_basis(Length::Number(0.0))
            .set_min_width(Length::Number(0.0))
            .set_height(Length::Percent(100.0))
            .set_padding(Edges::new(SPACE_SM, SPACE_SM, SPACE_SM, SPACE_MD))
            .set_overflow(Overflow::Scroll);
        let _: &mut Style = inner_style.set_text(input_st.get_text());
        let _: &mut PaintStyle = inner_style
            .get_mut_paint()
            .set_background(Some(COLOR_TRANSPARENT))
            .set_focus_ring(None);
        inner_style = inner_style.with_overrides(input_ov);
        let input_node: NodeId = view! {
            input {
                value: initial.clone()
                placeholder: placeholder_owned
                caret: caret
                multiline: true
                style: inner_style
                role: A11yRole::TextInput
                a11y_label: a11y_label.clone()
                a11y_value: initial.clone()
                on_change: on_change_cb
            }
        };
        attach_input_context_menu(input_node, base_tokens);
        let inner_btn_h: f32 = trailing_slot_button_height(geometry.get_control_md());
        let slot_node: NodeId = mount_input_trailing_slot(
            &ctx,
            trailing_nodes.as_slice(),
            inner_btn_h,
            outer_radius,
            AlignItems::End,
            Edges::new(CONTROL_INSET, CONTROL_INSET, CONTROL_INSET, 0.0),
        );
        let root_node: NodeId = view! {
            row {
                style: wrapper_style
                role: A11yRole::Group
                a11y_label: a11y_label.clone()
                a11y_value: initial
                { input_node }
                { slot_node }
            }
        };
        let focused_sig: Signal<bool> = Signal::new(false);
        ctx.on_focus(input_node, move |_: &Event| {
            let _: bool = focused_sig.set_if_changed(true);
        });
        ctx.on_blur(input_node, move |_: &Event| {
            let _: bool = focused_sig.set_if_changed(false);
        });
        let handle: SceneHandle = ctx.get_scene().clone();
        let prev_key: Cell<ThemeKey> = Cell::new(tok.key());
        let prev_focused: Cell<bool> = Cell::new(false);
        let trailing_for_theme: Vec<NodeId> = trailing_nodes;
        let (scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
            Effect::new(move || {
                let next_val: String = sig.get();
                let is_focused: bool = focused_sig.get();
                let live_tok: ThemeTokens = use_live_tokens(base_tokens);
                let theme_changed: bool = prev_key.replace(live_tok.key()) != live_tok.key();
                let focus_changed: bool = prev_focused.replace(is_focused) != is_focused;
                handle.with_write(
                    |tree: &mut SceneTree| {
                        let live_palette: ThemePalette = live_tok.get_palette();
                        let live_geo: ThemeGeometry = live_tok.get_geometry();
                        let surf: SurfaceColors = live_palette.surface(SurfaceRole::Card);
                        let mut input_changed: bool = false;
                        let mut input_text_changed: bool = false;
                        if let Some(in_node) = tree.get_node_mut(input_node) {
                            if let NodeKind::Input(input_state) = in_node.get_mut_kind()
                                && input_state.get_value() != &next_val
                            {
                                let _: &mut InputNodeState =
                                    input_state.set_value(next_val.clone());
                                input_changed = true;
                                input_text_changed = true;
                            }
                            if theme_changed {
                                let text: &mut TextStyle = in_node.get_mut_style().get_mut_text();
                                let _: &mut TextStyle = text.set_color(surf.get_fg());
                                EuvPartStyles::reapply_text_overrides(text, combined_single_ov);
                                input_changed = true;
                            }
                            if let Some(a11y) = in_node.get_mut_a11y().as_mut() {
                                let _: &mut A11yProps = a11y.set_value(next_val.clone());
                            } else {
                                let mut next_a11y: A11yProps =
                                    A11yProps::new(A11yRole::TextInput, a11y_label.clone());
                                let _: &mut A11yProps = next_a11y.set_value(next_val.clone());
                                let _: &mut SceneNode = in_node.set_a11y(Some(next_a11y));
                            }
                        }
                        if input_changed {
                            let dirty_mask: u16 = if input_text_changed {
                                (DIRTY_LAYOUT | DIRTY_TEXT) | DIRTY_PAINT
                            } else {
                                DIRTY_PAINT
                            };
                            tree.mark_dirty(input_node, dirty_mask);
                        }
                        let live_outer_r: f32 =
                            custom_outer_r.unwrap_or_else(|| live_geo.get_radius_md().max(0.0));
                        let mut root_changed: bool = false;
                        if let Some(wrap_node) = tree.get_node_mut(root_node) {
                            if theme_changed || focus_changed {
                                let border_col: Color = if is_focused {
                                    live_palette.get_ring()
                                } else {
                                    surf.get_border()
                                };
                                let paint: &mut PaintStyle =
                                    wrap_node.get_mut_style().get_mut_paint();
                                let _: &mut PaintStyle = paint
                                    .set_background(Some(surf.get_bg()))
                                    .set_radius(CornerRadius::all(live_outer_r))
                                    .set_border(Border::new(
                                        live_geo.get_border_width(),
                                        border_col,
                                    ));
                                EuvPartStyles::reapply_paint_overrides(paint, root_ov);
                                root_changed = true;
                            }
                            if let Some(a11y) = wrap_node.get_mut_a11y().as_mut() {
                                let _: &mut A11yProps = a11y.set_value(next_val);
                            }
                        }
                        if root_changed {
                            tree.mark_dirty(root_node, DIRTY_PAINT);
                        }
                        if theme_changed {
                            update_trailing_action_radii(
                                tree,
                                trailing_for_theme.as_slice(),
                                live_outer_r,
                            );
                        }
                    },
                    (),
                );
            })
        });
        ctx.get_scene().with_write(
            |tree: &mut SceneTree| {
                mark_theme_owned(tree, &[root_node, input_node]);
                tree.attach_scope(root_node, scope);
            },
            (),
        );
        root_node
    }
}

/// Fluent range and step builders for `EuvNumberInput`.
impl EuvNumberInput {
    /// Configures inclusive `[min, max]` clamp bounds fluently.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source number input.
    /// - `i64` - Inclusive minimum value.
    /// - `i64` - Inclusive maximum value.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated number input.
    #[must_use]
    pub fn range(mut self, min: i64, max: i64) -> Self {
        self.set_min(Some(min));
        self.set_max(Some(max));
        self
    }

    /// Configures the increment/decrement step size fluently.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source number input.
    /// - `i64` - Positive step delta.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated number input.
    #[must_use]
    pub fn step(mut self, step: i64) -> Self {
        self.set_step(step.max(1));
        self
    }
}

/// Component rendering implementation for [`EuvNumberInput`].
impl EuvNumberInput {
    /// Retains ASCII digits and an optional leading minus sign when `allow_negative` is `true`.
    ///
    /// # Arguments
    ///
    /// - `&str` - Raw numeric text typed or pasted by the user.
    /// - `bool` - Whether a leading `'-'` sign is permitted.
    ///
    /// # Returns
    ///
    /// - `String` - Sanitized integer draft string.
    #[must_use]
    fn sanitize_numeric(raw: &str, allow_negative: bool) -> String {
        let mut out: String = String::with_capacity(raw.len());
        for ch in raw.chars() {
            if ch.is_ascii_digit() || (allow_negative && ch == '-' && out.is_empty()) {
                out.push(ch);
            }
        }
        out
    }

    /// Writes `text` into `input_node`'s `InputNodeState` and accessibility value when it differs.
    ///
    /// # Arguments
    ///
    /// - `&WeakSceneHandle` - Weak handle to the owning scene tree.
    /// - `NodeId` - Backing `NodeKind::Input` scene node handle.
    /// - `String` - Formatted numeric string to display.
    fn sync_input_value(handle: &WeakSceneHandle, input_node: NodeId, text: String) {
        handle.with_write(
            |tree: &mut SceneTree| {
                if let Some(node) = tree.get_node_mut(input_node) {
                    let mut changed: bool = false;
                    if let NodeKind::Input(inp) = node.get_mut_kind()
                        && inp.get_value() != &text
                    {
                        inp.get_mut_value().clone_from(&text);
                        changed = true;
                    }
                    if changed {
                        if let Some(a11y) = node.get_mut_a11y().as_mut() {
                            let _: &mut A11yProps = a11y.set_value(text);
                        }
                        tree.mark_dirty(input_node, DIRTY_TEXT | DIRTY_PAINT);
                    }
                }
            },
            (),
        );
    }

    /// Renders `EuvNumberInput` into the ambient framework-managed `Context`.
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
        let tokens: ThemeTokens = live_tokens_untracked(base_tokens);
        let theme_palette: ThemePalette = tokens.get_palette();
        let geometry: ThemeGeometry = tokens.get_geometry();
        let card_surface: SurfaceColors = theme_palette.surface(SurfaceRole::Card);
        let sig: Signal<i64> = self.get_value();
        let step_v: i64 = if self.get_step() > 0 {
            self.get_step()
        } else {
            1
        };
        let Self { min, max, .. } = self;
        let raw_min: i64 = min.unwrap_or(i64::MIN / 2);
        let raw_max: i64 = max.unwrap_or(i64::MAX / 2);
        let (min_v, max_v): (i64, i64) = if raw_min <= raw_max {
            (raw_min, raw_max)
        } else {
            (raw_max, raw_min)
        };
        let allow_negative: bool = min_v < 0;
        let parts: &EuvPartStyles = self.get_parts();
        let initial_text: String = sig.get_untracked().to_string();
        let mut input_style: Style = parts.apply(
            EuvUiPart::Input,
            style! {
                Width::Size(Length::Number(72.0))
                Height::Size(Length::Number(geometry.get_control_sm()))
                Flex::Shrink(FlexFactor::None)
                Space::Padding(Edges::symmetric(0.0, SPACE_XS))
                Paint::Background(card_surface.get_bg())
                Paint::Border(Border::new(geometry.get_border_width(), card_surface.get_border()))
                Paint::Radius(Length::Number(geometry.get_radius_md()))
                Layout::Overflow(Overflow::Hidden)
                Text::Size(Length::Number(14.0))
                Text::Weight(FontWeight::Medium)
                Text::Color(card_surface.get_fg())
                Text::Align(TextAlign::Center)
            },
        );
        let _: &mut PaintStyle = input_style.get_mut_paint().set_focus_ring(Some(Border::new(
            geometry.get_ring_width(),
            theme_palette.get_ring(),
        )));
        let input_node: NodeId = view! {
            input {
                style: input_style
                value: initial_text.clone()
                placeholder: String::new()
                caret: initial_text.len()
                password: false
                multiline: false
                disabled: false
                focusable: true
                role: A11yRole::TextInput
                a11y_label: NUMBER_INPUT_A11Y_LABEL.to_string()
                a11y_value: initial_text
            }
        };
        attach_input_context_menu(input_node, base_tokens);
        let skip_effect: Rc<Cell<bool>> = Rc::new(Cell::new(false));
        let skip_change: Rc<Cell<bool>> = Rc::clone(&skip_effect);
        let handle_change: WeakSceneHandle = ctx.get_scene().downgrade();
        ctx.on_change(input_node, move |ui_event: &Event| {
            if let EventKind::Change(next_text) = ui_event.get_kind() {
                let clean: String = Self::sanitize_numeric(next_text.as_str(), allow_negative);
                if let Ok(parsed) = clean.parse::<i64>() {
                    let clamped: i64 = parsed.clamp(min_v, max_v);
                    skip_change.set(true);
                    let _: bool = sig.set_if_changed(clamped);
                    skip_change.set(false);
                }
                if clean != *next_text {
                    Self::sync_input_value(&handle_change, input_node, clean);
                }
            }
        });
        let handle_blur: WeakSceneHandle = ctx.get_scene().downgrade();
        ctx.on_blur(input_node, move |_: &Event| {
            Self::sync_input_value(&handle_blur, input_node, sig.get_untracked().to_string());
        });
        let handle_key: WeakSceneHandle = ctx.get_scene().downgrade();
        ctx.on_key(input_node, move |ui_event: &Event| {
            let EventKind::KeyDown(code, _) = ui_event.get_kind() else {
                return;
            };
            match code {
                KeyCode::ArrowUp => {
                    let next: i64 = sig
                        .get_untracked()
                        .saturating_add(step_v)
                        .clamp(min_v, max_v);
                    let _: bool = sig.set(next);
                    Self::sync_input_value(&handle_key, input_node, next.to_string());
                }
                KeyCode::ArrowDown => {
                    let next: i64 = sig
                        .get_untracked()
                        .saturating_sub(step_v)
                        .clamp(min_v, max_v);
                    let _: bool = sig.set(next);
                    Self::sync_input_value(&handle_key, input_node, next.to_string());
                }
                KeyCode::Enter => {
                    Self::sync_input_value(
                        &handle_key,
                        input_node,
                        sig.get_untracked().to_string(),
                    );
                }
                _ => {}
            }
        });
        let handle_dec: WeakSceneHandle = ctx.get_scene().downgrade();
        let on_dec = move |_: &Event| {
            if let Some(cur) = sig.try_get_untracked() {
                let next: i64 = cur.saturating_sub(step_v).clamp(min_v, max_v);
                let _: bool = sig.set(next);
                Self::sync_input_value(&handle_dec, input_node, next.to_string());
            }
        };
        let handle_inc: WeakSceneHandle = ctx.get_scene().downgrade();
        let on_inc = move |_: &Event| {
            if let Some(cur) = sig.try_get_untracked() {
                let next: i64 = cur.saturating_add(step_v).clamp(min_v, max_v);
                let _: bool = sig.set(next);
                Self::sync_input_value(&handle_inc, input_node, next.to_string());
            }
        };
        let row_seventeenth_style: Style = parts.apply_root(
            style! {
                Flex::Wrap(FlexWrap::NoWrap)
                Flex::AlignItems(AlignItems::Center)
                Space::Gap(Length::Number(SPACE_SM))
            },
            self.get_style(),
        );
        let root: NodeId = view! {
            row {
                style: row_seventeenth_style
                EuvButton {
                    label: STEP_MINUS.to_string()
                    tokens: tokens
                    outline()
                    small()
                    on_click: on_dec
                }
                { input_node }
                EuvButton {
                    label: STEP_PLUS.to_string()
                    tokens: tokens
                    outline()
                    small()
                    on_click: on_inc
                }
            }
        };
        let handle_fx: WeakSceneHandle = ctx.get_scene().downgrade();
        let (scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
            Effect::new(move || {
                let cur: i64 = sig.get();
                if !skip_effect.get() {
                    Self::sync_input_value(&handle_fx, input_node, cur.to_string());
                }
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

/// State-dependent palette helpers for `EuvRadioGroup`.
impl EuvRadioGroup {
    /// Resolves `(ring_bg, ring_border, dot_bg)` colors for the given active radio state.
    ///
    /// # Arguments
    ///
    /// - `ThemePalette` - Live theme palette.
    /// - `bool` - Whether this radio option is selected.
    ///
    /// # Returns
    ///
    /// - `(Color, Color, Color)` - Ring background, ring border, and center dot fill colors.
    #[must_use]
    pub fn state_colors(palette: ThemePalette, active: bool) -> (Color, Color, Color) {
        if active {
            let color_value: SurfaceColors = palette.surface(SurfaceRole::Primary);
            (
                color_value.get_bg(),
                color_value.get_border(),
                color_value.get_fg(),
            )
        } else {
            let tint_color: SurfaceColors = palette.surface(SurfaceRole::Card);
            (tint_color.get_bg(), palette.get_border(), COLOR_TRANSPARENT)
        }
    }
}

/// Component rendering implementation for [`EuvRadioGroup`].
impl EuvRadioGroup {
    /// Renders `EuvRadioGroup` into the ambient framework-managed `Context`.
    ///
    /// Both the outer radio ring and inner selection dot use `RADIUS_PILL`, and their state-dependent colors are
    /// owned by a reactive `Effect` tracking both `selected` and the live ambient theme.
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
        let geometry: ThemeGeometry = init_tok.get_geometry();
        let bg_surface: SurfaceColors = theme_palette.surface(SurfaceRole::Background);
        let selected: Signal<usize> = self.get_selected();
        let Self { options, .. } = self;
        let parts: &EuvPartStyles = self.get_parts();
        let item_ov: Option<Style> = parts.get(EuvUiPart::Item);
        let active_item_ov: Option<Style> = parts.get(EuvUiPart::ActiveItem);
        let ring_ov: Option<Style> = parts.get(EuvUiPart::Indicator);
        let dot_ov: Option<Style> = parts.get(EuvUiPart::Fill);
        let label_ov: Option<Style> = EuvPartStyles::combine_optional(
            parts.get(EuvUiPart::Text),
            parts.get(EuvUiPart::Label),
        );
        let init_sel: usize = selected.get_untracked();
        let mut ring_nodes: Vec<NodeId> = Vec::with_capacity(options.len());
        let mut dot_nodes: Vec<NodeId> = Vec::with_capacity(options.len());
        let mut row_nodes: Vec<NodeId> = Vec::with_capacity(options.len());
        let option_labels: Vec<String> = options.clone();
        for (idx, opt) in options.iter().enumerate() {
            let active: bool = init_sel == idx;
            let (ring_bg, ring_border, dot_bg): (Color, Color, Color) =
                Self::state_colors(theme_palette, active);
            let mut ring: NodeId = NodeId::default();
            let mut dot: NodeId = NodeId::default();
            let on_pick = move |_: &Event| {
                let _: bool = selected.set_if_changed(idx);
            };
            let init_item_ov: Option<Style> = if active {
                EuvPartStyles::combine_optional(item_ov, active_item_ov)
            } else {
                item_ov
            };
            let row_fifteenth_style: Style = style! {
                Flex::AlignItems(AlignItems::Center)
                Space::Padding(Edges::symmetric(SPACE_XS, SPACE_SM))
                Paint::Radius(Length::Number(geometry.get_radius_sm()))
                Space::Gap(Length::Number(SPACE_SM))
                Interact::Cursor(CursorIcon::Pointer)
            }
            .with_overrides(init_item_ov);
            let row_sixteenth_style: Style = style! {
                Width::Size(Length::Number(RADIO_RING_SIZE))
                Height::Size(Length::Number(RADIO_RING_SIZE))
                Flex::Shrink(FlexFactor::None)
                Flex::JustifyContent(JustifyContent::Center)
                Flex::AlignItems(AlignItems::Center)
                Paint::Radius(Length::Number(RADIUS_PILL))
                Layout::Overflow(Overflow::Hidden)
                Paint::Border(Border::new(RADIO_RING_BORDER_WIDTH, ring_border))
                Paint::Background(ring_bg)
            }
            .with_overrides(ring_ov);
            let view_tertiary_style: Style = style! {
                Width::Size(Length::Number(RADIO_DOT_SIZE))
                Height::Size(Length::Number(RADIO_DOT_SIZE))
                Paint::Radius(Length::Number(RADIUS_PILL))
                Paint::Background(dot_bg)
            }
            .with_overrides(dot_ov);
            let text_eighth_style: Style = style! {
                Flex::Grow(FlexFactor::One)
                Flex::Shrink(FlexFactor::One)
                Width::Min(Length::Number(0.0))
                Text::Size(Length::Number(14.0))
                Text::Color(bg_surface.get_fg())
            }
            .with_overrides(label_ov);
            let item: NodeId = view! {
                row {
                    style: row_fifteenth_style
                    on_click: on_pick
                    row {
                        node_ref: ring
                        style: row_sixteenth_style
                        view {
                            node_ref: dot
                            style: view_tertiary_style
                        }
                    }
                    text {
                        style: text_eighth_style
                        { opt.clone() }
                    }
                }
            };
            ring_nodes.push(ring);
            dot_nodes.push(dot);
            row_nodes.push(item);
        }
        let column_seventh_style: Style = parts.apply_root(
            style! {
                Space::Gap(Length::Number(SPACE_SM))
            },
            self.get_style(),
        );
        let root: NodeId = view! {
            column {
                style: column_seventh_style
            }
        };
        if !row_nodes.is_empty() {
            ctx.append_many(root, row_nodes.as_slice());
        }
        let mut owned_nodes: Vec<NodeId> =
            Vec::with_capacity(row_nodes.len() + ring_nodes.len() + dot_nodes.len());
        owned_nodes.extend(row_nodes.iter().copied());
        owned_nodes.extend(ring_nodes.iter().copied());
        owned_nodes.extend(dot_nodes.iter().copied());
        let init_rows: Vec<NodeId> = row_nodes.clone();
        let init_labels: Vec<String> = option_labels.clone();
        let init_hover_bg: Color = theme_palette
            .interaction_colors(InteractionRole::GhostSurface, false, true, false)
            .get_bg();
        let handle: SceneHandle = ctx.get_scene().clone();
        let prev_state: Cell<(usize, ThemeKey)> = Cell::new((init_sel, init_tok.key()));
        let (scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
            Effect::new(move || {
                let next_sel: usize = selected.get();
                let tok: ThemeTokens = use_live_tokens(base_tokens);
                let (old_sel, old_key): (usize, ThemeKey) =
                    prev_state.replace((next_sel, tok.key()));
                if old_sel == next_sel && old_key == tok.key() {
                    return;
                }
                let live_p: ThemePalette = tok.get_palette();
                let theme_changed: bool = old_key != tok.key();
                let live_hover_bg: Color = live_p
                    .interaction_colors(InteractionRole::GhostSurface, false, true, false)
                    .get_bg();
                handle.with_write(
                    |tree: &mut SceneTree| {
                        for (idx, (&ring_id, &dot_id)) in
                            ring_nodes.iter().zip(dot_nodes.iter()).enumerate()
                        {
                            let is_active: bool = idx == next_sel;
                            let (ring_bg, ring_border, dot_bg): (Color, Color, Color) =
                                Self::state_colors(live_p, is_active);
                            if let Some(item_count) = tree.get_node_mut(ring_id) {
                                let paint: &mut PaintStyle =
                                    item_count.get_mut_style().get_mut_paint();
                                let _: &mut PaintStyle = paint
                                    .set_background(Some(ring_bg))
                                    .set_border(Border::new(RADIO_RING_BORDER_WIDTH, ring_border));
                                EuvPartStyles::reapply_paint_overrides(paint, ring_ov);
                                tree.mark_dirty(ring_id, DIRTY_PAINT);
                            }
                            if let Some(node_entry) = tree.get_node_mut(dot_id) {
                                let paint: &mut PaintStyle =
                                    node_entry.get_mut_style().get_mut_paint();
                                let _: &mut PaintStyle = paint.set_background(Some(dot_bg));
                                EuvPartStyles::reapply_paint_overrides(paint, dot_ov);
                                tree.mark_dirty(dot_id, DIRTY_PAINT);
                            }
                            if let Some(&row_id) = row_nodes.get(idx)
                                && let Some(normal_vec) = tree.get_node_mut(row_id)
                            {
                                if theme_changed {
                                    let mut hover_paint: PaintStyle =
                                        normal_vec.style_ref().get_paint();
                                    let _: &mut PaintStyle =
                                        hover_paint.set_background(Some(live_hover_bg));
                                    let _: &mut SceneNode =
                                        normal_vec.set_hover_style(Some(hover_paint));
                                }
                                if let Some(a11y) = normal_vec.get_mut_a11y().as_mut() {
                                    let _: &mut A11yProps = a11y.set_checked(Some(is_active));
                                } else if let Some(label_text) = option_labels.get(idx) {
                                    let mut a11y: A11yProps =
                                        A11yProps::new(A11yRole::Checkbox, label_text.clone());
                                    let _: &mut A11yProps = a11y.set_checked(Some(is_active));
                                    let _: &mut SceneNode = normal_vec.set_a11y(Some(a11y));
                                }
                            }
                        }
                    },
                    (),
                );
            })
        });
        ctx.get_scene().with_write(
            |tree: &mut SceneTree| {
                for (idx, &row_id) in init_rows.iter().enumerate() {
                    if let Some(total_len) = tree.get_node_mut(row_id) {
                        let mut hover_paint: PaintStyle = total_len.style_ref().get_paint();
                        let _: &mut PaintStyle = hover_paint.set_background(Some(init_hover_bg));
                        let _: &mut SceneNode = total_len.set_hover_style(Some(hover_paint));
                        if let Some(caption_label) = init_labels.get(idx) {
                            let mut a11y: A11yProps =
                                A11yProps::new(A11yRole::Checkbox, caption_label.clone());
                            let _: &mut A11yProps = a11y.set_checked(Some(idx == init_sel));
                            let _: &mut SceneNode = total_len.set_a11y(Some(a11y));
                        }
                    }
                }
                mark_theme_owned(tree, owned_nodes.as_slice());
                tree.attach_scope(root, scope);
            },
            (),
        );
        root
    }
}

/// Palette helpers for `EuvSlider`.
impl EuvSlider {
    /// Resolves `(track_color, fill_color, thumb_fill, thumb_ring)` colors from `palette` with guaranteed thumb
    /// ring-to-center contrast across all 34 themes (including Monochrome).
    ///
    /// # Arguments
    ///
    /// - `ThemePalette` - Live theme palette.
    ///
    /// # Returns
    ///
    /// - `(Color, Color, Color, Color)` - Track, fill, thumb center fill, and thumb ring colors.
    #[must_use]
    pub fn palette_colors(palette: ThemePalette) -> (Color, Color, Color, Color) {
        let track_color: Color = palette.get_switch_track_off();
        let primary_surface: SurfaceColors = palette.surface(SurfaceRole::Primary);
        let fill_color: Color = primary_surface.get_bg();
        let thumb_ring: Color = primary_surface.get_bg();
        let thumb_fill: Color = primary_surface.get_fg();
        (track_color, fill_color, thumb_fill, thumb_ring)
    }
}

/// Component rendering implementation for [`EuvSlider`].
impl EuvSlider {
    /// Renders `EuvSlider` into the ambient framework-managed `Context`.
    ///
    /// Reads live theme tokens inside the canvas painter, draws crisp pill end caps with zero track-under-fill
    /// overlap or AA fringe (including 1-2% fill), and renders a circular `RADIUS_PILL` thumb with a contrast-safe
    /// ring across all 34 themes.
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
        let value: Signal<f32> = self.get_value();
        let raw_min: f32 = if self.get_min().is_finite() {
            self.get_min()
        } else {
            0.0
        };
        let raw_max: f32 = if self.get_max().is_finite() {
            self.get_max()
        } else {
            100.0
        };
        let (min_v, max_v): (f32, f32) = if raw_min <= raw_max {
            (raw_min, raw_max)
        } else {
            (raw_max, raw_min)
        };
        let span: f32 = (max_v - min_v).max(0.001);
        let init_val: f32 = value.get_untracked();
        let parts: &EuvPartStyles = self.get_parts();
        let track_ov: Option<Style> = parts.get(EuvUiPart::Track);
        let fill_ov: Option<Style> = parts.get(EuvUiPart::Fill);
        let thumb_ov: Option<Style> = parts.get(EuvUiPart::Thumb);
        let label_ov: Option<Style> = EuvPartStyles::combine_optional(
            parts.get(EuvUiPart::Text),
            parts.get(EuvUiPart::Label),
        );
        let custom_track_col: Option<Color> =
            track_ov.and_then(|st: Style| st.get_paint().background_color());
        let custom_fill_col: Option<Color> =
            fill_ov.and_then(|st: Style| st.get_paint().background_color());
        let custom_thumb_fill: Option<Color> =
            thumb_ov.and_then(|st: Style| st.get_paint().background_color());
        let custom_thumb_border: Option<Border> = thumb_ov
            .map(|st: Style| st.get_paint().get_border())
            .filter(|b: &Border| *b != Border::default());
        let mut track: NodeId = NodeId::default();
        let paint_slider = move |bounds: Rect, display_list: &mut DisplayList| {
            let live_p: ThemePalette = live_tokens_untracked(base_tokens).get_palette();
            let (def_track, def_fill, def_thumb_fill, def_thumb_ring): (
                Color,
                Color,
                Color,
                Color,
            ) = Self::palette_colors(live_p);
            let track_color: Color = custom_track_col.unwrap_or(def_track);
            let fill_color: Color = custom_fill_col.unwrap_or(def_fill);
            let thumb_fill: Color = custom_thumb_fill.unwrap_or(def_thumb_fill);
            let thumb_border: Border =
                custom_thumb_border.unwrap_or(Border::new(SLIDER_THUMB_RING_WIDTH, def_thumb_ring));
            let pct: f32 = ((value.get_untracked() - min_v) / span).clamp(0.0, 1.0);
            let track_h: f32 = SLIDER_TRACK_HEIGHT;
            let track_y: f32 = bounds.get_y() + (bounds.get_height() - track_h) * 0.5;
            let pad_x: f32 = SLIDER_THUMB_RADIUS;
            let track_w: f32 = (bounds.get_width() - pad_x * 2.0).max(8.0);
            let track_x: f32 = bounds.get_x() + pad_x;
            let track_rect: Rect = Rect::new(track_x, track_y, track_w, track_h);
            let pill_radius: CornerRadius = CornerRadius::all(RADIUS_PILL);
            let fill_w: f32 = (track_w * pct).clamp(0.0, track_w);
            let thumb_cx: f32 = track_x + fill_w;
            let thumb_cy: f32 = bounds.get_y() + bounds.get_height() * 0.5;
            if pct <= SLIDER_PCT_EPS {
                display_list.push(DrawCommand::FillRoundedRect {
                    rect: track_rect,
                    color: track_color,
                    radius: pill_radius,
                    border: Border::default(),
                });
            } else if pct >= 1.0 - SLIDER_PCT_EPS {
                display_list.push(DrawCommand::FillRoundedRect {
                    rect: track_rect,
                    color: fill_color,
                    radius: pill_radius,
                    border: Border::default(),
                });
            } else {
                let split_x: f32 = thumb_cx.clamp(track_x, track_rect.right());
                let left_w: f32 = (split_x - track_x).max(0.0);
                let right_w: f32 = (track_rect.right() - split_x).max(0.0);
                display_list.push(DrawCommand::PushRoundedClip {
                    rect: track_rect,
                    radius: pill_radius,
                });
                if left_w > 0.0 {
                    display_list.push(DrawCommand::FillRoundedRect {
                        rect: Rect::new(track_x, track_y, left_w, track_h),
                        color: fill_color,
                        radius: CornerRadius::all(0.0),
                        border: Border::default(),
                    });
                }
                if right_w > 0.0 {
                    display_list.push(DrawCommand::FillRoundedRect {
                        rect: Rect::new(split_x, track_y, right_w, track_h),
                        color: track_color,
                        radius: CornerRadius::all(0.0),
                        border: Border::default(),
                    });
                }
                display_list.push(DrawCommand::PopClip);
            }
            let thumb_d: f32 = SLIDER_THUMB_RADIUS * 2.0;
            display_list.push(DrawCommand::FillRoundedRect {
                rect: Rect::new(
                    thumb_cx - SLIDER_THUMB_RADIUS,
                    thumb_cy - SLIDER_THUMB_RADIUS,
                    thumb_d,
                    thumb_d,
                ),
                color: thumb_fill,
                radius: pill_radius,
                border: thumb_border,
            });
        };
        let value_text = move || -> String { format!("{:.1}", value.get()) };
        let row_thirteenth_style: Style = parts.apply_root(
            style! {
                Width::Size(Length::Percent(100.0))
                Height::Size(Length::Number(40.0))
                Flex::AlignItems(AlignItems::Center)
                Space::Gap(Length::Number(SPACE_SM))
                Interact::StopEvent(Toggle::On)
            },
            self.get_style(),
        );
        let canvas_tertiary_style: Style = style! {
            Flex::Grow(FlexFactor::One)
            Height::Size(Length::Number(40.0))
            Interact::StopEvent(Toggle::On)
            Interact::Cursor(CursorIcon::Pointer)
        };
        let row_fourteenth_style: Style = style! {
            Width::Size(Length::Number(40.0))
            Flex::JustifyContent(JustifyContent::End)
            Flex::AlignItems(AlignItems::Center)
        };
        let text_seventh_style: Style = style! {
            Text::Size(Length::Number(12.0))
            Text::Weight(FontWeight::Medium)
            Text::Color(theme_palette.get_muted_foreground())
        }
        .with_overrides(label_ov);
        let row: NodeId = view! {
            row {
                style: row_thirteenth_style
                canvas {
                    node_ref: track
                    style: canvas_tertiary_style
                    painter: paint_slider
                }
                row {
                    style: row_fourteenth_style
                    text {
                        style: text_seventh_style
                        { value_text }
                    }
                }
            }
        };
        let dragging: Rc<Cell<bool>> = Rc::new(Cell::new(false));
        let scene_down: WeakSceneHandle = ctx.get_scene().downgrade();
        let drag_down: Rc<Cell<bool>> = dragging.clone();
        ctx.on_pointer_down(track, move |ui_event: &Event| {
            drag_down.set(true);
            if let EventKind::PointerDown(pos) = ui_event.get_kind()
                && let Some(bounds) = scene_down.node_screen_bounds(track)
            {
                let pad_x: f32 = SLIDER_THUMB_RADIUS;
                let track_w: f32 = (bounds.get_width() - pad_x * 2.0).max(1.0);
                let frac: f32 =
                    ((pos.get_x() - (bounds.get_x() + pad_x)) / track_w).clamp(0.0, 1.0);
                let next: f32 = (min_v + frac * span).clamp(min_v, max_v);
                let _: bool = value.set_if_changed(next);
            }
        });
        let scene_move: WeakSceneHandle = ctx.get_scene().downgrade();
        let drag_move: Rc<Cell<bool>> = dragging.clone();
        ctx.on_pointer_move(track, move |interaction_event: &Event| {
            if !drag_move.get() {
                return;
            }
            if let EventKind::PointerMove(pos) = interaction_event.get_kind()
                && let Some(bounds) = scene_move.node_screen_bounds(track)
            {
                let pad_x: f32 = SLIDER_THUMB_RADIUS;
                let track_w: f32 = (bounds.get_width() - pad_x * 2.0).max(1.0);
                let frac: f32 =
                    ((pos.get_x() - (bounds.get_x() + pad_x)) / track_w).clamp(0.0, 1.0);
                let next: f32 = (min_v + frac * span).clamp(min_v, max_v);
                let _: bool = value.set_if_changed(next);
            }
        });
        let drag_up: Rc<Cell<bool>> = dragging.clone();
        ctx.on_pointer_up(track, move |_: &Event| {
            drag_up.set(false);
        });
        let drag_cancel: Rc<Cell<bool>> = dragging.clone();
        ctx.on_pointer_cancel(track, move |_: &Event| {
            drag_cancel.set(false);
        });
        let drag_state: Rc<Cell<bool>> = dragging.clone();
        let app_state_sig: Signal<AppState> = ctx.get_app_state();
        let scene_watch: SceneHandle = ctx.get_scene().clone();
        let prev_state: Cell<(f32, ThemeKey)> = Cell::new((init_val, init_tok.key()));
        let (scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
            let _: Effect = Effect::new(move || {
                if app_state_sig.get() != AppState::Active {
                    drag_state.set(false);
                }
            });
            Effect::new(move || {
                let next_val: f32 = value.get();
                let tok: ThemeTokens = use_live_tokens(base_tokens);
                let (old_val, old_key): (f32, ThemeKey) = prev_state.replace((next_val, tok.key()));
                if old_val.to_bits() == next_val.to_bits() && old_key == tok.key() {
                    return;
                }
                scene_watch.with_write(
                    |tree: &mut SceneTree| {
                        if let Some(item_count) = tree.get_node_mut(track)
                            && let Some(a11y) = item_count.get_mut_a11y().as_mut()
                        {
                            let _: &mut A11yProps = a11y.set_value(format!("{next_val:.1}"));
                        }
                        tree.mark_dirty(track, DIRTY_PAINT);
                    },
                    (),
                );
            })
        });
        ctx.get_scene().with_write(
            |tree: &mut SceneTree| {
                if let Some(node_entry) = tree.get_node_mut(track) {
                    let mut a11y: A11yProps =
                        A11yProps::new(A11yRole::Slider, SLIDER_A11Y_LABEL.to_string());
                    let _: &mut A11yProps = a11y.set_value(format!("{init_val:.1}"));
                    let _: &mut SceneNode = node_entry.set_a11y(Some(a11y));
                }
                mark_theme_owned(tree, &[track]);
                tree.attach_scope(track, scope);
            },
            (),
        );
        row
    }
}

/// State-dependent palette helpers for `EuvSelect`.
impl EuvSelect {
    /// Resolves contrast-safe `(row_bg, text_fg)` colors for a dropdown option row.
    ///
    /// # Arguments
    ///
    /// - `ThemePalette` - Live theme palette.
    /// - `bool` - Whether the option is currently selected.
    /// - `bool` - Whether the pointer hovers this option.
    ///
    /// # Returns
    ///
    /// - `(Color, Color)` - Option row background and paired foreground text color.
    #[must_use]
    pub fn option_colors(palette: ThemePalette, selected: bool, hovered: bool) -> (Color, Color) {
        let surface: SurfaceColors =
            palette.interaction_colors(InteractionRole::OptionItem, selected, hovered, false);
        (surface.get_bg(), surface.get_fg())
    }
}

/// Component rendering implementation for [`EuvSelect`].
impl EuvSelect {
    /// Renders `EuvSelect` into the ambient framework-managed `Context`.
    ///
    /// Trigger and popup menu align 1:1 in width; the menu obeys Equal-Inset + Equal-Gap (`CONTROL_INSET`) with
    /// concentric item radii, live-token chevron painting, owned selected/hovered option surfaces, and symmetric
    /// animated open/close transitions.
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
        let geometry: ThemeGeometry = init_tok.get_geometry();
        let bg_surface: SurfaceColors = theme_palette.surface(SurfaceRole::Background);
        let card_surface: SurfaceColors = theme_palette.surface(SurfaceRole::Card);
        let selected: Signal<usize> = self.get_selected();
        let open: Signal<bool> = self.get_open();
        let hovered_idx: Signal<Option<usize>> = Signal::new(None);
        let Self { options, .. } = self;
        let opts_for_label: Rc<[String]> = Rc::from(options.as_slice());
        let init_sel: usize = selected.get_untracked();
        let init_open: bool = open.get_untracked();
        let menu_radius: f32 = geometry.get_radius_lg();
        let item_radius: f32 = concentric_radius(menu_radius, CONTROL_INSET);
        let mut menu: NodeId = NodeId::default();
        let mut chevron: NodeId = NodeId::default();
        let suppress_trigger_click: Rc<Cell<bool>> = Rc::new(Cell::new(false));
        let suppress_toggle_click: Rc<Cell<bool>> = Rc::clone(&suppress_trigger_click);
        let on_toggle = move |_: &Event| {
            if suppress_toggle_click.replace(false) {
                return;
            }
            if !open.get_untracked() {
                let _: bool = hovered_idx.set_if_changed(Some(selected.get_untracked()));
            }
            let _: bool = open.set(!open.get_untracked());
        };
        let option_count: usize = options.len();
        let suppress_key_click: Rc<Cell<bool>> = Rc::clone(&suppress_trigger_click);
        let on_trigger_key = move |ui_event: &Event| {
            let EventKind::KeyDown(code, _) = ui_event.get_kind() else {
                return;
            };
            match code {
                KeyCode::ArrowDown | KeyCode::ArrowUp if option_count > 0 => {
                    let current: usize = hovered_idx
                        .get_untracked()
                        .unwrap_or(selected.get_untracked());
                    let next: usize = if *code == KeyCode::ArrowDown {
                        (current + 1) % option_count
                    } else {
                        (current + option_count - 1) % option_count
                    };
                    let _: bool = open.set_if_changed(true);
                    let _: bool = hovered_idx.set_if_changed(Some(next));
                }
                KeyCode::Enter | KeyCode::Space if open.get_untracked() => {
                    if let Some(idx) = hovered_idx.get_untracked() {
                        let _: bool = selected.set_if_changed(idx);
                        let _: bool = hovered_idx.set_if_changed(None);
                        let _: bool = open.set_if_changed(false);
                        suppress_key_click.set(true);
                    }
                }
                KeyCode::Escape | KeyCode::Back => {
                    let _: bool = open.set_if_changed(false);
                }
                _ => {}
            }
        };
        let selected_text = move || -> String {
            let idx: usize = selected.get();
            opts_for_label.get(idx).cloned().unwrap_or_default()
        };
        let paint_chevron = move |bounds: Rect, display_list: &mut DisplayList| {
            let chevron_color: Color = live_tokens_untracked(base_tokens)
                .get_palette()
                .get_muted_foreground();
            let cx: f32 = bounds.get_x() + bounds.get_width() * 0.5;
            let cy: f32 = bounds.get_y() + bounds.get_height() * 0.5;
            display_list.push(DrawCommand::Line {
                from: Point::new(cx - 4.0, cy - 2.0),
                to: Point::new(cx, cy + 2.5),
                color: chevron_color,
                width: 1.6,
            });
            display_list.push(DrawCommand::Line {
                from: Point::new(cx, cy + 2.5),
                to: Point::new(cx + 4.0, cy - 2.0),
                color: chevron_color,
                width: 1.6,
            });
        };
        let parts: &EuvPartStyles = self.get_parts();
        let trigger_ov: Option<Style> = parts.get(EuvUiPart::Trigger);
        let label_ov: Option<Style> = parts.get(EuvUiPart::Label);
        let menu_ov: Option<Style> = EuvPartStyles::combine_optional(
            parts.get(EuvUiPart::Popover),
            parts.get(EuvUiPart::Menu),
        );
        let item_ov: Option<Style> = parts.get(EuvUiPart::Item);
        let active_item_ov: Option<Style> = parts.get(EuvUiPart::ActiveItem);
        let hover_item_ov: Option<Style> = parts.get(EuvUiPart::ItemHover);
        let item_text_ov: Option<Style> = parts.get(EuvUiPart::Text);
        let mut option_rows: Vec<NodeId> = Vec::with_capacity(options.len());
        let mut option_texts: Vec<NodeId> = Vec::with_capacity(options.len());
        for (idx, opt) in options.iter().enumerate() {
            let is_sel: bool = init_sel == idx;
            let (row_bg, txt_fg): (Color, Color) =
                Self::option_colors(theme_palette, is_sel, false);
            let mut txt_id: NodeId = NodeId::default();
            let on_pick = move |_: &Event| {
                let _: bool = selected.set_if_changed(idx);
                let _: bool = open.set_if_changed(false);
            };
            let init_item_ov: Option<Style> = if is_sel {
                EuvPartStyles::combine_optional(item_ov, active_item_ov)
            } else {
                item_ov
            };
            let row_twelfth_style: Style = style! {
                Width::Size(Length::Percent(100.0))
                Height::Size(Length::Number(geometry.get_control_sm()))
                Space::Padding(Edges::symmetric(0.0, SPACE_MD))
                Flex::AlignItems(AlignItems::Center)
                Paint::Background(row_bg)
                Paint::Radius(Length::Number(item_radius))
                Layout::Overflow(Overflow::Hidden)
                Interact::Cursor(CursorIcon::Pointer)
            }
            .with_overrides(init_item_ov);
            let text_sixth_style: Style = style! {
                Width::Size(Length::Percent(100.0))
                Text::Size(Length::Number(13.0))
                Text::Weight(if is_sel { FontWeight::Medium } else { FontWeight::Normal })
                Text::Color(txt_fg)
                Text::Overflow(TextOverflow::Ellipsis)
            }
            .with_overrides(item_text_ov);
            let opt_row: NodeId = view! {
                row {
                    style: row_twelfth_style
                    role: A11yRole::ListItem
                    a11y_label: opt.clone()
                    on_click: on_pick
                    text {
                        node_ref: txt_id
                        style: text_sixth_style
                        { opt.clone() }
                    }
                }
            };
            ctx.on_hover(opt_row, move |ui_event: &Event| match ui_event.get_kind() {
                EventKind::PointerEnter => {
                    let _: bool = hovered_idx.set_if_changed(Some(idx));
                }
                EventKind::PointerLeave => {
                    let _: bool = {
                        if let Some(mut updated_value) = hovered_idx.try_get_untracked() {
                            {
                                let cur: &mut Option<usize> = &mut updated_value;
                                if *cur == Some(idx) {
                                    *cur = None;
                                }
                            }
                            hovered_idx.set(updated_value)
                        } else {
                            false
                        }
                    };
                }
                _ => {}
            });
            option_rows.push(opt_row);
            option_texts.push(txt_id);
        }
        let option_rows_for_menu: Vec<NodeId> = option_rows.clone();
        let column_fifth_style: Style = parts.apply_root(
            style! {
                Width::Size(Length::Percent(100.0))
                Space::Gap(Length::Number(SPACE_XS))
            },
            self.get_style(),
        );
        let row_eleventh_style: Style = style! {
            Width::Size(Length::Percent(100.0))
            Height::Size(Length::Number(geometry.get_control_md()))
            Space::Padding(Edges::symmetric(0.0, SPACE_MD))
            Flex::JustifyContent(JustifyContent::SpaceBetween)
            Flex::AlignItems(AlignItems::Center)
            Space::Gap(Length::Number(SPACE_SM))
            Paint::Background(bg_surface.get_bg())
            Paint::Border(Border::new(geometry.get_border_width(), bg_surface.get_border()))
            Paint::Radius(Length::Number(geometry.get_radius_md()))
            Layout::Overflow(Overflow::Hidden)
            Interact::Cursor(CursorIcon::Pointer)
            Interact::StopScroll(Toggle::On)
        }
        .with_overrides(trigger_ov);
        let text_fifth_style: Style = style! {
            Flex::Grow(FlexFactor::One)
            Flex::Shrink(FlexFactor::One)
            Width::Min(Length::Number(0.0))
            Text::Size(Length::Number(14.0))
            Text::Color(bg_surface.get_fg())
            Text::Overflow(TextOverflow::Ellipsis)
        }
        .with_overrides(label_ov);
        let canvas_secondary_style: Style = parts.apply(
            EuvUiPart::Icon,
            style! {
                Width::Size(Length::Number(12.0))
                Height::Size(Length::Number(12.0))
                Flex::Shrink(FlexFactor::None)
            },
        );
        let column_sixth_style: Style = style! {
            Layout::Display(if init_open { Display::Flex } else { Display::None })
            Interact::PointerEvents(if init_open { PointerEvents::Auto } else { PointerEvents::None })
            Flex::Direction(FlexDirection::Column)
            Layout::Position(if init_open { Position::Absolute } else { Position::Fixed })
            Space::Inset(Inset::new(Some(geometry.get_control_md() + FLOATING_PORTAL_GAP), None, None, Some(0.0)))
            Width::Size(Length::Percent(100.0))
            Space::Padding(Edges::all(CONTROL_INSET))
            Space::Gap(Length::Number(CONTROL_INSET))
            Paint::Background(card_surface.get_bg())
            Paint::Border(Border::new(geometry.get_border_width(), card_surface.get_border()))
            Paint::Radius(Length::Number(menu_radius))
            Layout::Overflow(Overflow::Scroll)
            Interact::StopEvent(Toggle::On)
            Interact::StopScroll(Toggle::On)
            Layout::ZIndex(ZIndex::Layer(Z_INDEX_FLOATING))
        }
        .with_overrides(menu_ov);
        let backdrop: NodeId =
            mount_floating_portal_backdrop(&mut ctx, open, Z_INDEX_FLOATING, init_open);
        let mut trigger_row: NodeId = NodeId::default();
        let wrapper: NodeId = view! {
            column {
                style: column_fifth_style
                row {
                    node_ref: trigger_row
                    style: row_eleventh_style
                    role: A11yRole::Button
                    a11y_label: SELECT_TRIGGER_A11Y.to_string()
                    on_click: on_toggle
                    text {
                        style: text_fifth_style
                        { selected_text }
                    }
                    canvas {
                        node_ref: chevron
                        style: canvas_secondary_style
                        painter: paint_chevron
                    }
                }
                portal {
                    node_ref: menu
                    style: column_sixth_style
                    ..option_rows_for_menu
                }
                { backdrop }
            }
        };
        attach_floating_portal_close_keys(&mut ctx, open, &[menu]);
        ctx.on_key(trigger_row, on_trigger_key);
        let vp_sig: Signal<Size> = ctx.get_viewport_size();
        let safe_sig: Signal<SafeAreaInsets> = ctx.get_safe_area();
        let mut owned_nodes: Vec<NodeId> =
            Vec::with_capacity(option_rows.len() + option_texts.len() + 2);
        owned_nodes.push(chevron);
        owned_nodes.extend(option_rows.iter().copied());
        owned_nodes.extend(option_texts.iter().copied());
        owned_nodes.push(trigger_row);
        let handle_open: SceneHandle = ctx.get_scene().clone();
        let handle_paint: SceneHandle = ctx.get_scene().clone();
        let prev_paint: Cell<(usize, Option<usize>, ThemeKey)> =
            Cell::new((init_sel, None, init_tok.key()));
        let (scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
            let _: Effect =
                EuvOverlayStack::bind_signal(open, SELECT_OVERLAY_NAME, Z_INDEX_FLOATING);
            let _: Effect = Effect::new(move || {
                if !open.get() {
                    let _: bool = hovered_idx.set_if_changed(None);
                }
            });
            let _: Effect = Effect::new(move || {
                let cur_sel: usize = selected.get();
                let cur_hov: Option<usize> = hovered_idx.get();
                let tok: ThemeTokens = use_live_tokens(base_tokens);
                let (old_sel, old_hov, old_key): (usize, Option<usize>, ThemeKey) =
                    prev_paint.replace((cur_sel, cur_hov, tok.key()));
                if old_sel == cur_sel && old_hov == cur_hov && old_key == tok.key() {
                    return;
                }
                let live_p: ThemePalette = tok.get_palette();
                handle_paint.with_write(
                    |tree: &mut SceneTree| {
                        for (idx, (&row_id, &txt_id)) in
                            option_rows.iter().zip(option_texts.iter()).enumerate()
                        {
                            let is_sel: bool = idx == cur_sel;
                            let is_hov: bool = cur_hov == Some(idx);
                            let (row_bg, txt_fg): (Color, Color) =
                                Self::option_colors(live_p, is_sel, is_hov);
                            let (hov_bg, _): (Color, Color) =
                                Self::option_colors(live_p, is_sel, true);
                            let state_row_ov: Option<Style> = EuvPartStyles::combine_optional(
                                item_ov,
                                if is_sel {
                                    active_item_ov
                                } else if is_hov {
                                    hover_item_ov
                                } else {
                                    None
                                },
                            );
                            if let Some(item_count) = tree.get_node_mut(row_id) {
                                let paint: &mut PaintStyle =
                                    item_count.get_mut_style().get_mut_paint();
                                let _: &mut PaintStyle = paint.set_background(Some(row_bg));
                                EuvPartStyles::reapply_paint_overrides(paint, state_row_ov);
                                let mut hover_p: PaintStyle = *paint;
                                let _: &mut PaintStyle = hover_p.set_background(Some(hov_bg));
                                EuvPartStyles::reapply_paint_overrides(
                                    &mut hover_p,
                                    EuvPartStyles::combine_optional(item_ov, hover_item_ov),
                                );
                                let _: &mut SceneNode = item_count.set_hover_style(Some(hover_p));
                                tree.mark_dirty(row_id, DIRTY_PAINT);
                            }
                            if let Some(node_entry) = tree.get_node_mut(txt_id) {
                                let text: &mut TextStyle =
                                    node_entry.get_mut_style().get_mut_text();
                                let _: &mut TextStyle =
                                    text.set_color(txt_fg).set_weight(if is_sel {
                                        FontWeight::Medium
                                    } else {
                                        FontWeight::Normal
                                    });
                                EuvPartStyles::reapply_text_overrides(text, item_text_ov);
                                let dirty_txt: u16 = if old_sel != cur_sel || old_key != tok.key() {
                                    (DIRTY_LAYOUT | DIRTY_TEXT) | DIRTY_PAINT
                                } else {
                                    DIRTY_PAINT
                                };
                                tree.mark_dirty(txt_id, dirty_txt);
                            }
                        }
                        if old_key != tok.key() {
                            if let Some(trig_node) = tree.get_node_mut(trigger_row) {
                                let live_bg: SurfaceColors =
                                    live_p.surface(SurfaceRole::Background);
                                let trig_hover: SurfaceColors = live_p.interaction_colors(
                                    InteractionRole::OutlineSurface,
                                    false,
                                    true,
                                    false,
                                );
                                let paint: &mut PaintStyle =
                                    trig_node.get_mut_style().get_mut_paint();
                                let _: &mut PaintStyle = paint
                                    .set_background(Some(live_bg.get_bg()))
                                    .set_border(Border::new(
                                        tok.get_geometry().get_border_width(),
                                        live_bg.get_border(),
                                    ));
                                EuvPartStyles::reapply_paint_overrides(paint, trigger_ov);
                                let mut hover_paint: PaintStyle = *paint;
                                let _: &mut PaintStyle =
                                    hover_paint.set_background(Some(trig_hover.get_bg()));
                                EuvPartStyles::reapply_paint_overrides(
                                    &mut hover_paint,
                                    trigger_ov,
                                );
                                let _: &mut SceneNode =
                                    trig_node.set_hover_style(Some(hover_paint));
                                tree.mark_dirty(trigger_row, DIRTY_PAINT);
                            }
                            tree.mark_dirty(chevron, DIRTY_PAINT);
                        }
                    },
                    (),
                );
            });
            bind_floating_portal_effect(
                ctx.clone(),
                handle_open,
                open,
                vp_sig,
                safe_sig,
                FloatingPortalAnchor {
                    trigger: trigger_row,
                    popup: menu,
                    backdrop: Some(backdrop),
                    match_trigger_width: true,
                    max_height_cap: FLOATING_PORTAL_MAX_HEIGHT,
                    extra_dirty: Some(chevron),
                },
                init_open,
            )
        });
        let init_trig_hover_bg: Color = theme_palette
            .interaction_colors(InteractionRole::OutlineSurface, false, true, false)
            .get_bg();
        ctx.get_scene().with_write(
            |tree: &mut SceneTree| {
                if let Some(trig_node) = tree.get_node_mut(trigger_row) {
                    let mut hover_paint: PaintStyle = trig_node.style_ref().get_paint();
                    let _: &mut PaintStyle = hover_paint.set_background(Some(init_trig_hover_bg));
                    EuvPartStyles::reapply_paint_overrides(&mut hover_paint, trigger_ov);
                    let _: &mut SceneNode = trig_node.set_hover_style(Some(hover_paint));
                }
                for (idx, &row_id) in owned_nodes.iter().skip(1).take(options.len()).enumerate() {
                    let (hov_bg, _): (Color, Color) =
                        Self::option_colors(theme_palette, idx == init_sel, true);
                    if let Some(item_count_primary) = tree.get_node_mut(row_id) {
                        let mut hover_p: PaintStyle = item_count_primary.style_ref().get_paint();
                        let _: &mut PaintStyle = hover_p.set_background(Some(hov_bg));
                        EuvPartStyles::reapply_paint_overrides(
                            &mut hover_p,
                            EuvPartStyles::combine_optional(item_ov, hover_item_ov),
                        );
                        let _: &mut SceneNode = item_count_primary.set_hover_style(Some(hover_p));
                    }
                }
                mark_theme_owned(tree, owned_nodes.as_slice());
                tree.attach_scope(menu, scope);
            },
            (),
        );
        wrapper
    }
}

/// Component rendering implementation for [`EuvRating`].
impl EuvRating {
    /// Renders `EuvRating` into the ambient framework-managed `Context`.
    ///
    /// Star canvases read live theme tokens inside their painter and track both `value` and the ambient theme so
    /// switching themes repaints stars without stale colors.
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
        let geometry: ThemeGeometry = init_tok.get_geometry();
        let value: Signal<usize> = self.get_value();
        let init_val: usize = value.get_untracked();
        let max_s: usize = self.get_max_stars().max(1);
        let mut star_cells: Vec<NodeId> = Vec::with_capacity(max_s);
        let mut badges: Vec<NodeId> = Vec::with_capacity(max_s);
        for star_idx in 1..=max_s {
            let mut star_canvas: NodeId = NodeId::default();
            let on_rate = move |_: &Event| {
                let _: bool = value.set_if_changed(star_idx);
            };
            let paint_star = move |bounds: Rect, display_list: &mut DisplayList| {
                let live_p: ThemePalette = live_tokens_untracked(base_tokens).get_palette();
                let active: bool = value.get_untracked() >= star_idx;
                let cx: f32 = bounds.get_x() + bounds.get_width() * 0.5;
                let cy: f32 = bounds.get_y() + bounds.get_height() * 0.5;
                let outer_r: f32 = (bounds.get_width().min(bounds.get_height()) * 0.44).max(4.0);
                let inner_r: f32 = outer_r * 0.44;
                let col: Color = if active {
                    live_p.get_warning()
                } else {
                    live_p.get_switch_track_off()
                };
                let center: Point = Point::new(cx, cy);
                for item_index in 0..10 {
                    let (c0, s0, outer0): (f32, f32, bool) = RATING_STAR_UNIT_VERTS[item_index];
                    let (c1, s1, outer1): (f32, f32, bool) =
                        RATING_STAR_UNIT_VERTS[(item_index + 1) % 10];
                    let r0: f32 = if outer0 { outer_r } else { inner_r };
                    let r1: f32 = if outer1 { outer_r } else { inner_r };
                    display_list.push(DrawCommand::Triangle {
                        p0: center,
                        p1: Point::new(cx + c0 * r0, cy + s0 * r0),
                        p2: Point::new(cx + c1 * r1, cy + s1 * r1),
                        color: col,
                    });
                }
            };
            let parts: &EuvPartStyles = self.get_parts();
            let row_tenth_style: Style = parts.apply(
                EuvUiPart::Item,
                style! {
                    Space::Padding(Edges::all(SPACE_XS))
                    Paint::Radius(Length::Number(geometry.get_radius_sm()))
                    Interact::Cursor(CursorIcon::Pointer)
                },
            );
            let canvas_style: Style = parts.apply(
                EuvUiPart::Icon,
                style! {
                    Width::Size(Length::Number(20.0))
                    Height::Size(Length::Number(20.0))
                },
            );
            let cell: NodeId = view! {
                row {
                    style: row_tenth_style
                    role: A11yRole::Button
                    a11y_label: format!("Rate {star_idx} of {max_s}")
                    on_click: on_rate
                    canvas {
                        node_ref: star_canvas
                        style: canvas_style
                        painter: paint_star
                    }
                }
            };
            star_cells.push(cell);
            badges.push(star_canvas);
        }
        let row_ninth_style: Style = self.get_parts().apply_root(
            style! {
                Flex::AlignItems(AlignItems::Center)
                Space::Gap(Length::Number(SPACE_XS))
            },
            self.get_style(),
        );
        let row: NodeId = view! {
            row {
                style: row_ninth_style
            }
        };
        if !star_cells.is_empty() {
            ctx.append_many(row, star_cells.as_slice());
        }
        let owned_badges: Vec<NodeId> = badges.clone();
        let handle: SceneHandle = ctx.get_scene().clone();
        let prev_state: Cell<(usize, ThemeKey)> = Cell::new((init_val, init_tok.key()));
        let (scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
            Effect::new(move || {
                let next_val: usize = value.get();
                let tok: ThemeTokens = use_live_tokens(base_tokens);
                let (old_val, old_key): (usize, ThemeKey) =
                    prev_state.replace((next_val, tok.key()));
                if old_val == next_val && old_key == tok.key() {
                    return;
                }
                let theme_changed: bool = old_key != tok.key();
                handle.with_write(
                    |tree: &mut SceneTree| {
                        if theme_changed {
                            for blue_val in badges.iter().copied() {
                                tree.mark_dirty(blue_val, DIRTY_PAINT);
                            }
                        } else {
                            let lo: usize = old_val.min(next_val).min(badges.len());
                            let hi: usize = old_val.max(next_val).min(badges.len());
                            for blue_val in badges[lo..hi].iter().copied() {
                                tree.mark_dirty(blue_val, DIRTY_PAINT);
                            }
                        }
                    },
                    (),
                );
            })
        });
        ctx.get_scene().with_write(
            |tree: &mut SceneTree| {
                mark_theme_owned(tree, owned_badges.as_slice());
                tree.attach_scope(row, scope);
            },
            (),
        );
        row
    }
}

/// Fluent swatch preset builder for `EuvColorPicker`.
impl EuvColorPicker {
    /// Overrides the clickable color swatch presets fluently.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source color picker.
    /// - `Vec<Color>` - Custom swatch palette colors.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated color picker.
    #[must_use]
    pub fn presets(mut self, presets: Vec<Color>) -> Self {
        self.set_presets(presets);
        self
    }
}

/// Component rendering implementation for [`EuvColorPicker`].
impl EuvColorPicker {
    /// Renders `EuvColorPicker` into the ambient framework-managed `Context`.
    ///
    /// Both the preview tile and preset swatches are marked theme-owned so their exact literal colors are never
    /// rewritten by generic palette remapping, while their active/idle borders update reactively from live tokens.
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
        let geometry: ThemeGeometry = init_tok.get_geometry();
        let bg_surface: SurfaceColors = theme_palette.surface(SurfaceRole::Background);
        let sig: Signal<Color> = self.get_value();
        let Self { presets, .. } = self;
        let swatches: Vec<Color> = if presets.is_empty() {
            COLOR_PICKER_DEFAULTS
                .iter()
                .copied()
                .map(Color::hex)
                .collect()
        } else {
            presets.clone()
        };
        let init_color: Color = sig.get_untracked();
        let border_w: f32 = geometry.get_border_width();
        let mut preview: NodeId = NodeId::default();
        let mut swatch_row: NodeId = NodeId::default();
        let parts: &EuvPartStyles = self.get_parts();
        let item_ov: Option<Style> = parts.get(EuvUiPart::Item);
        let preview_ov: Option<Style> = parts.get(EuvUiPart::Indicator);
        let label_ov: Option<Style> = EuvPartStyles::combine_optional(
            parts.get(EuvUiPart::Text),
            parts.get(EuvUiPart::Label),
        );
        let swatch_nodes: Vec<NodeId> = swatches
            .iter()
            .copied()
            .map(|swatch_color: Color| {
                let active: bool = init_color == swatch_color;
                let swatch_label: String = format!(
                    "#{:02X}{:02X}{:02X}",
                    swatch_color.get_red(),
                    swatch_color.get_green(),
                    swatch_color.get_blue()
                );
                let on_pick = move |_: &Event| {
                    let _: bool = sig.set_if_changed(swatch_color);
                };
                let view_secondary_style: Style = style! {
                    Width::Size(Length::Number(28.0))
                    Height::Size(Length::Number(28.0))
                    Paint::Radius(Length::Number(geometry.get_radius_sm()))
                    Layout::Overflow(Overflow::Hidden)
                    Paint::Background(swatch_color)
                    Paint::Border(Border::new(border_w, if active { theme_palette.get_foreground() } else { theme_palette.get_border() }))
                    Interact::Cursor(CursorIcon::Pointer)
                }
                .with_overrides(item_ov);
                view! {
                    view {
                        style: view_secondary_style
                        role: A11yRole::Button
                        a11y_label: swatch_label
                        on_click: on_pick
                    }
                }
            })
            .collect();
        let hex_text = move || -> String {
            let color_value: Color = sig.get();
            format!(
                "#{:02X}{:02X}{:02X}",
                color_value.get_red(),
                color_value.get_green(),
                color_value.get_blue()
            )
        };
        let column_quaternary_style: Style = parts.apply_root(
            style! {
                Width::Size(Length::Percent(100.0))
                Space::Gap(Length::Number(SPACE_SM))
            },
            self.get_style(),
        );
        let row_seventh_style: Style = parts.apply(
            EuvUiPart::Header,
            style! {
                Flex::AlignItems(AlignItems::Center)
                Space::Gap(Length::Number(SPACE_SM))
            },
        );
        let view_style: Style = style! {
            Width::Size(Length::Number(24.0))
            Height::Size(Length::Number(24.0))
            Paint::Radius(Length::Number(geometry.get_radius_sm()))
            Layout::Overflow(Overflow::Hidden)
            Paint::Background(init_color)
            Paint::Border(Border::new(border_w, theme_palette.get_border()))
        }
        .with_overrides(preview_ov);
        let text_quaternary_style: Style = style! {
            Text::Family(FontFamily::Monospace)
            Text::Size(Length::Number(13.0))
            Text::Weight(FontWeight::Medium)
            Text::Color(bg_surface.get_fg())
        }
        .with_overrides(label_ov);
        let row_eighth_style: Style = parts.apply(
            EuvUiPart::List,
            style! {
                Flex::Wrap(FlexWrap::Wrap)
                Width::Size(Length::Percent(100.0))
                Space::Gap(Length::Number(SPACE_XS))
            },
        );
        let root: NodeId = view! {
            column {
                style: column_quaternary_style
                row {
                    style: row_seventh_style
                    view {
                        node_ref: preview
                        style: view_style
                    }
                    text {
                        style: text_quaternary_style
                        { hex_text }
                    }
                }
                row {
                    node_ref: swatch_row
                    style: row_eighth_style
                }
            }
        };
        if !swatch_nodes.is_empty() {
            ctx.append_many(swatch_row, swatch_nodes.as_slice());
        }
        let mut owned_nodes: Vec<NodeId> = Vec::with_capacity(swatch_nodes.len() + 1);
        owned_nodes.push(preview);
        owned_nodes.extend(swatch_nodes.iter().copied());
        let handle: SceneHandle = ctx.get_scene().clone();
        let prev_state: Cell<(Color, ThemeKey)> = Cell::new((init_color, init_tok.key()));
        let swatch_dirty: u16 = DIRTY_PAINT;
        let (scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
            Effect::new(move || {
                let next_color: Color = sig.get();
                let tok: ThemeTokens = use_live_tokens(base_tokens);
                let (old_color, old_key): (Color, ThemeKey) =
                    prev_state.replace((next_color, tok.key()));
                if old_color == next_color && old_key == tok.key() {
                    return;
                }
                let live_p: ThemePalette = tok.get_palette();
                let live_bw: f32 = tok.get_geometry().get_border_width();
                let active_border: Border = Border::new(live_bw, live_p.get_foreground());
                let idle_border: Border = Border::new(live_bw, live_p.get_border());
                handle.with_write(
                    |tree: &mut SceneTree| {
                        if let Some(item_count) = tree.get_node_mut(preview) {
                            let _: &mut PaintStyle = item_count
                                .get_mut_style()
                                .get_mut_paint()
                                .set_background(Some(next_color))
                                .set_border(idle_border);
                            tree.mark_dirty(preview, DIRTY_PAINT);
                        }
                        for (idx, col) in swatches.iter().copied().enumerate() {
                            if let Some(&sid) = swatch_nodes.get(idx)
                                && let Some(node_entry) = tree.get_node_mut(sid)
                            {
                                let next_border: Border = if col == next_color {
                                    active_border
                                } else {
                                    idle_border
                                };
                                let _: &mut PaintStyle = node_entry
                                    .get_mut_style()
                                    .get_mut_paint()
                                    .set_background(Some(col))
                                    .set_border(next_border);
                                tree.mark_dirty(sid, swatch_dirty);
                            }
                        }
                    },
                    (),
                );
            })
        });
        ctx.get_scene().with_write(
            |tree: &mut SceneTree| {
                mark_theme_owned(tree, owned_nodes.as_slice());
                tree.attach_scope(root, scope);
            },
            (),
        );
        root
    }
}

/// Component rendering implementation for [`EuvTimePicker`].
impl EuvTimePicker {
    /// Renders `EuvTimePicker` into the ambient framework-managed `Context`.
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
        let theme_palette: ThemePalette = tokens.get_palette();
        let geometry: ThemeGeometry = tokens.get_geometry();
        let card_surface: SurfaceColors = theme_palette.surface(SurfaceRole::Card);
        let sig: Signal<(u8, u8)> = self.get_value();
        let time_readout_text = move || -> String {
            let (hh, mm): (u8, u8) = sig.get();
            format!("{:02}:{:02}", hh % 24, mm % 60)
        };
        let on_hour_dec = move |_: &Event| {
            let _: bool = {
                if let Some(mut updated_value) = sig.try_get_untracked() {
                    {
                        let item_val: &mut (u8, u8) = &mut updated_value;
                        let height_val: u8 = item_val.0 % 24;
                        item_val.0 = if height_val == 0 { 23 } else { height_val - 1 };
                    }
                    sig.set(updated_value)
                } else {
                    false
                }
            };
        };
        let on_hour_inc = move |_: &Event| {
            let _: bool = {
                if let Some(mut updated_value) = sig.try_get_untracked() {
                    {
                        let tex_v: &mut (u8, u8) = &mut updated_value;
                        tex_v.0 = ((tex_v.0 % 24) + 1) % 24;
                    }
                    sig.set(updated_value)
                } else {
                    false
                }
            };
        };
        let on_min_dec = move |_: &Event| {
            let _: bool = {
                if let Some(mut updated_value) = sig.try_get_untracked() {
                    {
                        let bary_v: &mut (u8, u8) = &mut updated_value;
                        bary_v.1 = ((bary_v.1 % 60) + 55) % 60;
                    }
                    sig.set(updated_value)
                } else {
                    false
                }
            };
        };
        let on_min_inc = move |_: &Event| {
            let _: bool = {
                if let Some(mut updated_value) = sig.try_get_untracked() {
                    {
                        let sample_val: &mut (u8, u8) = &mut updated_value;
                        sample_val.1 = ((sample_val.1 % 60) + 5) % 60;
                    }
                    sig.set(updated_value)
                } else {
                    false
                }
            };
        };
        let preset_nodes: Vec<NodeId> = TIME_PRESETS
            .iter()
            .copied()
            .map(|(ph, pm): (u8, u8)| {
                let on_preset = move |_: &Event| {
                    let _: bool = sig.set_if_changed((ph, pm));
                };
                EuvButton::new(format!("{ph:02}:{pm:02}"), tokens)
                    .secondary()
                    .small()
                    .on_click(on_preset)
                    .mount()
            })
            .collect();
        let parts: &EuvPartStyles = self.get_parts();
        let mut preset_row: NodeId = NodeId::default();
        let column_tertiary_style: Style = parts.apply_root(
            style! {
                Width::Size(Length::Percent(100.0))
                Space::Gap(Length::Number(SPACE_SM))
            },
            self.get_style(),
        );
        let row_quaternary_style: Style = parts.apply(
            EuvUiPart::Header,
            style! {
                Flex::Wrap(FlexWrap::Wrap)
                Flex::AlignItems(AlignItems::Center)
                Space::Gap(Length::Number(SPACE_XS))
            },
        );
        let text_secondary_style: Style = parts.apply(
            EuvUiPart::Label,
            style! {
                Text::Size(Length::Number(11.0))
                Text::Color(theme_palette.get_muted_foreground())
            },
        );
        let row_fifth_style: Style = parts.apply(
            EuvUiPart::Input,
            style! {
                Height::Size(Length::Number(geometry.get_control_sm()))
                Width::Min(Length::Number(76.0))
                Flex::Shrink(FlexFactor::None)
                Space::Padding(Edges::symmetric(0.0, SPACE_MD))
                Flex::JustifyContent(JustifyContent::Center)
                Flex::AlignItems(AlignItems::Center)
                Paint::Background(card_surface.get_bg())
                Paint::Border(Border::new(geometry.get_border_width(), card_surface.get_border()))
                Paint::Radius(Length::Number(geometry.get_radius_sm()))
                Layout::Overflow(Overflow::Hidden)
            },
        );
        let text_tertiary_style: Style = parts.apply(
            EuvUiPart::Text,
            style! {
                Text::Family(FontFamily::Monospace)
                Text::Size(Length::Number(14.0))
                Text::Weight(FontWeight::SemiBold)
                Text::Color(card_surface.get_fg())
                Text::Align(TextAlign::Center)
                Text::Overflow(TextOverflow::Clip)
            },
        );
        let row_sixth_style: Style = parts.apply(
            EuvUiPart::Actions,
            style! {
                Flex::Wrap(FlexWrap::Wrap)
                Width::Size(Length::Percent(100.0))
                Space::Gap(Length::Number(SPACE_XS))
            },
        );
        let root: NodeId = view! {
            column {
                style: column_tertiary_style
                row {
                    style: row_quaternary_style
                    text {
                        style: text_secondary_style
                        { TIME_HOUR_LABEL }
                    }
                    EuvButton {
                        label: STEP_MINUS.to_string()
                        tokens: tokens
                        outline()
                        small()
                        on_click: on_hour_dec
                    }
                    EuvButton {
                        label: STEP_PLUS.to_string()
                        tokens: tokens
                        outline()
                        small()
                        on_click: on_hour_inc
                    }
                    row {
                        style: row_fifth_style
                        text {
                            style: text_tertiary_style
                            { time_readout_text }
                        }
                    }
                    EuvButton {
                        label: STEP_MINUS.to_string()
                        tokens: tokens
                        outline()
                        small()
                        on_click: on_min_dec
                    }
                    EuvButton {
                        label: STEP_PLUS.to_string()
                        tokens: tokens
                        outline()
                        small()
                        on_click: on_min_inc
                    }
                    text {
                        style: text_secondary_style
                        { TIME_MIN_LABEL }
                    }
                }
                row {
                    node_ref: preset_row
                    style: row_sixth_style
                }
            }
        };
        if !preset_nodes.is_empty() {
            ctx.append_many(preset_row, preset_nodes.as_slice());
        }
        root
    }
}

/// Fluent placeholder builder for `EuvTagInput`.
impl EuvTagInput {
    /// Sets the tag input field placeholder text fluently.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source tag input.
    /// - `TextValue` - Placeholder string.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated tag input.
    #[must_use]
    pub fn placeholder<TextValue>(mut self, placeholder: TextValue) -> Self
    where
        TextValue: Into<String>,
    {
        self.set_placeholder(placeholder.into());
        self
    }
}

/// Component rendering implementation for [`EuvTagInput`].
impl EuvTagInput {
    /// Renders `EuvTagInput` into the ambient framework-managed `Context`.
    ///
    /// Tag chips render as full pills (`RADIUS_PILL`) with contrast-safe `SurfaceRole::Secondary` colors driven
    /// reactively by live ambient theme tokens so adding or removing tags after a theme switch never emits stale
    /// colors.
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
        let init_tok: ThemeTokens = live_tokens_untracked(base_tokens);
        let tags_sig: Signal<Vec<String>> = self.get_tags();
        let Self { placeholder, .. } = self;
        let resolved_ph: String = if placeholder.is_empty() {
            TAG_DEFAULT_PLACEHOLDER.to_string()
        } else {
            placeholder.clone()
        };
        let parts: &EuvPartStyles = self.get_parts();
        let tag_ov: Option<Style> = parts.get(EuvUiPart::Tag);
        let tag_label_ov: Option<Style> = EuvPartStyles::combine_optional(
            parts.get(EuvUiPart::Text),
            parts.get(EuvUiPart::Label),
        );
        let input_ov: Option<Style> = parts.get(EuvUiPart::Input);
        let draft: Signal<String> = Signal::new(String::new());
        let build_chips = move || -> Vec<NodeId> {
            let live_tok: ThemeTokens = use_live_tokens(base_tokens);
            let live_p: ThemePalette = live_tok.get_palette();
            let live_g: ThemeGeometry = live_tok.get_geometry();
            let chip_surface: SurfaceColors = live_p.surface(SurfaceRole::Secondary);
            let row_tertiary_style: Style = style! {
                Flex::JustifyContent(JustifyContent::Center)
                Flex::AlignItems(AlignItems::Center)
                Space::Padding(Edges::symmetric(SPACE_XS, SPACE_SM))
                Space::Gap(Length::Number(SPACE_XS))
                Paint::Background(chip_surface.get_bg())
                Paint::Border(Border::new(live_g.get_border_width(), chip_surface.get_border()))
                Paint::Radius(Length::Number(RADIUS_PILL))
                Layout::Overflow(Overflow::Hidden)
                Interact::Cursor(CursorIcon::Pointer)
            }
            .with_overrides(tag_ov);
            let text_style: Style = style! {
                Text::Size(Length::Number(12.0))
                Text::Weight(FontWeight::Medium)
                Text::Color(chip_surface.get_fg())
                Text::Align(TextAlign::Center)
            }
            .with_overrides(tag_label_ov);
            let chip_hover_bg: Color = live_p
                .interaction_colors(InteractionRole::SecondarySurface, false, true, false)
                .get_bg();
            let mut hover_paint: PaintStyle = row_tertiary_style.get_paint();
            let _: &mut PaintStyle = hover_paint.set_background(Some(chip_hover_bg));
            let scene_handle: SceneHandle = Context::current().get_scene().clone();
            let nodes: Vec<NodeId> = tags_sig.with_ref(|tags: &Vec<String>| {
                scene_handle.with_mount_batch(|| {
                    let mut out: Vec<NodeId> = Vec::with_capacity(tags.len());
                    for (idx, tag) in tags.iter().enumerate() {
                        let on_remove = move |_: &Event| {
                            let _: bool = {
                                if let Some(mut updated_value) = tags_sig.try_get_untracked() {
                                    {
                                        let list: &mut Vec<String> = &mut updated_value;
                                        if idx < list.len() {
                                            let _: String = list.remove(idx);
                                        }
                                    }
                                    tags_sig.set(updated_value)
                                } else {
                                    false
                                }
                            };
                        };
                        let chip_node: NodeId = view! {
                            row {
                                style: row_tertiary_style
                                role: A11yRole::Button
                                a11y_label: format!("Remove {tag}")
                                on_click: on_remove
                                text {
                                    style: text_style
                                    { format!("{tag}  x") }
                                }
                            }
                        };
                        out.push(chip_node);
                    }
                    out
                })
            });
            if !nodes.is_empty() {
                scene_handle.with_write(
                    |tree: &mut SceneTree| {
                        for &chip_node in nodes.iter() {
                            if let Some(node_mut) = tree.get_node_mut(chip_node) {
                                let _: &mut SceneNode = node_mut.set_hover_style(Some(hover_paint));
                            }
                        }
                    },
                    (),
                );
            }
            nodes
        };
        let on_add_tag = move |_: &Event| {
            let raw: String = draft.get_untracked().trim().to_string();
            if !raw.is_empty() {
                let _: bool = {
                    if let Some(mut updated_value) = tags_sig.try_get_untracked() {
                        {
                            let list: &mut Vec<String> = &mut updated_value;
                            if !list.iter().any(|existing: &String| existing == &raw) {
                                list.push(raw.clone());
                            }
                        }
                        tags_sig.set(updated_value)
                    } else {
                        false
                    }
                };
                let _: bool = draft.set_if_changed(String::new());
            }
        };
        let column_style: Style = parts.apply_root(
            style! {
                Width::Size(Length::Percent(100.0))
                Space::Gap(Length::Number(SPACE_SM))
            },
            self.get_style(),
        );
        let row_style: Style = parts.apply(
            EuvUiPart::List,
            style! {
                Flex::Wrap(FlexWrap::Wrap)
                Width::Size(Length::Percent(100.0))
                Space::Gap(Length::Number(SPACE_XS))
            },
        );
        let add_btn: NodeId = EuvButton::new(TAG_ADD_LABEL.to_string(), init_tok)
            .secondary()
            .small()
            .on_click(on_add_tag)
            .mount();
        let mut input_desc: EuvInput =
            EuvInput::new(draft, resolved_ph, init_tok).trailing(add_btn);
        let _: &mut EuvInput = input_desc.set_style(input_ov);
        let input_node: NodeId = input_desc.mount();
        view! {
            column {
                style: column_style
                row {
                    style: row_style
                    bind_children: build_chips
                }
                { input_node }
            }
        }
    }
}
