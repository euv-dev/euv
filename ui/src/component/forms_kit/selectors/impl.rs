use super::*;

/// Selection state operations and contrast-safe color helpers for `EuvMultiSelect`.
impl EuvMultiSelect {
    /// Toggles membership of `index` inside the sorted deduplicated `selected` signal.
    ///
    /// # Arguments
    ///
    /// - `Signal<Vec<usize>>` - Reactive selected indices signal.
    /// - `usize` - Option index to toggle.
    pub fn toggle_index(selected: Signal<Vec<usize>>, index: usize) {
        let mut next: Vec<usize> = selected.get_untracked();
        if let Some(pos) = next.iter().position(|val: &usize| *val == index) {
            let _: usize = next.remove(pos);
        } else {
            next.push(index);
            next.sort_unstable();
            next.dedup();
        }
        let _: bool = selected.set_if_changed(next);
    }

    /// Removes `index` from `selected` if present.
    ///
    /// # Arguments
    ///
    /// - `Signal<Vec<usize>>` - Reactive selected indices signal.
    /// - `usize` - Option index to remove.
    pub fn remove_index(selected: Signal<Vec<usize>>, index: usize) {
        let mut next: Vec<usize> = selected.get_untracked();
        let before: usize = next.len();
        next.retain(|val: &usize| *val != index);
        if next.len() != before {
            let _: bool = selected.set(next);
        }
    }

    /// Selects every index `0..option_count`.
    ///
    /// # Arguments
    ///
    /// - `Signal<Vec<usize>>` - Reactive selected indices signal.
    /// - `usize` - Total available option count.
    pub fn select_all(selected: Signal<Vec<usize>>, option_count: usize) {
        let all: Vec<usize> = (0..option_count).collect::<Vec<usize>>();
        let _: bool = selected.set_if_changed(all);
    }

    /// Clears every selected option index.
    ///
    /// # Arguments
    ///
    /// - `Signal<Vec<usize>>` - Reactive selected indices signal.
    pub fn clear_all(selected: Signal<Vec<usize>>) {
        let _: bool = selected.set_if_changed(Vec::new());
    }

    /// Resolves contrast-safe, hover-invariant colors for the multi-select trigger control.
    ///
    /// # Arguments
    ///
    /// - `ThemePalette` - Active theme palette.
    /// - `bool` - Whether the pointer hovers the trigger.
    ///
    /// # Returns
    ///
    /// - `SurfaceColors` - Paired `(bg, fg, border)` colors.
    #[must_use]
    pub fn trigger_colors(palette: ThemePalette, hovered: bool) -> SurfaceColors {
        palette.interaction_colors(InteractionRole::OutlineSurface, false, hovered, false)
    }

    /// Resolves contrast-safe, hover-invariant colors for one multi-select option row.
    ///
    /// # Arguments
    ///
    /// - `ThemePalette` - Active theme palette.
    /// - `bool` - Whether this option is currently selected.
    /// - `bool` - Whether the pointer or keyboard highlight targets this option.
    ///
    /// # Returns
    ///
    /// - `SurfaceColors` - Paired `(bg, fg, border)` colors.
    #[must_use]
    pub fn option_colors(palette: ThemePalette, selected: bool, hovered: bool) -> SurfaceColors {
        palette.interaction_colors(InteractionRole::OptionItem, selected, hovered, false)
    }
}

/// Component rendering implementation for [`EuvMultiSelect`].
impl EuvMultiSelect {
    /// Renders `EuvMultiSelect` into the ambient framework-managed `Context`.
    ///
    /// # Returns
    ///
    /// - `NodeId` - Mounted root scene node handle.
    pub fn render(&self) -> NodeId {
        let mut ctx: Context = Context::current();
        let base_tokens: ThemeTokens = self.get_tokens();
        let init_tok: ThemeTokens = live_tokens_untracked(base_tokens);
        let init_palette: ThemePalette = init_tok.get_palette();
        let init_geometry: ThemeGeometry = init_tok.get_geometry();
        let selected_sig: Signal<Vec<usize>> = self.get_selected();
        let open_sig: Signal<bool> = self.get_open();
        let raw_max_tags: usize = self.get_max_tags();
        let max_tags: usize = if raw_max_tags == 0 {
            MULTI_SELECT_DEFAULT_MAX_TAGS
        } else {
            raw_max_tags
        };
        let disabled: bool = self.get_disabled();
        let Self {
            options,
            query,
            placeholder,
            style,
            parts,
            ..
        } = self;
        let trigger_ov: Option<Style> = parts.get(EuvUiPart::Trigger);
        let popover_ov: Option<Style> = EuvPartStyles::combine_optional(
            parts.get(EuvUiPart::Menu),
            parts.get(EuvUiPart::Popover),
        );
        let toolbar_ov: Option<Style> = parts.get(EuvUiPart::Toolbar);
        let list_ov: Option<Style> = parts.get(EuvUiPart::List);
        let tag_ov: Option<Style> = parts.get(EuvUiPart::Tag);
        let placeholder_ov: Option<Style> = parts.get(EuvUiPart::Placeholder);
        let item_ov: Option<Style> = parts.get(EuvUiPart::Item);
        let active_item_ov: Option<Style> = parts.get(EuvUiPart::ActiveItem);
        let hover_ov: Option<Style> = parts.get(EuvUiPart::ItemHover);
        let label_ov: Option<Style> = EuvPartStyles::combine_optional(
            parts.get(EuvUiPart::Text),
            parts.get(EuvUiPart::Label),
        );
        let empty_ov: Option<Style> = parts.get(EuvUiPart::Empty);
        let helper_ov: Option<Style> = parts.get(EuvUiPart::Helper);
        let query_sig: Signal<String> = query.unwrap_or_else(|| Signal::new(String::new()));
        let resolved_placeholder: String = if placeholder.trim().is_empty() {
            MULTI_SELECT_DEFAULT_PLACEHOLDER.to_string()
        } else {
            placeholder.clone()
        };
        let options_rc: Rc<[String]> = Rc::from(options.as_slice());
        let option_count: usize = options_rc.len();
        let focused_idx: Signal<Option<usize>> = Signal::new(None);
        let init_open: bool = open_sig.get_untracked();
        let trigger_idle: SurfaceColors = Self::trigger_colors(init_palette, false);
        let card_surface: SurfaceColors = init_palette.surface(SurfaceRole::Card);
        let root_base_style: Style = style! {
            Width::Size(Length::Percent(100.0))
            Space::Gap(Length::Number(SPACE_XS))
            if disabled { Paint::Opacity(Opacity::Number(SELECTOR_DISABLED_OPACITY)) } else { Paint::Opacity(Opacity::Opaque) }
            Interact::Cursor(if disabled { CursorIcon::NotAllowed } else { CursorIcon::Default })
        };
        let root_style: Style = parts.apply_root(root_base_style, *style);
        let trigger_style: Style = style! {
            Width::Size(Length::Percent(100.0))
            Height::Min(Length::Number(init_geometry.get_control_md()))
            Space::Padding(Edges::symmetric(SPACE_XS, SPACE_SM))
            Flex::JustifyContent(JustifyContent::SpaceBetween)
            Flex::AlignItems(AlignItems::Center)
            Space::Gap(Length::Number(SPACE_SM))
            Paint::Background(trigger_idle.get_bg())
            Paint::Border(Border::new(init_geometry.get_border_width(), trigger_idle.get_border()))
            Paint::Radius(Length::Number(init_geometry.get_radius_md()))
            Interact::Cursor(if disabled { CursorIcon::NotAllowed } else { CursorIcon::Pointer })
        }
        .with_overrides(trigger_ov);
        let chips_wrap_style: Style = style! {
            Flex::Grow(FlexFactor::One)
            Flex::Shrink(FlexFactor::One)
            Width::Min(Length::Number(0.0))
            Flex::Wrap(FlexWrap::Wrap)
            Flex::AlignItems(AlignItems::Center)
            Space::Gap(Length::Number(SPACE_XS))
        };
        let chevron_style: Style = style! {
            Width::Size(Length::Number(12.0))
            Height::Size(Length::Number(12.0))
            Flex::Shrink(FlexFactor::None)
        };
        let popover_style: Style = style! {
            Layout::Display(if init_open { Display::Flex } else { Display::None })
            Interact::PointerEvents(if init_open { PointerEvents::Auto } else { PointerEvents::None })
            Flex::Direction(FlexDirection::Column)
            Layout::Position(if init_open { Position::Absolute } else { Position::Fixed })
            Space::Inset(Inset::new(Some(init_geometry.get_control_md() + FLOATING_PORTAL_GAP), None, None, Some(0.0)))
            Width::Size(Length::Percent(100.0))
            Space::Padding(Edges::all(SPACE_SM))
            Space::Gap(Length::Number(SPACE_XS))
            Paint::Background(card_surface.get_bg())
            Paint::Border(Border::new(init_geometry.get_border_width(), card_surface.get_border()))
            Paint::Radius(Length::Number(init_geometry.get_radius_lg()))
            Layout::Overflow(Overflow::Hidden)
            Interact::StopEvent(Toggle::On)
            Interact::StopScroll(Toggle::On)
            Layout::ZIndex(ZIndex::Layer(Z_INDEX_FLOATING))
        }
        .with_overrides(popover_ov);
        let toolbar_style: Style = style! {
            Width::Size(Length::Percent(100.0))
            Flex::JustifyContent(JustifyContent::SpaceBetween)
            Flex::AlignItems(AlignItems::Center)
            Space::Gap(Length::Number(SPACE_XS))
        }
        .with_overrides(toolbar_ov);
        let toolbar_actions_style: Style = style! {
            Flex::AlignItems(AlignItems::Center)
            Space::Gap(Length::Number(SPACE_XS))
        };
        let count_text_style: Style = style! {
            Text::Size(Length::Number(11.0))
            Text::Color(init_palette.readable_foreground_with(
                init_palette.get_muted_foreground(),
                card_surface.get_bg(),
            ))
        }
        .with_overrides(helper_ov);
        let list_col_style: Style = style! {
            Width::Size(Length::Percent(100.0))
            Height::Min(Length::Number(0.0))
            Flex::Shrink(FlexFactor::One)
            Space::Gap(Length::Number(CONTROL_INSET))
            Layout::Overflow(Overflow::Scroll)
            Interact::StopScroll(Toggle::On)
        }
        .with_overrides(list_ov);
        let opts_for_chips: Rc<[String]> = Rc::clone(&options_rc);
        let ph_for_chips: String = resolved_placeholder;
        let build_chips = move || -> Vec<NodeId> {
            let live_tok: ThemeTokens = use_live_tokens(base_tokens);
            let live_p: ThemePalette = live_tok.get_palette();
            let live_g: ThemeGeometry = live_tok.get_geometry();
            let chip_surface: SurfaceColors = live_p.surface(SurfaceRole::Secondary);
            let muted_fg: Color =
                live_p.readable_foreground_with(live_p.get_muted_foreground(), live_p.get_card());
            let sel: Vec<usize> = selected_sig.get();
            let valid: Vec<usize> = sel
                .into_iter()
                .filter(|idx: &usize| *idx < opts_for_chips.len())
                .collect::<Vec<usize>>();
            if valid.is_empty() {
                let ph_style: Style = style! {
                    Text::Size(Length::Number(13.0))
                    Text::Color(muted_fg)
                }
                .with_overrides(placeholder_ov);
                let ph_node: NodeId = view! {
                    text {
                        style: ph_style
                        { ph_for_chips.clone() }
                    }
                };
                return vec![ph_node];
            }
            let visible_len: usize = valid.len().min(max_tags);
            let overflow_count: usize = valid.len().saturating_sub(visible_len);
            let mut nodes: Vec<NodeId> = Vec::with_capacity(visible_len + 1);
            for &opt_idx in valid.iter().take(visible_len) {
                let chip_label: String = opts_for_chips[opt_idx].clone();
                let chip_style: Style = style! {
                    Height::Size(Length::Number(24.0))
                    Space::Padding(Edges::symmetric(0.0, SPACE_SM))
                    Flex::AlignItems(AlignItems::Center)
                    Space::Gap(Length::Number(SPACE_XS))
                    Paint::Background(chip_surface.get_bg())
                    Paint::Border(Border::new(live_g.get_border_width(), chip_surface.get_border()))
                    Paint::Radius(Length::Number(live_g.get_radius_sm()))
                }
                .with_overrides(tag_ov);
                let chip_txt_style: Style = style! {
                    Text::Size(Length::Number(12.0))
                    Text::Weight(FontWeight::Medium)
                    Text::Color(chip_surface.get_fg())
                }
                .with_overrides(tag_ov);
                let remove_style: Style = style! {
                    Width::Size(Length::Number(16.0))
                    Height::Size(Length::Number(16.0))
                    Flex::JustifyContent(JustifyContent::Center)
                    Flex::AlignItems(AlignItems::Center)
                    Paint::Radius(Length::Number(RADIUS_PILL))
                    Interact::Cursor(CursorIcon::Pointer)
                    Interact::StopEvent(Toggle::On)
                };
                let remove_txt_style: Style = style! {
                    Text::Size(Length::Number(11.0))
                    Text::Weight(FontWeight::SemiBold)
                    Text::Color(chip_surface.get_fg())
                };
                let on_chip_remove = move |_: &Event| {
                    if !disabled {
                        Self::remove_index(selected_sig, opt_idx);
                    }
                };
                let chip_a11y: String = format!("Remove {chip_label}");
                let chip_node: NodeId = view! {
                    row {
                        style: chip_style
                        text {
                            style: chip_txt_style
                            { chip_label }
                        }
                        row {
                            style: remove_style
                            role: A11yRole::Button
                            a11y_label: chip_a11y
                            on_click: on_chip_remove
                            text {
                                style: remove_txt_style
                                { SELECTOR_GLYPH_REMOVE }
                            }
                        }
                    }
                };
                nodes.push(chip_node);
            }
            if overflow_count > 0 {
                let badge_label: String = format!("+{overflow_count}");
                let overflow_node: NodeId = view! {
                    EuvBadge {
                        label: badge_label
                        tone: EuvTone::Neutral
                        tokens: live_tok
                    }
                };
                nodes.push(overflow_node);
            }
            nodes
        };
        let opts_for_list: Rc<[String]> = Rc::clone(&options_rc);
        let build_options = move || -> Vec<NodeId> {
            if !open_sig.get() {
                return Vec::new();
            }
            let live_tok: ThemeTokens = use_live_tokens(base_tokens);
            let live_p: ThemePalette = live_tok.get_palette();
            let live_g: ThemeGeometry = live_tok.get_geometry();
            let item_radius: f32 = concentric_radius(live_g.get_radius_lg(), CONTROL_INSET);
            let q: String = query_sig.get();
            let sel: Vec<usize> = selected_sig.get();
            let foc: Option<usize> = focused_idx.get();
            let mut rows: Vec<NodeId> = Vec::new();
            for (idx, label) in opts_for_list.iter().enumerate() {
                if !selector_matches_query(label, &q) {
                    continue;
                }
                let is_sel: bool = sel.contains(&idx);
                let is_foc: bool = foc == Some(idx);
                let row_colors: SurfaceColors = Self::option_colors(live_p, is_sel, is_foc);
                let row_hover_colors: SurfaceColors = Self::option_colors(live_p, is_sel, true);
                let cur_item_ov: Option<Style> = if is_sel {
                    EuvPartStyles::combine_optional(item_ov, active_item_ov)
                } else {
                    item_ov
                };
                let cur_hover_ov: Option<Style> =
                    EuvPartStyles::combine_optional(cur_item_ov, hover_ov);
                let row_style: Style = style! {
                    Width::Size(Length::Percent(100.0))
                    Height::Size(Length::Number(live_g.get_control_sm()))
                    Space::Padding(Edges::symmetric(0.0, SPACE_SM))
                    Flex::JustifyContent(JustifyContent::SpaceBetween)
                    Flex::AlignItems(AlignItems::Center)
                    Space::Gap(Length::Number(SPACE_SM))
                    Paint::Background(row_colors.get_bg())
                    Paint::Radius(Length::Number(item_radius))
                    Interact::Cursor(CursorIcon::Pointer)
                }
                .with_overrides(cur_item_ov);
                let label_style: Style = style! {
                    Flex::Grow(FlexFactor::One)
                    Flex::Shrink(FlexFactor::One)
                    Width::Min(Length::Number(0.0))
                    Text::Size(Length::Number(13.0))
                    Text::Weight(if is_sel { FontWeight::Medium } else { FontWeight::Normal })
                    Text::Color(row_colors.get_fg())
                    Text::Overflow(TextOverflow::Ellipsis)
                }
                .with_overrides(label_ov);
                let mark_style: Style = style! {
                    Text::Size(Length::Number(12.0))
                    Text::Weight(FontWeight::SemiBold)
                    Text::Color(row_colors.get_fg())
                };
                let on_row_click = move |_: &Event| {
                    if !disabled {
                        Self::toggle_index(selected_sig, idx);
                    }
                };
                let mark_str: &str = if is_sel {
                    SELECTOR_GLYPH_CHECK
                } else {
                    SELECTOR_GLYPH_EMPTY
                };
                let row_node: NodeId = view! {
                    row {
                        style: row_style
                        role: A11yRole::ListItem
                        a11y_label: label.clone()
                        on_click: on_row_click
                        text {
                            style: label_style
                            { label.clone() }
                        }
                        text {
                            style: mark_style
                            { mark_str }
                        }
                    }
                };
                Context::current().get_scene().with_write(
                    |tree: &mut SceneTree| {
                        if let Some(rn) = tree.get_node_mut(row_node) {
                            let mut h_paint: PaintStyle = rn.style_ref().get_paint();
                            let _: &mut PaintStyle =
                                h_paint.set_background(Some(row_hover_colors.get_bg()));
                            EuvPartStyles::reapply_paint_overrides(&mut h_paint, cur_hover_ov);
                            let _: &mut SceneNode = rn.set_hover_style(Some(h_paint));
                        }
                    },
                    (),
                );
                rows.push(row_node);
            }
            if rows.is_empty() {
                let empty_fg: Color = live_p
                    .readable_foreground_with(live_p.get_muted_foreground(), live_p.get_card());
                let empty_style: Style = style! {
                    Width::Size(Length::Percent(100.0))
                    Space::Padding(Edges::all(SPACE_SM))
                    Text::Size(Length::Number(12.0))
                    Text::Color(empty_fg)
                }
                .with_overrides(empty_ov);
                let empty_node: NodeId = view! {
                    text {
                        style: empty_style
                        { MULTI_SELECT_EMPTY_TEXT }
                    }
                };
                rows.push(empty_node);
            }
            rows
        };
        let on_toggle = move |_: &Event| {
            if !disabled {
                let _: bool = open_sig.set(!open_sig.get_untracked());
            }
        };
        let paint_chev = move |bounds: Rect, display_list: &mut DisplayList| {
            paint_selector_chevron(base_tokens, bounds, display_list);
        };
        let count_text = move || -> String {
            let sel_len: usize = selected_sig.get().len();
            format!("{sel_len} / {option_count}")
        };
        let select_all_btn: NodeId = EuvButton::new(MULTI_SELECT_ACTION_ALL.to_string(), init_tok)
            .ghost()
            .small()
            .disabled(disabled)
            .on_click(move |_: &Event| {
                Self::select_all(selected_sig, option_count);
            })
            .mount();
        let clear_all_btn: NodeId = EuvButton::new(MULTI_SELECT_ACTION_CLEAR.to_string(), init_tok)
            .ghost()
            .small()
            .disabled(disabled)
            .on_click(move |_: &Event| {
                Self::clear_all(selected_sig);
            })
            .mount();
        let backdrop: NodeId =
            mount_floating_portal_backdrop(&mut ctx, open_sig, Z_INDEX_FLOATING, init_open);
        let mut trigger_node: NodeId = NodeId::default();
        let mut popover_node: NodeId = NodeId::default();
        let mut count_node: NodeId = NodeId::default();
        let root: NodeId = view! {
            column {
                style: root_style
                row {
                    node_ref: trigger_node
                    style: trigger_style
                    role: A11yRole::Button
                    a11y_label: MULTI_SELECT_TRIGGER_A11Y.to_string()
                    a11y_disabled: disabled
                    on_click: on_toggle
                    row {
                        style: chips_wrap_style
                        bind_children: build_chips
                    }
                    canvas {
                        style: chevron_style
                        painter: paint_chev
                    }
                }
                portal {
                    node_ref: popover_node
                    style: popover_style
                    role: A11yRole::Menu
                    a11y_label: MULTI_SELECT_OVERLAY_NAME.to_string()
                    EuvInput {
                        value: query_sig
                        placeholder: MULTI_SELECT_SEARCH_PLACEHOLDER.to_string()
                        tokens: init_tok
                    }
                    row {
                        style: toolbar_style
                        row {
                            style: toolbar_actions_style
                            { select_all_btn }
                            { clear_all_btn }
                        }
                        text {
                            node_ref: count_node
                            style: count_text_style
                            { count_text }
                        }
                    }
                    column {
                        style: list_col_style
                        role: A11yRole::List
                        bind_children: build_options
                    }
                }
                { backdrop }
            }
        };
        let opts_key: Rc<[String]> = Rc::clone(&options_rc);
        let on_key_nav = move |ui_event: &Event| {
            if disabled {
                return;
            }
            let EventKind::KeyDown(code, _) = ui_event.get_kind() else {
                return;
            };
            match code {
                KeyCode::Escape | KeyCode::Back => {
                    let _: bool = open_sig.set_if_changed(false);
                }
                KeyCode::ArrowDown | KeyCode::ArrowUp => {
                    if !open_sig.get_untracked() {
                        let _: bool = open_sig.set_if_changed(true);
                    }
                    let q: String = query_sig.get_untracked();
                    let visible: Vec<usize> = opts_key
                        .iter()
                        .enumerate()
                        .filter(|(_, lbl): &(usize, &String)| selector_matches_query(lbl, &q))
                        .map(|(i, _): (usize, &String)| i)
                        .collect::<Vec<usize>>();
                    if visible.is_empty() {
                        let _: bool = focused_idx.set_if_changed(None);
                        return;
                    }
                    let cur: Option<usize> = focused_idx.get_untracked();
                    let cur_pos: Option<usize> =
                        cur.and_then(|c: usize| visible.iter().position(|v: &usize| *v == c));
                    let next_pos: usize = match (code, cur_pos) {
                        (KeyCode::ArrowDown, Some(p)) => (p + 1) % visible.len(),
                        (KeyCode::ArrowDown, None) => 0,
                        (KeyCode::ArrowUp, Some(p)) => (p + visible.len() - 1) % visible.len(),
                        (KeyCode::ArrowUp, None) => visible.len() - 1,
                        _ => 0,
                    };
                    let _: bool = focused_idx.set_if_changed(Some(visible[next_pos]));
                }
                KeyCode::Enter => {
                    if let Some(active) = focused_idx.get_untracked() {
                        Self::toggle_index(selected_sig, active);
                    }
                }
                _ => {}
            }
        };
        ctx.on_key(trigger_node, on_key_nav.clone());
        ctx.on_key(popover_node, on_key_nav);
        let vp_sig: Signal<Size> = ctx.get_viewport_size();
        let safe_sig: Signal<SafeAreaInsets> = ctx.get_safe_area();
        let handle_open: SceneHandle = ctx.get_scene().clone();
        let handle_theme: SceneHandle = ctx.get_scene().clone();
        let (scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
            let _: Effect =
                EuvOverlayStack::bind_signal(open_sig, MULTI_SELECT_OVERLAY_NAME, Z_INDEX_FLOATING);
            let _: Effect = bind_floating_portal_effect(
                ctx.clone(),
                handle_open,
                open_sig,
                vp_sig,
                safe_sig,
                FloatingPortalAnchor {
                    trigger: trigger_node,
                    popup: popover_node,
                    backdrop: Some(backdrop),
                    match_trigger_width: true,
                    max_height_cap: FLOATING_PORTAL_MAX_HEIGHT,
                    extra_dirty: None,
                },
                init_open,
            );
            Effect::new(move || {
                let live_tok: ThemeTokens = use_live_tokens(base_tokens);
                let live_p: ThemePalette = live_tok.get_palette();
                let live_g: ThemeGeometry = live_tok.get_geometry();
                let t_idle: SurfaceColors = Self::trigger_colors(live_p, false);
                let t_hov: SurfaceColors = Self::trigger_colors(live_p, true);
                let c_surf: SurfaceColors = live_p.surface(SurfaceRole::Card);
                let m_fg: Color =
                    live_p.readable_foreground_with(live_p.get_muted_foreground(), c_surf.get_bg());
                handle_theme.with_write(
                    |tree: &mut SceneTree| {
                        if let Some(tn) = tree.get_node_mut(trigger_node) {
                            let _: &mut PaintStyle = tn
                                .get_mut_style()
                                .get_mut_paint()
                                .set_background(Some(t_idle.get_bg()))
                                .set_border(Border::new(
                                    live_g.get_border_width(),
                                    t_idle.get_border(),
                                ));
                            EuvPartStyles::reapply_paint_overrides(
                                tn.get_mut_style().get_mut_paint(),
                                trigger_ov,
                            );
                            let mut h_paint: PaintStyle = tn.style_ref().get_paint();
                            let _: &mut PaintStyle = h_paint.set_background(Some(t_hov.get_bg()));
                            EuvPartStyles::reapply_paint_overrides(&mut h_paint, trigger_ov);
                            let _: &mut SceneNode = tn.set_hover_style(Some(h_paint));
                            tree.mark_dirty(trigger_node, DIRTY_PAINT);
                        }
                        if let Some(pn) = tree.get_node_mut(popover_node) {
                            let _: &mut PaintStyle = pn
                                .get_mut_style()
                                .get_mut_paint()
                                .set_background(Some(c_surf.get_bg()))
                                .set_border(Border::new(
                                    live_g.get_border_width(),
                                    c_surf.get_border(),
                                ));
                            EuvPartStyles::reapply_paint_overrides(
                                pn.get_mut_style().get_mut_paint(),
                                popover_ov,
                            );
                            tree.mark_dirty(popover_node, DIRTY_PAINT);
                        }
                        if let Some(cn) = tree.get_node_mut(count_node) {
                            let _: &mut TextStyle =
                                cn.get_mut_style().get_mut_text().set_color(m_fg);
                            EuvPartStyles::reapply_text_overrides(
                                cn.get_mut_style().get_mut_text(),
                                helper_ov,
                            );
                            tree.mark_dirty(count_node, DIRTY_PAINT);
                        }
                    },
                    (),
                );
            })
        });
        ctx.get_scene().with_write(
            |tree: &mut SceneTree| {
                mark_theme_owned(tree, &[trigger_node, popover_node, count_node]);
                tree.attach_scope(root, scope);
            },
            (),
        );
        root
    }
}

/// Fluent builders and safe optional getters for `EuvRichSelectOption`.
impl EuvRichSelectOption {
    /// Attaches a muted subtitle description fluently.
    ///
    /// # Arguments
    ///
    /// - `TextValue` - Subtitle text.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated option descriptor.
    #[must_use]
    pub fn description<TextValue>(mut self, description: TextValue) -> Self
    where
        TextValue: Into<String>,
    {
        let _: &mut Self = self.set_description(description.into());
        self
    }

    /// Attaches a leading color swatch fluently.
    ///
    /// # Arguments
    ///
    /// - `Color` - Leading swatch fill color.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated option descriptor.
    #[must_use]
    pub fn swatch(mut self, color: Color) -> Self {
        let _: &mut Self = self.set_swatch(Some(color));
        self
    }

    /// Attaches a leading native vector icon fluently.
    ///
    /// # Arguments
    ///
    /// - `EuvIconName` - Leading vector icon identifier.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated option descriptor.
    #[must_use]
    pub fn icon(mut self, icon: EuvIconName) -> Self {
        let _: &mut Self = self.set_icon(Some(icon));
        self
    }

    /// Attaches a leading avatar monogram fluently.
    ///
    /// # Arguments
    ///
    /// - `TextValue` - Avatar initials string.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated option descriptor.
    #[must_use]
    pub fn avatar<TextValue>(mut self, avatar: TextValue) -> Self
    where
        TextValue: Into<String>,
    {
        let _: &mut Self = self.set_avatar(avatar.into());
        self
    }

    /// Returns the optional leading swatch color without panicking.
    ///
    /// # Returns
    ///
    /// - `Option<Color>` - Configured swatch color if set.
    #[must_use]
    pub fn swatch_color(&self) -> Option<Color> {
        let Self { swatch, .. } = self;
        *swatch
    }

    /// Returns the optional leading vector icon name without panicking.
    ///
    /// # Returns
    ///
    /// - `Option<EuvIconName>` - Configured vector icon if set.
    #[must_use]
    pub fn icon_name(&self) -> Option<EuvIconName> {
        let Self { icon, .. } = self;
        *icon
    }
}

/// Callback builder and contrast-safe state helpers for `EuvRichSelect`.
impl EuvRichSelect {
    /// Attaches a change callback invoked with the newly selected option value string.
    ///
    /// # Arguments
    ///
    /// - `CallbackFn` - Closure receiving `&str`.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated rich select component.
    #[must_use]
    pub fn on_change<CallbackFn>(mut self, callback: CallbackFn) -> Self
    where
        CallbackFn: FnMut(&str) + 'static,
    {
        let _: &mut Self = self.set_on_change(Some(Rc::new(RefCell::new(callback))));
        self
    }

    /// Resolves contrast-safe, hover-invariant colors for the rich select trigger.
    ///
    /// # Arguments
    ///
    /// - `ThemePalette` - Active theme palette.
    /// - `bool` - Whether the pointer hovers the trigger.
    ///
    /// # Returns
    ///
    /// - `SurfaceColors` - Paired `(bg, fg, border)` colors.
    #[must_use]
    pub fn trigger_colors(palette: ThemePalette, hovered: bool) -> SurfaceColors {
        palette.interaction_colors(InteractionRole::OutlineSurface, false, hovered, false)
    }

    /// Resolves contrast-safe, hover-invariant colors for one rich select option row.
    ///
    /// # Arguments
    ///
    /// - `ThemePalette` - Active theme palette.
    /// - `bool` - Whether this option is currently active.
    /// - `bool` - Whether the pointer or keyboard highlight targets this option.
    ///
    /// # Returns
    ///
    /// - `SurfaceColors` - Paired `(bg, fg, border)` colors.
    #[must_use]
    pub fn option_colors(palette: ThemePalette, active: bool, hovered: bool) -> SurfaceColors {
        palette.interaction_colors(InteractionRole::OptionItem, active, hovered, false)
    }
}

/// Component rendering implementation for [`EuvRichSelect`].
impl EuvRichSelect {
    /// Renders `EuvRichSelect` into the ambient framework-managed `Context`.
    ///
    /// # Returns
    ///
    /// - `NodeId` - Mounted root scene node handle.
    pub fn render(&self) -> NodeId {
        let mut ctx: Context = Context::current();
        let base_tokens: ThemeTokens = self.get_tokens();
        let init_tok: ThemeTokens = live_tokens_untracked(base_tokens);
        let init_palette: ThemePalette = init_tok.get_palette();
        let init_geometry: ThemeGeometry = init_tok.get_geometry();
        let selected_sig: Signal<String> = self.get_selected();
        let open_sig: Signal<bool> = self.get_open();
        let disabled: bool = self.get_disabled();
        let max_menu_h: f32 = self.get_max_menu_height();
        let Self {
            options,
            placeholder,
            trigger_a11y_label,
            on_change,
            style,
            parts,
            ..
        } = self;
        let trigger_ov: Option<Style> = parts.get(EuvUiPart::Trigger);
        let popover_ov: Option<Style> = EuvPartStyles::combine_optional(
            parts.get(EuvUiPart::Menu),
            parts.get(EuvUiPart::Popover),
        );
        let list_ov: Option<Style> = parts.get(EuvUiPart::List);
        let placeholder_ov: Option<Style> = parts.get(EuvUiPart::Placeholder);
        let item_ov: Option<Style> = parts.get(EuvUiPart::Item);
        let active_item_ov: Option<Style> = parts.get(EuvUiPart::ActiveItem);
        let hover_ov: Option<Style> = parts.get(EuvUiPart::ItemHover);
        let label_ov: Option<Style> = EuvPartStyles::combine_optional(
            parts.get(EuvUiPart::Text),
            parts.get(EuvUiPart::Label),
        );
        let desc_ov: Option<Style> = parts.get(EuvUiPart::Description);
        let resolved_placeholder: String = if placeholder.trim().is_empty() {
            RICH_SELECT_DEFAULT_PLACEHOLDER.to_string()
        } else {
            placeholder.clone()
        };
        let resolved_trigger_a11y: String = if trigger_a11y_label.trim().is_empty() {
            RICH_SELECT_TRIGGER_A11Y.to_string()
        } else {
            trigger_a11y_label.clone()
        };
        let options_rc: Rc<[EuvRichSelectOption]> = Rc::from(options.as_slice());
        let on_change_cb: Option<EuvFormsStrCallback> = on_change.clone();
        let focused_idx: Signal<Option<usize>> = Signal::new(None);
        let init_open: bool = open_sig.get_untracked();
        let trigger_idle: SurfaceColors = Self::trigger_colors(init_palette, false);
        let card_surface: SurfaceColors = init_palette.surface(SurfaceRole::Card);
        let root_base_style: Style = style! {
            Width::Size(Length::Percent(100.0))
            Space::Gap(Length::Number(SPACE_XS))
            if disabled { Paint::Opacity(Opacity::Number(SELECTOR_DISABLED_OPACITY)) } else { Paint::Opacity(Opacity::Opaque) }
            Interact::Cursor(if disabled { CursorIcon::NotAllowed } else { CursorIcon::Default })
        };
        let root_style: Style = parts.apply_root(root_base_style, *style);
        let trigger_style: Style = style! {
            Width::Size(Length::Percent(100.0))
            Height::Min(Length::Number(init_geometry.get_control_md()))
            Space::Padding(Edges::symmetric(SPACE_XS, SPACE_MD))
            Flex::JustifyContent(JustifyContent::SpaceBetween)
            Flex::AlignItems(AlignItems::Center)
            Space::Gap(Length::Number(SPACE_SM))
            Paint::Background(trigger_idle.get_bg())
            Paint::Border(Border::new(init_geometry.get_border_width(), trigger_idle.get_border()))
            Paint::Radius(Length::Number(init_geometry.get_radius_md()))
            Layout::Overflow(Overflow::Hidden)
            Interact::Cursor(if disabled { CursorIcon::NotAllowed } else { CursorIcon::Pointer })
        }
        .with_overrides(trigger_ov);
        let trigger_inner_style: Style = style! {
            Flex::Grow(FlexFactor::One)
            Flex::Shrink(FlexFactor::One)
            Width::Min(Length::Number(0.0))
            Flex::AlignItems(AlignItems::Center)
            Space::Gap(Length::Number(SPACE_SM))
        };
        let chevron_style: Style = style! {
            Width::Size(Length::Number(12.0))
            Height::Size(Length::Number(12.0))
            Flex::Shrink(FlexFactor::None)
        };
        let popover_style: Style = style! {
            Layout::Display(if init_open { Display::Flex } else { Display::None })
            Interact::PointerEvents(if init_open { PointerEvents::Auto } else { PointerEvents::None })
            Flex::Direction(FlexDirection::Column)
            Layout::Position(if init_open { Position::Absolute } else { Position::Fixed })
            Space::Inset(Inset::new(Some(init_geometry.get_control_md() + FLOATING_PORTAL_GAP), None, None, Some(0.0)))
            Width::Size(Length::Percent(100.0))
            Space::Padding(Edges::all(CONTROL_INSET))
            Space::Gap(Length::Number(CONTROL_INSET))
            Paint::Background(card_surface.get_bg())
            Paint::Border(Border::new(init_geometry.get_border_width(), card_surface.get_border()))
            Paint::Radius(Length::Number(init_geometry.get_radius_lg()))
            Layout::Overflow(Overflow::Scroll)
            Interact::StopEvent(Toggle::On)
            Interact::StopScroll(Toggle::On)
            Layout::ZIndex(ZIndex::Layer(Z_INDEX_FLOATING))
        }
        .with_overrides(popover_ov);
        let opts_for_trig: Rc<[EuvRichSelectOption]> = Rc::clone(&options_rc);
        let ph_for_trig: String = resolved_placeholder;
        let build_trigger_content = move || -> Vec<NodeId> {
            let live_tok: ThemeTokens = use_live_tokens(base_tokens);
            let live_p: ThemePalette = live_tok.get_palette();
            let trig_colors: SurfaceColors = Self::trigger_colors(live_p, false);
            let cur_val: String = selected_sig.get();
            let found: Option<&EuvRichSelectOption> = opts_for_trig
                .iter()
                .find(|opt: &&EuvRichSelectOption| opt.get_value().as_str() == cur_val.as_str());
            let Some(active_opt) = found else {
                let ph_fg: Color = live_p
                    .readable_foreground_with(live_p.get_muted_foreground(), trig_colors.get_bg());
                let ph_style: Style = style! {
                    Text::Size(Length::Number(13.0))
                    Text::Color(ph_fg)
                    Text::Overflow(TextOverflow::Ellipsis)
                }
                .with_overrides(placeholder_ov);
                let ph_node: NodeId = view! {
                    text {
                        style: ph_style
                        { ph_for_trig.clone() }
                    }
                };
                return vec![ph_node];
            };
            let mut nodes: Vec<NodeId> = Vec::with_capacity(2);
            if let Some(lead) = build_rich_leading_node(active_opt, live_tok, trig_colors.get_fg())
            {
                nodes.push(lead);
            }
            let lbl_style: Style = style! {
                Flex::Grow(FlexFactor::One)
                Flex::Shrink(FlexFactor::One)
                Width::Min(Length::Number(0.0))
                Text::Size(Length::Number(13.0))
                Text::Weight(FontWeight::Medium)
                Text::Color(trig_colors.get_fg())
                Text::Overflow(TextOverflow::Ellipsis)
            }
            .with_overrides(label_ov);
            let lbl_node: NodeId = view! {
                text {
                    style: lbl_style
                    { active_opt.get_label().clone() }
                }
            };
            nodes.push(lbl_node);
            nodes
        };
        let opts_for_rows: Rc<[EuvRichSelectOption]> = Rc::clone(&options_rc);
        let cb_for_rows: Option<EuvFormsStrCallback> = on_change_cb.clone();
        let build_option_rows = move || -> Vec<NodeId> {
            if !open_sig.get() {
                return Vec::new();
            }
            let live_tok: ThemeTokens = use_live_tokens(base_tokens);
            let live_p: ThemePalette = live_tok.get_palette();
            let live_g: ThemeGeometry = live_tok.get_geometry();
            let item_radius: f32 = concentric_radius(live_g.get_radius_lg(), CONTROL_INSET);
            let cur_val: String = selected_sig.get();
            let foc: Option<usize> = focused_idx.get();
            let mut rows: Vec<NodeId> = Vec::with_capacity(opts_for_rows.len());
            for (idx, opt) in opts_for_rows.iter().enumerate() {
                let is_active: bool = opt.get_value().as_str() == cur_val.as_str();
                let is_foc: bool = foc == Some(idx);
                let row_colors: SurfaceColors = Self::option_colors(live_p, is_active, is_foc);
                let row_hover: SurfaceColors = Self::option_colors(live_p, is_active, true);
                let cur_item_ov: Option<Style> = if is_active {
                    EuvPartStyles::combine_optional(item_ov, active_item_ov)
                } else {
                    item_ov
                };
                let cur_hover_ov: Option<Style> =
                    EuvPartStyles::combine_optional(cur_item_ov, hover_ov);
                let eff_bg: Color = blend_over(row_colors.get_bg(), live_p.get_card());
                let desc_fg: Color = if is_active {
                    row_colors.get_fg()
                } else {
                    live_p.readable_foreground_with(live_p.get_muted_foreground(), eff_bg)
                };
                let row_style: Style = style! {
                    Width::Size(Length::Percent(100.0))
                    Height::Min(Length::Number(live_g.get_control_sm()))
                    Space::Padding(Edges::symmetric(SPACE_XS, SPACE_SM))
                    Flex::JustifyContent(JustifyContent::SpaceBetween)
                    Flex::AlignItems(AlignItems::Center)
                    Space::Gap(Length::Number(SPACE_SM))
                    Paint::Background(row_colors.get_bg())
                    Paint::Radius(Length::Number(item_radius))
                    Interact::Cursor(CursorIcon::Pointer)
                }
                .with_overrides(cur_item_ov);
                let left_style: Style = style! {
                    Flex::Grow(FlexFactor::One)
                    Flex::Shrink(FlexFactor::One)
                    Width::Min(Length::Number(0.0))
                    Flex::AlignItems(AlignItems::Center)
                    Space::Gap(Length::Number(SPACE_SM))
                };
                let txt_col_style: Style = style! {
                    Flex::Grow(FlexFactor::One)
                    Flex::Shrink(FlexFactor::One)
                    Width::Min(Length::Number(0.0))
                    Space::Gap(Length::Number(2.0))
                };
                let lbl_style: Style = style! {
                    Text::Size(Length::Number(13.0))
                    Text::Weight(if is_active { FontWeight::SemiBold } else { FontWeight::Normal })
                    Text::Color(row_colors.get_fg())
                    Text::Overflow(TextOverflow::Ellipsis)
                }
                .with_overrides(label_ov);
                let desc_style: Style = style! {
                    Text::Size(Length::Number(11.0))
                    Text::Color(desc_fg)
                    Text::Overflow(TextOverflow::Ellipsis)
                }
                .with_overrides(desc_ov);
                let opt_val: String = opt.get_value().clone();
                let opt_lbl: String = opt.get_label().clone();
                let opt_desc: String = opt.get_description().clone();
                let cb_click: Option<EuvFormsStrCallback> = cb_for_rows.clone();
                let on_pick = move |_: &Event| {
                    if disabled {
                        return;
                    }
                    let _: bool = selected_sig.set_if_changed(opt_val.clone());
                    let _: bool = open_sig.set_if_changed(false);
                    if let Some(cb) = cb_click.as_ref()
                        && let Ok(mut func) = cb.try_borrow_mut()
                    {
                        func(&opt_val);
                    }
                };
                let leading_opt: Option<NodeId> =
                    build_rich_leading_node(opt, live_tok, row_colors.get_fg());
                let check_override: Style = style! {
                    Text::Color(row_colors.get_fg())
                    Flex::Shrink(FlexFactor::None)
                };
                let check_node: Option<NodeId> = if is_active {
                    Some(view! {
                        EuvIcon {
                            symbol: String::new()
                            size: 14.0
                            icon: Some(EuvIconName::Check)
                            style: Some(check_override)
                        }
                    })
                } else {
                    None
                };
                let mut left_box: NodeId = NodeId::default();
                let row_node: NodeId = view! {
                    row {
                        style: row_style
                        role: A11yRole::ListItem
                        a11y_label: opt_lbl.clone()
                        on_click: on_pick
                        row {
                            node_ref: left_box
                            style: left_style
                        }
                        if let Some(chk) = check_node {
                            { chk }
                        }
                    }
                };
                let txt_col: NodeId = view! {
                    column {
                        style: txt_col_style
                        text {
                            style: lbl_style
                            { opt_lbl }
                        }
                        if !opt_desc.is_empty() {
                            text {
                                style: desc_style
                                { opt_desc }
                            }
                        }
                    }
                };
                Context::current().get_scene().with_write(
                    |tree: &mut SceneTree| {
                        let mut left_children: Vec<NodeId> = Vec::with_capacity(2);
                        if let Some(lead_id) = leading_opt {
                            left_children.push(lead_id);
                        }
                        left_children.push(txt_col);
                        tree.append_children(left_box, &left_children);
                        if let Some(rn) = tree.get_node_mut(row_node) {
                            let mut h_paint: PaintStyle = rn.style_ref().get_paint();
                            let _: &mut PaintStyle =
                                h_paint.set_background(Some(row_hover.get_bg()));
                            EuvPartStyles::reapply_paint_overrides(&mut h_paint, cur_hover_ov);
                            let _: &mut SceneNode = rn.set_hover_style(Some(h_paint));
                        }
                    },
                    (),
                );
                rows.push(row_node);
            }
            rows
        };
        let on_toggle = move |_: &Event| {
            if !disabled {
                let _: bool = open_sig.set(!open_sig.get_untracked());
            }
        };
        let paint_chev = move |bounds: Rect, display_list: &mut DisplayList| {
            paint_selector_chevron(base_tokens, bounds, display_list);
        };
        let backdrop: NodeId =
            mount_floating_portal_backdrop(&mut ctx, open_sig, Z_INDEX_FLOATING, init_open);
        let mut trigger_node: NodeId = NodeId::default();
        let mut popover_node: NodeId = NodeId::default();
        let menu_scroll_style: Style = style! {
            Flex::Direction(FlexDirection::Column)
            Width::Size(Length::Percent(100.0))
            Height::Size(Length::Number(max_menu_h.max(120.0)))
            Height::Max(Length::Number(max_menu_h.max(120.0)))
            Space::Gap(Length::Number(CONTROL_INSET))
        }
        .with_overrides(list_ov);
        let root: NodeId = if max_menu_h > 0.0 {
            view! {
                column {
                    style: root_style
                    row {
                        node_ref: trigger_node
                        style: trigger_style
                        role: A11yRole::Button
                        a11y_label: resolved_trigger_a11y.clone()
                        a11y_disabled: disabled
                        on_click: on_toggle
                        row {
                            style: trigger_inner_style
                            bind_children: build_trigger_content
                        }
                        canvas {
                            style: chevron_style
                            painter: paint_chev
                        }
                    }
                    portal {
                        node_ref: popover_node
                        style: popover_style
                        role: A11yRole::Menu
                        a11y_label: resolved_trigger_a11y
                        scroll {
                            style: menu_scroll_style
                            bind_children: build_option_rows
                        }
                    }
                    { backdrop }
                }
            }
        } else {
            view! {
                column {
                    style: root_style
                    row {
                        node_ref: trigger_node
                        style: trigger_style
                        role: A11yRole::Button
                        a11y_label: resolved_trigger_a11y
                        a11y_disabled: disabled
                        on_click: on_toggle
                        row {
                            style: trigger_inner_style
                            bind_children: build_trigger_content
                        }
                        canvas {
                            style: chevron_style
                            painter: paint_chev
                        }
                    }
                    portal {
                        node_ref: popover_node
                        style: popover_style
                        role: A11yRole::Menu
                        a11y_label: RICH_SELECT_OVERLAY_NAME.to_string()
                        bind_children: build_option_rows
                    }
                    { backdrop }
                }
            }
        };
        let opts_key: Rc<[EuvRichSelectOption]> = Rc::clone(&options_rc);
        let cb_key: Option<EuvFormsStrCallback> = on_change_cb;
        let on_key_nav = move |ui_event: &Event| {
            if disabled {
                return;
            }
            let EventKind::KeyDown(code, _) = ui_event.get_kind() else {
                return;
            };
            match code {
                KeyCode::Escape | KeyCode::Back => {
                    let _: bool = open_sig.set_if_changed(false);
                }
                KeyCode::ArrowDown | KeyCode::ArrowUp => {
                    if opts_key.is_empty() {
                        return;
                    }
                    if !open_sig.get_untracked() {
                        let _: bool = open_sig.set_if_changed(true);
                    }
                    let cur: Option<usize> = focused_idx.get_untracked().or_else(|| {
                        let sel_val: String = selected_sig.get_untracked();
                        opts_key.iter().position(|opt: &EuvRichSelectOption| {
                            opt.get_value().as_str() == sel_val.as_str()
                        })
                    });
                    let len: usize = opts_key.len();
                    let next: usize = match (code, cur) {
                        (KeyCode::ArrowDown, Some(i)) => (i + 1) % len,
                        (KeyCode::ArrowDown, None) => 0,
                        (KeyCode::ArrowUp, Some(i)) => (i + len - 1) % len,
                        (KeyCode::ArrowUp, None) => len - 1,
                        _ => 0,
                    };
                    let _: bool = focused_idx.set_if_changed(Some(next));
                }
                KeyCode::Enter => {
                    if let Some(idx) = focused_idx.get_untracked()
                        && let Some(opt) = opts_key.get(idx)
                    {
                        let next_val: String = opt.get_value().clone();
                        let _: bool = selected_sig.set_if_changed(next_val.clone());
                        let _: bool = open_sig.set_if_changed(false);
                        if let Some(cb) = cb_key.as_ref()
                            && let Ok(mut func) = cb.try_borrow_mut()
                        {
                            func(&next_val);
                        }
                    }
                }
                _ => {}
            }
        };
        ctx.on_key(trigger_node, on_key_nav.clone());
        ctx.on_key(popover_node, on_key_nav);
        let vp_sig: Signal<Size> = ctx.get_viewport_size();
        let safe_sig: Signal<SafeAreaInsets> = ctx.get_safe_area();
        let handle_open: SceneHandle = ctx.get_scene().clone();
        let handle_theme: SceneHandle = ctx.get_scene().clone();
        let (scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
            let _: Effect =
                EuvOverlayStack::bind_signal(open_sig, RICH_SELECT_OVERLAY_NAME, Z_INDEX_FLOATING);
            let _: Effect = bind_floating_portal_effect(
                ctx.clone(),
                handle_open,
                open_sig,
                vp_sig,
                safe_sig,
                FloatingPortalAnchor {
                    trigger: trigger_node,
                    popup: popover_node,
                    backdrop: Some(backdrop),
                    match_trigger_width: true,
                    max_height_cap: if max_menu_h > 0.0 {
                        0.0
                    } else {
                        FLOATING_PORTAL_MAX_HEIGHT
                    },
                    extra_dirty: None,
                },
                init_open,
            );
            Effect::new(move || {
                let live_tok: ThemeTokens = use_live_tokens(base_tokens);
                let live_p: ThemePalette = live_tok.get_palette();
                let live_g: ThemeGeometry = live_tok.get_geometry();
                let t_idle: SurfaceColors = Self::trigger_colors(live_p, false);
                let t_hov: SurfaceColors = Self::trigger_colors(live_p, true);
                let c_surf: SurfaceColors = live_p.surface(SurfaceRole::Card);
                handle_theme.with_write(
                    |tree: &mut SceneTree| {
                        if let Some(tn) = tree.get_node_mut(trigger_node) {
                            let _: &mut PaintStyle = tn
                                .get_mut_style()
                                .get_mut_paint()
                                .set_background(Some(t_idle.get_bg()))
                                .set_border(Border::new(
                                    live_g.get_border_width(),
                                    t_idle.get_border(),
                                ));
                            EuvPartStyles::reapply_paint_overrides(
                                tn.get_mut_style().get_mut_paint(),
                                trigger_ov,
                            );
                            let mut h_paint: PaintStyle = tn.style_ref().get_paint();
                            let _: &mut PaintStyle = h_paint.set_background(Some(t_hov.get_bg()));
                            EuvPartStyles::reapply_paint_overrides(&mut h_paint, trigger_ov);
                            let _: &mut SceneNode = tn.set_hover_style(Some(h_paint));
                            tree.mark_dirty(trigger_node, DIRTY_PAINT);
                        }
                        if let Some(pn) = tree.get_node_mut(popover_node) {
                            let _: &mut PaintStyle = pn
                                .get_mut_style()
                                .get_mut_paint()
                                .set_background(Some(c_surf.get_bg()))
                                .set_border(Border::new(
                                    live_g.get_border_width(),
                                    c_surf.get_border(),
                                ));
                            EuvPartStyles::reapply_paint_overrides(
                                pn.get_mut_style().get_mut_paint(),
                                popover_ov,
                            );
                            tree.mark_dirty(popover_node, DIRTY_PAINT);
                        }
                    },
                    (),
                );
            })
        });
        ctx.get_scene().with_write(
            |tree: &mut SceneTree| {
                mark_theme_owned(tree, &[trigger_node, popover_node]);
                tree.attach_scope(root, scope);
            },
            (),
        );
        root
    }
}

/// Fluent hierarchy builders for `EuvCascaderOption`.
impl EuvCascaderOption {
    /// Sets the child options slice fluently.
    ///
    /// # Arguments
    ///
    /// - `Vec<Self>` - Child tree nodes.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated cascader node.
    #[must_use]
    pub fn children(mut self, children: Vec<Self>) -> Self {
        let _: &mut Self = self.set_children(children);
        self
    }

    /// Appends a single child node fluently.
    ///
    /// # Arguments
    ///
    /// - `Self` - Child node to append.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated cascader node.
    #[must_use]
    pub fn child(mut self, child: Self) -> Self {
        self.get_mut_children().push(child);
        self
    }
}

/// Path resolution, multi-column expansion, and contrast-safe color helpers for `EuvCascader`.
impl EuvCascader {
    /// Resolves a value path (`["us", "ca", "sf"]`) into a human-readable `" / "` breadcrumb label.
    ///
    /// # Arguments
    ///
    /// - `&[EuvCascaderOption]` - Root cascader tree.
    /// - `&[String]` - Ordered selected value segments.
    ///
    /// # Returns
    ///
    /// - `String` - Breadcrumb string (empty if `path` is empty).
    #[must_use]
    pub fn resolve_breadcrumb(options: &[EuvCascaderOption], path: &[String]) -> String {
        let mut labels: Vec<&str> = Vec::with_capacity(path.len());
        let mut level: &[EuvCascaderOption] = options;
        for seg in path.iter() {
            let found: Option<&EuvCascaderOption> = level
                .iter()
                .find(|opt: &&EuvCascaderOption| opt.get_value().as_str() == seg.as_str());
            if let Some(node) = found {
                labels.push(node.get_label().as_str());
                level = node.get_children().as_slice();
            } else {
                labels.push(seg.as_str());
                break;
            }
        }
        labels.join(CASCADER_BREADCRUMB_SEP)
    }

    /// Computes the ordered slice of visible drill-down columns for `active_path`.
    ///
    /// # Arguments
    ///
    /// - `&'a [EuvCascaderOption]` - Root cascader tree.
    /// - `&[String]` - Active expanded value segments.
    ///
    /// # Returns
    ///
    /// - `Vec<&'a [EuvCascaderOption]>` - Non-empty column slices from depth 0 downward.
    #[must_use]
    pub fn columns_for_path<'a>(
        options: &'a [EuvCascaderOption],
        active_path: &[String],
    ) -> Vec<&'a [EuvCascaderOption]> {
        let mut columns: Vec<&'a [EuvCascaderOption]> = Vec::new();
        if options.is_empty() {
            return columns;
        }
        let mut current: &'a [EuvCascaderOption] = options;
        columns.push(current);
        for seg in active_path.iter() {
            let found: Option<&'a EuvCascaderOption> = current
                .iter()
                .find(|opt: &&EuvCascaderOption| opt.get_value().as_str() == seg.as_str());
            let Some(node) = found else {
                break;
            };
            if node.get_children().is_empty() {
                break;
            }
            current = node.get_children().as_slice();
            columns.push(current);
        }
        columns
    }

    /// Resolves contrast-safe, hover-invariant colors for one cascader option row.
    ///
    /// # Arguments
    ///
    /// - `ThemePalette` - Active theme palette.
    /// - `bool` - Whether this node is on the active path.
    /// - `bool` - Whether the pointer hovers this node.
    ///
    /// # Returns
    ///
    /// - `SurfaceColors` - Paired `(bg, fg, border)` colors.
    #[must_use]
    pub fn option_colors(palette: ThemePalette, active: bool, hovered: bool) -> SurfaceColors {
        palette.interaction_colors(InteractionRole::OptionItem, active, hovered, false)
    }
}

/// Component rendering implementation for [`EuvCascader`].
impl EuvCascader {
    /// Renders `EuvCascader` into the ambient framework-managed `Context`.
    ///
    /// # Returns
    ///
    /// - `NodeId` - Mounted root scene node handle.
    pub fn render(&self) -> NodeId {
        let mut ctx: Context = Context::current();
        let base_tokens: ThemeTokens = self.get_tokens();
        let init_tok: ThemeTokens = live_tokens_untracked(base_tokens);
        let init_palette: ThemePalette = init_tok.get_palette();
        let init_geometry: ThemeGeometry = init_tok.get_geometry();
        let selected_path_sig: Signal<Vec<String>> = self.get_selected_path();
        let open_sig: Signal<bool> = self.get_open();
        let change_on_select: bool = self.get_change_on_select();
        let disabled: bool = self.get_disabled();
        let Self {
            options,
            placeholder,
            style,
            parts,
            ..
        } = self;
        let trigger_ov: Option<Style> = parts.get(EuvUiPart::Trigger);
        let popover_ov: Option<Style> = EuvPartStyles::combine_optional(
            parts.get(EuvUiPart::Menu),
            parts.get(EuvUiPart::Popover),
        );
        let close_ov: Option<Style> = parts.get(EuvUiPart::CloseButton);
        let col_ov: Option<Style> = parts.get(EuvUiPart::Column);
        let item_ov: Option<Style> = parts.get(EuvUiPart::Item);
        let active_item_ov: Option<Style> = parts.get(EuvUiPart::ActiveItem);
        let hover_ov: Option<Style> = parts.get(EuvUiPart::ItemHover);
        let label_ov: Option<Style> = EuvPartStyles::combine_optional(
            parts.get(EuvUiPart::Text),
            parts.get(EuvUiPart::Label),
        );
        let resolved_placeholder: String = if placeholder.trim().is_empty() {
            CASCADER_DEFAULT_PLACEHOLDER.to_string()
        } else {
            placeholder.clone()
        };
        let options_rc: Rc<[EuvCascaderOption]> = Rc::from(options.as_slice());
        let browse_path_sig: Signal<Vec<String>> = Signal::new(selected_path_sig.get_untracked());
        let init_open: bool = open_sig.get_untracked();
        let init_empty: bool = selected_path_sig.get_untracked().is_empty();
        let trigger_idle: SurfaceColors =
            init_palette.interaction_colors(InteractionRole::OutlineSurface, false, false, false);
        let card_surface: SurfaceColors = init_palette.surface(SurfaceRole::Card);
        let clear_idle: SurfaceColors =
            init_palette.interaction_colors(InteractionRole::GhostSurface, false, false, false);
        let root_base_style: Style = style! {
            Width::Size(Length::Percent(100.0))
            Space::Gap(Length::Number(SPACE_XS))
            if disabled { Paint::Opacity(Opacity::Number(SELECTOR_DISABLED_OPACITY)) } else { Paint::Opacity(Opacity::Opaque) }
            Interact::Cursor(if disabled { CursorIcon::NotAllowed } else { CursorIcon::Default })
        };
        let root_style: Style = parts.apply_root(root_base_style, *style);
        let trigger_style: Style = style! {
            Width::Size(Length::Percent(100.0))
            Height::Size(Length::Number(init_geometry.get_control_md()))
            Space::Padding(Edges::symmetric(0.0, SPACE_MD))
            Flex::JustifyContent(JustifyContent::SpaceBetween)
            Flex::AlignItems(AlignItems::Center)
            Space::Gap(Length::Number(SPACE_SM))
            Paint::Background(trigger_idle.get_bg())
            Paint::Border(Border::new(init_geometry.get_border_width(), trigger_idle.get_border()))
            Paint::Radius(Length::Number(init_geometry.get_radius_md()))
            Layout::Overflow(Overflow::Hidden)
            Interact::Cursor(if disabled { CursorIcon::NotAllowed } else { CursorIcon::Pointer })
        }
        .with_overrides(trigger_ov);
        let trigger_text_style: Style = style! {
            Flex::Grow(FlexFactor::One)
            Flex::Shrink(FlexFactor::One)
            Width::Min(Length::Number(0.0))
            Text::Size(Length::Number(13.0))
            Text::Color(trigger_idle.get_fg())
            Text::Overflow(TextOverflow::Ellipsis)
        }
        .with_overrides(label_ov);
        let clear_style: Style = style! {
            Layout::Display(if init_empty { Display::None } else { Display::Flex })
            Width::Size(Length::Number(22.0))
            Height::Size(Length::Number(22.0))
            Flex::JustifyContent(JustifyContent::Center)
            Flex::AlignItems(AlignItems::Center)
            Paint::Background(clear_idle.get_bg())
            Paint::Radius(Length::Number(RADIUS_PILL))
            Interact::Cursor(CursorIcon::Pointer)
            Interact::StopEvent(Toggle::On)
        }
        .with_overrides(close_ov);
        let clear_txt_style: Style = style! {
            Text::Size(Length::Number(12.0))
            Text::Weight(FontWeight::SemiBold)
            Text::Color(clear_idle.get_fg())
        }
        .with_overrides(close_ov);
        let chevron_style: Style = style! {
            Width::Size(Length::Number(12.0))
            Height::Size(Length::Number(12.0))
            Flex::Shrink(FlexFactor::None)
        };
        let popover_style: Style = style! {
            Layout::Display(if init_open { Display::Flex } else { Display::None })
            Interact::PointerEvents(if init_open { PointerEvents::Auto } else { PointerEvents::None })
            Flex::Direction(FlexDirection::Column)
            Layout::Position(if init_open { Position::Absolute } else { Position::Fixed })
            Space::Inset(Inset::new(Some(init_geometry.get_control_md() + FLOATING_PORTAL_GAP), None, None, Some(0.0)))
            Width::Size(Length::Percent(100.0))
            Space::Padding(Edges::all(CONTROL_INSET))
            Space::Gap(Length::Number(SPACE_XS))
            Paint::Background(card_surface.get_bg())
            Paint::Border(Border::new(init_geometry.get_border_width(), card_surface.get_border()))
            Paint::Radius(Length::Number(init_geometry.get_radius_lg()))
            Layout::Overflow(Overflow::Hidden)
            Interact::StopEvent(Toggle::On)
            Interact::StopScroll(Toggle::On)
            Layout::ZIndex(ZIndex::Layer(Z_INDEX_FLOATING))
        }
        .with_overrides(popover_ov);
        let cols_row_style: Style = style! {
            Width::Size(Length::Percent(100.0))
            Space::Gap(Length::Number(SPACE_XS))
        };
        let opts_for_label: Rc<[EuvCascaderOption]> = Rc::clone(&options_rc);
        let ph_for_label: String = resolved_placeholder;
        let trigger_label = move || -> String {
            let path: Vec<String> = selected_path_sig.get();
            let crumb: String = Self::resolve_breadcrumb(&opts_for_label, &path);
            if crumb.is_empty() {
                ph_for_label.clone()
            } else {
                crumb
            }
        };
        let on_toggle = move |_: &Event| {
            if !disabled {
                let next_open: bool = !open_sig.get_untracked();
                if next_open {
                    let _: bool = browse_path_sig.set_if_changed(selected_path_sig.get_untracked());
                }
                let _: bool = open_sig.set(next_open);
            }
        };
        let on_clear = move |_: &Event| {
            if !disabled {
                let _: bool = selected_path_sig.set_if_changed(Vec::new());
                let _: bool = browse_path_sig.set_if_changed(Vec::new());
            }
        };
        let paint_chev = move |bounds: Rect, display_list: &mut DisplayList| {
            paint_selector_chevron(base_tokens, bounds, display_list);
        };
        let opts_for_cols: Rc<[EuvCascaderOption]> = Rc::clone(&options_rc);
        let build_columns = move || -> Vec<NodeId> {
            let live_tok: ThemeTokens = use_live_tokens(base_tokens);
            let live_p: ThemePalette = live_tok.get_palette();
            let live_g: ThemeGeometry = live_tok.get_geometry();
            let item_radius: f32 = concentric_radius(live_g.get_radius_lg(), CONTROL_INSET);
            let active_browse: Vec<String> = browse_path_sig.get();
            let cols: Vec<&[EuvCascaderOption]> =
                Self::columns_for_path(&opts_for_cols, &active_browse);
            let mut col_nodes: Vec<NodeId> = Vec::with_capacity(cols.len());
            for (depth, col_items) in cols.into_iter().enumerate() {
                let active_seg: Option<&str> =
                    active_browse.get(depth).map(|s: &String| s.as_str());
                let mut item_nodes: Vec<NodeId> = Vec::with_capacity(col_items.len());
                for item in col_items.iter() {
                    let is_active: bool = active_seg == Some(item.get_value().as_str());
                    let has_children: bool = !item.get_children().is_empty();
                    let row_colors: SurfaceColors = Self::option_colors(live_p, is_active, false);
                    let row_hover: SurfaceColors = Self::option_colors(live_p, is_active, true);
                    let cur_item_ov: Option<Style> = if is_active {
                        EuvPartStyles::combine_optional(item_ov, active_item_ov)
                    } else {
                        item_ov
                    };
                    let cur_hover_ov: Option<Style> =
                        EuvPartStyles::combine_optional(cur_item_ov, hover_ov);
                    let row_style: Style = style! {
                        Width::Size(Length::Percent(100.0))
                        Height::Size(Length::Number(live_g.get_control_sm()))
                        Space::Padding(Edges::symmetric(0.0, SPACE_SM))
                        Flex::JustifyContent(JustifyContent::SpaceBetween)
                        Flex::AlignItems(AlignItems::Center)
                        Space::Gap(Length::Number(SPACE_XS))
                        Paint::Background(row_colors.get_bg())
                        Paint::Radius(Length::Number(item_radius))
                        Interact::Cursor(CursorIcon::Pointer)
                    }
                    .with_overrides(cur_item_ov);
                    let lbl_style: Style = style! {
                        Flex::Grow(FlexFactor::One)
                        Flex::Shrink(FlexFactor::One)
                        Width::Min(Length::Number(0.0))
                        Text::Size(Length::Number(13.0))
                        Text::Weight(if is_active { FontWeight::SemiBold } else { FontWeight::Normal })
                        Text::Color(row_colors.get_fg())
                        Text::Overflow(TextOverflow::Ellipsis)
                    }
                    .with_overrides(label_ov);
                    let branch_style: Style = style! {
                        Text::Size(Length::Number(12.0))
                        Text::Color(row_colors.get_fg())
                    };
                    let val_owned: String = item.get_value().clone();
                    let lbl_owned: String = item.get_label().clone();
                    let prefix_path: Vec<String> = active_browse
                        .iter()
                        .take(depth)
                        .cloned()
                        .collect::<Vec<String>>();
                    let on_item_click = move |_: &Event| {
                        if disabled {
                            return;
                        }
                        let mut next_path: Vec<String> = prefix_path.clone();
                        next_path.push(val_owned.clone());
                        let _: bool = browse_path_sig.set_if_changed(next_path.clone());
                        if !has_children || change_on_select {
                            let _: bool = selected_path_sig.set_if_changed(next_path);
                        }
                        if !has_children {
                            let _: bool = open_sig.set_if_changed(false);
                        }
                    };
                    let item_node: NodeId = view! {
                        row {
                            style: row_style
                            role: A11yRole::ListItem
                            a11y_label: lbl_owned.clone()
                            on_click: on_item_click
                            text {
                                style: lbl_style
                                { lbl_owned }
                            }
                            if has_children {
                                text {
                                    style: branch_style
                                    { SELECTOR_GLYPH_BRANCH }
                                }
                            }
                        }
                    };
                    Context::current().get_scene().with_write(
                        |tree: &mut SceneTree| {
                            if let Some(rn) = tree.get_node_mut(item_node) {
                                let mut h_paint: PaintStyle = rn.style_ref().get_paint();
                                let _: &mut PaintStyle =
                                    h_paint.set_background(Some(row_hover.get_bg()));
                                EuvPartStyles::reapply_paint_overrides(&mut h_paint, cur_hover_ov);
                                let _: &mut SceneNode = rn.set_hover_style(Some(h_paint));
                            }
                        },
                        (),
                    );
                    item_nodes.push(item_node);
                }
                let col_style: Style = style! {
                    Flex::Grow(FlexFactor::One)
                    Flex::Shrink(FlexFactor::One)
                    Flex::Basis(Length::Number(0.0))
                    Width::Min(Length::Number(0.0))
                    Layout::Overflow(Overflow::Scroll)
                    Interact::StopScroll(Toggle::On)
                    Space::Gap(Length::Number(CONTROL_INSET))
                    Space::Padding(Edges::all(CONTROL_INSET))
                    Paint::Border(Border::new(live_g.get_border_width(), live_p.get_border()))
                    Paint::Radius(Length::Number(live_g.get_radius_md()))
                }
                .with_overrides(col_ov);
                let col_node: NodeId = view! {
                    column {
                        style: col_style
                        role: A11yRole::List
                    }
                };
                Context::current().get_scene().with_write(
                    |tree: &mut SceneTree| {
                        tree.append_children(col_node, &item_nodes);
                    },
                    (),
                );
                col_nodes.push(col_node);
            }
            col_nodes
        };
        let backdrop: NodeId =
            mount_floating_portal_backdrop(&mut ctx, open_sig, Z_INDEX_FLOATING, init_open);
        let mut trigger_node: NodeId = NodeId::default();
        let mut trigger_txt_node: NodeId = NodeId::default();
        let mut clear_node: NodeId = NodeId::default();
        let mut clear_txt_node: NodeId = NodeId::default();
        let mut popover_node: NodeId = NodeId::default();
        let root: NodeId = view! {
            column {
                style: root_style
                row {
                    node_ref: trigger_node
                    style: trigger_style
                    role: A11yRole::Button
                    a11y_label: CASCADER_TRIGGER_A11Y.to_string()
                    a11y_disabled: disabled
                    on_click: on_toggle
                    text {
                        node_ref: trigger_txt_node
                        style: trigger_text_style
                        { trigger_label }
                    }
                    row {
                        node_ref: clear_node
                        style: clear_style
                        role: A11yRole::Button
                        a11y_label: CASCADER_CLEAR_A11Y.to_string()
                        on_click: on_clear
                        text {
                            node_ref: clear_txt_node
                            style: clear_txt_style
                            { SELECTOR_GLYPH_REMOVE }
                        }
                    }
                    canvas {
                        style: chevron_style
                        painter: paint_chev
                    }
                }
                portal {
                    node_ref: popover_node
                    style: popover_style
                    role: A11yRole::Menu
                    a11y_label: CASCADER_OVERLAY_NAME.to_string()
                    row {
                        style: cols_row_style
                        bind_children: build_columns
                    }
                }
                { backdrop }
            }
        };
        attach_floating_portal_close_keys(&mut ctx, open_sig, &[trigger_node, popover_node]);
        let vp_sig: Signal<Size> = ctx.get_viewport_size();
        let safe_sig: Signal<SafeAreaInsets> = ctx.get_safe_area();
        let handle_open: SceneHandle = ctx.get_scene().clone();
        let handle_theme: SceneHandle = ctx.get_scene().clone();
        let (scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
            let _: Effect =
                EuvOverlayStack::bind_signal(open_sig, CASCADER_OVERLAY_NAME, Z_INDEX_FLOATING);
            let _: Effect = bind_floating_portal_effect(
                ctx.clone(),
                handle_open,
                open_sig,
                vp_sig,
                safe_sig,
                FloatingPortalAnchor {
                    trigger: trigger_node,
                    popup: popover_node,
                    backdrop: Some(backdrop),
                    match_trigger_width: true,
                    max_height_cap: FLOATING_PORTAL_MAX_HEIGHT,
                    extra_dirty: None,
                },
                init_open,
            );
            Effect::new(move || {
                let live_tok: ThemeTokens = use_live_tokens(base_tokens);
                let live_p: ThemePalette = live_tok.get_palette();
                let live_g: ThemeGeometry = live_tok.get_geometry();
                let is_empty: bool = selected_path_sig.get().is_empty();
                let t_idle: SurfaceColors =
                    live_p.interaction_colors(InteractionRole::OutlineSurface, false, false, false);
                let t_hov: SurfaceColors =
                    live_p.interaction_colors(InteractionRole::OutlineSurface, false, true, false);
                let g_idle: SurfaceColors =
                    live_p.interaction_colors(InteractionRole::GhostSurface, false, false, false);
                let g_hov: SurfaceColors =
                    live_p.interaction_colors(InteractionRole::GhostSurface, false, true, false);
                let c_surf: SurfaceColors = live_p.surface(SurfaceRole::Card);
                handle_theme.with_write(
                    |tree: &mut SceneTree| {
                        if let Some(tn) = tree.get_node_mut(trigger_node) {
                            let _: &mut PaintStyle = tn
                                .get_mut_style()
                                .get_mut_paint()
                                .set_background(Some(t_idle.get_bg()))
                                .set_border(Border::new(
                                    live_g.get_border_width(),
                                    t_idle.get_border(),
                                ));
                            EuvPartStyles::reapply_paint_overrides(
                                tn.get_mut_style().get_mut_paint(),
                                trigger_ov,
                            );
                            let mut h_paint: PaintStyle = tn.style_ref().get_paint();
                            let _: &mut PaintStyle = h_paint.set_background(Some(t_hov.get_bg()));
                            EuvPartStyles::reapply_paint_overrides(&mut h_paint, trigger_ov);
                            let _: &mut SceneNode = tn.set_hover_style(Some(h_paint));
                            tree.mark_dirty(trigger_node, DIRTY_PAINT);
                        }
                        if let Some(tt) = tree.get_node_mut(trigger_txt_node) {
                            let _: &mut TextStyle =
                                tt.get_mut_style().get_mut_text().set_color(t_idle.get_fg());
                            EuvPartStyles::reapply_text_overrides(
                                tt.get_mut_style().get_mut_text(),
                                label_ov,
                            );
                            tree.mark_dirty(trigger_txt_node, DIRTY_PAINT);
                        }
                        if let Some(cn) = tree.get_node_mut(clear_node) {
                            let _: &mut LayoutStyle = cn
                                .get_mut_style()
                                .get_mut_layout()
                                .set_display(if is_empty {
                                    Display::None
                                } else {
                                    Display::Flex
                                });
                            let _: &mut PaintStyle = cn
                                .get_mut_style()
                                .get_mut_paint()
                                .set_background(Some(g_idle.get_bg()));
                            EuvPartStyles::reapply_paint_overrides(
                                cn.get_mut_style().get_mut_paint(),
                                close_ov,
                            );
                            let mut h_paint: PaintStyle = cn.style_ref().get_paint();
                            let _: &mut PaintStyle = h_paint.set_background(Some(g_hov.get_bg()));
                            EuvPartStyles::reapply_paint_overrides(&mut h_paint, close_ov);
                            let _: &mut SceneNode = cn.set_hover_style(Some(h_paint));
                            tree.mark_dirty(clear_node, DIRTY_LAYOUT | DIRTY_PAINT);
                        }
                        if let Some(ct) = tree.get_node_mut(clear_txt_node) {
                            let _: &mut TextStyle =
                                ct.get_mut_style().get_mut_text().set_color(g_idle.get_fg());
                            EuvPartStyles::reapply_text_overrides(
                                ct.get_mut_style().get_mut_text(),
                                close_ov,
                            );
                            tree.mark_dirty(clear_txt_node, DIRTY_PAINT);
                        }
                        if let Some(pn) = tree.get_node_mut(popover_node) {
                            let _: &mut PaintStyle = pn
                                .get_mut_style()
                                .get_mut_paint()
                                .set_background(Some(c_surf.get_bg()))
                                .set_border(Border::new(
                                    live_g.get_border_width(),
                                    c_surf.get_border(),
                                ));
                            EuvPartStyles::reapply_paint_overrides(
                                pn.get_mut_style().get_mut_paint(),
                                popover_ov,
                            );
                            tree.mark_dirty(popover_node, DIRTY_PAINT);
                        }
                    },
                    (),
                );
            })
        });
        ctx.get_scene().with_write(
            |tree: &mut SceneTree| {
                mark_theme_owned(
                    tree,
                    &[
                        trigger_node,
                        trigger_txt_node,
                        clear_node,
                        clear_txt_node,
                        popover_node,
                    ],
                );
                tree.attach_scope(root, scope);
            },
            (),
        );
        root
    }
}

/// Fluent configuration builders for `EuvTransferItem`.
impl EuvTransferItem {
    /// Sets a muted secondary description fluently.
    ///
    /// # Arguments
    ///
    /// - `TextValue` - Subtitle text.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated transfer item.
    #[must_use]
    pub fn description<TextValue>(mut self, description: TextValue) -> Self
    where
        TextValue: Into<String>,
    {
        let _: &mut Self = self.set_description(description.into());
        self
    }

    /// Marks this item as non-transferable fluently.
    ///
    /// # Arguments
    ///
    /// - `bool` - Whether the item is disabled.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated transfer item.
    #[must_use]
    pub fn disabled(mut self, disabled: bool) -> Self {
        let _: &mut Self = self.set_disabled(disabled);
        self
    }
}

/// Transfer state mutation helpers and contrast-safe row colors for `EuvTransfer`.
impl EuvTransfer {
    /// Enables or disables per-pane search filters fluently (`true` by default).
    ///
    /// # Arguments
    ///
    /// - `bool` - Whether per-pane search inputs are rendered.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated transfer widget descriptor.
    #[must_use]
    pub fn searchable(mut self, enabled: bool) -> Self {
        let _: &mut Self = self.set_hide_search(!enabled);
        self
    }

    /// Moves all checked non-disabled source items into `target_keys` and clears `checked_source`.
    ///
    /// # Arguments
    ///
    /// - `Signal<Vec<String>>` - Reactive target key membership signal.
    /// - `Signal<Vec<String>>` - Reactive checked source keys signal.
    /// - `&[EuvTransferItem]` - Full catalog of transfer items.
    ///
    /// # Returns
    ///
    /// - `usize` - Number of items moved into the target pane.
    pub fn move_to_target(
        target_keys: Signal<Vec<String>>,
        checked_source: Signal<Vec<String>>,
        items: &[EuvTransferItem],
    ) -> usize {
        let checked: Vec<String> = checked_source.get_untracked();
        if checked.is_empty() {
            return 0;
        }
        let mut next_targets: Vec<String> = target_keys.get_untracked();
        let mut moved: usize = 0;
        for item in items.iter() {
            if item.get_disabled() {
                continue;
            }
            let key: &String = item.get_key();
            if checked.contains(key) && !next_targets.contains(key) {
                next_targets.push(key.clone());
                moved += 1;
            }
        }
        if moved > 0 {
            let _: bool = target_keys.set(next_targets);
        }
        let _: bool = checked_source.set_if_changed(Vec::new());
        moved
    }

    /// Moves all checked target items back to the source pane and clears `checked_target`.
    ///
    /// # Arguments
    ///
    /// - `Signal<Vec<String>>` - Reactive target key membership signal.
    /// - `Signal<Vec<String>>` - Reactive checked target keys signal.
    ///
    /// # Returns
    ///
    /// - `usize` - Number of items moved back to the source pane.
    pub fn move_to_source(
        target_keys: Signal<Vec<String>>,
        checked_target: Signal<Vec<String>>,
    ) -> usize {
        let checked: Vec<String> = checked_target.get_untracked();
        if checked.is_empty() {
            return 0;
        }
        let mut next_targets: Vec<String> = target_keys.get_untracked();
        let before: usize = next_targets.len();
        next_targets.retain(|key: &String| !checked.contains(key));
        let moved: usize = before.saturating_sub(next_targets.len());
        if moved > 0 {
            let _: bool = target_keys.set(next_targets);
        }
        let _: bool = checked_target.set_if_changed(Vec::new());
        moved
    }

    /// Resolves contrast-safe, hover-invariant colors for one transfer list row.
    ///
    /// # Arguments
    ///
    /// - `ThemePalette` - Active theme palette.
    /// - `bool` - Whether this item row is checked.
    /// - `bool` - Whether the pointer hovers this item row.
    ///
    /// # Returns
    ///
    /// - `SurfaceColors` - Paired `(bg, fg, border)` colors.
    #[must_use]
    pub fn row_colors(palette: ThemePalette, checked: bool, hovered: bool) -> SurfaceColors {
        palette.interaction_colors(InteractionRole::OptionItem, checked, hovered, false)
    }
}

/// Component rendering implementation for [`EuvTransfer`].
impl EuvTransfer {
    /// Renders `EuvTransfer` into the ambient framework-managed `Context`.
    ///
    /// # Returns
    ///
    /// - `NodeId` - Mounted root scene node handle.
    pub fn render(&self) -> NodeId {
        let ctx: Context = Context::current();
        let base_tokens: ThemeTokens = self.get_tokens();
        let init_tok: ThemeTokens = live_tokens_untracked(base_tokens);
        let init_palette: ThemePalette = init_tok.get_palette();
        let init_geometry: ThemeGeometry = init_tok.get_geometry();
        let target_keys_sig: Signal<Vec<String>> = self.get_target_keys();
        let searchable: bool = !self.get_hide_search();
        let Self {
            items,
            source_title,
            target_title,
            style,
            parts,
            ..
        } = self;
        let panel_ov: Option<Style> = parts.get(EuvUiPart::Panel);
        let header_ov: Option<Style> = parts.get(EuvUiPart::Header);
        let title_ov: Option<Style> = parts.get(EuvUiPart::Title);
        let helper_ov: Option<Style> = parts.get(EuvUiPart::Helper);
        let list_ov: Option<Style> = parts.get(EuvUiPart::List);
        let actions_ov: Option<Style> = parts.get(EuvUiPart::Actions);
        let item_ov: Option<Style> = parts.get(EuvUiPart::Item);
        let active_item_ov: Option<Style> = parts.get(EuvUiPart::ActiveItem);
        let hover_ov: Option<Style> = parts.get(EuvUiPart::ItemHover);
        let label_ov: Option<Style> = EuvPartStyles::combine_optional(
            parts.get(EuvUiPart::Text),
            parts.get(EuvUiPart::Label),
        );
        let empty_ov: Option<Style> = parts.get(EuvUiPart::Empty);
        let src_heading: String = if source_title.trim().is_empty() {
            TRANSFER_DEFAULT_SOURCE_TITLE.to_string()
        } else {
            source_title.clone()
        };
        let tgt_heading: String = if target_title.trim().is_empty() {
            TRANSFER_DEFAULT_TARGET_TITLE.to_string()
        } else {
            target_title.clone()
        };
        let items_rc: Rc<[EuvTransferItem]> = Rc::from(items.as_slice());
        let checked_source: Signal<Vec<String>> = Signal::new(Vec::new());
        let checked_target: Signal<Vec<String>> = Signal::new(Vec::new());
        let source_query: Signal<String> = Signal::new(String::new());
        let target_query: Signal<String> = Signal::new(String::new());
        let card_surface: SurfaceColors = init_palette.surface(SurfaceRole::Card);
        let muted_fg: Color = init_palette
            .readable_foreground_with(init_palette.get_muted_foreground(), card_surface.get_bg());
        let root_base_style: Style = style! {
            Width::Size(Length::Percent(100.0))
            Flex::AlignItems(AlignItems::Stretch)
            Space::Gap(Length::Number(SPACE_SM))
        };
        let root_style: Style = parts.apply_root(root_base_style, *style);
        let pane_style: Style = style! {
            Flex::Grow(FlexFactor::One)
            Flex::Basis(Length::Number(0.0))
            Width::Min(Length::Number(0.0))
            Space::Padding(Edges::all(SPACE_SM))
            Space::Gap(Length::Number(SPACE_XS))
            Paint::Background(card_surface.get_bg())
            Paint::Border(Border::new(init_geometry.get_border_width(), card_surface.get_border()))
            Paint::Radius(Length::Number(init_geometry.get_radius_lg()))
        }
        .with_overrides(panel_ov);
        let header_style: Style = style! {
            Width::Size(Length::Percent(100.0))
            Flex::JustifyContent(JustifyContent::SpaceBetween)
            Flex::AlignItems(AlignItems::Center)
            Space::Gap(Length::Number(SPACE_XS))
        }
        .with_overrides(header_ov);
        let header_left_style: Style = style! {
            Flex::AlignItems(AlignItems::Center)
            Space::Gap(Length::Number(SPACE_XS))
        };
        let select_all_box_idle: SurfaceColors =
            init_palette.interaction_colors(InteractionRole::OutlineSurface, false, false, false);
        let select_all_box_style: Style = style! {
            Width::Size(Length::Number(22.0))
            Height::Size(Length::Number(22.0))
            Flex::JustifyContent(JustifyContent::Center)
            Flex::AlignItems(AlignItems::Center)
            Paint::Background(select_all_box_idle.get_bg())
            Paint::Border(Border::new(init_geometry.get_border_width(), select_all_box_idle.get_border()))
            Paint::Radius(Length::Number(init_geometry.get_radius_sm()))
            Interact::Cursor(CursorIcon::Pointer)
        };
        let select_all_txt_style: Style = style! {
            Text::Size(Length::Number(11.0))
            Text::Weight(FontWeight::SemiBold)
            Text::Color(select_all_box_idle.get_fg())
        };
        let title_style: Style = style! {
            Text::Size(Length::Number(13.0))
            Text::Weight(FontWeight::SemiBold)
            Text::Color(card_surface.get_fg())
        }
        .with_overrides(title_ov);
        let counter_style: Style = style! {
            Text::Size(Length::Number(11.0))
            Text::Color(muted_fg)
        }
        .with_overrides(helper_ov);
        let list_style: Style = style! {
            Width::Size(Length::Percent(100.0))
            Space::Gap(Length::Number(CONTROL_INSET))
        }
        .with_overrides(list_ov);
        let center_col_style: Style = style! {
            Flex::JustifyContent(JustifyContent::Center)
            Flex::AlignItems(AlignItems::Center)
            Space::Gap(Length::Number(SPACE_XS))
            Flex::Shrink(FlexFactor::None)
        }
        .with_overrides(actions_ov);
        let items_src_all: Rc<[EuvTransferItem]> = Rc::clone(&items_rc);
        let on_toggle_all_source = move |_: &Event| {
            let selectable: Vec<String> =
                target_keys_sig.with_ref_untracked(|targets: &Vec<String>| {
                    let target_set: HashSet<&str> = targets.iter().map(String::as_str).collect();
                    source_query.with_ref_untracked(|q: &String| {
                        items_src_all
                            .iter()
                            .filter(|item: &&EuvTransferItem| {
                                !item.get_disabled()
                                    && !target_set.contains(item.get_key().as_str())
                                    && selector_matches_query(item.get_label(), q)
                            })
                            .map(|item: &EuvTransferItem| item.get_key().clone())
                            .collect::<Vec<String>>()
                    })
                });
            let all_checked: bool = checked_source.with_ref_untracked(|current: &Vec<String>| {
                if selectable.is_empty() {
                    return false;
                }
                let cur_set: HashSet<&str> = current.iter().map(String::as_str).collect();
                selectable
                    .iter()
                    .all(|k: &String| cur_set.contains(k.as_str()))
            });
            let next: Vec<String> = if all_checked { Vec::new() } else { selectable };
            let _: bool = checked_source.set_if_changed(next);
        };
        let items_tgt_all: Rc<[EuvTransferItem]> = Rc::clone(&items_rc);
        let on_toggle_all_target = move |_: &Event| {
            let selectable: Vec<String> =
                target_keys_sig.with_ref_untracked(|targets: &Vec<String>| {
                    let target_set: HashSet<&str> = targets.iter().map(String::as_str).collect();
                    target_query.with_ref_untracked(|q: &String| {
                        items_tgt_all
                            .iter()
                            .filter(|item: &&EuvTransferItem| {
                                !item.get_disabled()
                                    && target_set.contains(item.get_key().as_str())
                                    && selector_matches_query(item.get_label(), q)
                            })
                            .map(|item: &EuvTransferItem| item.get_key().clone())
                            .collect::<Vec<String>>()
                    })
                });
            let all_checked: bool = checked_target.with_ref_untracked(|current: &Vec<String>| {
                if selectable.is_empty() {
                    return false;
                }
                let cur_set: HashSet<&str> = current.iter().map(String::as_str).collect();
                selectable
                    .iter()
                    .all(|k: &String| cur_set.contains(k.as_str()))
            });
            let next: Vec<String> = if all_checked { Vec::new() } else { selectable };
            let _: bool = checked_target.set_if_changed(next);
        };
        let items_src_count: Rc<[EuvTransferItem]> = Rc::clone(&items_rc);
        let source_counter_fn = move || -> String {
            let total: usize = target_keys_sig.with_ref(|targets: &Vec<String>| {
                let target_set: HashSet<&str> = targets.iter().map(String::as_str).collect();
                items_src_count
                    .iter()
                    .filter(|item: &&EuvTransferItem| !target_set.contains(item.get_key().as_str()))
                    .count()
            });
            let checked: usize = checked_source.with_ref(|list: &Vec<String>| list.len());
            format!("{checked}/{total}")
        };
        let items_tgt_count: Rc<[EuvTransferItem]> = Rc::clone(&items_rc);
        let target_counter_fn = move || -> String {
            let total: usize = target_keys_sig.with_ref(|targets: &Vec<String>| {
                let target_set: HashSet<&str> = targets.iter().map(String::as_str).collect();
                items_tgt_count
                    .iter()
                    .filter(|item: &&EuvTransferItem| target_set.contains(item.get_key().as_str()))
                    .count()
            });
            let checked: usize = checked_target.with_ref(|list: &Vec<String>| list.len());
            format!("{checked}/{total}")
        };
        let source_all_mark_fn = move || -> String {
            if checked_source.with_ref(|list: &Vec<String>| list.is_empty()) {
                SELECTOR_GLYPH_EMPTY.to_string()
            } else {
                SELECTOR_GLYPH_CHECK.to_string()
            }
        };
        let target_all_mark_fn = move || -> String {
            if checked_target.with_ref(|list: &Vec<String>| list.is_empty()) {
                SELECTOR_GLYPH_EMPTY.to_string()
            } else {
                SELECTOR_GLYPH_CHECK.to_string()
            }
        };
        let items_src_list: Rc<[EuvTransferItem]> = Rc::clone(&items_rc);
        let build_source_rows = move || -> Vec<NodeId> {
            let live_tok: ThemeTokens = use_live_tokens(base_tokens);
            let live_p: ThemePalette = live_tok.get_palette();
            let live_g: ThemeGeometry = live_tok.get_geometry();
            let rc_off: SurfaceColors = Self::row_colors(live_p, false, false);
            let rh_off: SurfaceColors = Self::row_colors(live_p, false, true);
            let rc_on: SurfaceColors = Self::row_colors(live_p, true, false);
            let rh_on: SurfaceColors = Self::row_colors(live_p, true, true);
            let ov_on: Option<Style> = EuvPartStyles::combine_optional(item_ov, active_item_ov);
            let hov_off_ov: Option<Style> = EuvPartStyles::combine_optional(item_ov, hover_ov);
            let hov_on_ov: Option<Style> = EuvPartStyles::combine_optional(ov_on, hover_ov);
            let scene_handle: SceneHandle = Context::current().get_scene().clone();
            let mut hover_updates: Vec<(NodeId, PaintStyle)> = Vec::new();
            let rows: Vec<NodeId> = target_keys_sig.with_ref(|targets: &Vec<String>| {
                let target_set: HashSet<&str> = targets.iter().map(String::as_str).collect();
                checked_source.with_ref(|checked: &Vec<String>| {
                    let checked_set: HashSet<&str> = checked.iter().map(String::as_str).collect();
                    source_query.with_ref(|q: &String| {
                        scene_handle.with_mount_batch(|| {
                            let mut out: Vec<NodeId> = Vec::new();
                            for item in items_src_list.iter() {
                                if target_set.contains(item.get_key().as_str())
                                    || !selector_matches_query(item.get_label(), q)
                                {
                                    continue;
                                }
                                let is_chk: bool = checked_set.contains(item.get_key().as_str());
                                let is_dis: bool = item.get_disabled();
                                let rc: SurfaceColors = if is_chk { rc_on } else { rc_off };
                                let rh: SurfaceColors = if is_chk { rh_on } else { rh_off };
                                let cur_item_ov: Option<Style> =
                                    if is_chk { ov_on } else { item_ov };
                                let cur_hover_ov: Option<Style> =
                                    if is_chk { hov_on_ov } else { hov_off_ov };
                                let r_style: Style = style! {
                                    Width::Size(Length::Percent(100.0))
                                    Height::Min(Length::Number(live_g.get_control_sm()))
                                    Space::Padding(Edges::symmetric(SPACE_XS, SPACE_SM))
                                    Flex::JustifyContent(JustifyContent::SpaceBetween)
                                    Flex::AlignItems(AlignItems::Center)
                                    Space::Gap(Length::Number(SPACE_XS))
                                    Paint::Background(rc.get_bg())
                                    Paint::Radius(Length::Number(live_g.get_radius_sm()))
                                    if is_dis { Paint::Opacity(Opacity::Number(SELECTOR_DISABLED_OPACITY)) } else { Paint::Opacity(Opacity::Opaque) }
                                    Interact::Cursor(if is_dis { CursorIcon::NotAllowed } else { CursorIcon::Pointer })
                                }
                                .with_overrides(cur_item_ov);
                                let l_style: Style = style! {
                                    Flex::Grow(FlexFactor::One)
                                    Flex::Shrink(FlexFactor::One)
                                    Width::Min(Length::Number(0.0))
                                    Text::Size(Length::Number(12.0))
                                    Text::Weight(if is_chk { FontWeight::Medium } else { FontWeight::Normal })
                                    Text::Color(rc.get_fg())
                                    Text::Overflow(TextOverflow::Ellipsis)
                                }
                                .with_overrides(label_ov);
                                let m_style: Style = style! {
                                    Text::Size(Length::Number(12.0))
                                    Text::Weight(FontWeight::SemiBold)
                                    Text::Color(rc.get_fg())
                                };
                                let key_owned: String = item.get_key().clone();
                                let lbl_owned: String = item.get_label().clone();
                                let on_toggle_row = move |_: &Event| {
                                    if is_dis {
                                        return;
                                    }
                                    let mut next: Vec<String> = checked_source.get_untracked();
                                    if let Some(pos) =
                                        next.iter().position(|k: &String| k == &key_owned)
                                    {
                                        let _: String = next.remove(pos);
                                    } else {
                                        next.push(key_owned.clone());
                                    }
                                    let _: bool = checked_source.set(next);
                                };
                                let mark: &str = if is_chk {
                                    SELECTOR_GLYPH_CHECK
                                } else {
                                    SELECTOR_GLYPH_EMPTY
                                };
                                let row_node: NodeId = view! {
                                    row {
                                        style: r_style
                                        role: A11yRole::ListItem
                                        a11y_label: lbl_owned.clone()
                                        a11y_disabled: is_dis
                                        on_click: on_toggle_row
                                        text {
                                            style: l_style
                                            { lbl_owned }
                                        }
                                        text {
                                            style: m_style
                                            { mark }
                                        }
                                    }
                                };
                                if !is_dis {
                                    let mut h_paint: PaintStyle = r_style.get_paint();
                                    let _: &mut PaintStyle =
                                        h_paint.set_background(Some(rh.get_bg()));
                                    EuvPartStyles::reapply_paint_overrides(
                                        &mut h_paint,
                                        cur_hover_ov,
                                    );
                                    hover_updates.push((row_node, h_paint));
                                }
                                out.push(row_node);
                            }
                            if out.is_empty() {
                                let e_fg: Color = live_p.readable_foreground_with(
                                    live_p.get_muted_foreground(),
                                    live_p.get_card(),
                                );
                                let e_style: Style = style! {
                                    Space::Padding(Edges::all(SPACE_SM))
                                    Text::Size(Length::Number(12.0))
                                    Text::Color(e_fg)
                                }
                                .with_overrides(empty_ov);
                                out.push(view! {
                                    text {
                                        style: e_style
                                        { TRANSFER_EMPTY_PANE_TEXT }
                                    }
                                });
                            }
                            out
                        })
                    })
                })
            });
            if !hover_updates.is_empty() {
                scene_handle.with_write(
                    |tree: &mut SceneTree| {
                        for (row_node, h_paint) in hover_updates.into_iter() {
                            if let Some(rn) = tree.get_node_mut(row_node) {
                                let _: &mut SceneNode = rn.set_hover_style(Some(h_paint));
                            }
                        }
                    },
                    (),
                );
            }
            rows
        };
        let items_tgt_list: Rc<[EuvTransferItem]> = Rc::clone(&items_rc);
        let build_target_rows = move || -> Vec<NodeId> {
            let live_tok: ThemeTokens = use_live_tokens(base_tokens);
            let live_p: ThemePalette = live_tok.get_palette();
            let live_g: ThemeGeometry = live_tok.get_geometry();
            let rc_off: SurfaceColors = Self::row_colors(live_p, false, false);
            let rh_off: SurfaceColors = Self::row_colors(live_p, false, true);
            let rc_on: SurfaceColors = Self::row_colors(live_p, true, false);
            let rh_on: SurfaceColors = Self::row_colors(live_p, true, true);
            let ov_on: Option<Style> = EuvPartStyles::combine_optional(item_ov, active_item_ov);
            let hov_off_ov: Option<Style> = EuvPartStyles::combine_optional(item_ov, hover_ov);
            let hov_on_ov: Option<Style> = EuvPartStyles::combine_optional(ov_on, hover_ov);
            let scene_handle: SceneHandle = Context::current().get_scene().clone();
            let mut hover_updates: Vec<(NodeId, PaintStyle)> = Vec::new();
            let rows: Vec<NodeId> = target_keys_sig.with_ref(|targets: &Vec<String>| {
                let target_set: HashSet<&str> = targets.iter().map(String::as_str).collect();
                checked_target.with_ref(|checked: &Vec<String>| {
                    let checked_set: HashSet<&str> = checked.iter().map(String::as_str).collect();
                    target_query.with_ref(|q: &String| {
                        scene_handle.with_mount_batch(|| {
                            let mut out: Vec<NodeId> = Vec::new();
                            for item in items_tgt_list.iter() {
                                if !target_set.contains(item.get_key().as_str())
                                    || !selector_matches_query(item.get_label(), q)
                                {
                                    continue;
                                }
                                let is_chk: bool = checked_set.contains(item.get_key().as_str());
                                let is_dis: bool = item.get_disabled();
                                let rc: SurfaceColors = if is_chk { rc_on } else { rc_off };
                                let rh: SurfaceColors = if is_chk { rh_on } else { rh_off };
                                let cur_item_ov: Option<Style> =
                                    if is_chk { ov_on } else { item_ov };
                                let cur_hover_ov: Option<Style> =
                                    if is_chk { hov_on_ov } else { hov_off_ov };
                                let r_style: Style = style! {
                                    Width::Size(Length::Percent(100.0))
                                    Height::Min(Length::Number(live_g.get_control_sm()))
                                    Space::Padding(Edges::symmetric(SPACE_XS, SPACE_SM))
                                    Flex::JustifyContent(JustifyContent::SpaceBetween)
                                    Flex::AlignItems(AlignItems::Center)
                                    Space::Gap(Length::Number(SPACE_XS))
                                    Paint::Background(rc.get_bg())
                                    Paint::Radius(Length::Number(live_g.get_radius_sm()))
                                    if is_dis { Paint::Opacity(Opacity::Number(SELECTOR_DISABLED_OPACITY)) } else { Paint::Opacity(Opacity::Opaque) }
                                    Interact::Cursor(if is_dis { CursorIcon::NotAllowed } else { CursorIcon::Pointer })
                                }
                                .with_overrides(cur_item_ov);
                                let l_style: Style = style! {
                                    Flex::Grow(FlexFactor::One)
                                    Flex::Shrink(FlexFactor::One)
                                    Width::Min(Length::Number(0.0))
                                    Text::Size(Length::Number(12.0))
                                    Text::Weight(if is_chk { FontWeight::Medium } else { FontWeight::Normal })
                                    Text::Color(rc.get_fg())
                                    Text::Overflow(TextOverflow::Ellipsis)
                                }
                                .with_overrides(label_ov);
                                let m_style: Style = style! {
                                    Text::Size(Length::Number(12.0))
                                    Text::Weight(FontWeight::SemiBold)
                                    Text::Color(rc.get_fg())
                                };
                                let key_owned: String = item.get_key().clone();
                                let lbl_owned: String = item.get_label().clone();
                                let on_toggle_row = move |_: &Event| {
                                    if is_dis {
                                        return;
                                    }
                                    let mut next: Vec<String> = checked_target.get_untracked();
                                    if let Some(pos) =
                                        next.iter().position(|k: &String| k == &key_owned)
                                    {
                                        let _: String = next.remove(pos);
                                    } else {
                                        next.push(key_owned.clone());
                                    }
                                    let _: bool = checked_target.set(next);
                                };
                                let mark: &str = if is_chk {
                                    SELECTOR_GLYPH_CHECK
                                } else {
                                    SELECTOR_GLYPH_EMPTY
                                };
                                let row_node: NodeId = view! {
                                    row {
                                        style: r_style
                                        role: A11yRole::ListItem
                                        a11y_label: lbl_owned.clone()
                                        a11y_disabled: is_dis
                                        on_click: on_toggle_row
                                        text {
                                            style: l_style
                                            { lbl_owned }
                                        }
                                        text {
                                            style: m_style
                                            { mark }
                                        }
                                    }
                                };
                                if !is_dis {
                                    let mut h_paint: PaintStyle = r_style.get_paint();
                                    let _: &mut PaintStyle =
                                        h_paint.set_background(Some(rh.get_bg()));
                                    EuvPartStyles::reapply_paint_overrides(
                                        &mut h_paint,
                                        cur_hover_ov,
                                    );
                                    hover_updates.push((row_node, h_paint));
                                }
                                out.push(row_node);
                            }
                            if out.is_empty() {
                                let e_fg: Color = live_p.readable_foreground_with(
                                    live_p.get_muted_foreground(),
                                    live_p.get_card(),
                                );
                                let e_style: Style = style! {
                                    Space::Padding(Edges::all(SPACE_SM))
                                    Text::Size(Length::Number(12.0))
                                    Text::Color(e_fg)
                                }
                                .with_overrides(empty_ov);
                                out.push(view! {
                                    text {
                                        style: e_style
                                        { TRANSFER_EMPTY_PANE_TEXT }
                                    }
                                });
                            }
                            out
                        })
                    })
                })
            });
            if !hover_updates.is_empty() {
                scene_handle.with_write(
                    |tree: &mut SceneTree| {
                        for (row_node, h_paint) in hover_updates.into_iter() {
                            if let Some(rn) = tree.get_node_mut(row_node) {
                                let _: &mut SceneNode = rn.set_hover_style(Some(h_paint));
                            }
                        }
                    },
                    (),
                );
            }
            rows
        };
        let items_move_r: Rc<[EuvTransferItem]> = Rc::clone(&items_rc);
        let move_right_btn: NodeId =
            EuvButton::new(TRANSFER_MOVE_RIGHT_LABEL.to_string(), init_tok)
                .outline()
                .small()
                .on_click(move |_: &Event| {
                    let _: usize =
                        Self::move_to_target(target_keys_sig, checked_source, &items_move_r);
                })
                .mount();
        let move_left_btn: NodeId = EuvButton::new(TRANSFER_MOVE_LEFT_LABEL.to_string(), init_tok)
            .outline()
            .small()
            .on_click(move |_: &Event| {
                let _: usize = Self::move_to_source(target_keys_sig, checked_target);
            })
            .mount();
        let mut src_pane: NodeId = NodeId::default();
        let mut tgt_pane: NodeId = NodeId::default();
        let mut src_title_node: NodeId = NodeId::default();
        let mut tgt_title_node: NodeId = NodeId::default();
        let mut src_cnt_node: NodeId = NodeId::default();
        let mut tgt_cnt_node: NodeId = NodeId::default();
        let mut src_all_btn: NodeId = NodeId::default();
        let mut src_all_txt: NodeId = NodeId::default();
        let mut tgt_all_btn: NodeId = NodeId::default();
        let mut tgt_all_txt: NodeId = NodeId::default();
        let root: NodeId = view! {
            row {
                style: root_style
                role: A11yRole::Group
                column {
                    node_ref: src_pane
                    style: pane_style
                    row {
                        style: header_style
                        row {
                            style: header_left_style
                            row {
                                node_ref: src_all_btn
                                style: select_all_box_style
                                role: A11yRole::Checkbox
                                a11y_label: src_heading.clone()
                                on_click: on_toggle_all_source
                                text {
                                    node_ref: src_all_txt
                                    style: select_all_txt_style
                                    { source_all_mark_fn }
                                }
                            }
                            text {
                                node_ref: src_title_node
                                style: title_style
                                { src_heading }
                            }
                        }
                        text {
                            node_ref: src_cnt_node
                            style: counter_style
                            { source_counter_fn }
                        }
                    }
                    if searchable {
                        EuvInput {
                            value: source_query
                            placeholder: TRANSFER_SEARCH_PLACEHOLDER.to_string()
                            tokens: init_tok
                        }
                    }
                    column {
                        style: list_style
                        role: A11yRole::List
                        bind_children: build_source_rows
                    }
                }
                column {
                    style: center_col_style
                    { move_right_btn }
                    { move_left_btn }
                }
                column {
                    node_ref: tgt_pane
                    style: pane_style
                    row {
                        style: header_style
                        row {
                            style: header_left_style
                            row {
                                node_ref: tgt_all_btn
                                style: select_all_box_style
                                role: A11yRole::Checkbox
                                a11y_label: tgt_heading.clone()
                                on_click: on_toggle_all_target
                                text {
                                    node_ref: tgt_all_txt
                                    style: select_all_txt_style
                                    { target_all_mark_fn }
                                }
                            }
                            text {
                                node_ref: tgt_title_node
                                style: title_style
                                { tgt_heading }
                            }
                        }
                        text {
                            node_ref: tgt_cnt_node
                            style: counter_style
                            { target_counter_fn }
                        }
                    }
                    if searchable {
                        EuvInput {
                            value: target_query
                            placeholder: TRANSFER_SEARCH_PLACEHOLDER.to_string()
                            tokens: init_tok
                        }
                    }
                    column {
                        style: list_style
                        role: A11yRole::List
                        bind_children: build_target_rows
                    }
                }
            }
        };
        let handle_theme: SceneHandle = ctx.get_scene().clone();
        let (scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
            Effect::new(move || {
                let live_tok: ThemeTokens = use_live_tokens(base_tokens);
                let live_p: ThemePalette = live_tok.get_palette();
                let live_g: ThemeGeometry = live_tok.get_geometry();
                let c_surf: SurfaceColors = live_p.surface(SurfaceRole::Card);
                let m_fg: Color =
                    live_p.readable_foreground_with(live_p.get_muted_foreground(), c_surf.get_bg());
                let box_idle: SurfaceColors =
                    live_p.interaction_colors(InteractionRole::OutlineSurface, false, false, false);
                let box_hov: SurfaceColors =
                    live_p.interaction_colors(InteractionRole::OutlineSurface, false, true, false);
                handle_theme.with_write(
                    |tree: &mut SceneTree| {
                        for pane_id in [src_pane, tgt_pane] {
                            if let Some(pn) = tree.get_node_mut(pane_id) {
                                let _: &mut PaintStyle = pn
                                    .get_mut_style()
                                    .get_mut_paint()
                                    .set_background(Some(c_surf.get_bg()))
                                    .set_border(Border::new(
                                        live_g.get_border_width(),
                                        c_surf.get_border(),
                                    ));
                                EuvPartStyles::reapply_paint_overrides(
                                    pn.get_mut_style().get_mut_paint(),
                                    panel_ov,
                                );
                                tree.mark_dirty(pane_id, DIRTY_PAINT);
                            }
                        }
                        for title_id in [src_title_node, tgt_title_node] {
                            if let Some(tn) = tree.get_node_mut(title_id) {
                                let _: &mut TextStyle =
                                    tn.get_mut_style().get_mut_text().set_color(c_surf.get_fg());
                                EuvPartStyles::reapply_text_overrides(
                                    tn.get_mut_style().get_mut_text(),
                                    title_ov,
                                );
                                tree.mark_dirty(title_id, DIRTY_PAINT);
                            }
                        }
                        for cnt_id in [src_cnt_node, tgt_cnt_node] {
                            if let Some(cn) = tree.get_node_mut(cnt_id) {
                                let _: &mut TextStyle =
                                    cn.get_mut_style().get_mut_text().set_color(m_fg);
                                EuvPartStyles::reapply_text_overrides(
                                    cn.get_mut_style().get_mut_text(),
                                    helper_ov,
                                );
                                tree.mark_dirty(cnt_id, DIRTY_PAINT);
                            }
                        }
                        for (btn_id, txt_id) in
                            [(src_all_btn, src_all_txt), (tgt_all_btn, tgt_all_txt)]
                        {
                            if let Some(bn) = tree.get_node_mut(btn_id) {
                                let _: &mut PaintStyle = bn
                                    .get_mut_style()
                                    .get_mut_paint()
                                    .set_background(Some(box_idle.get_bg()))
                                    .set_border(Border::new(
                                        live_g.get_border_width(),
                                        box_idle.get_border(),
                                    ));
                                let mut h_paint: PaintStyle = bn.style_ref().get_paint();
                                let _: &mut PaintStyle =
                                    h_paint.set_background(Some(box_hov.get_bg()));
                                let _: &mut SceneNode = bn.set_hover_style(Some(h_paint));
                                tree.mark_dirty(btn_id, DIRTY_PAINT);
                            }
                            if let Some(tn) = tree.get_node_mut(txt_id) {
                                let _: &mut TextStyle = tn
                                    .get_mut_style()
                                    .get_mut_text()
                                    .set_color(box_idle.get_fg());
                                tree.mark_dirty(txt_id, DIRTY_PAINT);
                            }
                        }
                    },
                    (),
                );
            })
        });
        ctx.get_scene().with_write(
            |tree: &mut SceneTree| {
                if let Some(btn) = tree.get_node_mut(move_right_btn)
                    && let Some(a11y) = btn.get_mut_a11y().as_mut()
                {
                    let _: &mut A11yProps = a11y.set_label(TRANSFER_MOVE_RIGHT_A11Y.to_string());
                }
                if let Some(btn) = tree.get_node_mut(move_left_btn)
                    && let Some(a11y) = btn.get_mut_a11y().as_mut()
                {
                    let _: &mut A11yProps = a11y.set_label(TRANSFER_MOVE_LEFT_A11Y.to_string());
                }
                mark_theme_owned(
                    tree,
                    &[
                        src_pane,
                        tgt_pane,
                        src_title_node,
                        tgt_title_node,
                        src_cnt_node,
                        tgt_cnt_node,
                        src_all_btn,
                        src_all_txt,
                        tgt_all_btn,
                        tgt_all_txt,
                    ],
                );
                tree.attach_scope(root, scope);
            },
            (),
        );
        root
    }
}
