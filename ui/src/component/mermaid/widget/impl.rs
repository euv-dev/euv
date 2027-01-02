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
        let inline_max_h: Option<f32> =
            match style.map(|computed_style: Style| computed_style.get_layout().get_max_height()) {
                Some(Length::Number(px)) if px > 0.0 => Some(px),
                _ => None,
            };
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
            let cur_scale: f32 = ViewportMetrics::clamp_scale(draw_commands.get_scale_factor());
            let scale_bits: u32 = cur_scale.to_bits();
            let cur_size: Size = Size::new(bounds.get_width(), bounds.get_height());
            if let Ok(guard) = inline_cache.try_borrow()
                && let Some(cached) = guard.as_ref()
                && cached.size == cur_size
                && cached.tokens == live_tok
                && cached.scale_bits == scale_bits
            {
                draw_commands.extend_commands_translated(
                    cached.commands.as_slice(),
                    bounds.get_x(),
                    bounds.get_y(),
                );
                return;
            }
            let mut scratch: DisplayList = DisplayList::default();
            scratch.reset(cur_size, cur_scale);
            let local_rect: Rect = Rect::new(0.0, 0.0, bounds.get_width(), bounds.get_height());
            draw_mermaid_diagram(&diag_inline, local_rect, &mut scratch, live_tok);
            let cmds: Vec<DrawCommand> = take(scratch.get_mut_commands());
            draw_commands.extend_commands_translated(
                cmds.as_slice(),
                bounds.get_x(),
                bounds.get_y(),
            );
            if let Ok(mut guard) = inline_cache.try_borrow_mut() {
                *guard = Some(MermaidInlinePaintEntry {
                    size: cur_size,
                    tokens: live_tok,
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
                    && cached.tokens == cur_tok
                    && cached.zoom_bits == zoom_bits
                    && cached.scale_bits == scale_bits
                {
                    display_list_primary.extend_commands_translated(
                        cached.commands.as_slice(),
                        bounds.get_x(),
                        bounds.get_y(),
                    );
                    return;
                }
                let mut scratch: DisplayList = DisplayList::default();
                scratch.reset(Size::new(modal_base_w, modal_base_h), cur_scale);
                let base_rect: Rect = Rect::new(0.0, 0.0, modal_base_w, modal_base_h);
                draw_mermaid_diagram(&diag_modal, base_rect, &mut scratch, cur_tok);
                scale_mermaid_display_list(
                    scratch.get_mut_commands(),
                    Point::new(0.0, 0.0),
                    cur_zoom,
                );
                let cmds: Vec<DrawCommand> = take(scratch.get_mut_commands());
                display_list_primary.extend_commands_translated(
                    cmds.as_slice(),
                    bounds.get_x(),
                    bounds.get_y(),
                );
                if let Ok(mut guard) = modal_cache.try_borrow_mut() {
                    *guard = Some(MermaidModalPaintEntry {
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
            let row_eighth_style: Style = EuvFullscreenButton::toolbar_action_badge_style(live_tok);
            let text_tertiary_style: Style = style! {
                Text::Size(Length::Number(10.5))
                Text::Weight(FontWeight::Bold)
                Text::Color(modal_action_surface.get_fg())
                Text::Overflow(TextOverflow::Clip)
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
                Flex::Basis(Length::Number(0.0))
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
                            caching: CanvasCaching::RetainedStatic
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
            let handle_modal_theme: SceneHandle = handle_safe.clone();
            let prev_modal_theme: Cell<ThemeKey> = Cell::new(live_tok.key());
            let (safe_scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
                let _: Effect = Effect::new(move || {
                    let next_theme_key: ThemeKey = use_live_tokens(base_tokens).key();
                    if prev_modal_theme.replace(next_theme_key) != next_theme_key {
                        handle_modal_theme.mark_dirty(modal_canvas_node, DIRTY_PAINT);
                    }
                });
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
                    let next_w: Length = Length::Number((fit_w * depth_z).max(240.0));
                    let next_h: Length = Length::Number((fit_h * depth_z).max(160.0));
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
                                if lay.get_width() != next_w || lay.get_height() != next_h {
                                    let _: &mut LayoutStyle =
                                        lay.set_width(next_w).set_height(next_h);
                                    tree.mark_dirty(modal_canvas_node, dirty_l | DIRTY_PAINT);
                                }
                            }
                            tree.set_text(zoom_reset_txt, pct_label);
                        },
                        (),
                    );
                });
                Effect::new(move || {
                    let fs_lay: FullscreenSafeLayout =
                        resolve_fullscreen_safe_layout(vp_sig.get(), safe_sig.get());
                    let next_hdr_pad: Edges = fs_lay.get_header_padding();
                    let fs_body: Edges = fs_lay.get_body_padding();
                    let next_body_pad: Edges = Edges::new(
                        SPACE_MD,
                        SPACE_MD + fs_body.get_right(),
                        SPACE_MD + fs_body.get_bottom(),
                        SPACE_MD + fs_body.get_left(),
                    );
                    handle_safe.with_write(
                        |tree: &mut SceneTree| {
                            let dirty_l: u16 = DIRTY_LAYOUT | DIRTY_SUBTREE_LAYOUT;
                            if let Some(normal_vec) = tree.get_node_mut(top_bar_node) {
                                let lay: &mut LayoutStyle =
                                    normal_vec.get_mut_style().get_mut_layout();
                                if lay.get_padding() != next_hdr_pad {
                                    let _: &mut LayoutStyle = lay.set_padding(next_hdr_pad);
                                    tree.mark_dirty(top_bar_node, dirty_l | DIRTY_PAINT);
                                }
                            }
                            if let Some(total_len) = tree.get_node_mut(body_scroll_node) {
                                let lay: &mut LayoutStyle =
                                    total_len.get_mut_style().get_mut_layout();
                                if lay.get_padding() != next_body_pad {
                                    let _: &mut LayoutStyle = lay.set_padding(next_body_pad);
                                    tree.mark_dirty(body_scroll_node, dirty_l | DIRTY_PAINT);
                                }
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
        let mut inline_canvas_node: NodeId = NodeId::default();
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
            .set_flex_direction(FlexDirection::Column);
        if let Some(max_h) = inline_max_h {
            inline_scroll_st
                .get_mut_layout()
                .set_max_height(Length::Number(max_h));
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
        let row_tertiary_style: Style = parts.apply(
            EuvUiPart::Badge,
            EuvFullscreenButton::toolbar_action_badge_style(tokens),
        );
        let text_style: Style = style! {
            Text::Size(Length::Number(10.5))
            Text::Weight(FontWeight::Bold)
            Text::Color(action_surface.get_fg())
            Text::Overflow(TextOverflow::Clip)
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
                        { inline_copy_btn }
                        { inline_fs_btn }
                    }
                }
                view {
                    style: view_style
                }
                scroll {
                    style: scroll_style
                    canvas {
                        node_ref: inline_canvas_node
                        caching: CanvasCaching::RetainedStatic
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
        let on_fs_key: EventHandler = Rc::new(RefCell::new(move |ui_event: &Event| {
            if matches!(
                ui_event.get_kind(),
                EventKind::KeyDown(KeyCode::Escape | KeyCode::Back, _)
            ) && fs_open.get_untracked()
            {
                let _: bool = fs_open.set_if_changed(false);
            }
        }));
        ctx.get_scene().with_write(
            |tree: &mut SceneTree| {
                if let Some(node) = tree.get_node_mut(fs_portal) {
                    let _: &mut InteractionState = node.get_mut_interaction().set_focusable(true);
                    let _: &mut EventHandlers =
                        node.get_mut_handlers().set_on_key_down(Some(on_fs_key));
                }
            },
            (),
        );
        let handle: SceneHandle = ctx.get_scene().clone();
        let handle_copy: SceneHandle = handle.clone();
        let handle_inline_theme: SceneHandle = handle.clone();
        let prev_inline_theme: Cell<ThemeKey> = Cell::new(tokens.key());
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
            let _: Effect = Effect::new(move || {
                let next_theme_key: ThemeKey = use_live_tokens(base_tokens).key();
                if prev_inline_theme.replace(next_theme_key) != next_theme_key {
                    handle_inline_theme.mark_dirty(inline_canvas_node, DIRTY_PAINT);
                }
            });
            let _: Effect = EuvOverlayStack::bind_signal(
                fs_open,
                MERMAID_FULLSCREEN_OVERLAY_NAME,
                Z_INDEX_FULLSCREEN,
            );
            let vp_sig: Signal<Size> = ctx_build.get_viewport_size();
            let handle_vp: SceneHandle = handle.clone();
            let prev_vp: Rc<Cell<Size>> = Rc::new(Cell::new(vp_sig.get_untracked()));
            let prev_vp_enter: Rc<Cell<Size>> = Rc::clone(&prev_vp);
            let _: Effect = Effect::new(move || {
                let box_size: Size = vp_sig.get();
                let is_open: bool = fs_open.get();
                if !is_open || box_size == prev_vp.get() {
                    return;
                }
                prev_vp.set(box_size);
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
                    in_enter_guard.set(true);
                    saw_global_reset.set(false);
                    saw_ctx_reset.set(false);
                    let live_eva: CodeThemePalette =
                        CodeThemePalette::resolve(live_tokens_untracked(base_tokens).get_mode());
                    prev_vp_enter.set(vp_sig.get_untracked());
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
                                tree.replace_children(fs_portal, &[modal_panel]);
                                if let Some(item_count_next) = tree.get_node_mut(fs_portal) {
                                    let element_style: &mut Style = item_count_next.get_mut_style();
                                    element_style
                                        .get_mut_layout()
                                        .set_display(Display::Flex)
                                        .set_width(Length::Percent(100.0))
                                        .set_height(Length::Percent(100.0));
                                    element_style
                                        .get_mut_paint()
                                        .set_background(Some(live_eva.get_background()))
                                        .set_pointer_events(PointerEvents::Auto);
                                }
                                animate_fullscreen_portal_enter(tree, fs_portal);
                                let _: Vec<(EventHandler, Event)> =
                                    tree.update_focus(Some(fs_portal));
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
