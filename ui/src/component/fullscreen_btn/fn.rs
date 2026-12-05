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
        EuvFullscreenButtonMode::Enter => InteractionRole::SecondarySurface,
        EuvFullscreenButtonMode::Exit => InteractionRole::SolidPrimary,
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
