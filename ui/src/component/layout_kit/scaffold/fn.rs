use super::*;

/// Computes responsive horizontal and vertical page padding for `EuvPageScaffold` based on active breakpoint.
///
/// # Arguments
///
/// - `Breakpoint` - Live viewport breakpoint classification.
///
/// # Returns
///
/// - `Edges` - Symmetric padding edges for the scaffold root container.
pub(crate) fn scaffold_responsive_padding(breakpoint: Breakpoint) -> Edges {
    match breakpoint {
        Breakpoint::Compact => Edges::symmetric(SPACE_SM, SPACE_SM),
        Breakpoint::Medium => Edges::symmetric(SPACE_MD, SPACE_MD),
        Breakpoint::Expanded => Edges::symmetric(SPACE_MD, SPACE_LG),
    }
}

/// Computes the inline stage height for `EuvGameViewportFrame` from viewport size, requested `min_height`, and `aspect_ratio`.
///
/// # Arguments
///
/// - `Size` - Live logical viewport dimensions.
/// - `f32` - Minimum requested stage height in logical pixels.
/// - `f32` - Preferred aspect ratio (`width / height`).
///
/// # Returns
///
/// - `f32` - Clamped inline stage height in logical pixels.
pub(crate) fn resolve_viewport_frame_height(
    viewport_size: Size,
    min_height: f32,
    aspect_ratio: f32,
) -> f32 {
    let safe_min: f32 = if min_height.is_finite() && min_height > 0.0 {
        min_height.clamp(120.0, GAME_VIEWPORT_MAX_INLINE_HEIGHT)
    } else {
        GAME_VIEWPORT_DEFAULT_MIN_HEIGHT
    };
    let safe_aspect: f32 = if aspect_ratio.is_finite() && aspect_ratio > 0.25 {
        aspect_ratio.clamp(0.5, 4.0)
    } else {
        GAME_VIEWPORT_DEFAULT_ASPECT
    };
    let vw: f32 = viewport_size.get_width().max(320.0);
    let vh: f32 = viewport_size
        .get_height()
        .max(safe_min + GAME_VIEWPORT_CHROME_RESERVE);
    let from_aspect: f32 = (vw * 0.72) / safe_aspect;
    let max_from_vh: f32 = (vh - GAME_VIEWPORT_CHROME_RESERVE)
        .max(safe_min)
        .min(GAME_VIEWPORT_MAX_INLINE_HEIGHT);
    from_aspect.clamp(safe_min, max_from_vh)
}

/// Mounts a dark cinema-surface vector fullscreen toggle button with strict hover-invariant foreground and border colors.
///
/// # Arguments
///
/// - `Signal<bool>` - Controlled fullscreen active signal.
/// - `bool` - When `true`, renders the exit-fullscreen minimize icon; otherwise renders enter-fullscreen maximize.
/// - `ThemeTokens` - Fallback theme token bundle.
///
/// # Returns
///
/// - `NodeId` - Mounted interactive fullscreen toggle button node handle.
pub(crate) fn mount_frame_fullscreen_button(
    fullscreen_sig: Signal<bool>,
    is_exit: bool,
    tokens: ThemeTokens,
) -> NodeId {
    let hovered: Signal<bool> = Signal::new(false);
    let pressed: Signal<bool> = Signal::new(false);
    let on_enter = move |_: &UiEvent| {
        let _: bool = hovered.set_if_changed(true);
    };
    let on_leave = move |_: &UiEvent| {
        let _: bool = hovered.set_if_changed(false);
        let _: bool = pressed.set_if_changed(false);
    };
    let on_down = move |_: &UiEvent| {
        let _: bool = pressed.set_if_changed(true);
    };
    let on_up = move |_: &UiEvent| {
        let _: bool = pressed.set_if_changed(false);
    };
    let on_toggle = move |_: &UiEvent| {
        let _: bool = fullscreen_sig.set_if_changed(!is_exit);
    };
    let btn_style = move || -> Style {
        let dark_tok: ThemeTokens =
            ThemeTokens::resolve(use_live_tokens(tokens).get_scheme(), ThemeMode::Dark);
        let dark_p: ThemePalette = dark_tok.get_palette();
        let dark_g: ThemeGeometry = dark_tok.get_geometry();
        let surface: SurfaceColors = dark_p.interaction_colors(
            InteractionRole::OutlineSurface,
            false,
            hovered.get(),
            pressed.get(),
        );
        style! {
            FlexDirection::Row
            Width(Length::Px(GAME_VIEWPORT_FS_BTN_SIZE))
            Height(Length::Px(GAME_VIEWPORT_FS_BTN_SIZE))
            JustifyContent::Center
            AlignItems::Center
            Radius(RADIUS_PILL)
            Background(surface.get_bg().with_alpha(232))
            Border::new(dark_g.get_border_width(), surface.get_border())
            CursorIcon::Pointer
            PointerEvents::Auto
            StopEventPropagation(true)
        }
    };
    let icon_name: EuvIconName = if is_exit {
        EuvIconName::Minimize
    } else {
        EuvIconName::Maximize
    };
    let paint_icon = move |bounds: Rect, display_list: &mut DisplayList| {
        let dark_tok: ThemeTokens =
            ThemeTokens::resolve(live_tokens_untracked(tokens).get_scheme(), ThemeMode::Dark);
        let surface: SurfaceColors = dark_tok.get_palette().interaction_colors(
            InteractionRole::OutlineSurface,
            false,
            false,
            false,
        );
        draw_euv_icon(icon_name, bounds, display_list, surface.get_fg());
    };
    let icon_canvas_style: Style = style! {
        Width(Length::Px(GAME_VIEWPORT_FS_ICON_SIZE))
        Height(Length::Px(GAME_VIEWPORT_FS_ICON_SIZE))
    };
    let label: String = if is_exit {
        GAME_VIEWPORT_EXIT_FS_LABEL.to_string()
    } else {
        GAME_VIEWPORT_ENTER_FS_LABEL.to_string()
    };
    view! {
        row {
            bind_style: btn_style
            role: A11yRole::Button
            a11y_label: label
            on_pointer_enter: on_enter
            on_pointer_leave: on_leave
            on_pointer_down: on_down
            on_pointer_up: on_up
            on_click: on_toggle
            canvas {
                caching: CanvasCaching::RetainedStatic
                style: icon_canvas_style
                painter: paint_icon
            }
        }
    }
}
