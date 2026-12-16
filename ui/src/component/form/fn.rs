use super::*;

/// Paints a crisp GPU-vector Eye (`revealed == false`) or Eye-Off (`revealed == true`) icon inside `bounds`.
///
/// # Arguments
///
/// - `Rect` - Target logical bounds of the icon canvas.
/// - `&mut DisplayList` - Active frame display list receiving vector strokes and pupil circle.
/// - `Color` - Foreground stroke color matching active input palette.
/// - `bool` - When `true`, draws a diagonal slash indicating plaintext is visible and clicking will hide it.
pub(crate) fn paint_password_eye_icon(
    bounds: Rect,
    display_list: &mut DisplayList,
    stroke: Color,
    revealed: bool,
) {
    let cx: f32 = bounds.get_x() + bounds.get_width() * 0.5;
    let cy: f32 = bounds.get_y() + bounds.get_height() * 0.5;
    let rx: f32 = (bounds.get_width() * 0.42).max(4.0);
    let ry: f32 = (bounds.get_height() * 0.25).max(2.5);
    let stroke_w: f32 = 1.5;
    let left_pt: Point = Point::new(cx - rx, cy);
    let top_l: Point = Point::new(cx - rx * 0.45, cy - ry);
    let top_r: Point = Point::new(cx + rx * 0.45, cy - ry);
    let right_pt: Point = Point::new(cx + rx, cy);
    let bot_r: Point = Point::new(cx + rx * 0.45, cy + ry);
    let bot_l: Point = Point::new(cx - rx * 0.45, cy + ry);
    let outline_segs: [(Point, Point); 6] = [
        (left_pt, top_l),
        (top_l, top_r),
        (top_r, right_pt),
        (right_pt, bot_r),
        (bot_r, bot_l),
        (bot_l, left_pt),
    ];
    for (from, to) in outline_segs {
        display_list.push(DrawCommand::Line {
            from,
            to,
            width: stroke_w,
            color: stroke,
        });
    }
    let pupil_r: f32 = (ry * 0.55).clamp(1.6, 2.4);
    display_list.push(DrawCommand::Circle {
        center: Point::new(cx, cy),
        radius: pupil_r,
        color: stroke,
    });
    if revealed {
        let slash_dx: f32 = rx * 0.85;
        let slash_dy: f32 = ry * 1.35;
        display_list.push(DrawCommand::Line {
            from: Point::new(cx - slash_dx, cy + slash_dy),
            to: Point::new(cx + slash_dx, cy - slash_dy),
            width: stroke_w + 0.15,
            color: stroke,
        });
    }
}

/// Sanitizes pasted UTF-8 text according to whether the target input supports multiple lines.
///
/// # Arguments
///
/// - `&str` - Raw UTF-8 clipboard string.
/// - `bool` - `true` for multiline inputs (`EuvTextarea` / composers); `false` for single-line inputs.
///
/// # Returns
///
/// - `String` - Sanitized UTF-8 string safe for insertion into `InputNodeState`.
#[must_use]
fn sanitize_input_paste_text(raw: &str, allow_newline: bool) -> String {
    let normalized: String = raw.replace("\r\n", "\n").replace('\r', "\n");
    let mut sanitized: String = String::with_capacity(normalized.len());
    for ch in normalized.chars() {
        if ('\u{F700}'..='\u{F8FF}').contains(&ch) {
            continue;
        }
        if ch == '\n' {
            if allow_newline {
                sanitized.push('\n');
            } else {
                sanitized.push(' ');
            }
        } else if !ch.is_control() {
            sanitized.push(ch);
        }
    }
    sanitized
}

/// Builds one interactive or disabled row inside the floating input right-click context menu.
///
/// # Arguments
///
/// - `&'static str` - Visible action label (also used as accessibility label).
/// - `&'static str` - Keyboard shortcut hint displayed on the right.
/// - `bool` - Whether this action is currently enabled.
/// - `ThemeTokens` - Live resolved theme tokens.
/// - `EventHandler` - Click callback invoked when the row is activated while enabled.
///
/// # Returns
///
/// - `NodeId` - Mounted context menu row handle.
fn build_input_ctx_menu_row(
    label: &'static str,
    shortcut: &'static str,
    enabled: bool,
    tokens: ThemeTokens,
    on_click_cb: EventHandler,
) -> NodeId {
    let palette: ThemePalette = tokens.get_palette();
    let geometry: ThemeGeometry = tokens.get_geometry();
    let card_surface: SurfaceColors = palette.surface(SurfaceRole::Card);
    let hover_bg: Color = palette
        .interaction_colors(InteractionRole::GhostSurface, false, true, false)
        .get_bg();
    let fg_color: Color = if enabled {
        card_surface.get_fg()
    } else {
        card_surface.get_fg().multiply_alpha(0.42)
    };
    let hint_color: Color =
        palette
            .get_muted_foreground()
            .multiply_alpha(if enabled { 0.85 } else { 0.4 });
    let mut row_st: Style = style! {
        Width::Size(Length::Percent(100.0))
        Height::Size(Length::Number(INPUT_CTX_MENU_ITEM_HEIGHT))
        Flex::Direction(FlexDirection::Row)
        Flex::AlignItems(AlignItems::Center)
        Flex::JustifyContent(JustifyContent::SpaceBetween)
        Space::Padding(Edges::symmetric(0.0, SPACE_SM))
        Paint::Radius(Length::Number(geometry.get_radius_sm()))
        Paint::Background(COLOR_TRANSPARENT)
        Interact::StopEvent(Toggle::On)
    };
    if enabled {
        row_st.get_mut_paint().set_cursor(CursorIcon::Pointer);
    }
    let lbl_st: Style = style! {
        Text::Size(Length::Number(13.0))
        Text::Weight(FontWeight::Normal)
        Text::Color(fg_color)
    };
    let key_st: Style = style! {
        Text::Size(Length::Number(11.5))
        Text::Weight(FontWeight::Normal)
        Text::Color(hint_color)
    };
    let row_node: NodeId = view! {
        row {
            style: row_st
            role: A11yRole::MenuItem
            a11y_label: label.to_string()
            a11y_disabled: !enabled
            focusable: false
            text {
                style: lbl_st
                { label.to_string() }
            }
            text {
                style: key_st
                { shortcut.to_string() }
            }
        }
    };
    let ctx: Context = Context::current();
    ctx.get_scene().with_write(
        |tree: &mut SceneTree| {
            if let Some(node) = tree.get_node_mut(row_node)
                && enabled
            {
                let mut hov_paint: PaintStyle = row_st.get_paint();
                let _: &mut PaintStyle = hov_paint.set_background(Some(hover_bg));
                let _: &mut SceneNode = node.set_hover_style(Some(hov_paint));
                node.get_mut_handlers().set_on_click(Some(on_click_cb));
            }
        },
        (),
    );
    row_node
}

/// Attaches a native-grade right-click context menu (`Cut`, `Copy`, `Paste`, `Select All`) onto a `NodeKind::Input` scene node.
///
/// # Arguments
///
/// - `NodeId` - Target `NodeKind::Input` scene node handle.
/// - `ThemeTokens` - Fallback theme tokens resolved live when the menu opens.
pub(crate) fn attach_input_context_menu(input_node: NodeId, tokens: ThemeTokens) {
    let mut ctx: Context = Context::current();
    let scene: SceneHandle = ctx.get_scene().clone();
    let active_portal_slot: Rc<Cell<Option<(NodeId, NodeId)>>> = Rc::new(Cell::new(None));
    let overlay_id_slot: Rc<Cell<u64>> = Rc::new(Cell::new(0));
    let scene_open: SceneHandle = scene.clone();
    let ctx_open: Context = ctx.clone();
    ctx.on_context_menu(input_node, move |ev: &Event| {
        let EventKind::ContextMenu(click_pt) = ev.get_kind() else {
            return;
        };
        let state_snap: Option<(bool, bool, bool, bool, NodeId)> = scene_open.with_read(
            |tree: &SceneTree| {
                let root_id: NodeId = tree.get_root();
                if root_id == NodeId::default() {
                    return None;
                }
                let node: &SceneNode = tree.get_node(input_node)?;
                let NodeKind::Input(state) = node.get_kind() else {
                    return None;
                };
                Some((
                    state.get_disabled(),
                    state.get_password(),
                    state.selection_byte_range().is_some(),
                    !state.get_value().is_empty(),
                    root_id,
                ))
            },
            None,
        );
        let Some((disabled, password, has_sel, has_val, root_id)) = state_snap else {
            return;
        };
        if disabled && !has_val {
            return;
        }
        if let Some((prev_root, prev_portal)) = active_portal_slot.take() {
            scene_open.remove_and_dispose_child(prev_root, prev_portal);
        }
        let prev_overlay_id: u64 = overlay_id_slot.replace(0);
        EuvOverlayStack::remove(prev_overlay_id);
        let mut portal_st: Style = Style::default();
        portal_st
            .get_mut_layout()
            .set_position(Position::Fixed)
            .set_left(Some(0.0))
            .set_top(Some(0.0))
            .set_width(Length::Percent(100.0))
            .set_height(Length::Percent(100.0))
            .set_display(Display::Flex)
            .set_z_index(1200);
        portal_st
            .get_mut_paint()
            .set_stop_event_propagation(true)
            .set_stop_scroll_propagation(true);
        let portal_id: NodeId = scene_open.with_write(
            |tree: &mut SceneTree| {
                let pid: NodeId = tree.create_portal(portal_st);
                tree.append_child(root_id, pid);
                pid
            },
            NodeId::default(),
        );
        if portal_id == NodeId::default() {
            return;
        }
        active_portal_slot.set(Some((root_id, portal_id)));
        let close_scene: SceneHandle = scene_open.clone();
        let close_portal_slot: Rc<Cell<Option<(NodeId, NodeId)>>> = Rc::clone(&active_portal_slot);
        let close_overlay_slot: Rc<Cell<u64>> = Rc::clone(&overlay_id_slot);
        let close_menu: Rc<dyn Fn()> = Rc::new(move || {
            if let Some((r_id, p_id)) = close_portal_slot.take() {
                close_scene.remove_and_dispose_child(r_id, p_id);
                close_scene.with_write(
                    |tree: &mut SceneTree| {
                        let dirty_mask: u16 = DIRTY_LAYOUT + DIRTY_SUBTREE_LAYOUT + DIRTY_PAINT;
                        tree.mark_dirty(r_id, dirty_mask);
                    },
                    (),
                );
            }
            let active_id: u64 = close_overlay_slot.replace(0);
            EuvOverlayStack::remove(active_id);
        });
        let close_esc: Rc<dyn Fn()> = Rc::clone(&close_menu);
        let pushed_id: u64 = EuvOverlayStack::push(INPUT_CTX_MENU_OVERLAY_NAME, 1200, move || {
            close_esc();
        });
        overlay_id_slot.set(pushed_id);
        let live_tok: ThemeTokens = live_tokens_untracked(tokens);
        let palette: ThemePalette = live_tok.get_palette();
        let geometry: ThemeGeometry = live_tok.get_geometry();
        let card_surface: SurfaceColors = palette.surface(SurfaceRole::Card);
        let vp: Size = ctx_open.get_viewport_size().get_untracked();
        let safe: SafeAreaInsets = ctx_open.get_safe_area().get_untracked();
        let vp_w: f32 = vp.get_width().max(320.0);
        let vp_h: f32 = vp.get_height().max(240.0);
        let min_x: f32 = safe.get_left() + INPUT_CTX_MENU_MARGIN;
        let min_y: f32 = safe.get_top() + INPUT_CTX_MENU_MARGIN;
        let max_x: f32 = (vp_w - safe.get_right() - INPUT_CTX_MENU_WIDTH - INPUT_CTX_MENU_MARGIN)
            .max(min_x);
        let max_y: f32 =
            (vp_h - safe.get_bottom() - INPUT_CTX_MENU_EST_HEIGHT - INPUT_CTX_MENU_MARGIN)
                .max(min_y);
        let menu_x: f32 = click_pt.get_x().clamp(min_x, max_x);
        let menu_y: f32 = click_pt.get_y().clamp(min_y, max_y);
        let can_cut: bool = !disabled && !password && has_sel;
        let can_copy: bool = !password && has_sel;
        let can_paste: bool = !disabled;
        let can_select_all: bool = has_val;
        let scene_cut: SceneHandle = scene_open.clone();
        let close_cut: Rc<dyn Fn()> = Rc::clone(&close_menu);
        let on_cut: EventHandler = Rc::new(RefCell::new(move |_: &Event| {
            let (cut_opt, change_cb): (Option<String>, Option<(EventHandler, Event)>) = scene_cut
                .with_write(
                    |tree: &mut SceneTree| {
                        let mut cut_str: Option<String> = None;
                        let mut cb: Option<(EventHandler, Event)> = None;
                        if let Some(node) = tree.get_node_mut(input_node)
                            && let NodeKind::Input(state) = node.get_mut_kind()
                            && let Some(removed) = state.cut_selected()
                        {
                            let updated: String = state.get_value().clone();
                            cut_str = Some(removed);
                            if let Some(handler) = node
                                .get_handlers()
                                .handler_for(&EventKind::Change(String::new()))
                            {
                                cb = Some((handler, Event::new(input_node, EventKind::Change(updated))));
                            }
                        }
                        if cut_str.is_some() {
                            let dirty_mask: u16 = DIRTY_LAYOUT + DIRTY_PAINT + DIRTY_TEXT;
                            tree.mark_dirty(input_node, dirty_mask);
                        }
                        (cut_str, cb)
                    },
                    (None, None),
                );
            if let Some(removed) = cut_opt {
                let _: bool = SystemCapabilities::write_clipboard(removed.as_str());
            }
            if let Some((handler, ev_out)) = change_cb
                && let Ok(mut func) = handler.try_borrow_mut()
            {
                func(&ev_out);
            }
            close_cut();
        }));
        let scene_copy: SceneHandle = scene_open.clone();
        let close_copy: Rc<dyn Fn()> = Rc::clone(&close_menu);
        let on_copy: EventHandler = Rc::new(RefCell::new(move |_: &Event| {
            let sel_opt: Option<String> = scene_copy.with_read(
                |tree: &SceneTree| {
                    let node: &SceneNode = tree.get_node(input_node)?;
                    let NodeKind::Input(state) = node.get_kind() else {
                        return None;
                    };
                    state.selected_text().map(str::to_string)
                },
                None,
            );
            if let Some(sel) = sel_opt {
                let _: bool = SystemCapabilities::write_clipboard(sel.as_str());
            }
            close_copy();
        }));
        let scene_paste: SceneHandle = scene_open.clone();
        let close_paste: Rc<dyn Fn()> = Rc::clone(&close_menu);
        let on_paste: EventHandler = Rc::new(RefCell::new(move |_: &Event| {
            close_paste();
            let scene_apply: SceneHandle = scene_paste.clone();
            SystemCapabilities::request_clipboard(Rc::new(move |clip_opt: Option<String>| {
                let Some(raw_clip) = clip_opt else {
                    return;
                };
                if raw_clip.is_empty() {
                    return;
                }
                let change_cb: Option<(EventHandler, Event)> = scene_apply.with_write(
                    |tree: &mut SceneTree| {
                        let mut cb: Option<(EventHandler, Event)> = None;
                        let mut did_change: bool = false;
                        if let Some(node) = tree.get_node_mut(input_node)
                            && let NodeKind::Input(state) = node.get_mut_kind()
                            && !state.get_disabled()
                        {
                            let sanitized: String =
                                sanitize_input_paste_text(raw_clip.as_str(), state.get_multiline());
                            if !sanitized.is_empty() {
                                state.insert_str(sanitized.as_str());
                                let updated: String = state.get_value().clone();
                                did_change = true;
                                if let Some(handler) = node
                                    .get_handlers()
                                    .handler_for(&EventKind::Change(String::new()))
                                {
                                    cb = Some((
                                        handler,
                                        Event::new(input_node, EventKind::Change(updated)),
                                    ));
                                }
                            }
                        }
                        if did_change {
                            let dirty_mask: u16 = DIRTY_LAYOUT + DIRTY_PAINT + DIRTY_TEXT;
                            tree.mark_dirty(input_node, dirty_mask);
                        }
                        cb
                    },
                    None,
                );
                if let Some((handler, ev_out)) = change_cb
                    && let Ok(mut func) = handler.try_borrow_mut()
                {
                    func(&ev_out);
                }
                Context::notify_frame_needed();
            }));
        }));
        let scene_sel_all: SceneHandle = scene_open.clone();
        let close_sel_all: Rc<dyn Fn()> = Rc::clone(&close_menu);
        let on_select_all: EventHandler = Rc::new(RefCell::new(move |_: &Event| {
            scene_sel_all.with_write(
                |tree: &mut SceneTree| {
                    let _: Vec<(EventHandler, Event)> = tree.update_focus(Some(input_node));
                    tree.clear_text_selection();
                    tree.set_caret_visible(true);
                    if let Some(node) = tree.get_node_mut(input_node)
                        && let NodeKind::Input(state) = node.get_mut_kind()
                    {
                        let _: bool = state.select_all();
                        tree.mark_dirty(input_node, DIRTY_PAINT | DIRTY_TEXT);
                    }
                },
                (),
            );
            close_sel_all();
        }));
        let close_backdrop: Rc<dyn Fn()> = Rc::clone(&close_menu);
        let on_backdrop_click = move |_: &Event| {
            close_backdrop();
        };
        let close_backdrop_ctx: Rc<dyn Fn()> = Rc::clone(&close_menu);
        let on_backdrop_ctx = move |_: &Event| {
            close_backdrop_ctx();
        };
        let backdrop_st: Style = style! {
            Width::Size(Length::Percent(100.0))
            Height::Size(Length::Percent(100.0))
            Paint::Background(COLOR_TRANSPARENT)
            Interact::StopEvent(Toggle::On)
        };
        let mut menu_card_st: Style = style! {
            Layout::Position(Position::Absolute)
            Width::Size(Length::Number(INPUT_CTX_MENU_WIDTH))
            Flex::Direction(FlexDirection::Column)
            Space::Padding(Edges::all(SPACE_XS))
            Space::Gap(Length::Number(2.0))
            Paint::Background(card_surface.get_bg())
            Paint::Border(Border::new(geometry.get_border_width().max(1.0), card_surface.get_border()))
            Paint::Radius(Length::Number(geometry.get_radius_md()))
            Paint::Shadow(geometry.get_shadow_lg())
            Interact::StopEvent(Toggle::On)
        };
        menu_card_st
            .get_mut_layout()
            .set_left(Some(menu_x))
            .set_top(Some(menu_y));
        let divider_st: Style = style! {
            Width::Size(Length::Percent(100.0))
            Height::Size(Length::Number(1.0))
            Space::Margin(Edges::symmetric(2.0, 0.0))
            Paint::Background(palette.get_border())
        };
        let menu_content: NodeId = Context::with(ctx_open.clone(), || {
            let cut_row: NodeId = build_input_ctx_menu_row(
                INPUT_CTX_LABEL_CUT,
                if cfg!(target_os = "macos") { "⌘X" } else { "Ctrl+X" },
                can_cut,
                live_tok,
                on_cut,
            );
            let copy_row: NodeId = build_input_ctx_menu_row(
                INPUT_CTX_LABEL_COPY,
                if cfg!(target_os = "macos") { "⌘C" } else { "Ctrl+C" },
                can_copy,
                live_tok,
                on_copy,
            );
            let paste_row: NodeId = build_input_ctx_menu_row(
                INPUT_CTX_LABEL_PASTE,
                if cfg!(target_os = "macos") { "⌘V" } else { "Ctrl+V" },
                can_paste,
                live_tok,
                on_paste,
            );
            let select_all_row: NodeId = build_input_ctx_menu_row(
                INPUT_CTX_LABEL_SELECT_ALL,
                if cfg!(target_os = "macos") { "⌘A" } else { "Ctrl+A" },
                can_select_all,
                live_tok,
                on_select_all,
            );
            view! {
                view {
                    style: backdrop_st
                    on_click: on_backdrop_click
                    column {
                        style: menu_card_st
                        role: A11yRole::Menu
                        a11y_label: INPUT_CTX_MENU_A11Y.to_string()
                        { cut_row }
                        { copy_row }
                        { paste_row }
                        view {
                            style: divider_st
                        }
                        { select_all_row }
                    }
                }
            }
        });
        let mut ctx_attach: Context = ctx_open.clone();
        ctx_attach.on_context_menu(menu_content, on_backdrop_ctx);
        let close_key: Rc<dyn Fn()> = Rc::clone(&close_menu);
        let on_menu_key = move |ui_event: &Event| {
            if matches!(
                ui_event.get_kind(),
                EventKind::KeyDown(KeyCode::Escape | KeyCode::Back, _)
            ) {
                close_key();
            }
        };
        ctx_attach.set_focusable(menu_content, true);
        ctx_attach.on_key(menu_content, on_menu_key);
        scene_open.with_write(
            |tree: &mut SceneTree| {
                tree.append_child(portal_id, menu_content);
                let _: Vec<(EventHandler, Event)> = tree.update_focus(Some(menu_content));
                let dirty_mask: u16 = DIRTY_LAYOUT + DIRTY_SUBTREE_LAYOUT + DIRTY_PAINT;
                tree.mark_dirty(root_id, dirty_mask);
                tree.mark_dirty(portal_id, dirty_mask);
            },
            (),
        );
    });
}
