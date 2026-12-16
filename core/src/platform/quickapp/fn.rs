use super::*;

/// Converts a QuickApp design-space coordinate (`designWidth = 750px`) into EUV logical dp.
///
/// # Arguments
///
/// - `f32` - Coordinate in QuickApp design pixels (`0..=design_width`).
/// - `&QuickAppDeviceMetrics` - Active QuickApp device screen and density metrics.
///
/// # Returns
///
/// - `f32` - Equivalent EUV logical coordinate in dp.
#[must_use]
pub(crate) fn quickapp_design_px_to_dp(design_px: f32, metrics: &QuickAppDeviceMetrics) -> f32 {
    if !design_px.is_finite() {
        return 0.0;
    }
    let dw: f32 = if metrics.get_design_width().is_finite() && metrics.get_design_width() > 0.0 {
        metrics.get_design_width()
    } else {
        QUICKAPP_DESIGN_WIDTH_PX
    };
    let density: f32 =
        if metrics.get_screen_density().is_finite() && metrics.get_screen_density() >= 0.75 {
            metrics.get_screen_density()
        } else {
            1.0
        };
    let logical_screen_w: f32 = (metrics.get_screen_width_px().max(1) as f32) / density;
    design_px * (logical_screen_w / dw)
}

/// Resolves logical `SafeAreaInsets` from QuickApp physical status-bar and navigation-bar heights.
///
/// # Arguments
///
/// - `&QuickAppDeviceMetrics` - QuickApp device display metrics.
///
/// # Returns
///
/// - `SafeAreaInsets` - Sanitized safe-area insets in logical dp.
#[must_use]
pub(crate) fn resolve_quickapp_safe_area(metrics: &QuickAppDeviceMetrics) -> SafeAreaInsets {
    let density: f32 =
        if metrics.get_screen_density().is_finite() && metrics.get_screen_density() >= 0.75 {
            metrics.get_screen_density()
        } else {
            1.0
        };
    let top: f32 = (metrics.get_status_bar_height_px() as f32) / density;
    let bottom: f32 = (metrics.get_nav_bar_height_px() as f32) / density;
    SafeAreaInsets::new(top.max(0.0), 0.0, bottom.max(0.0), 0.0)
}
