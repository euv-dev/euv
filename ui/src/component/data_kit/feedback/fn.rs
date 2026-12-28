use super::*;

/// Draws the vector status emblem for `EuvResult` directly into `display_list` with WCAG-safe surface contrast.
///
/// # Arguments
///
/// - `EuvResultStatus` - Semantic result status variant.
/// - `Rect` - Target logical bounds of the emblem canvas.
/// - `&mut DisplayList` - Destination vector draw command list.
/// - `ThemePalette` - Live theme palette.
pub(crate) fn draw_result_status_emblem(
    status: EuvResultStatus,
    bounds: Rect,
    display_list: &mut DisplayList,
    palette: ThemePalette,
) {
    let surface: SurfaceColors = match status {
        EuvResultStatus::Success => palette.surface(SurfaceRole::Success),
        EuvResultStatus::Info => palette.surface(SurfaceRole::Primary),
        EuvResultStatus::Warning => palette.surface(SurfaceRole::Warning),
        EuvResultStatus::Error => palette.surface(SurfaceRole::Destructive),
        EuvResultStatus::Custom(colors) => colors,
    };
    let side: f32 = bounds.get_width().min(bounds.get_height()).max(16.0);
    let cx: f32 = bounds.get_x() + bounds.get_width() * 0.5;
    let cy: f32 = bounds.get_y() + bounds.get_height() * 0.5;
    let radius: f32 = side * 0.46;
    let stroke: f32 = (side * 0.08).clamp(2.0, 4.0);
    display_list.push(DrawCommand::Circle {
        center: Point::new(cx, cy),
        radius,
        color: surface.get_bg(),
    });
    let fg: Color = surface.get_fg();
    match status {
        EuvResultStatus::Success => {
            display_list.push(DrawCommand::Line {
                from: Point::new(cx - radius * 0.42, cy + radius * 0.02),
                to: Point::new(cx - radius * 0.1, cy + radius * 0.34),
                color: fg,
                width: stroke,
            });
            display_list.push(DrawCommand::Line {
                from: Point::new(cx - radius * 0.1, cy + radius * 0.34),
                to: Point::new(cx + radius * 0.44, cy - radius * 0.3),
                color: fg,
                width: stroke,
            });
        }
        EuvResultStatus::Info => {
            display_list.push(DrawCommand::Circle {
                center: Point::new(cx, cy - radius * 0.36),
                radius: stroke * 0.65,
                color: fg,
            });
            display_list.push(DrawCommand::Line {
                from: Point::new(cx, cy - radius * 0.08),
                to: Point::new(cx, cy + radius * 0.42),
                color: fg,
                width: stroke,
            });
        }
        EuvResultStatus::Warning => {
            display_list.push(DrawCommand::Line {
                from: Point::new(cx, cy - radius * 0.4),
                to: Point::new(cx, cy + radius * 0.12),
                color: fg,
                width: stroke,
            });
            display_list.push(DrawCommand::Circle {
                center: Point::new(cx, cy + radius * 0.38),
                radius: stroke * 0.65,
                color: fg,
            });
        }
        EuvResultStatus::Error => {
            let arm: f32 = radius * 0.36;
            display_list.push(DrawCommand::Line {
                from: Point::new(cx - arm, cy - arm),
                to: Point::new(cx + arm, cy + arm),
                color: fg,
                width: stroke,
            });
            display_list.push(DrawCommand::Line {
                from: Point::new(cx + arm, cy - arm),
                to: Point::new(cx - arm, cy + arm),
                color: fg,
                width: stroke,
            });
        }
        EuvResultStatus::Custom(_) => {
            display_list.push(DrawCommand::Circle {
                center: Point::new(cx, cy),
                radius: radius * 0.36,
                color: fg,
            });
        }
    }
}

/// Draws the vector empty-state tray illustration directly into `display_list`.
///
/// # Arguments
///
/// - `Option<EuvIconName>` - Optional custom built-in vector icon glyph.
/// - `Rect` - Target logical bounds of the illustration canvas.
/// - `&mut DisplayList` - Destination vector draw command list.
/// - `ThemePalette` - Live theme palette.
pub(crate) fn draw_empty_state_illustration(
    icon: Option<EuvIconName>,
    bounds: Rect,
    display_list: &mut DisplayList,
    palette: ThemePalette,
) {
    let muted_s: SurfaceColors = palette.surface(SurfaceRole::Muted);
    let side: f32 = bounds.get_width().min(bounds.get_height()).max(20.0);
    let cx: f32 = bounds.get_x() + bounds.get_width() * 0.5;
    let cy: f32 = bounds.get_y() + bounds.get_height() * 0.5;
    display_list.push(DrawCommand::Circle {
        center: Point::new(cx, cy),
        radius: side * 0.48,
        color: muted_s.get_bg(),
    });
    if let Some(icon_name) = icon {
        let inset: f32 = side * 0.24;
        let inner: Rect = Rect::new(
            cx - side * 0.5 + inset,
            cy - side * 0.5 + inset,
            side - inset * 2.0,
            side - inset * 2.0,
        );
        draw_euv_icon(icon_name, inner, display_list, muted_s.get_fg());
        return;
    }
    let ink: Color = muted_s.get_fg();
    let tray_w: f32 = side * 0.52;
    let tray_h: f32 = side * 0.34;
    let tray_x: f32 = cx - tray_w * 0.5;
    let tray_y: f32 = cy - tray_h * 0.36;
    display_list.push(DrawCommand::FillRoundedRect {
        rect: Rect::new(tray_x, tray_y, tray_w, tray_h),
        color: palette.get_card(),
        radius: CornerRadius::all(6.0),
        border: Border::new(1.8, ink),
    });
    display_list.push(DrawCommand::Line {
        from: Point::new(tray_x + tray_w * 0.16, tray_y + tray_h * 0.52),
        to: Point::new(tray_x + tray_w * 0.84, tray_y + tray_h * 0.52),
        color: palette.get_primary(),
        width: 1.8,
    });
    display_list.push(DrawCommand::Circle {
        center: Point::new(cx, tray_y - side * 0.12),
        radius: 3.0,
        color: palette.get_primary(),
    });
}
