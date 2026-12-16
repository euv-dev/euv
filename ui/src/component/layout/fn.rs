use super::*;

/// Applies the responsive grid policy to a wrapped action row without allocating row vectors.
///
/// # Arguments
///
/// - `&mut SceneTree` - Retained tree containing the controls.
/// - `&[NodeId]` - Ordered child handles.
/// - `u16` - Maximum columns at this breakpoint.
///
/// # Returns
///
/// - `bool` - Whether any flex sizing changed.
pub(crate) fn apply_balanced_row_basis(
    tree: &mut SceneTree,
    children: &[NodeId],
    max_per_row: u16,
) -> bool {
    let cols: usize = usize::from(EuvResponsiveGrid::resolve_balanced_columns(
        children.len(),
        max_per_row,
    ));
    let mut remaining: &[NodeId] = children;
    let mut changed: bool = false;
    while !remaining.is_empty() {
        let count: usize = EuvResponsiveGrid::balanced_row_len(remaining.len(), cols);
        let (row, rest): (&[NodeId], &[NodeId]) = remaining.split_at(count);
        remaining = rest;
        let basis: Length = Length::Percent(if count == 1 {
            100.0
        } else {
            (100.0 / ((count + 1) as f32) + 2.0).min(48.0)
        });
        for &child_id in row {
            let Some(node) = tree.get_node_mut(child_id) else {
                continue;
            };
            let layout: &mut LayoutStyle = node.get_mut_style().get_mut_layout();
            if !matches!(layout.get_width(), Length::Auto) {
                continue;
            }
            let min_width: Length = layout.get_min_width();
            let constrained: bool = matches!(min_width, Length::Number(px) if px > 0.0);
            let target_basis: Length = if constrained { min_width } else { basis };
            let target_min: Length = if constrained {
                min_width
            } else {
                Length::Number(0.0)
            };
            if layout.get_flex_grow() != 1.0
                || layout.get_flex_shrink() != 1.0
                || layout.get_flex_basis() != target_basis
                || min_width != target_min
            {
                let _: &mut LayoutStyle = layout
                    .set_flex_grow(1.0)
                    .set_flex_shrink(1.0)
                    .set_flex_basis(target_basis)
                    .set_min_width(target_min);
                changed = true;
            }
        }
    }
    changed
}

/// Computes the next quantized integer FPS HUD bucket, suppressing sub-1 FPS jitter and idle updates.
///
/// # Arguments
///
/// - `u16` - Previously committed quantized FPS bucket (`0` denotes idle).
/// - `f32` - Latest raw live FPS telemetry sample.
/// - `bool` - Whether the application runner is currently idle.
///
/// # Returns
///
/// - `u16` - Next quantized integer FPS bucket (`0` when idle, unchanged when active delta `< 1`).
#[must_use]
pub(crate) fn resolve_shell_fps_bucket(prev_bucket: u16, raw_fps: f32, is_idle: bool) -> u16 {
    if is_idle || !raw_fps.is_finite() || raw_fps <= SHELL_FPS_ACTIVE_THRESHOLD {
        return 0;
    }
    let clamped: f32 = raw_fps.clamp(1.0, 999.0);
    if prev_bucket == 0 {
        return clamped.round() as u16;
    }
    if (clamped - (prev_bucket as f32)).abs() < 1.0 {
        prev_bucket
    } else {
        clamped.round() as u16
    }
}

/// Computes the next quantized display refresh rate bucket in whole Hertz, suppressing sub-1 Hz jitter.
///
/// # Arguments
///
/// - `u16` - Previously committed refresh rate bucket (`0` when uninitialized).
/// - `f32` - Latest raw display refresh rate sample in Hertz.
///
/// # Returns
///
/// - `u16` - Quantized integer refresh rate in `30..=480` Hertz.
#[must_use]
pub(crate) fn resolve_shell_hz_bucket(prev_hz: u16, raw_hz: f32) -> u16 {
    let clamped: f32 = if raw_hz.is_finite() {
        raw_hz.clamp(30.0, 480.0)
    } else {
        60.0
    };
    if prev_hz == 0 {
        return clamped.round() as u16;
    }
    if (clamped - (prev_hz as f32)).abs() < 1.0 {
        prev_hz
    } else {
        clamped.round() as u16
    }
}

/// Formats the compact mobile top-bar FPS badge text for a quantized integer FPS bucket.
///
/// # Arguments
///
/// - `u16` - Quantized integer FPS bucket (`0` denotes idle).
///
/// # Returns
///
/// - `String` - Formatted badge label (`"Idle"` or whole-integer FPS).
#[must_use]
pub(crate) fn format_shell_fps_mobile_label(fps_bucket: u16) -> String {
    if fps_bucket == 0 {
        SHELL_FPS_IDLE_LABEL.to_string()
    } else {
        format!("{fps_bucket}")
    }
}

/// Formats the desktop top-bar FPS badge text for quantized FPS and display refresh rate buckets.
///
/// # Arguments
///
/// - `u16` - Quantized integer FPS bucket (`0` denotes idle).
/// - `u16` - Quantized display refresh rate in whole Hertz.
///
/// # Returns
///
/// - `String` - Formatted desktop badge label (`"Idle · 60Hz"` or `"120 · 120Hz"`).
#[must_use]
pub(crate) fn format_shell_fps_desktop_label(fps_bucket: u16, hz_bucket: u16) -> String {
    if fps_bucket == 0 {
        format!("{SHELL_FPS_IDLE_LABEL} · {hz_bucket}Hz")
    } else {
        format!("{fps_bucket} · {hz_bucket}Hz")
    }
}
