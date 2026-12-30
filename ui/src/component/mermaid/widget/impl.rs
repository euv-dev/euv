use super::*;

/// Fluent builder helpers for `EuvMermaid`.
impl EuvMermaid {
    /// Registers a callback invoked when the user clicks Copy on the Mermaid diagram header.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source Mermaid component.
    /// - `CallbackFn` - Callback receiving the raw Mermaid source text.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated Mermaid component.
    #[must_use]
    pub fn on_copy<CallbackFn>(mut self, handler: CallbackFn) -> Self
    where
        CallbackFn: Fn(&str) + 'static,
    {
        self.set_on_copy(Some(Rc::new(handler)));
        self
    }
}

/// Component rendering implementation for [`EuvMermaid`].
impl EuvMermaid {
    /// Renders a native vector Mermaid diagram with scrollable viewport, Copy button, and interactive Fullscreen modal.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mermaid component descriptor reference.
    ///
    /// # Returns
    ///
    /// - `NodeId` - Mounted Mermaid diagram card handle.
    pub fn render(&self) -> NodeId {
        let ctx: Context = Context::current();
        bind_fullscreen_context(&ctx);
        let base_tokens: ThemeTokens = self.get_tokens();
        let tokens: ThemeTokens = live_tokens_untracked(base_tokens);
        let palette: ThemePalette = tokens.get_palette();
        let geometry: ThemeGeometry = tokens.get_geometry();
        let header_surface: SurfaceColors = resolve_toolbar_header_surface(palette);
        let action_surface: SurfaceColors = resolve_toolbar_action_surface(palette, false, false);
        let eva: CodeThemePalette = CodeThemePalette::resolve(tokens.get_mode());
        let Self {
            source,
            style,
            on_copy,
            ..
        } = self;
        let diagram: Rc<MermaidDiagram> = Rc::new(parse_mermaid_diagram(source));
        let nat_sz: Size = measure_mermaid_diagram(&diagram);
        let badge: &'static str = mermaid_badge_label(&diagram);
        let title_raw: String = mermaid_diagram_title(&diagram);
        let header_title_rc: Option<Rc<str>> = if title_raw.is_empty() {
            None
        } else {
            Some(Rc::from(title_raw))
        };
        let caller_max_h: Option<f32> = style.and_then(|computed_style: Style| {
            let lay: LayoutStyle = computed_style.get_layout();
            match lay.get_max_height() {
                Length::Number(px) if px > 0.0 => Some(px),
                _ => match lay.get_height() {
                    Length::Number(px) if px > 0.0 => Some(px),
                    _ => None,
                },
            }
        });
        let inline_header_chrome_h: f32 =
            geometry.get_control_sm() + SPACE_SM * 2.0 + geometry.get_border_width() * 2.0 + 1.0;
        let inline_scroll_max_h: f32 = match caller_max_h {
            Some(px) => (px - inline_header_chrome_h).max(48.0),
            None => MERMAID_INLINE_MAX_HEIGHT,
        };
        let inline_zoom_sig: Signal<f32> = Signal::new(1.0);
        let copied_sig: Signal<bool> = Signal::new(false);
        let copy_timer_slot: Rc<Cell<u64>> = Rc::new(Cell::new(0));
        let fs_open: Signal<bool> = Signal::new(false);
        let source_rc: Rc<str> = Rc::from(source.as_str());
        let copy_src: Rc<str> = Rc::clone(&source_rc);
        let copy_cb: Option<MarkdownStrCallback> = on_copy.clone();
        let ctx_copy: Context = ctx.clone();
        let inline_timer_slot: Rc<Cell<u64>> = Rc::clone(&copy_timer_slot);
        let on_copy_click = move |_: &Event| {
            let _: bool = ctx_copy.copy_to_clipboard(&copy_src);
            let _: bool = copied_sig.set(true);
            schedule_copy_feedback_reset(&ctx_copy, &inline_timer_slot, move || {
                let _: bool = copied_sig.set_if_changed(false);
            });
            if let Some(callback_fn) = copy_cb.as_ref() {
                callback_fn(&copy_src);
            }
        };
        let paint_inline_copy_icon = move |bounds: Rect, display_list: &mut DisplayList| {
            let cur_tok: ThemeTokens = live_tokens_untracked(base_tokens);
            let cur_palette: ThemePalette = cur_tok.get_palette();
            if copied_sig.get_untracked() {
                draw_euv_icon(
                    EuvIconName::Check,
                    bounds,
                    display_list,
                    resolve_toolbar_success_icon_color(cur_palette),
                );
            } else {
                let icon_fg: Color =
                    resolve_toolbar_action_surface(cur_palette, false, false).get_fg();
                draw_euv_icon(EuvIconName::Copy, bounds, display_list, icon_fg);
            }
        };
        let on_open_fs = move |_: &Event| {
            let _: bool = fs_open.set_if_changed(true);
        };
        let diag_inline: Rc<MermaidDiagram> = Rc::clone(&diagram);
        let inline_cache: RefCell<Option<MermaidInlinePaintEntry>> = RefCell::new(None);
        let paint_inline = move |bounds: Rect, draw_commands: &mut DisplayList| {
            let live_tok: ThemeTokens = live_tokens_untracked(base_tokens);
            let cur_zoom: f32 = inline_zoom_sig.get_untracked();
            let zoom_bits: u32 = cur_zoom.to_bits();
            let cur_scale: f32 = ViewportMetrics::clamp_scale(draw_commands.get_scale_factor());
            let scale_bits: u32 = cur_scale.to_bits();
            if let Ok(guard) = inline_cache.try_borrow()
                && let Some(cached) = guard.as_ref()
                && cached.bounds == bounds
                && cached.tokens == live_tok
                && cached.zoom_bits == zoom_bits
                && cached.scale_bits == scale_bits
            {
                draw_commands
                    .get_mut_commands()
                    .extend_from_slice(cached.commands.as_slice());
                return;
            }
            let mut scratch: DisplayList = DisplayList::default();
            if (cur_zoom - 1.0).abs() < 0.001 {
                scratch.reset(
                    Size::new(bounds.get_width(), bounds.get_height()),
                    cur_scale,
                );
                draw_mermaid_diagram(&diag_inline, bounds, &mut scratch, live_tok);
            } else {
                scratch.reset(
                    Size::new(nat_sz.get_width(), nat_sz.get_height()),
                    cur_scale,
                );
                let base_rect: Rect = Rect::new(
                    bounds.get_x(),
                    bounds.get_y(),
                    nat_sz.get_width(),
                    nat_sz.get_height(),
                );
                draw_mermaid_diagram(&diag_inline, base_rect, &mut scratch, live_tok);
                scale_mermaid_display_list(
                    scratch.get_mut_commands(),
                    Point::new(bounds.get_x(), bounds.get_y()),
                    cur_zoom,
                );
            }
            let cmds: Vec<DrawCommand> = take(scratch.get_mut_commands());
            draw_commands
                .get_mut_commands()
                .extend_from_slice(cmds.as_slice());
            if let Ok(mut guard) = inline_cache.try_borrow_mut() {
                *guard = Some(MermaidInlinePaintEntry {
                    bounds,
                    tokens: live_tok,
                    zoom_bits,
                    scale_bits,
                    commands: cmds,
                });
            }
        };
        let diag_fs: Rc<MermaidDiagram> = Rc::clone(&diagram);
        let fs_src_copy: Rc<str> = Rc::clone(&source_rc);
        let fs_cb_copy: Option<MarkdownStrCallback> = on_copy.clone();
        let fs_title_rc: Option<Rc<str>> = header_title_rc.clone();
        let ctx_fs_copy: Context = ctx.clone();
        let modal_timer_slot: Rc<Cell<u64>> = Rc::clone(&copy_timer_slot);
        let build_fs_panel = move || -> NodeId {
            let live_tok: ThemeTokens = live_tokens_untracked(base_tokens);
            let live_p: ThemePalette = live_tok.get_palette();
            let modal_header_surface: SurfaceColors = resolve_toolbar_header_surface(live_p);
            let modal_action_surface: SurfaceColors =
                resolve_toolbar_action_surface(live_p, false, false);
            let live_eva: CodeThemePalette = CodeThemePalette::resolve(live_tok.get_mode());
            let diag_modal: Rc<MermaidDiagram> = Rc::clone(&diag_fs);
            let modal_base_w: f32 = nat_sz.get_width().max(640.0);
            let modal_base_h: f32 = nat_sz.get_height().max(320.0);
            let zoom_sig: Signal<f32> = Signal::new(1.0);
            let modal_cache: RefCell<Option<MermaidModalPaintEntry>> = RefCell::new(None);
            let paint_modal = move |bounds: Rect, display_list_primary: &mut DisplayList| {
                let cur_tok: ThemeTokens = live_tokens_untracked(base_tokens);
                let cur_zoom: f32 = zoom_sig.get_untracked();
                let zoom_bits: u32 = cur_zoom.to_bits();
                let cur_scale: f32 =
                    ViewportMetrics::clamp_scale(display_list_primary.get_scale_factor());
                let scale_bits: u32 = cur_scale.to_bits();
                if let Ok(guard) = modal_cache.try_borrow()
                    && let Some(cached) = guard.as_ref()
                    && cached.bounds == bounds
                    && cached.tokens == cur_tok
                    && cached.zoom_bits == zoom_bits
                    && cached.scale_bits == scale_bits
                {
                    display_list_primary
                        .get_mut_commands()
                        .extend_from_slice(cached.commands.as_slice());
                    return;
                }
                let mut scratch: DisplayList = DisplayList::default();
                scratch.reset(Size::new(modal_base_w, modal_base_h), cur_scale);
                let base_rect: Rect =
                    Rect::new(bounds.get_x(), bounds.get_y(), modal_base_w, modal_base_h);
                draw_mermaid_diagram(&diag_modal, base_rect, &mut scratch, cur_tok);
                scale_mermaid_display_list(
                    scratch.get_mut_commands(),
                    Point::new(bounds.get_x(), bounds.get_y()),
                    cur_zoom,
                );
                let cmds: Vec<DrawCommand> = take(scratch.get_mut_commands());
                display_list_primary
                    .get_mut_commands()
                    .extend_from_slice(cmds.as_slice());
                if let Ok(mut guard) = modal_cache.try_borrow_mut() {
                    *guard = Some(MermaidModalPaintEntry {
                        bounds,
                        tokens: cur_tok,
                        zoom_bits,
                        scale_bits,
                        commands: cmds,
                    });
                }
            };
            let modal_src: Rc<str> = Rc::clone(&fs_src_copy);
            let modal_cb: Option<MarkdownStrCallback> = fs_cb_copy.clone();
            let ctx_m: Context = ctx_fs_copy.clone();
            let modal_copy_icon_cell: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
            let modal_copy_icon_cb: Rc<Cell<NodeId>> = Rc::clone(&modal_copy_icon_cell);
            let modal_copy_btn_cell: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
            let modal_copy_btn_cb: Rc<Cell<NodeId>> = Rc::clone(&modal_copy_btn_cell);
            let modal_timer_for_click: Rc<Cell<u64>> = Rc::clone(&modal_timer_slot);
            let on_modal_copy = move |_: &Event| {
                let _: bool = ctx_m.copy_to_clipboard(&modal_src);
                let _: bool = copied_sig.set(true);
                schedule_copy_feedback_reset(&ctx_m, &modal_timer_for_click, move || {
                    let _: bool = copied_sig.set_if_changed(false);
                });
                let m_icon: NodeId = modal_copy_icon_cb.get();
                let m_btn: NodeId = modal_copy_btn_cb.get();
                ctx_m.get_scene().with_write(
                    |tree: &mut SceneTree| {
                        if let Some(item_count) = tree.get_node_mut(m_btn) {
                            *item_count.get_mut_a11y() = Some(A11yProps::new(
                                A11yRole::Button,
                                MERMAID_BUTTON_COPIED.to_string(),
                            ));
                        }
                        tree.mark_dirty(m_icon, DIRTY_PAINT);
                    },
                    (),
                );
                if let Some(handler_cb) = modal_cb.as_ref() {
                    handler_cb(&modal_src);
                }
            };
            let paint_modal_copy_icon = move |bounds: Rect, draw_list: &mut DisplayList| {
                let cur_tok: ThemeTokens = live_tokens_untracked(base_tokens);
                let cur_palette: ThemePalette = cur_tok.get_palette();
                if copied_sig.get_untracked() {
                    draw_euv_icon(
                        EuvIconName::Check,
                        bounds,
                        draw_list,
                        resolve_toolbar_success_icon_color(cur_palette),
                    );
                } else {
                    let icon_fg: Color =
                        resolve_toolbar_action_surface(cur_palette, false, false).get_fg();
                    draw_euv_icon(EuvIconName::Copy, bounds, draw_list, icon_fg);
                }
            };
            let on_close_fs = move |_: &Event| {
                let _: bool = fs_open.set_if_changed(false);
            };
            let close_fs_btn: NodeId = EuvFullscreenButton::exit(base_tokens)
                .a11y_label(MERMAID_BUTTON_CLOSE)
                .on_click(on_close_fs)
                .mount();
            let on_zoom_out = move |_: &Event| {
                let _: bool = {
                    if let Some(mut updated_value) = zoom_sig.try_get_untracked() {
                        {
                            let pos_z: &mut f32 = &mut updated_value;
                            *pos_z = (*pos_z - MERMAID_ZOOM_STEP)
                                .clamp(MERMAID_ZOOM_MIN, MERMAID_ZOOM_MAX);
                        }
                        zoom_sig.set(updated_value)
                    } else {
                        false
                    }
                };
            };
            let on_zoom_in = move |_: &Event| {
                let _: bool = {
                    if let Some(mut updated_value) = zoom_sig.try_get_untracked() {
                        {
                            let coord_z: &mut f32 = &mut updated_value;
                            *coord_z = (*coord_z + MERMAID_ZOOM_STEP)
                                .clamp(MERMAID_ZOOM_MIN, MERMAID_ZOOM_MAX);
                        }
                        zoom_sig.set(updated_value)
                    } else {
                        false
                    }
                };
            };
            let body_scroll_cell: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
            let body_scroll_reset: Rc<Cell<NodeId>> = Rc::clone(&body_scroll_cell);
            let scene_reset: WeakSceneHandle = ctx_fs_copy.get_scene().downgrade();
            let on_zoom_reset = move |_: &Event| {
                let _: bool = zoom_sig.set_if_changed(1.0);
                let node_id: NodeId = body_scroll_reset.get();
                scene_reset.with_write(
                    |tree: &mut SceneTree| {
                        tree.set_scroll_offset(node_id, Point::default());
                    },
                    (),
                );
            };
            let init_copy_a11y: String = if copied_sig.get_untracked() {
                MERMAID_BUTTON_COPIED.to_string()
            } else {
                MERMAID_BUTTON_COPY.to_string()
            };
            let modal_title_str: &str = fs_title_rc.as_deref().unwrap_or(badge);
            let safe_sig: Signal<SafeAreaInsets> = ctx_fs_copy.get_safe_area();
            let vp_sig: Signal<Size> = ctx_fs_copy.get_viewport_size();
            let init_vp: Size = vp_sig.get_untracked();
            let init_fs: FullscreenSafeLayout =
                resolve_fullscreen_safe_layout(init_vp, safe_sig.get_untracked());
            let init_body: Edges = init_fs.get_body_padding();
            let modal_aspect_ratio: f32 = (modal_base_h / modal_base_w.max(1.0)).max(0.1);
            let init_avail_w: f32 = (init_vp.get_width()
                - (SPACE_MD + init_body.get_left())
                - (SPACE_MD + init_body.get_right()))
            .max(240.0);
            let init_fit_w: f32 = init_avail_w.max(modal_base_w);
            let init_fit_h: f32 = (init_fit_w * modal_aspect_ratio).max(160.0);
            let mut modal_scroll_st: Style = Style::default();
            modal_scroll_st
                .get_mut_layout()
                .set_flex_direction(FlexDirection::Column);
            let (zoom_out_btn, _): (NodeId, NodeId) =
                EuvFullscreenButton::mount_toolbar_label_button(
                    base_tokens,
                    MERMAID_ZOOM_MINUS,
                    MERMAID_BUTTON_ZOOM_OUT,
                    (false, true),
                    on_zoom_out,
                );
            let (zoom_reset_btn, zoom_reset_txt): (NodeId, NodeId) =
                EuvFullscreenButton::mount_toolbar_label_button(
                    base_tokens,
                    MERMAID_ZOOM_INIT_LABEL,
                    MERMAID_BUTTON_ZOOM_RESET,
                    (true, false),
                    on_zoom_reset,
                );
            let (zoom_in_btn, _): (NodeId, NodeId) =
                EuvFullscreenButton::mount_toolbar_label_button(
                    base_tokens,
                    MERMAID_ZOOM_PLUS,
                    MERMAID_BUTTON_ZOOM_IN,
                    (false, true),
                    on_zoom_in,
                );
            let mut top_bar_node: NodeId = NodeId::default();
            let mut body_scroll_node: NodeId = NodeId::default();
            let mut modal_canvas_node: NodeId = NodeId::default();
            let (modal_copy_btn, modal_copy_icon): (NodeId, NodeId) =
                EuvFullscreenButton::mount_toolbar_icon_button(
                    base_tokens,
                    init_copy_a11y,
                    on_modal_copy,
                    paint_modal_copy_icon,
                );
            let column_secondary_style: Style = style! {
                Width::Size(Length::Percent(100.0))
                Height::Size(Length::Percent(100.0))
                Flex::Grow(FlexFactor::One)
                Space::Padding(Edges::all(0.0))
                Space::Margin(Edges::all(0.0))
                Paint::Background(live_eva.get_background())
                Paint::Border(Border::new(0.0, COLOR_TRANSPARENT))
                Paint::Radius(Length::Number(0.0))
                Layout::Overflow(Overflow::Hidden)
                Interact::StopEvent(Toggle::On)
            };
            let row_sixth_style: Style = style! {
                Width::Size(Length::Percent(100.0))
                Flex::Shrink(FlexFactor::None)
                Flex::Wrap(FlexWrap::Wrap)
                Space::Padding(init_fs.get_header_padding())
                Flex::JustifyContent(JustifyContent::SpaceBetween)
                Flex::AlignItems(AlignItems::Center)
                Space::Gap(Length::Number(SPACE_SM))
                Layout::Overflow(Overflow::Hidden)
                Paint::Background(modal_header_surface.get_bg())
            };
            let row_seventh_style: Style = style! {
                Flex::Grow(FlexFactor::One)
                Flex::Shrink(FlexFactor::One)
                Width::Min(Length::Number(0.0))
                Flex::AlignItems(AlignItems::Center)
                Space::Gap(Length::Number(SPACE_SM))
                Layout::Overflow(Overflow::Hidden)
            };
            let mut modal_badge_base: Style =
                EuvFullscreenButton::toolbar_action_badge_style(live_tok);
            let _: &mut LayoutStyle = modal_badge_base
                .get_mut_layout()
                .set_flex_shrink(1.0)
                .set_min_width(Length::Number(0.0))
                .set_max_width(Length::Percent(100.0));
            let row_eighth_style: Style = modal_badge_base;
            let text_tertiary_style: Style = style! {
                Flex::Shrink(FlexFactor::One)
                Width::Min(Length::Number(0.0))
                Layout::Overflow(Overflow::Hidden)
                Text::Size(Length::Number(10.5))
                Text::Weight(FontWeight::Bold)
                Text::Color(modal_action_surface.get_fg())
                Text::Overflow(TextOverflow::Ellipsis)
            };
            let text_quaternary_style: Style = style! {
                Flex::Grow(FlexFactor::One)
                Flex::Shrink(FlexFactor::One)
                Width::Min(Length::Number(0.0))
                Layout::Overflow(Overflow::Hidden)
                Text::Overflow(TextOverflow::Ellipsis)
                Text::Size(Length::Number(13.0))
                Text::Weight(FontWeight::SemiBold)
                Text::Color(modal_header_surface.get_fg())
            };
            let row_ninth_style: Style = style! {
                Flex::Shrink(FlexFactor::None)
                Flex::AlignItems(AlignItems::Center)
                Space::Gap(Length::Number(SPACE_SM))
            };
            let view_secondary_style: Style = style! {
                Width::Size(Length::Percent(100.0))
                Height::Size(Length::Number(1.0))
                Paint::Background(live_p.get_border())
            };
            let scroll_secondary_style: Style = style! {
                modal_scroll_st
                Flex::Grow(FlexFactor::One)
                Flex::Shrink(FlexFactor::One)
                Height::Min(Length::Number(0.0))
                Width::Size(Length::Percent(100.0))
                Flex::AlignItems(AlignItems::Start)
                Space::Padding(Edges::new(
                    SPACE_MD,
                    SPACE_MD + init_body.get_right(),
                    SPACE_MD + init_body.get_bottom(),
                    SPACE_MD + init_body.get_left()
                ))
                Interact::StopScroll(Toggle::On)
            };
            let canvas_quaternary_style: Style = style! {
                Width::Size(Length::Number(init_fit_w))
                Height::Size(Length::Number(init_fit_h))
                Flex::Shrink(FlexFactor::None)
                Interact::Cursor(CursorIcon::Grab)
            };
            let modal_panel: NodeId = view! {
                column {
                    style: column_secondary_style
                    row {
                        node_ref: top_bar_node
                        style: row_sixth_style
                        row {
                            style: row_seventh_style
                            row {
                                style: row_eighth_style
                                text {
                                    style: text_tertiary_style
                                    { badge }
                                }
                            }
                            text {
                                style: text_quaternary_style
                                { modal_title_str }
                            }
                        }
                        row {
                            style: row_ninth_style
                            { zoom_out_btn }
                            { zoom_reset_btn }
                            { zoom_in_btn }
                            { modal_copy_btn }
                            { close_fs_btn }
                        }
                    }
                    view {
                        style: view_secondary_style
                    }
                    scroll {
                        node_ref: body_scroll_node
                        style: scroll_secondary_style
                        canvas {
                            node_ref: modal_canvas_node
                            style: canvas_quaternary_style
                            painter: paint_modal
                        }
                    }
                }
            };
            body_scroll_cell.set(body_scroll_node);
            let handle_safe: SceneHandle = ctx_fs_copy.get_scene().clone();
            let handle_zoom: SceneHandle = handle_safe.clone();
            let handle_modal_copy: SceneHandle = handle_safe.clone();
            let (safe_scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
                let _: Effect = Effect::new(move || {
                    let is_copied: bool = copied_sig.get();
                    let next_label: &str = if is_copied {
                        MERMAID_BUTTON_COPIED
                    } else {
                        MERMAID_BUTTON_COPY
                    };
                    handle_modal_copy.with_write(
                        |tree: &mut SceneTree| {
                            if let Some(copy_node) = tree.get_node_mut(modal_copy_btn) {
                                *copy_node.get_mut_a11y() =
                                    Some(A11yProps::new(A11yRole::Button, next_label.to_string()));
                            }
                            tree.mark_dirty(modal_copy_icon, DIRTY_PAINT);
                        },
                        (),
                    );
                });
                let _: Effect = Effect::new(move || {
                    let depth_z: f32 = zoom_sig.get();
                    let cur_vp: Size = vp_sig.get();
                    let cur_safe: SafeAreaInsets = safe_sig.get();
                    let cur_fs: FullscreenSafeLayout =
                        resolve_fullscreen_safe_layout(cur_vp, cur_safe);
                    let cur_body: Edges = cur_fs.get_body_padding();
                    let avail_w: f32 = (cur_vp.get_width()
                        - (SPACE_MD + cur_body.get_left())
                        - (SPACE_MD + cur_body.get_right()))
                    .max(240.0);
                    let fit_w: f32 = avail_w.max(modal_base_w);
                    let fit_h: f32 = (fit_w * modal_aspect_ratio).max(160.0);
                    let next_w: f32 = (fit_w * depth_z).max(240.0);
                    let next_h: f32 = (fit_h * depth_z).max(160.0);
                    if !fs_open.get_untracked() {
                        return;
                    }
                    let pct_label: String = format!("{}%", (depth_z * 100.0).round() as u32);
                    handle_zoom.with_write(
                        |tree: &mut SceneTree| {
                            let dirty_l: u16 = DIRTY_LAYOUT | DIRTY_SUBTREE_LAYOUT;
                            if let Some(node_entry) = tree.get_node_mut(modal_canvas_node) {
                                let lay: &mut LayoutStyle =
                                    node_entry.get_mut_style().get_mut_layout();
                                lay.set_width(Length::Number(next_w))
                                    .set_height(Length::Number(next_h));
                                tree.mark_dirty(modal_canvas_node, dirty_l | DIRTY_PAINT);
                            }
                            tree.set_text(zoom_reset_txt, pct_label);
                        },
                        (),
                    );
                });
                Effect::new(move || {
                    let fs_lay: FullscreenSafeLayout =
                        resolve_fullscreen_safe_layout(vp_sig.get(), safe_sig.get());
                    let fs_body: Edges = fs_lay.get_body_padding();
                    handle_safe.with_write(
                        |tree: &mut SceneTree| {
                            let dirty_l: u16 = DIRTY_LAYOUT | DIRTY_SUBTREE_LAYOUT;
                            if let Some(normal_vec) = tree.get_node_mut(top_bar_node) {
                                normal_vec
                                    .get_mut_style()
                                    .get_mut_layout()
                                    .set_padding(fs_lay.get_header_padding());
                                tree.mark_dirty(top_bar_node, dirty_l | DIRTY_PAINT);
                            }
                            if let Some(total_len) = tree.get_node_mut(body_scroll_node) {
                                total_len
                                    .get_mut_style()
                                    .get_mut_layout()
                                    .set_padding(Edges::new(
                                        SPACE_MD,
                                        SPACE_MD + fs_body.get_right(),
                                        SPACE_MD + fs_body.get_bottom(),
                                        SPACE_MD + fs_body.get_left(),
                                    ));
                                tree.mark_dirty(body_scroll_node, dirty_l | DIRTY_PAINT);
                            }
                        },
                        (),
                    );
                })
            });
            ctx_fs_copy.get_scene().with_write(
                |tree: &mut SceneTree| {
                    tree.attach_scope(modal_panel, safe_scope);
                },
                (),
            );
            modal_copy_btn_cell.set(modal_copy_btn);
            modal_copy_icon_cell.set(modal_copy_icon);
            modal_panel
        };
        let mut fs_portal: NodeId = NodeId::default();
        let mut inline_scroll_node: NodeId = NodeId::default();
        let mut inline_canvas_node: NodeId = NodeId::default();
        let inline_scroll_cell: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
        let on_inline_zoom_out = move |_: &Event| {
            let _: bool = {
                if let Some(mut updated_value) = inline_zoom_sig.try_get_untracked() {
                    updated_value = (updated_value - MERMAID_ZOOM_STEP)
                        .clamp(MERMAID_ZOOM_MIN, MERMAID_ZOOM_MAX);
                    inline_zoom_sig.set(updated_value)
                } else {
                    false
                }
            };
        };
        let on_inline_zoom_in = move |_: &Event| {
            let _: bool = {
                if let Some(mut updated_value) = inline_zoom_sig.try_get_untracked() {
                    updated_value = (updated_value + MERMAID_ZOOM_STEP)
                        .clamp(MERMAID_ZOOM_MIN, MERMAID_ZOOM_MAX);
                    inline_zoom_sig.set(updated_value)
                } else {
                    false
                }
            };
        };
        let inline_scroll_reset: Rc<Cell<NodeId>> = Rc::clone(&inline_scroll_cell);
        let scene_inline_reset: WeakSceneHandle = ctx.get_scene().downgrade();
        let on_inline_zoom_reset = move |_: &Event| {
            let _: bool = inline_zoom_sig.set_if_changed(1.0);
            let sc_id: NodeId = inline_scroll_reset.get();
            scene_inline_reset.with_write(
                |tree: &mut SceneTree| {
                    tree.set_scroll_offset(sc_id, Point::default());
                },
                (),
            );
        };
        let (inline_zoom_out, _): (NodeId, NodeId) =
            EuvFullscreenButton::mount_toolbar_label_button(
                base_tokens,
                MERMAID_ZOOM_MINUS,
                MERMAID_BUTTON_ZOOM_OUT,
                (false, true),
                on_inline_zoom_out,
            );
        let (inline_zoom_reset, inline_zoom_reset_txt): (NodeId, NodeId) =
            EuvFullscreenButton::mount_toolbar_label_button(
                base_tokens,
                MERMAID_ZOOM_INIT_LABEL,
                MERMAID_BUTTON_ZOOM_RESET,
                (true, false),
                on_inline_zoom_reset,
            );
        let (inline_zoom_in, _): (NodeId, NodeId) = EuvFullscreenButton::mount_toolbar_label_button(
            base_tokens,
            MERMAID_ZOOM_PLUS,
            MERMAID_BUTTON_ZOOM_IN,
            (false, true),
            on_inline_zoom_in,
        );
        let inline_zoom_group_st: Style = style! {
            Flex::Shrink(FlexFactor::None)
            Flex::AlignItems(AlignItems::Center)
            Space::Gap(Length::Number(SPACE_XS))
        };
        let inline_zoom_group: NodeId = view! {
            row {
                style: inline_zoom_group_st
                { inline_zoom_out }
                { inline_zoom_reset }
                { inline_zoom_in }
            }
        };
        let (inline_copy_btn, inline_copy_icon): (NodeId, NodeId) =
            EuvFullscreenButton::mount_toolbar_icon_button(
                base_tokens,
                MERMAID_BUTTON_COPY,
                on_copy_click,
                paint_inline_copy_icon,
            );
        let mut inline_scroll_st: Style = Style::default();
        inline_scroll_st
            .get_mut_layout()
            .set_flex_direction(FlexDirection::Column)
            .set_max_height(Length::Number(inline_scroll_max_h));
        if caller_max_h.is_some() {
            let _: &mut LayoutStyle = inline_scroll_st
                .get_mut_layout()
                .set_flex_grow(1.0)
                .set_min_height(Length::Number(0.0));
        }
        let parts: &EuvPartStyles = self.get_parts();
        let column_style: Style = parts.apply_root(
            style! {
                Width::Size(Length::Percent(100.0))
                Width::Min(Length::Number(0.0))
                Width::Max(Length::Percent(100.0))
                Flex::Shrink(FlexFactor::One)
                Paint::Background(eva.get_background())
                Paint::Border(Border::new(geometry.get_border_width(), palette.get_border()))
                Paint::Radius(Length::Number(geometry.get_radius_lg()))
                Layout::Overflow(Overflow::Hidden)
            },
            *style,
        );
        let row_style: Style = parts.apply(
            EuvUiPart::Header,
            style! {
                Width::Size(Length::Percent(100.0))
                Flex::Shrink(FlexFactor::None)
                Flex::Wrap(FlexWrap::Wrap)
                Space::Padding(Edges::symmetric(SPACE_SM, SPACE_MD))
                Flex::JustifyContent(JustifyContent::SpaceBetween)
                Flex::AlignItems(AlignItems::Center)
                Space::Gap(Length::Number(SPACE_SM))
                Layout::Overflow(Overflow::Hidden)
                Paint::Background(header_surface.get_bg())
            },
        );
        let row_secondary_style: Style = style! {
            Flex::Grow(FlexFactor::One)
            Flex::Shrink(FlexFactor::One)
            Width::Min(Length::Number(0.0))
            Flex::AlignItems(AlignItems::Center)
            Space::Gap(Length::Number(SPACE_SM))
            Layout::Overflow(Overflow::Hidden)
        };
        let mut inline_badge_base: Style = EuvFullscreenButton::toolbar_action_badge_style(tokens);
        let _: &mut LayoutStyle = inline_badge_base
            .get_mut_layout()
            .set_flex_shrink(1.0)
            .set_min_width(Length::Number(0.0))
            .set_max_width(Length::Percent(100.0));
        let row_tertiary_style: Style = parts.apply(EuvUiPart::Badge, inline_badge_base);
        let text_style: Style = style! {
            Flex::Shrink(FlexFactor::One)
            Width::Min(Length::Number(0.0))
            Layout::Overflow(Overflow::Hidden)
            Text::Size(Length::Number(10.5))
            Text::Weight(FontWeight::Bold)
            Text::Color(action_surface.get_fg())
            Text::Overflow(TextOverflow::Ellipsis)
        };
        let text_secondary_style: Style = parts.apply(
            EuvUiPart::Title,
            style! {
                Flex::Grow(FlexFactor::One)
                Flex::Shrink(FlexFactor::One)
                Width::Min(Length::Number(0.0))
                Layout::Overflow(Overflow::Hidden)
                Text::Overflow(TextOverflow::Ellipsis)
                Text::Size(Length::Number(12.0))
                Text::Weight(FontWeight::SemiBold)
                Text::Color(header_surface.get_fg())
            },
        );
        let row_quaternary_style: Style = parts.apply(
            EuvUiPart::Toolbar,
            parts.apply(
                EuvUiPart::Actions,
                style! {
                    Flex::Shrink(FlexFactor::None)
                    Flex::AlignItems(AlignItems::Center)
                    Space::Gap(Length::Number(SPACE_XS))
                },
            ),
        );
        let view_style: Style = parts.apply(
            EuvUiPart::Divider,
            style! {
                Width::Size(Length::Percent(100.0))
                Height::Size(Length::Number(1.0))
                Flex::Shrink(FlexFactor::None)
                Paint::Background(palette.get_border())
            },
        );
        let scroll_style: Style = parts.apply(
            EuvUiPart::Body,
            parts.apply(
                EuvUiPart::Content,
                style! {
                    inline_scroll_st
                    Width::Size(Length::Percent(100.0))
                    Width::Min(Length::Number(0.0))
                    Width::Max(Length::Percent(100.0))
                    Flex::Shrink(FlexFactor::One)
                    Flex::AlignItems(AlignItems::Start)
                    Layout::Overflow(Overflow::Scroll)
                },
            ),
        );
        let canvas_secondary_style: Style = style! {
            Width::Size(Length::Number(nat_sz.get_width()))
            Height::Size(Length::Number(nat_sz.get_height()))
            Flex::Shrink(FlexFactor::None)
            Interact::Cursor(CursorIcon::Grab)
        };
        let portal_style: Style = style! {
            Flex::Direction(FlexDirection::Column)
            Layout::Display(Display::None)
            Layout::Position(Position::Fixed)
            Space::Inset(Inset::new(Some(0.0), Some(0.0), Some(0.0), Some(0.0)))
            Width::Size(Length::Percent(100.0))
            Height::Size(Length::Percent(100.0))
            Space::Padding(Edges::all(0.0))
            Space::Margin(Edges::all(0.0))
            Flex::JustifyContent(JustifyContent::Start)
            Flex::AlignItems(AlignItems::Stretch)
            Paint::Background(eva.get_background())
            Paint::Border(Border::new(0.0, COLOR_TRANSPARENT))
            Paint::Radius(Length::Number(0.0))
            Layout::Overflow(Overflow::Hidden)
            Interact::PointerEvents(PointerEvents::None)
            Interact::StopScroll(Toggle::On)
            Interact::StopEvent(Toggle::On)
            Layout::ZIndex(ZIndex::Layer(Z_INDEX_FULLSCREEN))
        };
        let inline_fs_btn: NodeId = EuvFullscreenButton::enter(base_tokens)
            .a11y_label(MERMAID_BUTTON_FULLSCREEN)
            .on_click(on_open_fs)
            .mount();
        let root: NodeId = view! {
            column {
                style: column_style
                row {
                    style: row_style
                    row {
                        style: row_secondary_style
                        row {
                            style: row_tertiary_style
                            text {
                                style: text_style
                                { badge }
                            }
                        }
                        if let Some(title_text) = header_title_rc.as_deref() {
                            text {
                                style: text_secondary_style
                                { title_text }
                            }
                        }
                    }
                    row {
                        style: row_quaternary_style
                        { inline_zoom_group }
                        { inline_copy_btn }
                        { inline_fs_btn }
                    }
                }
                view {
                    style: view_style
                }
                scroll {
                    node_ref: inline_scroll_node
                    style: scroll_style
                    canvas {
                        node_ref: inline_canvas_node
                        style: canvas_secondary_style
                        painter: paint_inline
                    }
                }
                portal {
                    node_ref: fs_portal
                    style: portal_style
                }
            }
        };
        inline_scroll_cell.set(inline_scroll_node);
        let handle: SceneHandle = ctx.get_scene().clone();
        let handle_copy: SceneHandle = handle.clone();
        let ctx_build: Context = ctx.clone();
        let prev_open: Rc<Cell<bool>> = Rc::new(Cell::new(false));
        let fs_acquired: Rc<Cell<bool>> = Rc::new(Cell::new(false));
        let fs_cleanup: Rc<Cell<bool>> = Rc::clone(&fs_acquired);
        let ctx_cleanup: Context = ctx.clone();
        let timer_cleanup: Rc<Cell<u64>> = Rc::clone(&copy_timer_slot);
        let (scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
            ReactiveRuntime::on_cleanup(move || {
                let pending_timer: u64 = timer_cleanup.replace(0);
                if pending_timer != 0 {
                    ctx_cleanup.cancel_timeout(pending_timer);
                }
                if fs_cleanup.replace(false) {
                    exit_fullscreen();
                }
            });
            let handle_inline_zoom: SceneHandle = handle.clone();
            let inline_zoom_first: Cell<bool> = Cell::new(true);
            let _: Effect = Effect::new(move || {
                let cur_z: f32 = inline_zoom_sig.get();
                if inline_zoom_first.replace(false) {
                    return;
                }
                let next_w: f32 = (nat_sz.get_width() * cur_z).max(120.0);
                let next_h: f32 = (nat_sz.get_height() * cur_z).max(80.0);
                let pct_label: String = format!("{}%", (cur_z * 100.0).round() as u32);
                handle_inline_zoom.with_write(
                    |tree: &mut SceneTree| {
                        let dirty_l: u16 = DIRTY_LAYOUT | DIRTY_SUBTREE_LAYOUT;
                        if let Some(cv) = tree.get_node_mut(inline_canvas_node) {
                            let _: &mut LayoutStyle = cv
                                .get_mut_style()
                                .get_mut_layout()
                                .set_width(Length::Number(next_w))
                                .set_height(Length::Number(next_h));
                            tree.mark_dirty(inline_canvas_node, dirty_l | DIRTY_PAINT);
                        }
                        tree.set_text(inline_zoom_reset_txt, pct_label);
                    },
                    (),
                );
            });
            let _: Effect = Effect::new(move || {
                let is_copied: bool = copied_sig.get();
                let next_label: &str = if is_copied {
                    MERMAID_BUTTON_COPIED
                } else {
                    MERMAID_BUTTON_COPY
                };
                handle_copy.with_write(
                    |tree: &mut SceneTree| {
                        if let Some(item_count_primary) = tree.get_node_mut(inline_copy_btn) {
                            *item_count_primary.get_mut_a11y() =
                                Some(A11yProps::new(A11yRole::Button, next_label.to_string()));
                        }
                        tree.mark_dirty(inline_copy_icon, DIRTY_PAINT);
                    },
                    (),
                );
            });
            let _: Effect = EuvOverlayStack::bind_signal(
                fs_open,
                MERMAID_FULLSCREEN_OVERLAY_NAME,
                Z_INDEX_FULLSCREEN,
            );
            let vp_sig: Signal<Size> = ctx_build.get_viewport_size();
            let handle_vp: SceneHandle = handle.clone();
            let vp_first_run: Cell<bool> = Cell::new(true);
            let _: Effect = Effect::new(move || {
                let box_size: Size = vp_sig.get();
                let is_open: bool = fs_open.get();
                if vp_first_run.replace(false) || !is_open {
                    return;
                }
                let next_w: Length = Length::Number(box_size.get_width().max(1.0));
                let next_h: Length = Length::Number(box_size.get_height().max(1.0));
                handle_vp.with_write(
                    |scene_tree: &mut SceneTree| {
                        if let Some(item_count_secondary) = scene_tree.get_node_mut(fs_portal) {
                            let layout: &mut LayoutStyle =
                                item_count_secondary.get_mut_style().get_mut_layout();
                            if layout.get_width() != next_w || layout.get_height() != next_h {
                                let _: &mut LayoutStyle =
                                    layout.set_width(next_w).set_height(next_h);
                                let dirty_l: u16 = DIRTY_LAYOUT | DIRTY_SUBTREE_LAYOUT;
                                scene_tree.mark_dirty(fs_portal, dirty_l | DIRTY_PAINT);
                                Context::notify_frame_needed();
                            }
                        }
                    },
                    (),
                );
            });
            let in_enter_guard: Rc<Cell<bool>> = Rc::new(Cell::new(false));
            let global_fs_sig: Signal<bool> = use_fullscreen_active();
            let ctx_fs_sig: Signal<bool> = ctx_build.immersive_fullscreen_signal();
            let saw_global_fs: Rc<Cell<bool>> = Rc::new(Cell::new(false));
            let saw_ctx_fs: Rc<Cell<bool>> = Rc::new(Cell::new(false));
            let saw_global_reset: Rc<Cell<bool>> = Rc::clone(&saw_global_fs);
            let saw_ctx_reset: Rc<Cell<bool>> = Rc::clone(&saw_ctx_fs);
            let fs_acquired_sync: Rc<Cell<bool>> = Rc::clone(&fs_acquired);
            let enter_guard_sync: Rc<Cell<bool>> = Rc::clone(&in_enter_guard);
            let _: Effect = Effect::new(move || {
                let g_active: bool = global_fs_sig.get();
                let c_active: bool = ctx_fs_sig.get();
                if enter_guard_sync.get() {
                    if g_active {
                        saw_global_fs.set(true);
                    }
                    if c_active {
                        saw_ctx_fs.set(true);
                    }
                    return;
                }
                if !fs_acquired_sync.get() {
                    saw_global_fs.set(false);
                    saw_ctx_fs.set(false);
                    return;
                }
                if g_active {
                    saw_global_fs.set(true);
                }
                if c_active {
                    saw_ctx_fs.set(true);
                }
                let external_exit: bool =
                    (saw_global_fs.get() && !g_active) || (saw_ctx_fs.get() && !c_active);
                if external_exit {
                    let _: bool = fs_open.set_if_changed(false);
                }
            });
            Effect::new(move || {
                let is_open: bool = fs_open.get();
                if is_open == prev_open.replace(is_open) {
                    return;
                }
                if is_open {
                    handle.with_write(
                        |tree: &mut SceneTree| {
                            if let Some(gn) = tree.get_node_mut(inline_zoom_group) {
                                let _: &mut LayoutStyle = gn
                                    .get_mut_style()
                                    .get_mut_layout()
                                    .set_display(Display::None);
                                tree.mark_dirty(inline_zoom_group, DIRTY_LAYOUT | DIRTY_PAINT);
                            }
                        },
                        (),
                    );
                    in_enter_guard.set(true);
                    saw_global_reset.set(false);
                    saw_ctx_reset.set(false);
                    let live_eva: CodeThemePalette =
                        CodeThemePalette::resolve(live_tokens_untracked(base_tokens).get_mode());
                    let vp_now: Size = vp_sig.get_untracked();
                    let vw: f32 = vp_now.get_width().max(1.0);
                    let vh: f32 = vp_now.get_height().max(1.0);
                    let modal_panel: NodeId = Context::with(ctx_build.clone(), &build_fs_panel);
                    let portal_shown: bool = modal_panel != NodeId::default()
                        && handle.with_write(
                            |tree: &mut SceneTree| {
                                if tree.get_node(fs_portal).is_none()
                                    || tree.get_node(modal_panel).is_none()
                                {
                                    return false;
                                }
                                tree.cancel_subtree_transitions(fs_portal);
                                tree.replace_children(fs_portal, vec![modal_panel]);
                                if let Some(item_count_next) = tree.get_node_mut(fs_portal) {
                                    let element_style: &mut Style = item_count_next.get_mut_style();
                                    element_style
                                        .get_mut_layout()
                                        .set_display(Display::Flex)
                                        .set_width(Length::Number(vw))
                                        .set_height(Length::Number(vh));
                                    element_style
                                        .get_mut_paint()
                                        .set_background(Some(live_eva.get_background()))
                                        .set_pointer_events(PointerEvents::Auto);
                                }
                                animate_fullscreen_portal_enter(tree, fs_portal);
                                let dirty_l: u16 = DIRTY_LAYOUT | DIRTY_SUBTREE_LAYOUT;
                                tree.mark_dirty(fs_portal, dirty_l | DIRTY_PAINT);
                                Context::notify_frame_needed();
                                true
                            },
                            false,
                        );
                    let entered: bool = portal_shown
                        && (fs_acquired.get()
                            || enter_fullscreen_for_portal(&ctx_build, fs_portal));
                    if entered {
                        fs_acquired.set(true);
                    } else {
                        handle.dismiss_portal_immediate(fs_portal);
                        if fs_acquired.replace(false) {
                            exit_fullscreen();
                        }
                        prev_open.set(false);
                        let _: bool = fs_open.set_if_changed(false);
                    }
                    in_enter_guard.set(false);
                    Context::notify_frame_needed();
                } else {
                    handle.with_write(
                        |tree: &mut SceneTree| {
                            if let Some(gn) = tree.get_node_mut(inline_zoom_group) {
                                let _: &mut LayoutStyle = gn
                                    .get_mut_style()
                                    .get_mut_layout()
                                    .set_display(Display::Flex);
                                tree.mark_dirty(inline_zoom_group, DIRTY_LAYOUT | DIRTY_PAINT);
                            }
                        },
                        (),
                    );
                    in_enter_guard.set(false);
                    if fs_acquired.replace(false) {
                        exit_fullscreen();
                    }
                    animate_fullscreen_portal_exit(&ctx_build, fs_portal, true);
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

/// Static associated API wrappers on `EuvMermaid`.
impl EuvMermaid {
    /// Parses raw Mermaid source text into a structured `MermaidDiagram` AST covering flowchart, sequence, state, class, ER, pie, Gantt, timeline, mindmap, XY chart, and gitGraph diagrams.
    ///
    /// # Arguments
    ///
    /// - `&str` - Raw Mermaid diagram definition.
    ///
    /// # Returns
    ///
    /// - `MermaidDiagram` - Parsed diagram ready for native vector or SVG rendering.
    #[must_use]
    pub fn parse(source: &str) -> MermaidDiagram {
        parse_mermaid_diagram(source)
    }

    /// Computes the exact intrinsic logical canvas `(width, height)` enclosing all primitives of `diagram` plus safe outer viewport margins.
    ///
    /// # Arguments
    ///
    /// - `&MermaidDiagram` - Parsed Mermaid diagram AST.
    ///
    /// # Returns
    ///
    /// - `Size` - Intrinsic logical canvas dimensions in pixels guaranteed to prevent clipping.
    #[must_use]
    pub fn measure(diagram: &MermaidDiagram) -> Size {
        measure_mermaid_diagram(diagram)
    }

    /// Renders a parsed `MermaidDiagram` directly onto `display_list` strictly inside logical `bounds` with zero overlaps and zero clipped primitives.
    ///
    /// # Arguments
    ///
    /// - `&MermaidDiagram` - Parsed Mermaid diagram AST.
    /// - `Rect` - Target logical canvas bounds.
    /// - `&mut DisplayList` - Active draw command buffer.
    /// - `ThemeTokens` - Active theme tokens.
    pub fn draw(
        diagram: &MermaidDiagram,
        bounds: Rect,
        display_list: &mut DisplayList,
        tokens: ThemeTokens,
    ) {
        draw_mermaid_diagram(diagram, bounds, display_list, tokens)
    }
}
