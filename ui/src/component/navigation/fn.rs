use super::*;

/// Returns whether `haystack` contains `needle` using ASCII case-insensitive matching without allocating.
///
/// # Arguments
///
/// - `&str` - Text searched for the needle.
/// - `&str` - ASCII needle to find.
///
/// # Returns
///
/// - `bool` - Whether a case-insensitive match exists.
#[must_use]
pub(crate) fn contains_ascii_ignore_case(haystack: &str, needle: &str) -> bool {
    if needle.is_empty() {
        return true;
    }
    haystack
        .as_bytes()
        .windows(needle.len())
        .any(|window: &[u8]| window.eq_ignore_ascii_case(needle.as_bytes()))
}

/// Returns whether `haystack` ends with `needle` using ASCII case-insensitive matching without allocating.
///
/// # Arguments
///
/// - `&str` - Text searched for the suffix.
/// - `&str` - ASCII suffix to find.
///
/// # Returns
///
/// - `bool` - Whether a case-insensitive suffix match exists.
#[must_use]
pub(crate) fn ends_with_ascii_ignore_case(haystack: &str, needle: &str) -> bool {
    if needle.is_empty() {
        return true;
    }
    haystack
        .as_bytes()
        .get(haystack.len().saturating_sub(needle.len())..)
        .is_some_and(|suffix: &[u8]| suffix.eq_ignore_ascii_case(needle.as_bytes()))
}

/// Draws a crisp anti-aliased vector icon for a floating `EuvBottomNav` tab item.
///
/// # Arguments
///
/// - `Rect` - Logical bounds of the icon canvas box.
/// - `&mut DisplayList` - Active draw command list.
/// - `&str` - Tab route path used for icon selection.
/// - `&str` - Tab display label used for icon selection.
/// - `Color` - Foreground stroke and fill color.
pub(crate) fn draw_bottom_nav_icon(
    bounds: Rect,
    display_list: &mut DisplayList,
    path: &str,
    label: &str,
    color: Color,
) {
    let cx: f32 = bounds.get_x() + bounds.get_width() * 0.5;
    let cy: f32 = bounds.get_y() + bounds.get_height() * 0.5;
    let stroke: f32 = 1.65;
    if path.eq_ignore_ascii_case("/")
        || contains_ascii_ignore_case(path, NAV_ICON_HOME)
        || contains_ascii_ignore_case(path, NAV_ICON_OVERVIEW)
        || contains_ascii_ignore_case(label, NAV_ICON_HOME)
    {
        let top: Point = Point::new(cx, cy - 6.5);
        let roof_l: Point = Point::new(cx - 7.0, cy - 0.5);
        let roof_r: Point = Point::new(cx + 7.0, cy - 0.5);
        let wall_tl: Point = Point::new(cx - 5.0, cy - 2.2);
        let wall_bl: Point = Point::new(cx - 5.0, cy + 6.0);
        let wall_br: Point = Point::new(cx + 5.0, cy + 6.0);
        let wall_tr: Point = Point::new(cx + 5.0, cy - 2.2);
        display_list.push(DrawCommand::Line {
            from: roof_l,
            to: top,
            color,
            width: stroke,
        });
        display_list.push(DrawCommand::Line {
            from: top,
            to: roof_r,
            color,
            width: stroke,
        });
        display_list.push(DrawCommand::Line {
            from: wall_tl,
            to: wall_bl,
            color,
            width: stroke,
        });
        display_list.push(DrawCommand::Line {
            from: wall_bl,
            to: wall_br,
            color,
            width: stroke,
        });
        display_list.push(DrawCommand::Line {
            from: wall_br,
            to: wall_tr,
            color,
            width: stroke,
        });
        display_list.push(DrawCommand::FillRoundedRect {
            rect: Rect::new(cx - 1.6, cy + 1.5, 3.2, 4.5),
            color,
            radius: CornerRadius::new(1.0, 1.0, 0.0, 0.0),
            border: Border::default(),
        });
        return;
    }
    if contains_ascii_ignore_case(path, NAV_ICON_MARKDOWN)
        || contains_ascii_ignore_case(path, NAV_ICON_DOCS)
        || contains_ascii_ignore_case(label, NAV_ICON_DOCS)
    {
        display_list.push(DrawCommand::FillRoundedRect {
            rect: Rect::new(cx - 5.5, cy - 6.5, 11.0, 13.0),
            color: COLOR_TRANSPARENT,
            radius: CornerRadius::all(2.4),
            border: Border::new(1.5, color),
        });
        display_list.push(DrawCommand::Line {
            from: Point::new(cx - 2.8, cy - 2.8),
            to: Point::new(cx + 2.8, cy - 2.8),
            color,
            width: 1.4,
        });
        display_list.push(DrawCommand::Line {
            from: Point::new(cx - 2.8, cy),
            to: Point::new(cx + 2.8, cy),
            color,
            width: 1.4,
        });
        display_list.push(DrawCommand::Line {
            from: Point::new(cx - 2.8, cy + 2.8),
            to: Point::new(cx + 1.0, cy + 2.8),
            color,
            width: 1.4,
        });
        return;
    }
    if contains_ascii_ignore_case(path, NAV_ICON_CASES)
        || contains_ascii_ignore_case(path, NAV_ICON_FORMS)
        || ends_with_ascii_ignore_case(path, NAV_ICON_LAB_SUFFIX)
        || contains_ascii_ignore_case(label, NAV_ICON_CASES)
    {
        let sz: f32 = 5.2;
        let gap: f32 = 1.6;
        let x0: f32 = cx - sz - gap * 0.5;
        let x1: f32 = cx + gap * 0.5;
        let y0: f32 = cy - sz - gap * 0.5;
        let y1: f32 = cy + gap * 0.5;
        for (rx, ry) in [(x0, y0), (x1, y0), (x0, y1), (x1, y1)].into_iter() {
            display_list.push(DrawCommand::FillRoundedRect {
                rect: Rect::new(rx, ry, sz, sz),
                color: COLOR_TRANSPARENT,
                radius: CornerRadius::all(1.6),
                border: Border::new(1.45, color),
            });
        }
        return;
    }
    if contains_ascii_ignore_case(path, NAV_ICON_STRESS)
        || contains_ascii_ignore_case(path, NAV_ICON_PERF)
        || contains_ascii_ignore_case(label, NAV_ICON_STRESS)
    {
        let p0: Point = Point::new(cx + 1.2, cy - 6.5);
        let p1: Point = Point::new(cx - 5.0, cy + 0.6);
        let p2: Point = Point::new(cx + 0.2, cy + 0.6);
        let p3: Point = Point::new(cx - 1.2, cy + 6.5);
        let p4: Point = Point::new(cx + 5.0, cy - 0.6);
        let p5: Point = Point::new(cx - 0.2, cy - 0.6);
        for (alpha_val, blue_val) in
            [(p0, p1), (p1, p2), (p2, p3), (p3, p4), (p4, p5), (p5, p0)].into_iter()
        {
            display_list.push(DrawCommand::Line {
                from: alpha_val,
                to: blue_val,
                color,
                width: stroke,
            });
        }
        return;
    }
    if contains_ascii_ignore_case(path, NAV_ICON_GAME)
        || contains_ascii_ignore_case(path, "3d")
        || contains_ascii_ignore_case(label, "3d")
    {
        let top: Point = Point::new(cx, cy - 6.6);
        let mid: Point = Point::new(cx, cy);
        let bot: Point = Point::new(cx, cy + 6.6);
        let ul: Point = Point::new(cx - 5.8, cy - 3.3);
        let ur: Point = Point::new(cx + 5.8, cy - 3.3);
        let bl: Point = Point::new(cx - 5.8, cy + 3.3);
        let br: Point = Point::new(cx + 5.8, cy + 3.3);
        for (first_val, byte_val) in [
            (top, ur),
            (ur, br),
            (br, bot),
            (bot, bl),
            (bl, ul),
            (ul, top),
            (ul, mid),
            (ur, mid),
            (mid, bot),
        ]
        .into_iter()
        {
            display_list.push(DrawCommand::Line {
                from: first_val,
                to: byte_val,
                color,
                width: 1.45,
            });
        }
        return;
    }
    let top: Point = Point::new(cx, cy - 6.2);
    let right: Point = Point::new(cx + 6.2, cy);
    let bot: Point = Point::new(cx, cy + 6.2);
    let left: Point = Point::new(cx - 6.2, cy);
    for (area_val, bounds_val) in [(top, right), (right, bot), (bot, left), (left, top)].into_iter()
    {
        display_list.push(DrawCommand::Line {
            from: area_val,
            to: bounds_val,
            color,
            width: stroke,
        });
    }
    display_list.push(DrawCommand::Circle {
        center: Point::new(cx, cy),
        radius: 1.8,
        color,
    });
}

/// Determines whether tab `tab_idx` is currently covered by the sliding `EuvBottomNav` active pill.
///
/// # Arguments
///
/// - `usize` - Zero-based tab index being styled or painted.
/// - `Option<usize>` - Currently active route tab index.
/// - `usize` - Total tab count in the bottom navigation dock.
/// - `f32` - Live horizontal swipe drag offset in logical pixels.
/// - `f32` - Active viewport width in logical pixels.
///
/// # Returns
///
/// - `bool` - `true` when the active pill sits squarely behind `tab_idx`.
pub(crate) fn bottom_nav_tab_under_pill(
    tab_idx: usize,
    active_idx: Option<usize>,
    item_count: usize,
    dx: f32,
    vp_w: f32,
) -> bool {
    let Some(cur_i) = active_idx else {
        return false;
    };
    if dx.abs() <= 0.5 {
        return tab_idx == cur_i;
    }
    let mut frac: f32 = (-dx / vp_w.max(1.0)).clamp(-1.0, 1.0);
    if cur_i == 0 && frac < 0.0 {
        frac = 0.0;
    }
    if cur_i + 1 >= item_count && frac > 0.0 {
        frac = 0.0;
    }
    let pill_pos: f32 = (cur_i as f32) + frac;
    ((tab_idx as f32) - pill_pos).abs() <= 0.28
}
