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
    let cursor_icon: CursorIcon = if enabled {
        CursorIcon::Pointer
    } else {
        CursorIcon::NotAllowed
    };
    let _: &mut PaintStyle = row_st.get_mut_paint().set_cursor(cursor_icon);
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
    let scene_open: WeakSceneHandle = scene.downgrade();
    let vp_sig: Signal<Size> = ctx.get_viewport_size();
    let safe_sig: Signal<SafeAreaInsets> = ctx.get_safe_area();
    let platform: PlatformKind = ctx.get_platform();
    ctx.on_context_menu(input_node, move |ev: &Event| {
        let EventKind::ContextMenu(click_pt) = ev.get_kind() else {
            return;
        };
        let Some(strong_scene) = scene_open.upgrade() else {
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
        let close_scene: WeakSceneHandle = scene_open.clone();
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
        let vp: Size = vp_sig.get_untracked();
        let safe: SafeAreaInsets = safe_sig.get_untracked();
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
        let scene_cut: WeakSceneHandle = scene_open.clone();
        let close_cut: Rc<dyn Fn()> = Rc::clone(&close_menu);
        let on_cut: EventHandler = Rc::new(RefCell::new(move |_: &Event| {
            let (cut_opt, callbacks): (Option<String>, Vec<(EventHandler, Event)>) = scene_cut
                .with_write(
                    |tree: &mut SceneTree| {
                        let mut cut_str: Option<String> = None;
                        let mut out_cbs: Vec<(EventHandler, Event)> = Vec::new();
                        let mut dirty: bool = false;
                        if let Some(node) = tree.get_node_mut(input_node)
                            && let NodeKind::Input(state) = node.get_mut_kind()
                        {
                            if !state.get_preedit().is_empty() {
                                let _: &mut InputNodeState = state.set_preedit(String::new());
                                dirty = true;
                            }
                            if let Some(removed) = state.cut_selected() {
                                let updated: String = state.get_value().clone();
                                cut_str = Some(removed);
                                dirty = true;
                                if let Some(handler) = node
                                    .get_handlers()
                                    .handler_for(&EventKind::Change(String::new()))
                                {
                                    out_cbs.push((
                                        handler,
                                        Event::new(input_node, EventKind::Change(updated)),
                                    ));
                                }
                            }
                        }
                        if dirty {
                            let dirty_mask: u16 = DIRTY_LAYOUT + DIRTY_PAINT + DIRTY_TEXT;
                            tree.mark_dirty(input_node, dirty_mask);
                            tree.set_caret_visible(true);
                            out_cbs.extend(tree.update_focus(Some(input_node)));
                        }
                        (cut_str, out_cbs)
                    },
                    (None, Vec::new()),
                );
            if let Some(removed) = cut_opt {
                let _: bool = SystemCapabilities::write_clipboard(removed.as_str());
            }
            for (handler, ev_out) in callbacks.into_iter() {
                if let Ok(mut func) = handler.try_borrow_mut() {
                    func(&ev_out);
                }
            }
            Context::notify_frame_needed();
            close_cut();
        }));
        let scene_copy: WeakSceneHandle = scene_open.clone();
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
        let scene_paste: WeakSceneHandle = scene_open.clone();
        let close_paste: Rc<dyn Fn()> = Rc::clone(&close_menu);
        let on_paste: EventHandler = Rc::new(RefCell::new(move |_: &Event| {
            close_paste();
            let scene_apply: WeakSceneHandle = scene_paste.clone();
            SystemCapabilities::request_clipboard(Rc::new(move |clip_opt: Option<String>| {
                let Some(raw_clip) = clip_opt else {
                    return;
                };
                if raw_clip.is_empty() {
                    return;
                }
                let callbacks: Vec<(EventHandler, Event)> = scene_apply.with_write(
                    |tree: &mut SceneTree| {
                        let mut out_cbs: Vec<(EventHandler, Event)> = Vec::new();
                        let mut did_change: bool = false;
                        if let Some(node) = tree.get_node_mut(input_node)
                            && let NodeKind::Input(state) = node.get_mut_kind()
                            && !state.get_disabled()
                        {
                            let sanitized: String =
                                sanitize_input_paste_text(raw_clip.as_str(), state.get_multiline());
                            if !sanitized.is_empty() {
                                let _: &mut InputNodeState = state.set_preedit(String::new());
                                state.insert_str(sanitized.as_str());
                                let updated: String = state.get_value().clone();
                                did_change = true;
                                if let Some(handler) = node
                                    .get_handlers()
                                    .handler_for(&EventKind::Change(String::new()))
                                {
                                    out_cbs.push((
                                        handler,
                                        Event::new(input_node, EventKind::Change(updated)),
                                    ));
                                }
                            } else if !state.get_preedit().is_empty() {
                                let _: &mut InputNodeState = state.set_preedit(String::new());
                                did_change = true;
                            }
                        }
                        if did_change {
                            let dirty_mask: u16 = DIRTY_LAYOUT + DIRTY_PAINT + DIRTY_TEXT;
                            tree.mark_dirty(input_node, dirty_mask);
                            tree.set_caret_visible(true);
                            out_cbs.extend(tree.update_focus(Some(input_node)));
                        }
                        out_cbs
                    },
                    Vec::new(),
                );
                for (handler, ev_out) in callbacks.into_iter() {
                    if let Ok(mut func) = handler.try_borrow_mut() {
                        func(&ev_out);
                    }
                }
                Context::notify_frame_needed();
            }));
        }));
        let scene_sel_all: WeakSceneHandle = scene_open.clone();
        let close_sel_all: Rc<dyn Fn()> = Rc::clone(&close_menu);
        let on_select_all: EventHandler = Rc::new(RefCell::new(move |_: &Event| {
            let focus_cbs: Vec<(EventHandler, Event)> = scene_sel_all.with_write(
                |tree: &mut SceneTree| {
                    let out_cbs: Vec<(EventHandler, Event)> = tree.update_focus(Some(input_node));
                    tree.clear_text_selection();
                    tree.set_caret_visible(true);
                    if let Some(node) = tree.get_node_mut(input_node)
                        && let NodeKind::Input(state) = node.get_mut_kind()
                    {
                        let _: bool = state.select_all();
                        tree.mark_dirty(input_node, DIRTY_PAINT | DIRTY_TEXT);
                    }
                    out_cbs
                },
                Vec::new(),
            );
            for (handler, ev_out) in focus_cbs.into_iter() {
                if let Ok(mut func) = handler.try_borrow_mut() {
                    func(&ev_out);
                }
            }
            Context::notify_frame_needed();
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
        let ctx_open: Context = Context::new(strong_scene, platform);
        let is_macos: bool = platform == PlatformKind::MacOs;
        let menu_content: NodeId = Context::with(ctx_open.clone(), || {
            let cut_row: NodeId = build_input_ctx_menu_row(
                INPUT_CTX_LABEL_CUT,
                if is_macos {
                    INPUT_CTX_SHORTCUT_MAC_CUT
                } else {
                    INPUT_CTX_SHORTCUT_CUT
                },
                can_cut,
                live_tok,
                on_cut,
            );
            let copy_row: NodeId = build_input_ctx_menu_row(
                INPUT_CTX_LABEL_COPY,
                if is_macos {
                    INPUT_CTX_SHORTCUT_MAC_COPY
                } else {
                    INPUT_CTX_SHORTCUT_COPY
                },
                can_copy,
                live_tok,
                on_copy,
            );
            let paste_row: NodeId = build_input_ctx_menu_row(
                INPUT_CTX_LABEL_PASTE,
                if is_macos {
                    INPUT_CTX_SHORTCUT_MAC_PASTE
                } else {
                    INPUT_CTX_SHORTCUT_PASTE
                },
                can_paste,
                live_tok,
                on_paste,
            );
            let select_all_row: NodeId = build_input_ctx_menu_row(
                INPUT_CTX_LABEL_SELECT_ALL,
                if is_macos {
                    INPUT_CTX_SHORTCUT_MAC_SELECT_ALL
                } else {
                    INPUT_CTX_SHORTCUT_SELECT_ALL
                },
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

/// Collects an optional primary trailing node followed by ordered extra trailing action nodes.
///
/// # Arguments
///
/// - `Option<NodeId>` - Optional primary trailing action node mounted first.
/// - `&[NodeId]` - Ordered trailing action nodes appended after the primary node.
///
/// # Returns
///
/// - `Vec<NodeId>` - Combined ordered list of trailing action nodes.
#[must_use]
pub(crate) fn collect_trailing_action_nodes(
    primary: Option<NodeId>,
    extra: &[NodeId],
) -> Vec<NodeId> {
    let cap: usize = extra.len() + usize::from(primary.is_some());
    let mut nodes: Vec<NodeId> = Vec::with_capacity(cap);
    if let Some(first_node) = primary {
        nodes.push(first_node);
    }
    nodes.extend_from_slice(extra);
    nodes
}

/// Computes the clamped inner height for controls placed inside an input trailing slot.
///
/// # Arguments
///
/// - `f32` - Effective outer control height in logical pixels.
///
/// # Returns
///
/// - `f32` - Maximum allowed trailing control height respecting `CONTROL_INSET` on top and bottom.
#[must_use]
pub(crate) fn trailing_slot_button_height(control_height: f32) -> f32 {
    (control_height - 2.0 * CONTROL_INSET).max(INPUT_TRAILING_MIN_BTN_HEIGHT)
}

/// Updates rectangular corner radii (and hover radii) of trailing action nodes concentrically on theme change.
///
/// # Arguments
///
/// - `&mut SceneTree` - Active mutable scene tree.
/// - `&[NodeId]` - Mounted trailing action node handles.
/// - `f32` - Outer input frame corner radius in logical pixels.
pub(crate) fn update_trailing_action_radii(
    tree: &mut SceneTree,
    trailing_ids: &[NodeId],
    outer_radius: f32,
) {
    let slot_radius: f32 = concentric_radius(outer_radius.max(0.0), CONTROL_INSET);
    for &action_id in trailing_ids {
        if let Some(action_node) = tree.get_node_mut(action_id) {
            let mut changed: bool = false;
            let paint: &mut PaintStyle = action_node.get_mut_style().get_mut_paint();
            let cur_r: f32 = paint.get_radius().get_top_left();
            if (0.01..RADIUS_PILL * 0.5).contains(&cur_r) && (cur_r - slot_radius).abs() > 0.01 {
                let _: &mut PaintStyle = paint.set_radius(CornerRadius::all(slot_radius));
                changed = true;
            }
            if let Some(hov) = action_node.get_mut_hover_style().as_mut() {
                let hov_r: f32 = hov.get_radius().get_top_left();
                if (0.01..RADIUS_PILL * 0.5).contains(&hov_r) && (hov_r - slot_radius).abs() > 0.01
                {
                    let _: &mut PaintStyle = hov.set_radius(CornerRadius::all(slot_radius));
                    changed = true;
                }
            }
            if changed {
                tree.mark_dirty(action_id, DIRTY_PAINT);
            }
        }
    }
}

/// Normalizes a mounted trailing action node so it stays inline, never crushes the input, and uses concentric radii.
///
/// # Arguments
///
/// - `&mut SceneTree` - Active mutable scene tree.
/// - `NodeId` - Trailing action node handle to normalize.
/// - `f32` - Maximum inner button height in logical pixels.
/// - `f32` - Concentric rectangular corner radius in logical pixels.
pub(crate) fn normalize_trailing_action_node(
    tree: &mut SceneTree,
    action_id: NodeId,
    inner_btn_h: f32,
    slot_radius: f32,
) {
    if let Some(action_node) = tree.get_node_mut(action_id) {
        let lay: &mut LayoutStyle = action_node.get_mut_style().get_mut_layout();
        let was_fill: bool = lay.get_flex_grow() > 0.0;
        let orig_w: Length = lay.get_width();
        let orig_h: Length = lay.get_height();
        let was_square_icon: bool = matches!(
            (orig_w, orig_h),
            (Length::Number(w), Length::Number(h)) if (w - h).abs() <= 0.5 && w > inner_btn_h
        );
        let _: &mut LayoutStyle = lay
            .set_flex_grow(0.0)
            .set_flex_shrink(0.0)
            .set_flex_basis(Length::Auto)
            .set_max_height(Length::Number(inner_btn_h));
        if matches!(orig_w, Length::Percent(pct) if pct > 0.0) {
            let _: &mut LayoutStyle = lay.set_width(Length::Auto);
        }
        if was_fill {
            let _: &mut LayoutStyle = lay.set_min_width(Length::Auto);
        }
        if let Length::Number(explicit_h) = orig_h {
            let _: &mut LayoutStyle = lay.set_height(Length::Number(explicit_h.min(inner_btn_h)));
        }
        if let Length::Number(explicit_min_h) = lay.get_min_height() {
            let _: &mut LayoutStyle =
                lay.set_min_height(Length::Number(explicit_min_h.min(inner_btn_h)));
        }
        if was_square_icon {
            let _: &mut LayoutStyle = lay
                .set_width(Length::Number(inner_btn_h))
                .set_max_width(Length::Number(inner_btn_h));
        }
        let paint: &mut PaintStyle = action_node.get_mut_style().get_mut_paint();
        let cur_r: f32 = paint.get_radius().get_top_left();
        if (0.01..RADIUS_PILL * 0.5).contains(&cur_r) {
            let _: &mut PaintStyle = paint.set_radius(CornerRadius::all(slot_radius));
        }
        if let Some(hov) = action_node.get_mut_hover_style().as_mut() {
            let hov_r: f32 = hov.get_radius().get_top_left();
            if (0.01..RADIUS_PILL * 0.5).contains(&hov_r) {
                let _: &mut PaintStyle = hov.set_radius(CornerRadius::all(slot_radius));
            }
        }
        tree.mark_dirty(action_id, DIRTY_LAYOUT | DIRTY_PAINT);
    }
}

/// Mounts a non-wrapping inline trailing action slot row containing normalized action nodes.
///
/// # Arguments
///
/// - `&Context` - Active framework build context.
/// - `&[NodeId]` - Ordered trailing action nodes to normalize and append.
/// - `f32` - Maximum inner button height in logical pixels.
/// - `f32` - Outer input frame corner radius in logical pixels.
/// - `AlignItems` - Cross-axis alignment inside the slot (`Center` for single-line, `End` for multiline).
/// - `Edges` - Slot padding preserving `CONTROL_INSET` on the right edge.
///
/// # Returns
///
/// - `NodeId` - Mounted trailing slot row node handle.
#[must_use]
pub(crate) fn mount_input_trailing_slot(
    ctx: &Context,
    trailing_nodes: &[NodeId],
    inner_btn_h: f32,
    outer_radius: f32,
    align_items: AlignItems,
    padding: Edges,
) -> NodeId {
    let slot_radius: f32 = concentric_radius(outer_radius.max(0.0), CONTROL_INSET);
    let slot_style: Style = style! {
        Height::Size(Length::Percent(100.0))
        Flex::Direction(FlexDirection::Row)
        Flex::Wrap(FlexWrap::NoWrap)
        Flex::AlignItems(align_items)
        Flex::Shrink(FlexFactor::None)
        Space::Gap(Length::Number(CONTROL_INSET))
        Space::Padding(padding)
        Interact::StopEvent(Toggle::On)
    };
    let slot_node: NodeId = view! {
        row {
            style: slot_style
        }
    };
    let nodes_to_mount: Vec<NodeId> = trailing_nodes.to_vec();
    ctx.get_scene().mutate(move |tree: &mut SceneTree| {
        for action_id in nodes_to_mount {
            normalize_trailing_action_node(tree, action_id, inner_btn_h, slot_radius);
            tree.append_child(slot_node, action_id);
        }
    });
    slot_node
}

/// Mounts a non-wrapping inline leading slot row containing normalized icon or control nodes placed before the editable input area.
///
/// # Arguments
///
/// - `&Context` - Active framework build context.
/// - `&[NodeId]` - Ordered leading slot nodes to normalize and append.
/// - `f32` - Maximum inner control height in logical pixels.
/// - `f32` - Outer input frame corner radius in logical pixels.
/// - `Edges` - Slot padding preserving outer horizontal inset on the leading edge.
/// - `NodeId` - Underlying editable input node focused when clicking non-interactive leading slot area.
/// - `bool` - Whether the input is disabled.
///
/// # Returns
///
/// - `NodeId` - Mounted leading slot row node handle.
#[must_use]
pub(crate) fn mount_input_leading_slot(
    ctx: &Context,
    leading_nodes: &[NodeId],
    inner_btn_h: f32,
    outer_radius: f32,
    padding: Edges,
    focus_target: NodeId,
    disabled: bool,
) -> NodeId {
    let slot_radius: f32 = concentric_radius(outer_radius.max(0.0), CONTROL_INSET);
    let mut slot_style: Style = style! {
        Height::Size(Length::Percent(100.0))
        Flex::Direction(FlexDirection::Row)
        Flex::Wrap(FlexWrap::NoWrap)
        Flex::AlignItems(AlignItems::Center)
        Flex::Shrink(FlexFactor::None)
        Space::Gap(Length::Number(CONTROL_INSET))
        Space::Padding(padding)
    };
    if !disabled {
        let _: &mut PaintStyle = slot_style.get_mut_paint().set_cursor(CursorIcon::Text);
    }
    let slot_node: NodeId = view! {
        row {
            style: slot_style
            focusable: false
        }
    };
    let nodes_to_mount: Vec<NodeId> = leading_nodes.to_vec();
    let focus_handler: Option<EventHandler> = if disabled {
        None
    } else {
        let scene_weak: WeakSceneHandle = ctx.get_scene().downgrade();
        Some(Rc::new(RefCell::new(move |ui_event: &Event| {
            let target_id: NodeId = ui_event.get_target();
            let ev_kind: &EventKind = ui_event.get_kind();
            let focused: Option<Vec<(EventHandler, Event)>> = scene_weak.with_write(
                |tree: &mut SceneTree| {
                    let mut cursor: Option<NodeId> = Some(target_id);
                    while let Some(cur_id) = cursor {
                        if cur_id == slot_node {
                            break;
                        }
                        let Some(cur_node) = tree.get_node(cur_id) else {
                            break;
                        };
                        if cur_node.get_handlers().has_handler_for(ev_kind) {
                            return None;
                        }
                        cursor = cur_node.parent_id();
                    }
                    let out_cbs: Vec<(EventHandler, Event)> = tree.update_focus(Some(focus_target));
                    tree.set_caret_visible(true);
                    tree.mark_dirty(focus_target, DIRTY_PAINT);
                    Some(out_cbs)
                },
                None,
            );
            if let Some(focus_cbs) = focused {
                for (handler, ev_out) in focus_cbs.into_iter() {
                    if let Ok(mut func) = handler.try_borrow_mut() {
                        func(&ev_out);
                    }
                }
                Context::notify_frame_needed();
            }
        })))
    };
    ctx.get_scene().mutate(move |tree: &mut SceneTree| {
        if let Some(handler) = focus_handler
            && let Some(slot_mut) = tree.get_node_mut(slot_node)
        {
            let _: &mut EventHandlers = slot_mut.get_mut_handlers().set_on_click(Some(handler));
        }
        for action_id in nodes_to_mount {
            normalize_trailing_action_node(tree, action_id, inner_btn_h, slot_radius);
            tree.append_child(slot_node, action_id);
        }
    });
    slot_node
}

/// Mounts the shared single-row toggle shell, reactive theme/checked effect, hover style, and accessibility bindings for `EuvSwitch` and `EuvCheckbox`.
///
/// # Arguments
///
/// - `Signal<bool>` - Reactive checked state signal.
/// - `String` - Visible and accessible label text.
/// - `(bool, ThemeTokens, A11yRole)` - Tuple of `(disabled, base_tokens, a11y_role)` configuring interactivity, live theme fallback, and accessibility role (`Switch` or `Checkbox`).
/// - `(NodeId, NodeId)` - Pair of `(indicator_container, inner_mark)` mounted nodes placed before the label.
/// - `(Option<Style>, Option<Style>)` - Optional `(root_override, label_override)` styles preserved across theme updates.
/// - `UpdateFn` - Callback updating indicator-specific paint/layout whenever `checked` or the live theme changes.
///
/// # Returns
///
/// - `NodeId` - Mounted root toggle row node handle.
#[must_use]
pub(crate) fn mount_toggle_control_row<UpdateFn>(
    checked: Signal<bool>,
    label_owned: String,
    control_meta: (bool, ThemeTokens, A11yRole),
    indicator_nodes: (NodeId, NodeId),
    style_overrides: (Option<Style>, Option<Style>),
    on_update: UpdateFn,
) -> NodeId
where
    UpdateFn: Fn(&mut SceneTree, bool, bool, ThemeTokens) + 'static,
{
    let (disabled, base_tokens, role): (bool, ThemeTokens, A11yRole) = control_meta;
    let (indicator, inner_mark): (NodeId, NodeId) = indicator_nodes;
    let (root_ov, label_ov): (Option<Style>, Option<Style>) = style_overrides;
    let ctx: Context = Context::current();
    let init_tok: ThemeTokens = live_tokens_untracked(base_tokens);
    let theme_palette: ThemePalette = init_tok.get_palette();
    let theme_geometry: ThemeGeometry = init_tok.get_geometry();
    let init_on: bool = checked.get_untracked();
    let a11y_label: String = label_owned.clone();
    let has_label: bool = !label_owned.trim().is_empty();
    let mut label_node: NodeId = NodeId::default();
    let on_toggle = move |_: &Event| {
        if disabled {
            return;
        }
        let _: bool = checked.set(!checked.get_untracked());
    };
    let row_style: Style = style! {
        Flex::Wrap(FlexWrap::NoWrap)
        Flex::AlignItems(AlignItems::Center)
        Flex::Shrink(FlexFactor::One)
        Width::Min(Length::Number(0.0))
        Width::Max(Length::Percent(100.0))
        Layout::Overflow(Overflow::Hidden)
        Space::Padding(if has_label {
            Edges::symmetric(SPACE_XS, SPACE_SM)
            } else {
                Edges::all(SPACE_XS)
        })
        Paint::Radius(Length::Number(theme_geometry.get_radius_sm()))
        if has_label { Space::Gap(Length::Number(SPACE_SM)) } else { Space::Gap(Length::Number(0.0)) }
        if disabled { Paint::Opacity(Opacity::Number(TOGGLE_DISABLED_OPACITY)) } else { Paint::Opacity(Opacity::Opaque) }
        Interact::Cursor(if disabled { CursorIcon::NotAllowed } else { CursorIcon::Pointer })
    }
    .with_overrides(root_ov);
    let label_style: Style = style! {
        Layout::Display(if has_label { Display::Flex } else { Display::None })
        Flex::Shrink(FlexFactor::One)
        Width::Min(Length::Number(0.0))
        Text::Size(Length::Number(13.5))
        Text::Weight(FontWeight::Medium)
        Text::Color(theme_palette.get_foreground())
    }
    .with_overrides(label_ov);
    let row: NodeId = view! {
        row {
            style: row_style
            on_click: on_toggle
            { indicator }
            text {
                node_ref: label_node
                style: label_style
                { label_owned }
            }
        }
    };
    let handle: SceneHandle = ctx.get_scene().clone();
    let prev_state: Cell<(bool, ThemeKey)> = Cell::new((init_on, init_tok.key()));
    let a11y_fallback: Rc<str> = Rc::from(a11y_label.as_str());
    let update_cb: Rc<UpdateFn> = Rc::new(on_update);
    let (scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
        Effect::new(move || {
            let is_on: bool = checked.get();
            let tok: ThemeTokens = use_live_tokens(base_tokens);
            let (prev_on, prev_key): (bool, ThemeKey) = prev_state.replace((is_on, tok.key()));
            if prev_on == is_on && prev_key == tok.key() {
                return;
            }
            let live_p: ThemePalette = tok.get_palette();
            let theme_changed: bool = prev_key != tok.key();
            let fallback_label: Rc<str> = Rc::clone(&a11y_fallback);
            let updater: Rc<UpdateFn> = Rc::clone(&update_cb);
            handle.mutate(move |tree: &mut SceneTree| {
                updater(tree, is_on, prev_on, tok);
                if theme_changed && let Some(lbl_node) = tree.get_node_mut(label_node) {
                    let _: &mut TextStyle = lbl_node
                        .get_mut_style()
                        .get_mut_text()
                        .set_color(live_p.get_foreground());
                    EuvPartStyles::reapply_text_overrides(
                        lbl_node.get_mut_style().get_mut_text(),
                        label_ov,
                    );
                    tree.mark_dirty(label_node, DIRTY_PAINT);
                }
                if let Some(row_node) = tree.get_node_mut(row) {
                    if theme_changed && !disabled {
                        let hover_bg: Color = live_p
                            .interaction_colors(InteractionRole::GhostSurface, false, true, false)
                            .get_bg();
                        let mut hover_paint: PaintStyle = row_node.style_ref().get_paint();
                        let _: &mut PaintStyle = hover_paint.set_background(Some(hover_bg));
                        EuvPartStyles::reapply_paint_overrides(&mut hover_paint, root_ov);
                        let _: &mut SceneNode = row_node.set_hover_style(Some(hover_paint));
                    }
                    if let Some(a11y) = row_node.get_mut_a11y().as_mut() {
                        let _: &mut A11yProps =
                            a11y.set_checked(Some(is_on)).set_disabled(disabled);
                    } else {
                        let mut a11y: A11yProps = A11yProps::new(role, fallback_label.to_string());
                        let _: &mut A11yProps =
                            a11y.set_checked(Some(is_on)).set_disabled(disabled);
                        let _: &mut SceneNode = row_node.set_a11y(Some(a11y));
                    }
                }
            });
        })
    });
    let init_hover_bg: Color = theme_palette
        .interaction_colors(InteractionRole::GhostSurface, false, true, false)
        .get_bg();
    ctx.get_scene().mutate(move |tree: &mut SceneTree| {
        if let Some(row_node) = tree.get_node_mut(row) {
            let mut a11y: A11yProps = A11yProps::new(role, a11y_label);
            let _: &mut A11yProps = a11y.set_checked(Some(init_on)).set_disabled(disabled);
            let _: &mut SceneNode = row_node.set_a11y(Some(a11y));
            if !disabled {
                let mut hover_paint: PaintStyle = row_node.style_ref().get_paint();
                let _: &mut PaintStyle = hover_paint.set_background(Some(init_hover_bg));
                let _: &mut SceneNode = row_node.set_hover_style(Some(hover_paint));
            }
        }
        mark_theme_owned(tree, &[row, indicator, inner_mark, label_node]);
        tree.attach_scope(indicator, scope);
    });
    row
}
