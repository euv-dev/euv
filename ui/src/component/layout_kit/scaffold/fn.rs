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
    let clamped_min: f32 = safe_min.min(GAME_VIEWPORT_MAX_INLINE_HEIGHT);
    let max_from_vh: f32 = (vh - GAME_VIEWPORT_CHROME_RESERVE)
        .max(clamped_min)
        .min(GAME_VIEWPORT_MAX_INLINE_HEIGHT);
    from_aspect.clamp(clamped_min, max_from_vh)
}

/// Mounts the unified icon-only fullscreen enter/exit button matching `EuvEChart` pixel-for-pixel.
///
/// # Arguments
///
/// - `Signal<bool>` - Controlled fullscreen active signal.
/// - `bool` - When `true`, renders the exit-fullscreen collapse icon; otherwise renders enter-fullscreen expand.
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
    if is_exit {
        EuvFullscreenButton::exit(tokens)
            .fullscreen_sig(fullscreen_sig)
            .mount()
    } else {
        EuvFullscreenButton::enter(tokens)
            .fullscreen_sig(fullscreen_sig)
            .hide_when_fullscreen(fullscreen_sig)
            .mount()
    }
}
