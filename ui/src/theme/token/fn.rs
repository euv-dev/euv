use super::*;

/// Computes the concentric inner corner radius for a child inset `inset` px inside a container of radius `outer`.
///
/// # Arguments
///
/// - `f32` - Outer container corner radius in logical pixels.
/// - `f32` - Uniform inset between the container edge and the child in logical pixels.
///
/// # Returns
///
/// - `f32` - Inner radius `(outer - inset).max(2.0)` (full pills stay full pills).
#[must_use]
pub(crate) fn concentric_radius(outer: f32, inset: f32) -> f32 {
    if outer >= RADIUS_PILL {
        RADIUS_PILL
    } else {
        (outer - inset).max(2.0)
    }
}

/// Builds the 256-entry compile-time sRGB-to-linear lookup table for O(1) WCAG luminance evaluation.
///
/// # Returns
///
/// - `[f32; 256]` - Exact linear-light intensities indexed by 8-bit sRGB channel value.
pub(crate) const fn build_srgb_to_linear_lut() -> [f32; 256] {
    let mut table: [f32; 256] = [0.0; 256];
    let mut idx: usize = 0;
    while idx < 256 {
        table[idx] = srgb_channel_to_linear(idx as u8);
        idx += 1;
    }
    table
}

/// Converts one 8-bit sRGB channel into linear-light intensity (WCAG 2.1) using pure `const fn` arithmetic.
///
/// # Arguments
///
/// - `u8` - sRGB channel value.
///
/// # Returns
///
/// - `f32` - Linear channel intensity in `[0.0, 1.0]`.
pub(crate) const fn srgb_channel_to_linear(channel: u8) -> f32 {
    let char_item: f32 = channel as f32 / 255.0;
    if char_item <= 0.04045 {
        return char_item / 12.92;
    }
    let pos_x: f32 = (char_item + 0.055) / 1.055;
    let x2: f32 = pos_x * pos_x;
    let mut pos_y: f32 = 0.75;
    let mut step: usize = 0;
    while step < 12 {
        let y4: f32 = pos_y * pos_y * pos_y * pos_y;
        pos_y = (4.0 * pos_y + x2 / y4) * 0.2;
        step += 1;
    }
    x2 * pos_y
}

/// Computes the WCAG 2.1 relative luminance from 8-bit sRGB channels in `const` contexts.
///
/// # Arguments
///
/// - `u8` - Red channel.
/// - `u8` - Green channel.
/// - `u8` - Blue channel.
///
/// # Returns
///
/// - `f32` - Relative luminance in `[0.0, 1.0]`.
#[must_use]
pub(crate) const fn relative_luminance_rgb(red_val: u8, green_val: u8, blue_val: u8) -> f32 {
    0.2126 * srgb_channel_to_linear(red_val)
        + 0.7152 * srgb_channel_to_linear(green_val)
        + 0.0722 * srgb_channel_to_linear(blue_val)
}

/// Computes the WCAG 2.1 contrast ratio between two opaque 24-bit RGB hex colors in `const` contexts.
///
/// # Arguments
///
/// - `u32` - First `0xRRGGBB` color.
/// - `u32` - Second `0xRRGGBB` color.
///
/// # Returns
///
/// - `f32` - Contrast ratio in `[1.0, 21.0]`.
#[must_use]
pub(crate) const fn contrast_ratio_hex(lhs: u32, rhs: u32) -> f32 {
    let l1: f32 = relative_luminance_rgb(
        ((lhs >> 16) & 0xFF) as u8,
        ((lhs >> 8) & 0xFF) as u8,
        (lhs & 0xFF) as u8,
    );
    let l2: f32 = relative_luminance_rgb(
        ((rhs >> 16) & 0xFF) as u8,
        ((rhs >> 8) & 0xFF) as u8,
        (rhs & 0xFF) as u8,
    );
    if l1 >= l2 {
        (l1 + 0.05) / (l2 + 0.05)
    } else {
        (l2 + 0.05) / (l1 + 0.05)
    }
}

/// Computes the WCAG 2.1 relative luminance of an opaque color (alpha ignored) via the compile-time 256-entry sRGB LUT.
///
/// # Arguments
///
/// - `Color` - Source color.
///
/// # Returns
///
/// - `f32` - Relative luminance in `[0.0, 1.0]`.
#[inline(always)]
#[must_use]
pub(crate) fn relative_luminance(color: Color) -> f32 {
    let bytes: [u8; 4] = color.to_rgba_bytes();
    0.2126 * SRGB_TO_LINEAR_LUT[bytes[0] as usize]
        + 0.7152 * SRGB_TO_LINEAR_LUT[bytes[1] as usize]
        + 0.0722 * SRGB_TO_LINEAR_LUT[bytes[2] as usize]
}

/// Composites a (possibly translucent) foreground color over an opaque background (source-over).
///
/// # Arguments
///
/// - `Color` - Foreground color with alpha.
/// - `Color` - Background color (treated as opaque).
///
/// # Returns
///
/// - `Color` - Opaque composited color.
#[inline(always)]
#[must_use]
pub(crate) fn blend_over(fg: Color, bg: Color) -> Color {
    if fg.get_alpha() == 255 {
        return fg;
    }
    fg.blend_over(bg.with_alpha(255))
}

/// Linearly mixes two opaque RGB colors in `const` contexts using an 8-bit weight `rhs_weight` in `0..=255`.
///
/// # Arguments
///
/// - `Color` - Base color (`weight = 255 - rhs_weight`).
/// - `Color` - Target color (`weight = rhs_weight`).
/// - `u8` - Interpolation factor toward `rhs` (`0` = `lhs`, `255` = `rhs`).
///
/// # Returns
///
/// - `Color` - Opaque interpolated color.
#[must_use]
pub(crate) const fn mix_rgb_const(lhs: Color, rhs: Color, rhs_weight: u8) -> Color {
    let lhs_rgba: [u8; 4] = lhs.to_rgba_bytes();
    let rhs_rgba: [u8; 4] = rhs.to_rgba_bytes();
    let w_rhs: u32 = rhs_weight as u32;
    let w_lhs: u32 = 255_u32.saturating_sub(w_rhs);
    let red: u8 = (((lhs_rgba[0] as u32) * w_lhs + (rhs_rgba[0] as u32) * w_rhs + 127) / 255) as u8;
    let green: u8 =
        (((lhs_rgba[1] as u32) * w_lhs + (rhs_rgba[1] as u32) * w_rhs + 127) / 255) as u8;
    let blue: u8 =
        (((lhs_rgba[2] as u32) * w_lhs + (rhs_rgba[2] as u32) * w_rhs + 127) / 255) as u8;
    Color::rgba(red, green, blue, 255)
}

/// Computes the WCAG 2.1 contrast ratio between two colors (`1.0` = identical, `21.0` = black on white).
///
/// `fg` is alpha-composited over `bg` first, so translucent text is measured as it is actually perceived.
///
/// # Arguments
///
/// - `Color` - Foreground color.
/// - `Color` - Background color.
///
/// # Returns
///
/// - `f32` - Contrast ratio in `[1.0, 21.0]`.
#[inline(always)]
#[must_use]
pub(crate) fn contrast_ratio(fg: Color, bg: Color) -> f32 {
    let opaque_bg: Color = if bg.get_alpha() == 255 {
        bg
    } else {
        bg.with_alpha(255)
    };
    let eff_fg: Color = if fg.get_alpha() == 255 {
        fg
    } else {
        fg.blend_over(opaque_bg)
    };
    let l1: f32 = relative_luminance(eff_fg);
    let l2: f32 = relative_luminance(opaque_bg);
    if l1 >= l2 {
        (l1 + 0.05) / (l2 + 0.05)
    } else {
        (l2 + 0.05) / (l1 + 0.05)
    }
}

/// Returns the live shared Reduced Motion signal slot, lazily creating it when absent or disposed.
///
/// # Returns
///
/// - `Signal<bool>` - Shared thread-local Reduced Motion signal.
fn reduced_motion_signal() -> Signal<bool> {
    REDUCED_MOTION_SIG.with(|slot: &RefCell<Option<Signal<bool>>>| {
        if let Ok(guard) = slot.try_borrow()
            && let Some(sig) = *guard
            && ReactiveRuntime::untracked(|| sig.try_get().is_some())
        {
            return sig;
        }
        let fresh: Signal<bool> = Signal::new(false);
        if let Ok(mut guard) = slot.try_borrow_mut() {
            *guard = Some(fresh);
        }
        fresh
    })
}

/// Returns the global reactive Reduced Motion signal shared by every `euv-ui` transition.
///
/// Setting it to `true` collapses every unified motion duration to `MOTION_REDUCED_SECS`.
///
/// # Returns
///
/// - `Signal<bool>` - Shared reactive Reduced Motion toggle.
#[must_use]
pub(crate) fn use_reduced_motion() -> Signal<bool> {
    reduced_motion_signal()
}

/// Returns whether global Reduced Motion is enabled without creating a reactive dependency.
///
/// # Returns
///
/// - `bool` - `true` while Reduced Motion is enabled.
#[must_use]
pub(crate) fn is_reduced_motion() -> bool {
    REDUCED_MOTION_SIG.with(|slot: &RefCell<Option<Signal<bool>>>| {
        let current: Option<Signal<bool>> = slot
            .try_borrow()
            .ok()
            .and_then(|guard: Ref<'_, Option<Signal<bool>>>| *guard);
        current
            .and_then(|sig: Signal<bool>| ReactiveRuntime::untracked(|| sig.try_get()))
            .unwrap_or(false)
    })
}

/// Enables or disables global Reduced Motion for every `euv-ui` transition.
///
/// # Arguments
///
/// - `bool` - `true` to collapse all unified motion durations to `MOTION_REDUCED_SECS`.
pub(crate) fn set_reduced_motion(enabled: bool) {
    let _: bool = reduced_motion_signal().set_if_changed(enabled);
}

/// Returns or lazily initializes the global thread-local reactive High Contrast signal.
///
/// # Returns
///
/// - `Signal<bool>` - Shared thread-local High Contrast signal.
fn high_contrast_signal() -> Signal<bool> {
    HIGH_CONTRAST_SIG.with(|slot: &RefCell<Option<Signal<bool>>>| {
        if let Ok(guard) = slot.try_borrow()
            && let Some(sig) = *guard
            && ReactiveRuntime::untracked(|| sig.try_get().is_some())
        {
            return sig;
        }
        let fresh: Signal<bool> = Signal::new(false);
        if let Ok(mut guard) = slot.try_borrow_mut() {
            *guard = Some(fresh);
        }
        fresh
    })
}

/// Returns the global reactive High Contrast signal shared by every `euv-ui` component.
///
/// # Returns
///
/// - `Signal<bool>` - Shared reactive High Contrast toggle.
#[must_use]
pub(crate) fn use_high_contrast() -> Signal<bool> {
    high_contrast_signal()
}

/// Returns whether global High Contrast mode is enabled without creating a reactive dependency.
///
/// # Returns
///
/// - `bool` - `true` while High Contrast mode is enabled.
#[must_use]
pub(crate) fn is_high_contrast() -> bool {
    HIGH_CONTRAST_SIG.with(|slot: &RefCell<Option<Signal<bool>>>| {
        let current: Option<Signal<bool>> = slot
            .try_borrow()
            .ok()
            .and_then(|guard: Ref<'_, Option<Signal<bool>>>| *guard);
        current
            .and_then(|sig: Signal<bool>| ReactiveRuntime::untracked(|| sig.try_get()))
            .unwrap_or(false)
    })
}

/// Enables or disables global High Contrast mode across `euv-ui`.
///
/// # Arguments
///
/// - `bool` - `true` to enable High Contrast accessibility rendering.
pub(crate) fn set_high_contrast(enabled: bool) {
    let _: bool = high_contrast_signal().set_if_changed(enabled);
}

/// Resolves a unified motion duration against the global Reduced Motion preference.
///
/// # Arguments
///
/// - `f32` - Base duration in seconds (`MOTION_MICRO_SECS`, `MOTION_STANDARD_SECS`, or `MOTION_EMPHASIZED_SECS`).
///
/// # Returns
///
/// - `f32` - `MOTION_REDUCED_SECS` while Reduced Motion is enabled, otherwise `base_secs`.
#[must_use]
pub(crate) fn motion_duration(base_secs: f32) -> f32 {
    if is_reduced_motion() {
        MOTION_REDUCED_SECS
    } else {
        base_secs
    }
}

/// Builds the unified smooth theme surface re-tint transition (`MOTION_STANDARD_SECS`, `MOTION_EASE_ENTER`, zero overshoot).
///
/// # Arguments
///
/// - `NodeId` - Target visible surface or card container node handle.
///
/// # Returns
///
/// - `NodeTransition` - Monotonic paint-only composite fade transition respecting Reduced Motion.
#[must_use]
pub(crate) fn theme_surface_transition(node: NodeId) -> NodeTransition {
    *NodeTransition::fade(
        node,
        THEME_TRANSITION_FROM_OPACITY,
        1.0,
        motion_duration(MOTION_STANDARD_SECS),
        false,
    )
    .set_easing(MOTION_EASE_ENTER)
}

/// Builds the unified smooth theme icon or swatch transition (`MOTION_STANDARD_SECS`, `MOTION_EASE_ENTER`, zero overshoot).
///
/// # Arguments
///
/// - `NodeId` - Target visible icon canvas or color swatch dot node handle.
///
/// # Returns
///
/// - `NodeTransition` - Monotonic fade + micro-scale transition respecting Reduced Motion.
#[must_use]
pub(crate) fn theme_icon_transition(node: NodeId) -> NodeTransition {
    let mut transition: NodeTransition = NodeTransition::fade(
        node,
        THEME_ICON_FROM_OPACITY,
        1.0,
        motion_duration(MOTION_STANDARD_SECS),
        false,
    );
    let _: &mut NodeTransition = transition
        .set_from_scale(THEME_ICON_FROM_SCALE)
        .set_to_scale(1.0)
        .set_easing(MOTION_EASE_ENTER);
    transition
}

/// Builds the unified smooth `EuvSegmented` active pill selection transition (`MOTION_STANDARD_SECS`, `MOTION_EASE_ENTER`, zero overshoot).
///
/// # Arguments
///
/// - `NodeId` - Newly active segment tab node handle.
/// - `f32` - Directional horizontal starting offset in logical pixels clamped to `[-SEGMENTED_PILL_SLIDE_OFFSET_PX, SEGMENTED_PILL_SLIDE_OFFSET_PX]`.
///
/// # Returns
///
/// - `NodeTransition` - Monotonic directional glide + fade + micro-scale transition respecting Reduced Motion.
#[must_use]
pub(crate) fn segmented_pill_transition(node: NodeId, from_offset_x: f32) -> NodeTransition {
    let clamped_x: f32 = from_offset_x.clamp(
        -SEGMENTED_PILL_SLIDE_OFFSET_PX,
        SEGMENTED_PILL_SLIDE_OFFSET_PX,
    );
    let mut transition: NodeTransition = NodeTransition::slide_fade(
        node,
        Point::new(clamped_x, 0.0),
        Point::new(0.0, 0.0),
        SEGMENTED_PILL_FROM_OPACITY,
        1.0,
        motion_duration(MOTION_STANDARD_SECS),
        false,
    );
    let _: &mut NodeTransition = transition
        .set_from_scale(SEGMENTED_PILL_FROM_SCALE)
        .set_to_scale(1.0)
        .set_easing(MOTION_EASE_ENTER);
    transition
}

/// Builds the unified smooth dropdown enter transition shared by theme palette selectors (`MOTION_STANDARD_SECS`, `MOTION_EASE_ENTER`).
///
/// # Arguments
///
/// - `NodeId` - Target dropdown menu panel node handle.
///
/// # Returns
///
/// - `NodeTransition` - Monotonic downward slide + fade + scale transition respecting Reduced Motion.
#[must_use]
pub(crate) fn theme_dropdown_enter_transition(node: NodeId) -> NodeTransition {
    let mut transition: NodeTransition = NodeTransition::slide_fade(
        node,
        Point::new(0.0, -THEME_DROPDOWN_SLIDE_OFFSET_Y),
        Point::new(0.0, 0.0),
        THEME_DROPDOWN_FROM_OPACITY,
        1.0,
        motion_duration(MOTION_STANDARD_SECS),
        false,
    );
    let _: &mut NodeTransition = transition
        .set_from_scale(THEME_DROPDOWN_CLOSED_SCALE)
        .set_to_scale(1.0)
        .set_easing(MOTION_EASE_ENTER);
    transition
}

/// Starts `theme_surface_transition(node)` on `tree` only when `node` is alive and currently visible.
///
/// # Arguments
///
/// - `&mut SceneTree` - Mutable retained scene tree.
/// - `NodeId` - Target surface container node handle.
pub(crate) fn start_theme_surface_transition(tree: &mut SceneTree, node: NodeId) {
    if tree.is_node_visible(node) {
        tree.start_transition(theme_surface_transition(node));
    }
}

/// Starts `theme_icon_transition(node)` on `tree` only when `node` is alive and currently visible.
///
/// # Arguments
///
/// - `&mut SceneTree` - Mutable retained scene tree.
/// - `NodeId` - Target icon canvas or swatch node handle.
pub(crate) fn start_theme_icon_transition(tree: &mut SceneTree, node: NodeId) {
    if tree.is_node_visible(node) {
        tree.start_transition(theme_icon_transition(node));
    }
}

/// Starts `theme_dropdown_enter_transition(node)` on `tree` only when `node` is alive and currently visible.
///
/// # Arguments
///
/// - `&mut SceneTree` - Mutable retained scene tree.
/// - `NodeId` - Target dropdown panel node handle.
pub(crate) fn start_theme_dropdown_enter_transition(tree: &mut SceneTree, node: NodeId) {
    if tree.is_node_visible(node) {
        tree.start_transition(theme_dropdown_enter_transition(node));
    }
}

/// Cancels any active theme transition on `node` and restores full opacity and identity transform.
///
/// # Arguments
///
/// - `&mut SceneTree` - Mutable retained scene tree.
/// - `NodeId` - Target node handle.
pub(crate) fn cancel_theme_transition(tree: &mut SceneTree, node: NodeId) {
    tree.cancel_node_transitions(node);
    if let Some(target) = tree.get_node_mut(node) {
        let paint: &mut PaintStyle = target.get_mut_style().get_mut_paint();
        if (paint.get_opacity() - 1.0).abs() > f32::EPSILON
            || paint.get_transform() != Transform2D::default()
        {
            let _: &mut PaintStyle = paint.set_opacity(1.0).set_transform(Transform2D::default());
            tree.mark_dirty(node, DIRTY_COMPOSITE);
        }
    }
}
