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
pub(crate) fn draw_fullscreen_expand_icon(
    bounds: Rect,
    display_list: &mut DisplayList,
    color: Color,
) {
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
pub(crate) fn draw_fullscreen_collapse_icon(
    bounds: Rect,
    display_list: &mut DisplayList,
    color: Color,
) {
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

/// Renders a crisp, optically centered vector close (`✕`) icon inside `bounds` for prominent fullscreen exit pill buttons.
///
/// # Arguments
///
/// - `Rect` - Target logical canvas bounding box.
/// - `&mut DisplayList` - Destination draw command list.
/// - `Color` - Foreground stroke color.
pub(crate) fn draw_fullscreen_close_icon(
    bounds: Rect,
    display_list: &mut DisplayList,
    color: Color,
) {
    let (ox, oy, tex_u, base_stroke, _): (f32, f32, f32, f32, f32) = resolve_fs_icon_frame(bounds);
    let stroke_width: f32 = (base_stroke * 1.15).clamp(1.6, 2.4);
    fs_icon_line(
        display_list,
        fs_icon_pt(ox, oy, tex_u, 6.0, 6.0),
        fs_icon_pt(ox, oy, tex_u, 18.0, 18.0),
        color,
        stroke_width,
    );
    fs_icon_line(
        display_list,
        fs_icon_pt(ox, oy, tex_u, 18.0, 6.0),
        fs_icon_pt(ox, oy, tex_u, 6.0, 18.0),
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
pub(crate) fn draw_fullscreen_icon(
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
pub(crate) fn resolve_fullscreen_button_surface(
    palette: ThemePalette,
    mode: EuvFullscreenButtonMode,
    hovered: bool,
    pressed: bool,
) -> SurfaceColors {
    match mode {
        EuvFullscreenButtonMode::Enter => {
            palette.interaction_colors(InteractionRole::OutlineSurface, false, hovered, pressed)
        }
        EuvFullscreenButtonMode::Exit => {
            let base: SurfaceColors = palette.interaction_colors(
                InteractionRole::SecondarySurface,
                false,
                hovered,
                pressed,
            );
            let strong_border: Color = blend_over(
                base.get_fg()
                    .with_alpha(FULLSCREEN_EXIT_BORDER_CONTRAST_ALPHA),
                base.get_border(),
            );
            SurfaceColors::new(base.get_bg(), base.get_fg(), strong_border)
        }
    }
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
pub(crate) const fn fullscreen_button_default_label(mode: EuvFullscreenButtonMode) -> &'static str {
    match mode {
        EuvFullscreenButtonMode::Enter => FULLSCREEN_BTN_ENTER_LABEL,
        EuvFullscreenButtonMode::Exit => FULLSCREEN_BTN_EXIT_LABEL,
    }
}

/// Builds the canonical `Style` for fullscreen enter (compact square toolbar icon) and exit (generous `>= 36px` high-contrast `"✕ Exit"` pill) buttons.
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
/// - `Style` - Canonical fullscreen enter or exit button style with keyboard focus ring.
#[must_use]
pub(crate) fn fullscreen_button_base_style(
    tokens: ThemeTokens,
    mode: EuvFullscreenButtonMode,
    hovered: bool,
    pressed: bool,
) -> Style {
    let palette: ThemePalette = tokens.get_palette();
    let geometry: ThemeGeometry = tokens.get_geometry();
    let surface: SurfaceColors = resolve_fullscreen_button_surface(palette, mode, hovered, pressed);
    let focus_ring: Border = Border::new(
        geometry
            .get_ring_width()
            .max(FULLSCREEN_FOCUS_RING_MIN_WIDTH),
        palette.get_ring(),
    );
    match mode {
        EuvFullscreenButtonMode::Enter => {
            let btn_sz: f32 = geometry.get_control_sm();
            style! {
                Flex::Direction(FlexDirection::Row)
                Width::Size(Length::Number(btn_sz))
                Height::Size(Length::Number(btn_sz))
                Flex::Shrink(FlexFactor::None)
                Flex::JustifyContent(JustifyContent::Center)
                Flex::AlignItems(AlignItems::Center)
                Paint::Radius(Length::Number(geometry.get_radius_sm()))
                Paint::Background(surface.get_bg())
                Paint::Border(Border::new(geometry.get_border_width(), surface.get_border()))
                Paint::FocusRing(focus_ring)
                Layout::Overflow(Overflow::Hidden)
                Interact::Cursor(CursorIcon::Pointer)
                Interact::PointerEvents(PointerEvents::Auto)
                Interact::StopEvent(Toggle::On)
            }
        }
        EuvFullscreenButtonMode::Exit => {
            let exit_h: f32 = geometry
                .get_control_md()
                .max(FULLSCREEN_EXIT_BTN_MIN_HEIGHT);
            let border_w: f32 = geometry
                .get_border_width()
                .max(FULLSCREEN_EXIT_BORDER_MIN_WIDTH);
            style! {
                Flex::Direction(FlexDirection::Row)
                Width::Min(Length::Number(FULLSCREEN_EXIT_BTN_MIN_WIDTH))
                Height::Size(Length::Number(exit_h))
                Flex::Shrink(FlexFactor::None)
                Space::Padding(Edges::symmetric(0.0, SPACE_MD))
                Space::Gap(Length::Number(FULLSCREEN_EXIT_ICON_TEXT_GAP))
                Flex::JustifyContent(JustifyContent::Center)
                Flex::AlignItems(AlignItems::Center)
                Paint::Radius(Length::Number(RADIUS_PILL))
                Paint::Background(surface.get_bg())
                Paint::Border(Border::new(border_w, surface.get_border()))
                Paint::FocusRing(focus_ring)
                Layout::Overflow(Overflow::Hidden)
                Interact::Cursor(CursorIcon::Pointer)
                Interact::PointerEvents(PointerEvents::Auto)
                Interact::StopEvent(Toggle::On)
            }
        }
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
pub(crate) fn resolve_fullscreen_corner_insets(
    viewport: Size,
    safe_area: SafeAreaInsets,
) -> (f32, f32) {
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
pub(crate) fn resolve_toolbar_header_surface(palette: ThemePalette) -> SurfaceColors {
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
pub(crate) fn resolve_toolbar_action_surface(
    palette: ThemePalette,
    hovered: bool,
    pressed: bool,
) -> SurfaceColors {
    resolve_fullscreen_button_surface(palette, EuvFullscreenButtonMode::Enter, hovered, pressed)
}

/// Resolves a WCAG AA contrast-safe success icon foreground color (`Check`) across resting, hovered, and pressed toolbar action surfaces.
///
/// # Arguments
///
/// - `ThemePalette` - Live theme palette.
///
/// # Returns
///
/// - `Color` - Success icon foreground color achieving `>= CONTRAST_MIN_TEXT` across all toolbar button states.
#[must_use]
pub(crate) fn resolve_toolbar_success_icon_color(palette: ThemePalette) -> Color {
    let idle: SurfaceColors = resolve_toolbar_action_surface(palette, false, false);
    let hover: SurfaceColors = resolve_toolbar_action_surface(palette, true, false);
    let pressed: SurfaceColors = resolve_toolbar_action_surface(palette, true, true);
    let candidate: Color = palette.get_success();
    let states_ok: bool = contrast_ratio(candidate, idle.get_bg()) >= CONTRAST_MIN_TEXT
        && contrast_ratio(candidate, hover.get_bg()) >= CONTRAST_MIN_TEXT
        && contrast_ratio(candidate, pressed.get_bg()) >= CONTRAST_MIN_TEXT;
    if states_ok {
        candidate
    } else {
        palette.readable_foreground_with(candidate, pressed.get_bg())
    }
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
pub(crate) fn toolbar_action_badge_style(tokens: ThemeTokens) -> Style {
    let palette: ThemePalette = tokens.get_palette();
    let geometry: ThemeGeometry = tokens.get_geometry();
    let surface: SurfaceColors = resolve_toolbar_action_surface(palette, false, false);
    style! {
        Flex::Direction(FlexDirection::Row)
        Height::Size(Length::Number(geometry.get_control_sm()))
        Flex::Shrink(FlexFactor::None)
        Space::Padding(Edges::symmetric(0.0, SPACE_SM))
        Flex::JustifyContent(JustifyContent::Center)
        Flex::AlignItems(AlignItems::Center)
        Paint::Radius(Length::Number(geometry.get_radius_sm()))
        Paint::Background(surface.get_bg())
        Paint::Border(Border::new(geometry.get_border_width(), surface.get_border()))
        Layout::Overflow(Overflow::Hidden)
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
pub(crate) fn toolbar_action_button_style(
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
        Flex::Direction(FlexDirection::Row)
        Height::Size(Length::Number(btn_sz))
        Flex::Shrink(FlexFactor::None)
        Flex::JustifyContent(JustifyContent::Center)
        Flex::AlignItems(AlignItems::Center)
        Paint::Radius(Length::Number(geometry.get_radius_sm()))
        Paint::Background(surface.get_bg())
        Paint::Border(Border::new(geometry.get_border_width(), surface.get_border()))
        Layout::Overflow(Overflow::Hidden)
        Interact::Cursor(CursorIcon::Pointer)
        Interact::PointerEvents(PointerEvents::Auto)
        Interact::StopEvent(Toggle::On)
    };
    if square {
        let _: &mut LayoutStyle = base.get_mut_layout().set_width(Length::Number(btn_sz));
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
pub(crate) fn mount_toolbar_label_button<LabelStr, CallbackFn>(
    tokens: ThemeTokens,
    label: LabelStr,
    a11y_label: &'static str,
    layout_flags: (bool, bool),
    on_click: CallbackFn,
) -> (NodeId, NodeId)
where
    LabelStr: Into<String>,
    CallbackFn: FnMut(&Event) + 'static,
{
    let (monospace, square): (bool, bool) = layout_flags;
    let label_owned: String = label.into();
    let init_tok: ThemeTokens = live_tokens_untracked(tokens);
    let init_surface: SurfaceColors =
        resolve_toolbar_action_surface(init_tok.get_palette(), false, false);
    let hovered_sig: Signal<bool> = Signal::new(false);
    let pressed_sig: Signal<bool> = Signal::new(false);
    let on_enter = move |_: &Event| {
        let _: bool = hovered_sig.set_if_changed(true);
    };
    let on_leave = move |_: &Event| {
        let _: bool = hovered_sig.set_if_changed(false);
        let _: bool = pressed_sig.set_if_changed(false);
    };
    let on_down = move |_: &Event| {
        let _: bool = pressed_sig.set_if_changed(true);
    };
    let on_up = move |_: &Event| {
        let _: bool = pressed_sig.set_if_changed(false);
    };
    let on_cancel: EventHandler = Rc::new(RefCell::new(move |_: &Event| {
        let _: bool = hovered_sig.set_if_changed(false);
        let _: bool = pressed_sig.set_if_changed(false);
    }));
    let btn_style = move || -> Style {
        let live_tok: ThemeTokens = use_live_tokens(tokens);
        toolbar_action_button_style(live_tok, square, hovered_sig.get(), pressed_sig.get())
    };
    let txt_style = move || -> Style {
        let live_palette: ThemePalette = use_live_tokens(tokens).get_palette();
        let surf: SurfaceColors = resolve_toolbar_action_surface(live_palette, false, false);
        let mut label_style: Style = style! {
            Text::Size(Length::Number(if monospace { 11.0 } else { 14.0 }))
            Text::Weight(if monospace { FontWeight::SemiBold } else { FontWeight::Bold })
            Text::Color(surf.get_fg())
            Text::Overflow(TextOverflow::Ellipsis)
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
    let scene_hover: SceneHandle = Context::current().get_scene().clone();
    let hover_first_run: Cell<bool> = Cell::new(true);
    let (hover_scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
        Effect::new(move || {
            let live_tok: ThemeTokens = use_live_tokens(tokens);
            if hover_first_run.replace(false) {
                return;
            }
            let next_hover: PaintStyle =
                toolbar_action_button_style(live_tok, square, true, false).get_paint();
            scene_hover.with_write(
                |tree: &mut SceneTree| {
                    if let Some(node) = tree.get_node_mut(btn_node) {
                        let _: &mut SceneNode = node.set_hover_style(Some(next_hover));
                    }
                },
                (),
            );
        })
    });
    Context::current().get_scene().with_write(
        |tree: &mut SceneTree| {
            if let Some(node) = tree.get_node_mut(btn_node) {
                let _: &mut InteractionState = node.get_mut_interaction().set_focusable(true);
                let _: &mut SceneNode = node.set_hover_style(Some(hover_paint));
                let _: &mut EventHandlers = node
                    .get_mut_handlers()
                    .set_on_pointer_cancel(Some(on_cancel));
            }
            mark_theme_owned(tree, &[btn_node, txt_node]);
            tree.attach_scope(btn_node, hover_scope);
        },
        (),
    );
    (btn_node, txt_node)
}

/// Mounts a reactive hover/press/theme-aware square icon-only toolbar button directly inside an already-borrowed `SceneTree`, matching `EuvFullscreenButton` geometry, corner radius, shadow, icon box, and `OutlineSurface` colors across all 34 themes.
///
/// # Arguments
///
/// - `&mut SceneTree` - Mutable borrowed scene tree.
/// - `SceneHandle` - Scene handle used by reactive hover, press, and live theme updates.
/// - `ThemeTokens` - Base theme tokens.
/// - `LabelStr` - Initial accessible button label.
/// - `EventHandler` - Shared click event handler.
/// - `PaintFn` - Vector icon canvas draw callback.
///
/// # Returns
///
/// - `(NodeId, NodeId)` - Mounted `(button_root_node, icon_canvas_node)` handles.
pub(crate) fn mount_toolbar_icon_button_in_tree<LabelStr, PaintFn>(
    tree: &mut SceneTree,
    scene: SceneHandle,
    base_tokens: ThemeTokens,
    a11y_label: LabelStr,
    on_click: EventHandler,
    paint_icon: PaintFn,
) -> (NodeId, NodeId)
where
    LabelStr: Into<String>,
    PaintFn: FnMut(Rect, &mut DisplayList) + 'static,
{
    let init_tok: ThemeTokens = live_tokens_untracked(base_tokens);
    let init_style: Style = toolbar_action_button_style(init_tok, true, false, false);
    let init_hover_paint: PaintStyle =
        toolbar_action_button_style(init_tok, true, true, false).get_paint();
    let btn_node: NodeId = tree.create_view(init_style);
    let canvas_style: Style = style! {
        Width::Size(Length::Number(FULLSCREEN_BTN_ICON_SIZE))
        Height::Size(Length::Number(FULLSCREEN_BTN_ICON_SIZE))
        Flex::Shrink(FlexFactor::None)
    };
    let paint_cb: CanvasDrawCallback = Rc::new(RefCell::new(paint_icon));
    let icon_canvas: NodeId =
        tree.create_canvas_with_caching(canvas_style, CanvasCaching::RetainedStatic, paint_cb);
    tree.append_child(btn_node, icon_canvas);
    let hovered_sig: Signal<bool> = Signal::new(false);
    let pressed_sig: Signal<bool> = Signal::new(false);
    let enter_handler: EventHandler = Rc::new(RefCell::new(move |_: &Event| {
        let _: bool = hovered_sig.set_if_changed(true);
    }));
    let leave_handler: EventHandler = Rc::new(RefCell::new(move |_: &Event| {
        let _: bool = hovered_sig.set_if_changed(false);
        let _: bool = pressed_sig.set_if_changed(false);
    }));
    let down_handler: EventHandler = Rc::new(RefCell::new(move |_: &Event| {
        let _: bool = pressed_sig.set_if_changed(true);
    }));
    let up_handler: EventHandler = Rc::new(RefCell::new(move |_: &Event| {
        let _: bool = pressed_sig.set_if_changed(false);
    }));
    let cancel_handler: EventHandler = Rc::new(RefCell::new(move |_: &Event| {
        let _: bool = hovered_sig.set_if_changed(false);
        let _: bool = pressed_sig.set_if_changed(false);
    }));
    if let Some(node) = tree.get_node_mut(btn_node) {
        let _: &mut SceneNode =
            node.set_a11y(Some(A11yProps::new(A11yRole::Button, a11y_label.into())));
        let _: &mut SceneNode = node.set_hover_style(Some(init_hover_paint));
        let _: &mut InteractionState = node.get_mut_interaction().set_focusable(true);
        let _: &mut EventHandlers = node
            .get_mut_handlers()
            .set_on_click(Some(on_click))
            .set_on_pointer_enter(Some(enter_handler))
            .set_on_pointer_leave(Some(leave_handler))
            .set_on_pointer_down(Some(down_handler))
            .set_on_pointer_up(Some(up_handler))
            .set_on_pointer_cancel(Some(cancel_handler));
    }
    let first_run: Cell<bool> = Cell::new(true);
    let prev_theme_key: Cell<ThemeKey> = Cell::new(init_tok.key());
    let (scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
        Effect::new(move || {
            let live_tok: ThemeTokens = use_live_tokens(base_tokens);
            let is_hovered: bool = hovered_sig.get();
            let is_pressed: bool = pressed_sig.get();
            if first_run.replace(false) {
                return;
            }
            let next_key: ThemeKey = live_tok.key();
            let theme_changed: bool = prev_theme_key.replace(next_key) != next_key;
            let live_p: ThemePalette = live_tok.get_palette();
            let live_g: ThemeGeometry = live_tok.get_geometry();
            let next_surface: SurfaceColors =
                resolve_toolbar_action_surface(live_p, is_hovered, is_pressed);
            let next_hover_paint: PaintStyle =
                toolbar_action_button_style(live_tok, true, true, false).get_paint();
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
                            .set_radius(CornerRadius::all(live_g.get_radius_sm()));
                        let _: &mut SceneNode = node.set_hover_style(Some(next_hover_paint));
                        scene_tree.mark_dirty(btn_node, DIRTY_PAINT);
                    }
                    if theme_changed {
                        scene_tree.mark_dirty(icon_canvas, DIRTY_PAINT);
                    }
                },
                (),
            );
        })
    });
    mark_theme_owned(tree, &[btn_node, icon_canvas]);
    tree.attach_scope(btn_node, scope);
    (btn_node, icon_canvas)
}

/// Mounts a reactive hover/press/theme-aware square icon-only toolbar button into the ambient `Context`, matching `EuvFullscreenButton` across all 34 themes.
///
/// # Arguments
///
/// - `ThemeTokens` - Base theme tokens.
/// - `LabelStr` - Initial accessible button label.
/// - `ClickFn` - Click event callback closure.
/// - `PaintFn` - Vector icon canvas draw callback.
///
/// # Returns
///
/// - `(NodeId, NodeId)` - Mounted `(button_root_node, icon_canvas_node)` handles.
pub(crate) fn mount_toolbar_icon_button<LabelStr, ClickFn, PaintFn>(
    tokens: ThemeTokens,
    a11y_label: LabelStr,
    on_click: ClickFn,
    paint_icon: PaintFn,
) -> (NodeId, NodeId)
where
    LabelStr: Into<String>,
    ClickFn: FnMut(&Event) + 'static,
    PaintFn: FnMut(Rect, &mut DisplayList) + 'static,
{
    let ctx: Context = Context::current();
    let scene: SceneHandle = ctx.get_scene().clone();
    let label_owned: String = a11y_label.into();
    let click_handler: EventHandler = Rc::new(RefCell::new(on_click));
    ctx.get_scene().with_write(
        |tree: &mut SceneTree| {
            EuvFullscreenButton::mount_toolbar_icon_button_in_tree(
                tree,
                scene,
                tokens,
                label_owned,
                click_handler,
                paint_icon,
            )
        },
        (NodeId::default(), NodeId::default()),
    )
}

/// Synchronizes toolbar header chrome (`header`, `title`, `divider`, and `(badge, label)` pills) to `tokens` inside an already-borrowed `SceneTree`.
///
/// # Arguments
///
/// - `&mut SceneTree` - Mutable borrowed scene tree.
/// - `ThemeTokens` - Live theme tokens.
/// - `(NodeId, NodeId, NodeId)` - Tuple `(header_node, title_text_node, divider_node)`.
/// - `&[(NodeId, NodeId)]` - Slice of `(badge_container_node, badge_text_node)` pairs sharing `toolbar_action_badge_style`.
pub(crate) fn sync_toolbar_header_theme(
    tree: &mut SceneTree,
    tokens: ThemeTokens,
    chrome_nodes: (NodeId, NodeId, NodeId),
    badge_pairs: &[(NodeId, NodeId)],
) {
    let (header_node, title_node, div_node): (NodeId, NodeId, NodeId) = chrome_nodes;
    let palette: ThemePalette = tokens.get_palette();
    let geometry: ThemeGeometry = tokens.get_geometry();
    let hdr_surf: SurfaceColors = resolve_toolbar_header_surface(palette);
    let act_surf: SurfaceColors = resolve_toolbar_action_surface(palette, false, false);
    for (bg_id, bg_color) in [
        (header_node, hdr_surf.get_bg()),
        (div_node, palette.get_border()),
    ] {
        if let Some(node) = tree.get_node_mut(bg_id) {
            let _: &mut PaintStyle = node
                .get_mut_style()
                .get_mut_paint()
                .set_background(Some(bg_color));
            tree.mark_dirty(bg_id, DIRTY_PAINT);
        }
    }
    if let Some(node) = tree.get_node_mut(title_node) {
        let _: &mut TextStyle = node
            .get_mut_style()
            .get_mut_text()
            .set_color(hdr_surf.get_fg());
        tree.mark_dirty(title_node, DIRTY_PAINT);
    }
    for &(badge_id, txt_id) in badge_pairs {
        if let Some(node) = tree.get_node_mut(badge_id) {
            let _: &mut PaintStyle = node
                .get_mut_style()
                .get_mut_paint()
                .set_background(Some(act_surf.get_bg()))
                .set_border(Border::new(
                    geometry.get_border_width(),
                    act_surf.get_border(),
                ))
                .set_radius(CornerRadius::all(geometry.get_radius_sm()));
            tree.mark_dirty(badge_id, DIRTY_PAINT);
        }
        if let Some(node) = tree.get_node_mut(txt_id) {
            let _: &mut TextStyle = node
                .get_mut_style()
                .get_mut_text()
                .set_color(act_surf.get_fg());
            tree.mark_dirty(txt_id, DIRTY_PAINT);
        }
    }
}

/// Prepares a fullscreen portal for immediate Frame 0 opaque occlusion culling (`opacity: 1.0`, `scale: 1.0`) while optionally running a lightweight inner-content fade when reduced motion is off.
///
/// # Arguments
///
/// - `&mut SceneTree` - Mutable scene tree.
/// - `NodeId` - Fullscreen portal node handle already set to `Display::Flex`.
pub(crate) fn animate_fullscreen_portal_enter(tree: &mut SceneTree, portal: NodeId) {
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
    tree.cancel_node_transitions(portal);
    if let Some(node) = tree.get_node_mut(portal) {
        let _: &mut PaintStyle = node
            .get_mut_style()
            .get_mut_paint()
            .set_opacity(1.0)
            .set_transform(Transform2D::default());
    }
    let dur: f32 = motion_duration(FULLSCREEN_PORTAL_TRANSITION_SECS);
    if dur > 0.001
        && let Some(content_node) = tree.first_child(portal)
    {
        tree.cancel_node_transitions(content_node);
        if let Some(child_mut) = tree.get_node_mut(content_node) {
            let _: &mut PaintStyle = child_mut
                .get_mut_style()
                .get_mut_paint()
                .set_opacity(FULLSCREEN_PORTAL_CONTENT_ENTER_OPACITY);
        }
        let mut content_tr: NodeTransition = NodeTransition::for_node(content_node);
        let _: &mut NodeTransition = content_tr
            .set_duration(dur.max(0.016))
            .set_from_opacity(FULLSCREEN_PORTAL_CONTENT_ENTER_OPACITY.clamp(0.0, 1.0))
            .set_to_opacity(1.0)
            .set_easing(MOTION_EASE_ENTER);
        tree.start_transition(content_tr);
    }
}

/// Immediately dismisses a fullscreen portal (`Display::None`, `PointerEvents::None`, identity scale) without triggering translucent full-viewport double-render storms.
///
/// # Arguments
///
/// - `&Context` - Active framework context used for portal child cleanup.
/// - `NodeId` - Fullscreen portal node handle.
/// - `bool` - When `true`, clears portal children immediately on dismissal.
pub(crate) fn animate_fullscreen_portal_exit(
    ctx: &Context,
    portal: NodeId,
    clear_children_on_complete: bool,
) {
    let scene: SceneHandle = ctx.get_scene().clone();
    if clear_children_on_complete {
        scene.dismiss_portal_immediate(portal);
    } else {
        scene.with_write(
            |tree: &mut SceneTree| {
                tree.cancel_subtree_transitions(portal);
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
        Context::notify_frame_needed();
    }
}

/// Schedules (or reschedules) the unified 1.8s copy-feedback auto-reset timer, cancelling any prior pending reset stored in `timer_slot`.
///
/// # Arguments
///
/// - `&Context` - Active framework context owning the cross-platform timeout queue.
/// - `&Rc<Cell<u64>>` - Mutable slot tracking the most recent scheduled timer ID.
/// - `ResetFn` - One-shot closure restoring the copy button to its idle icon/label/a11y state.
pub(crate) fn schedule_copy_feedback_reset<ResetFn>(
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

/// Builds a relative-positioned inline game or 3D viewport frame style that anchors overlaid corner `EuvFullscreenButton` controls inside the frame across all 34 themes.
///
/// # Arguments
///
/// - `ThemeTokens` - Active design tokens supplying border and corner radius geometry.
/// - `f32` - Desired logical viewport frame height in pixels.
///
/// # Returns
///
/// - `Style` - Relative-positioned clipped container style for inline game and 3D viewports.
#[must_use]
pub(crate) fn game_viewport_frame_style(tokens: ThemeTokens, height_px: f32) -> Style {
    let safe_height: f32 = height_px.max(1.0);
    style! {
        Layout::Position(Position::Relative)
        Flex::Direction(FlexDirection::Column)
        Width::Size(Length::Percent(100.0))
        Height::Size(Length::Number(safe_height))
        Layout::Overflow(Overflow::Hidden)
        Paint::Border(Border::new(tokens.get_geometry().get_border_width(), tokens.get_palette().get_border()))
        Paint::Radius(Length::Number(tokens.get_geometry().get_radius_md()))
    }
}
