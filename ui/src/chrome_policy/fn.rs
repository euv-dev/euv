use super::*;

/// Computes the vertical signal/camera clearance inside a right or left hardware safe-area strip so vertical navigation never overlaps OS clock/signal indicators.
///
/// # Arguments
///
/// - `f32` - Logical viewport width in dp.
/// - `f32` - Logical viewport height in dp.
/// - `SafeAreaInsets` - Hardware safe-area insets.
///
/// # Returns
///
/// - `f32` - Top Y clearance in logical dp inside the side safe-area rail.
#[must_use]
pub fn compute_side_rail_signal_clearance(vp_w: f32, vp_h: f32, safe: SafeAreaInsets) -> f32 {
    let base_top: f32 = safe.get_top().max(0.0);
    if vp_h >= vp_w {
        base_top.max(CHROME_SIDE_RAIL_SIGNAL_CLEARANCE_PORTRAIT)
    } else {
        base_top.max(CHROME_SIDE_RAIL_SIGNAL_CLEARANCE_LANDSCAPE)
    }
}

/// Resolves the canonical `NavDockPresentation` (`placement`, `orientation`, `icon_only`) shared by `EuvAppShell` and `EuvBottomNav`.
///
/// # Arguments
///
/// - `Size` - Active logical viewport size.
/// - `SafeAreaInsets` - Active hardware safe-area insets.
///
/// # Returns
///
/// - `NavDockPresentation` - Dock orientation and compact icon-only state.
#[must_use]
pub fn resolve_nav_dock_presentation(
    viewport: Size,
    safe_area: SafeAreaInsets,
) -> NavDockPresentation {
    let metrics: ShellViewportMetrics = ShellViewportMetrics::new(
        viewport.get_width(),
        viewport.get_height(),
        safe_area,
        true,
        false,
        false,
        viewport.get_width() < 640.0,
    );
    let resolved: ResolvedChromeLayout = EuvChromeLayoutPolicy::resolve(&metrics);
    NavDockPresentation {
        placement: resolved.get_dock_placement(),
        orientation: resolved.get_dock_orientation(),
        icon_only: resolved.get_dock_icon_only(),
    }
}

/// Resolves unified fullscreen safe-area and display corner-radius padding for all fullscreen portals and rich components.
///
/// Keeps immersive canvases edge-to-edge while guaranteeing every close button, toolbar action, and interactive corner stays cleanly inside large curved display corners, notches, Dynamic Islands, and side signal rails.
///
/// # Arguments
///
/// - `Size` - Active logical viewport size.
/// - `SafeAreaInsets` - Hardware safe-area insets reported by the host OS.
///
/// # Returns
///
/// - `FullscreenSafeLayout` - Header, footer, and body safe padding plus corner clearance.
#[must_use]
pub fn resolve_fullscreen_safe_layout(
    viewport: Size,
    safe: SafeAreaInsets,
) -> FullscreenSafeLayout {
    let vp_w: f32 = viewport.get_width().max(CHROME_MIN_VIEWPORT_CLAMP);
    let vp_h: f32 = viewport.get_height().max(CHROME_MIN_VIEWPORT_CLAMP);
    let top_raw: f32 = safe.get_top().max(0.0);
    let right_raw: f32 = safe.get_right().max(0.0);
    let bottom_raw: f32 = safe.get_bottom().max(0.0);
    let left_raw: f32 = safe.get_left().max(0.0);
    let is_watch: bool = vp_w < CHROME_WATCH_VIEWPORT_MAX || vp_h < CHROME_WATCH_VIEWPORT_MAX;
    let has_hw_safe_v: bool = top_raw > 0.5 || bottom_raw > 0.5;
    let has_hw_safe_h: bool = right_raw > 0.5 || left_raw > 0.5;
    let has_hw_safe: bool = has_hw_safe_v || has_hw_safe_h;
    if is_watch {
        let dial_pad: f32 = (vp_w.min(vp_h) * 0.14).clamp(18.0, 36.0);
        let h_pad: f32 = left_raw.max(right_raw).max(dial_pad);
        let v_top: f32 = top_raw.max(dial_pad);
        let v_bot: f32 = bottom_raw.max(dial_pad);
        return FullscreenSafeLayout {
            header_padding: Edges::new(v_top, h_pad, SPACE_XS, h_pad),
            footer_padding: Edges::new(SPACE_XS, h_pad, v_bot, h_pad),
            body_padding: Edges::new(0.0, h_pad * 0.5, v_bot * 0.5, h_pad * 0.5),
            corner_clearance: dial_pad,
        };
    }
    if !has_hw_safe {
        return FullscreenSafeLayout {
            header_padding: Edges::new(SPACE_SM, SPACE_MD, SPACE_SM, SPACE_MD),
            footer_padding: Edges::new(SPACE_SM, SPACE_MD, SPACE_SM, SPACE_MD),
            body_padding: Edges::all(0.0),
            corner_clearance: 0.0,
        };
    }
    let top_clear: f32 = top_raw.max(CHROME_FULLSCREEN_CORNER_V_MIN);
    let bot_clear: f32 = bottom_raw.max(CHROME_FULLSCREEN_CORNER_V_MIN);
    let left_clear: f32 = left_raw.max(CHROME_FULLSCREEN_CORNER_H_MIN);
    let right_clear: f32 = right_raw.max(CHROME_FULLSCREEN_CORNER_H_MIN);
    let header_padding: Edges = Edges::new(
        top_clear + SPACE_SM,
        right_clear + SPACE_SM,
        SPACE_SM,
        left_clear + SPACE_SM,
    );
    let footer_padding: Edges = Edges::new(
        SPACE_SM,
        right_clear + SPACE_SM,
        bot_clear + SPACE_SM,
        left_clear + SPACE_SM,
    );
    let body_padding: Edges = Edges::new(0.0, right_raw, bottom_raw, left_raw);
    FullscreenSafeLayout {
        header_padding,
        footer_padding,
        body_padding,
        corner_clearance: CHROME_FULLSCREEN_CORNER_H_MIN,
    }
}
