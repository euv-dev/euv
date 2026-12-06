use super::*;

/// Projects a normalized 24x24 fullscreen icon coordinate into the centered inscribed square of `bounds`.
///
/// # Arguments
///
/// - `f32` - Inscribed square origin X coordinate.
/// - `f32` - Inscribed square origin Y coordinate.
/// - `f32` - Unit scale (`side / 24.0`).
/// - `f32` - Normalized X coordinate in `[0.0, 24.0]`.
/// - `f32` - Normalized Y coordinate in `[0.0, 24.0]`.
///
/// # Returns
///
/// - `Point` - Projected logical canvas point.
#[must_use]
fn fs_icon_pt(origin_x: f32, origin_y: f32, unit: f32, pos_x: f32, pos_y: f32) -> Point {
    Point::new(origin_x + pos_x * unit, origin_y + pos_y * unit)
}

/// Appends one stroked diagonal vector segment for a fullscreen icon.
///
/// # Arguments
///
/// - `&mut DisplayList` - Destination draw command buffer.
/// - `Point` - Segment start coordinate.
/// - `Point` - Segment end coordinate.
/// - `Color` - Stroke color.
/// - `f32` - Stroke width in logical pixels.
fn fs_icon_line(display_list: &mut DisplayList, from: Point, to: Point, color: Color, width: f32) {
    display_list.push(DrawCommand::Line {
        from,
        to,
        color,
        width,
    });
}

/// Appends a rounded axis-aligned bracket arm inside a fullscreen icon without overlapping round line caps.
///
/// # Arguments
///
/// - `&mut DisplayList` - Destination draw command buffer.
/// - `Rect` - Logical bar bounding box.
/// - `f32` - Uniform corner radius in logical pixels.
/// - `Color` - Fill color.
fn fs_icon_bar(display_list: &mut DisplayList, rect: Rect, radius: f32, color: Color) {
    display_list.push(DrawCommand::FillRoundedRect {
        rect,
        color,
        radius: CornerRadius::all(radius),
        border: Border::default(),
    });
}

/// Computes the centered inscribed 24x24 vector icon coordinate frame and stroke metrics for `bounds`.
///
/// # Arguments
///
/// - `Rect` - Target logical icon canvas bounds.
///
/// # Returns
///
/// - `(f32, f32, f32, f32, f32)` - Tuple `(origin_x, origin_y, unit, stroke_width, arm_radius)`.
#[must_use]
fn resolve_fs_icon_frame(bounds: Rect) -> (f32, f32, f32, f32, f32) {
    let width_val: f32 = bounds.get_width().max(FULLSCREEN_BTN_MIN_SIDE);
    let height_val: f32 = bounds.get_height().max(FULLSCREEN_BTN_MIN_SIDE);
    let side: f32 = width_val.min(height_val);
    let origin_x: f32 = bounds.get_x() + (width_val - side) * 0.5;
    let origin_y: f32 = bounds.get_y() + (height_val - side) * 0.5;
    let unit: f32 = side / FULLSCREEN_BTN_GRID_UNITS;
    let stroke_width: f32 = (side * FULLSCREEN_BTN_STROKE_RATIO)
        .clamp(FULLSCREEN_BTN_STROKE_MIN, FULLSCREEN_BTN_STROKE_MAX);
    let arm_radius: f32 =
        (stroke_width * FULLSCREEN_BTN_ARM_RADIUS_RATIO).max(FULLSCREEN_BTN_ARM_RADIUS_MIN);
    (origin_x, origin_y, unit, stroke_width, arm_radius)
}

/// Renders the canonical `EuvEChart` outward diagonal expand vector icon inside `bounds` with safe `[3.5..20.5]` inset margins.
///
/// # Arguments
///
/// - `Rect` - Target logical canvas bounding box.
/// - `&mut DisplayList` - Destination draw command list.
/// - `Color` - Foreground stroke and bracket fill color.
pub fn draw_fullscreen_expand_icon(bounds: Rect, display_list: &mut DisplayList, color: Color) {
    let (ox, oy, tex_u, stroke_width, arm_r): (f32, f32, f32, f32, f32) =
        resolve_fs_icon_frame(bounds);
    let tr_x1: f32 = ox + 19.8 * tex_u;
    let tr_y0: f32 = oy + 4.2 * tex_u;
    let arm_len: f32 = 5.8 * tex_u;
    fs_icon_bar(
        display_list,
        Rect::new(tr_x1 - arm_len, tr_y0, arm_len, stroke_width),
        arm_r,
        color,
    );
    fs_icon_bar(
        display_list,
        Rect::new(
            tr_x1 - stroke_width,
            tr_y0 + stroke_width * 0.5,
            stroke_width,
            (arm_len - stroke_width * 0.5).max(1.0),
        ),
        arm_r,
        color,
    );
    fs_icon_line(
        display_list,
        fs_icon_pt(ox, oy, tex_u, 13.8, 10.2),
        fs_icon_pt(ox, oy, tex_u, 18.5, 5.5),
        color,
        stroke_width,
    );
    let bl_x0: f32 = ox + 4.2 * tex_u;
    let bl_y1: f32 = oy + 19.8 * tex_u;
    fs_icon_bar(
        display_list,
        Rect::new(bl_x0, bl_y1 - stroke_width, arm_len, stroke_width),
        arm_r,
        color,
    );
    fs_icon_bar(
        display_list,
        Rect::new(
            bl_x0,
            bl_y1 - arm_len,
            stroke_width,
            (arm_len - stroke_width * 0.5).max(1.0),
        ),
        arm_r,
        color,
    );
    fs_icon_line(
        display_list,
        fs_icon_pt(ox, oy, tex_u, 10.2, 13.8),
        fs_icon_pt(ox, oy, tex_u, 5.5, 18.5),
        color,
        stroke_width,
    );
}

/// Renders the canonical `EuvEChart` inward diagonal collapse vector icon inside `bounds` with safe `[3.5..20.5]` inset margins.
///
/// # Arguments
///
/// - `Rect` - Target logical canvas bounding box.
/// - `&mut DisplayList` - Destination draw command list.
/// - `Color` - Foreground stroke and bracket fill color.
pub fn draw_fullscreen_collapse_icon(bounds: Rect, display_list: &mut DisplayList, color: Color) {
    let (ox, oy, tex_u, stroke_width, arm_r): (f32, f32, f32, f32, f32) =
        resolve_fs_icon_frame(bounds);
    let arm_len: f32 = 5.6 * tex_u;
    let tr_cx: f32 = ox + 14.0 * tex_u;
    let tr_cy: f32 = oy + 10.0 * tex_u;
    fs_icon_bar(
        display_list,
        Rect::new(tr_cx, tr_cy - arm_len, stroke_width, arm_len),
        arm_r,
        color,
    );
    fs_icon_bar(
        display_list,
        Rect::new(
            tr_cx + stroke_width * 0.5,
            tr_cy - stroke_width,
            (arm_len - stroke_width * 0.5).max(1.0),
            stroke_width,
        ),
        arm_r,
        color,
    );
    fs_icon_line(
        display_list,
        fs_icon_pt(ox, oy, tex_u, 19.5, 4.5),
        fs_icon_pt(ox, oy, tex_u, 15.2, 8.8),
        color,
        stroke_width,
    );
    let bl_cx: f32 = ox + 10.0 * tex_u;
    let bl_cy: f32 = oy + 14.0 * tex_u;
    fs_icon_bar(
        display_list,
        Rect::new(bl_cx - arm_len, bl_cy, arm_len, stroke_width),
        arm_r,
        color,
    );
    fs_icon_bar(
        display_list,
        Rect::new(
            bl_cx - stroke_width,
            bl_cy + stroke_width * 0.5,
            stroke_width,
            (arm_len - stroke_width * 0.5).max(1.0),
        ),
        arm_r,
        color,
    );
    fs_icon_line(
        display_list,
        fs_icon_pt(ox, oy, tex_u, 4.5, 19.5),
        fs_icon_pt(ox, oy, tex_u, 8.8, 15.2),
        color,
        stroke_width,
    );
}

/// Renders either the expand or collapse fullscreen vector icon selected by `mode`.
///
/// # Arguments
///
/// - `EuvFullscreenButtonMode` - Active fullscreen button mode (`Enter` or `Exit`).
/// - `Rect` - Target logical canvas bounding box.
/// - `&mut DisplayList` - Destination draw command list.
/// - `Color` - Foreground icon color.
pub fn draw_fullscreen_icon(
    mode: EuvFullscreenButtonMode,
    bounds: Rect,
    display_list: &mut DisplayList,
    color: Color,
) {
    match mode {
        EuvFullscreenButtonMode::Enter => draw_fullscreen_expand_icon(bounds, display_list, color),
        EuvFullscreenButtonMode::Exit => draw_fullscreen_collapse_icon(bounds, display_list, color),
    }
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
pub fn resolve_fullscreen_button_surface(
    palette: ThemePalette,
    mode: EuvFullscreenButtonMode,
    hovered: bool,
    pressed: bool,
) -> SurfaceColors {
    let role: InteractionRole = match mode {
        EuvFullscreenButtonMode::Enter | EuvFullscreenButtonMode::Exit => {
            InteractionRole::OutlineSurface
        }
    };
    palette.interaction_colors(role, false, hovered, pressed)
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
pub const fn fullscreen_button_default_label(mode: EuvFullscreenButtonMode) -> &'static str {
    match mode {
        EuvFullscreenButtonMode::Enter => FULLSCREEN_BTN_ENTER_LABEL,
        EuvFullscreenButtonMode::Exit => FULLSCREEN_BTN_EXIT_LABEL,
    }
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
pub fn fullscreen_button_base_style(
    tokens: ThemeTokens,
    mode: EuvFullscreenButtonMode,
    hovered: bool,
    pressed: bool,
) -> Style {
    let palette: ThemePalette = tokens.get_palette();
    let geometry: ThemeGeometry = tokens.get_geometry();
    let btn_sz: f32 = geometry.get_control_sm();
    let surface: SurfaceColors = resolve_fullscreen_button_surface(palette, mode, hovered, pressed);
    style! {
        FlexDirection::Row
        Width(Length::Px(btn_sz))
        Height(Length::Px(btn_sz))
        FlexShrink(0.0)
        JustifyContent::Center
        AlignItems::Center
        Radius(geometry.get_radius_sm())
        Background(surface.get_bg())
        Border::new(geometry.get_border_width(), surface.get_border())
        geometry.get_shadow_xs()
        Overflow::Hidden
        CursorIcon::Pointer
        PointerEvents::Auto
        StopEventPropagation(true)
    }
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
pub fn resolve_fullscreen_corner_insets(viewport: Size, safe_area: SafeAreaInsets) -> (f32, f32) {
    let safe_lay: FullscreenSafeLayout = resolve_fullscreen_safe_layout(viewport, safe_area);
    let pad: Edges = safe_lay.get_header_padding();
    (pad.get_top().max(SPACE_SM), pad.get_right().max(SPACE_SM))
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
    palette.surface(SurfaceRole::Muted)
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
    resolve_fullscreen_button_surface(palette, EuvFullscreenButtonMode::Enter, hovered, pressed)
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
    let palette: ThemePalette = tokens.get_palette();
    let geometry: ThemeGeometry = tokens.get_geometry();
    let surface: SurfaceColors = resolve_toolbar_action_surface(palette, false, false);
    style! {
        FlexDirection::Row
        Height(Length::Px(geometry.get_control_sm()))
        FlexShrink(0.0)
        Padding(Edges::symmetric(0.0, SPACE_SM))
        JustifyContent::Center
        AlignItems::Center
        Radius(geometry.get_radius_sm())
        Background(surface.get_bg())
        Border::new(geometry.get_border_width(), surface.get_border())
        Overflow::Hidden
    }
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
    let palette: ThemePalette = tokens.get_palette();
    let geometry: ThemeGeometry = tokens.get_geometry();
    let btn_sz: f32 = geometry.get_control_sm();
    let surface: SurfaceColors = resolve_toolbar_action_surface(palette, hovered, pressed);
    let mut base: Style = style! {
        FlexDirection::Row
        Height(Length::Px(btn_sz))
        FlexShrink(0.0)
        JustifyContent::Center
        AlignItems::Center
        Radius(geometry.get_radius_sm())
        Background(surface.get_bg())
        Border::new(geometry.get_border_width(), surface.get_border())
        geometry.get_shadow_xs()
        Overflow::Hidden
        CursorIcon::Pointer
        PointerEvents::Auto
        StopEventPropagation(true)
    };
    if square {
        let _: &mut LayoutStyle = base.get_mut_layout().set_width(Length::Px(btn_sz));
    } else {
        let _: &mut LayoutStyle = base
            .get_mut_layout()
            .set_padding(Edges::symmetric(0.0, SPACE_SM));
    }
    base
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
    CallbackFn: FnMut(&UiEvent) + 'static,
{
    let (monospace, square): (bool, bool) = layout_flags;
    let label_owned: String = label.into();
    let init_tok: ThemeTokens = live_tokens_untracked(tokens);
    let init_surface: SurfaceColors =
        resolve_toolbar_action_surface(init_tok.get_palette(), false, false);
    let hovered_sig: Signal<bool> = Signal::new(false);
    let pressed_sig: Signal<bool> = Signal::new(false);
    let on_enter = move |_: &UiEvent| {
        let _: bool = hovered_sig.set_if_changed(true);
    };
    let on_leave = move |_: &UiEvent| {
        let _: bool = hovered_sig.set_if_changed(false);
        let _: bool = pressed_sig.set_if_changed(false);
    };
    let on_down = move |_: &UiEvent| {
        let _: bool = pressed_sig.set_if_changed(true);
    };
    let on_up = move |_: &UiEvent| {
        let _: bool = pressed_sig.set_if_changed(false);
    };
    let btn_style = move || -> Style {
        let live_tok: ThemeTokens = use_live_tokens(tokens);
        toolbar_action_button_style(live_tok, square, hovered_sig.get(), pressed_sig.get())
    };
    let txt_style = move || -> Style {
        let live_palette: ThemePalette = use_live_tokens(tokens).get_palette();
        let surf: SurfaceColors = resolve_toolbar_action_surface(live_palette, false, false);
        let mut label_style: Style = style! {
            FontSize(if monospace { 11.0 } else { 14.0 })
            if monospace { FontWeight::SemiBold } else { FontWeight::Bold }
            TextColor(surf.get_fg())
            TextOverflow::Clip
        };
        if monospace {
            let _: &mut TextStyle = label_style.get_mut_text().set_family(FontFamily::Monospace);
        }
        label_style
    };
    let mut txt_node: NodeId = NodeId::default();
    let btn_node: NodeId = view! {
        row {
            bind_style: btn_style
            role: A11yRole::Button
            a11y_label: a11y_label.to_string()
            on_pointer_enter: on_enter
            on_pointer_leave: on_leave
            on_pointer_down: on_down
            on_pointer_up: on_up
            on_click: on_click
            text {
                node_ref: txt_node
                bind_style: txt_style
                { label_owned }
            }
        }
    };
    let hover_paint: PaintStyle =
        toolbar_action_button_style(init_tok, square, true, false).get_paint();
    let _: Color = init_surface.get_fg();
    current_context().get_scene().with_write(
        |tree: &mut SceneTree| {
            if let Some(node) = tree.get_node_mut(btn_node) {
                let _: &mut SceneNode = node.set_hover_style(Some(hover_paint));
            }
        },
        (),
    );
    (btn_node, txt_node)
}

/// Starts the unified smooth monotonic enter transition (`opacity 0 -> 1`, `scale 0.96 -> 1.0`, `MOTION_EASE_ENTER`) on a fullscreen portal without disturbing descendant transitions.
///
/// # Arguments
///
/// - `&mut SceneTree` - Mutable scene tree.
/// - `NodeId` - Fullscreen portal node handle already set to `Display::Flex`.
pub fn animate_fullscreen_portal_enter(tree: &mut SceneTree, portal: NodeId) {
    let exiting_portals: Vec<NodeId> = tree
        .get_nodes()
        .iter()
        .enumerate()
        .filter_map(|(idx, node_ref): (usize, &SceneNode)| {
            if !node_ref.get_alive() || !matches!(node_ref.get_kind(), NodeKind::Portal) {
                return None;
            }
            let candidate_id: NodeId = NodeId::new(idx as u32, node_ref.get_generation());
            if candidate_id == portal {
                return None;
            }
            let node_style: &Style = node_ref.style_ref();
            if node_style.get_layout().get_z_index() == Z_INDEX_FULLSCREEN
                && node_style.get_layout().get_display() != Display::None
                && node_style.get_paint().get_pointer_events() == PointerEvents::None
            {
                Some(candidate_id)
            } else {
                None
            }
        })
        .collect();
    for stale_portal in exiting_portals {
        tree.cancel_node_transitions(stale_portal);
        if let Some(stale_node) = tree.get_node_mut(stale_portal) {
            let stale_style: &mut Style = stale_node.get_mut_style();
            let _: &mut LayoutStyle = stale_style.get_mut_layout().set_display(Display::None);
            let _: &mut PaintStyle = stale_style
                .get_mut_paint()
                .set_opacity(0.0)
                .set_transform(Transform2D::default());
        }
        tree.mark_dirty(stale_portal, DIRTY_LAYOUT | DIRTY_PAINT);
    }
    let dur: f32 = motion_duration(FULLSCREEN_PORTAL_TRANSITION_SECS);
    tree.cancel_node_transitions(portal);
    if dur <= 0.001 {
        if let Some(node) = tree.get_node_mut(portal) {
            let _: &mut PaintStyle = node
                .get_mut_style()
                .get_mut_paint()
                .set_opacity(1.0)
                .set_transform(Transform2D::default());
        }
        return;
    }
    let enter_start_opacity: f32 = 0.02;
    if let Some(node) = tree.get_node_mut(portal) {
        let _: &mut PaintStyle = node
            .get_mut_style()
            .get_mut_paint()
            .set_opacity(enter_start_opacity)
            .set_transform(Transform2D::new(
                0.0,
                0.0,
                FULLSCREEN_PORTAL_ENTER_SCALE,
                FULLSCREEN_PORTAL_ENTER_SCALE,
                0.0,
            ));
    }
    tree.start_transition(
        NodeTransition::for_node(portal)
            .with_duration(dur)
            .with_easing(MOTION_EASE_ENTER)
            .with_opacity(enter_start_opacity, 1.0)
            .with_scale(FULLSCREEN_PORTAL_ENTER_SCALE, 1.0),
    );
}

/// Starts the unified smooth monotonic exit transition (`opacity cur -> 0`, `scale cur -> 0.96`, `MOTION_EASE_EXIT`, `hide_on_complete = true`) on a fullscreen portal and releases pointer hit-testing immediately.
///
/// # Arguments
///
/// - `&Context` - Active framework context used for deferred post-exit child cleanup.
/// - `NodeId` - Fullscreen portal node handle.
/// - `bool` - When `true`, clears portal children after the exit transition finishes if the portal remains hidden.
pub fn animate_fullscreen_portal_exit(
    ctx: &Context,
    portal: NodeId,
    clear_children_on_complete: bool,
) {
    let dur: f32 = motion_duration(FULLSCREEN_PORTAL_TRANSITION_SECS);
    let scene: SceneHandle = ctx.get_scene().clone();
    if dur <= 0.001 {
        if clear_children_on_complete {
            scene.dismiss_portal_immediate(portal);
        } else {
            scene.with_write(
                |tree: &mut SceneTree| {
                    tree.cancel_node_transitions(portal);
                    tree.clear_subtree_hover(portal);
                    if let Some(node) = tree.get_node_mut(portal) {
                        let portal_style: &mut Style = node.get_mut_style();
                        let _: &mut LayoutStyle =
                            portal_style.get_mut_layout().set_display(Display::None);
                        let _: &mut PaintStyle = portal_style
                            .get_mut_paint()
                            .set_pointer_events(PointerEvents::None)
                            .set_opacity(0.0)
                            .set_transform(Transform2D::default());
                    }
                    let dirty_layout: u16 = DIRTY_LAYOUT | DIRTY_SUBTREE_LAYOUT;
                    tree.mark_dirty(portal, dirty_layout | DIRTY_PAINT);
                },
                (),
            );
            notify_frame_needed();
        }
        return;
    }
    let started: bool = scene.with_write(
        |tree: &mut SceneTree| {
            let Some(node_ref) = tree.get_node(portal) else {
                return false;
            };
            if node_ref.style_ref().get_layout().get_display() == Display::None {
                return false;
            }
            let cur_paint: PaintStyle = node_ref.style_ref().get_paint();
            let cur_op: f32 = cur_paint.get_opacity().clamp(0.0, 1.0);
            let cur_sc: f32 = cur_paint.get_transform().get_scale_x().clamp(0.85, 1.15);
            tree.cancel_node_transitions(portal);
            tree.clear_subtree_hover(portal);
            if let Some(node_mut) = tree.get_node_mut(portal) {
                let _: &mut PaintStyle = node_mut
                    .get_mut_style()
                    .get_mut_paint()
                    .set_pointer_events(PointerEvents::None);
            }
            tree.start_transition(
                NodeTransition::for_node(portal)
                    .with_duration(dur)
                    .with_easing(MOTION_EASE_EXIT)
                    .with_opacity(cur_op, 0.0)
                    .with_scale(cur_sc, FULLSCREEN_PORTAL_EXIT_SCALE)
                    .with_hide_on_complete(true),
            );
            tree.mark_dirty(portal, DIRTY_COMPOSITE | DIRTY_PAINT);
            true
        },
        false,
    );
    if started {
        notify_frame_needed();
        if clear_children_on_complete {
            let cleanup_delay_ms: u64 = ((dur * 1000.0).ceil() as u64).saturating_add(32);
            let cleanup_scene: SceneHandle = scene;
            let _: u64 = ctx.schedule_timeout(cleanup_delay_ms, move || {
                let is_still_hidden: bool = cleanup_scene.with_read(
                    |tree: &SceneTree| {
                        tree.get_node(portal).is_some_and(|node_ref: &SceneNode| {
                            node_ref.style_ref().get_layout().get_display() == Display::None
                        })
                    },
                    false,
                );
                if is_still_hidden {
                    cleanup_scene.replace_children_safe(portal, Vec::new());
                }
            });
        }
    }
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
    let prev_id: u64 = timer_slot.replace(0);
    if prev_id != 0 {
        ctx.cancel_timeout(prev_id);
    }
    let slot_clear: Rc<Cell<u64>> = Rc::clone(timer_slot);
    let next_id: u64 = ctx.schedule_timeout(COPY_FEEDBACK_RESET_MS, move || {
        slot_clear.set(0);
        on_reset();
    });
    timer_slot.set(next_id);
}
