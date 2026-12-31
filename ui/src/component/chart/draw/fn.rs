use super::*;

/// Returns an accessible high-contrast text color (dark ink or white ink) atop `bg`.
///
/// # Arguments
///
/// - `Color` - Background surface color.
///
/// # Returns
///
/// - `Color` - Contrasting text ink color.
#[must_use]
pub(crate) fn contrast_ink_for(bg: Color) -> Color {
    let lum: u32 =
        (bg.get_red() as u32) * 299 + (bg.get_green() as u32) * 587 + (bg.get_blue() as u32) * 114;
    if lum < 145_000 {
        Color::hex(0xFFFFFF)
    } else {
        Color::hex(0x0F172A)
    }
}

/// Emits a crisp dashed straight line segment from `from` to `to`.
///
/// # Arguments
///
/// - `&mut DisplayList` - Target draw command buffer.
/// - `Point` - Segment start point.
/// - `Point` - Segment end point.
/// - `Color` - Stroke color.
/// - `f32` - Stroke width in logical pixels.
/// - `f32` - Dash length in logical pixels.
/// - `f32` - Gap length in logical pixels.
pub(crate) fn draw_dashed_line(
    display_list: &mut DisplayList,
    from: Point,
    to: Point,
    color: Color,
    width: f32,
    dash: f32,
    gap: f32,
) {
    let dx: f32 = to.get_x() - from.get_x();
    let dy: f32 = to.get_y() - from.get_y();
    let total_len: f32 = (dx * dx + dy * dy).sqrt();
    if !total_len.is_finite() || total_len < 0.5 {
        return;
    }
    let ux: f32 = dx / total_len;
    let uy: f32 = dy / total_len;
    let step: f32 = (dash + gap).max(1.0);
    let mut dist: f32 = 0.0;
    while dist < total_len {
        let end_d: f32 = (dist + dash).min(total_len);
        display_list.push(DrawCommand::Line {
            from: Point::new(from.get_x() + ux * dist, from.get_y() + uy * dist),
            to: Point::new(from.get_x() + ux * end_d, from.get_y() + uy * end_d),
            color,
            width,
        });
        dist += step;
    }
}

/// Emits a connected polyline with optional dashing.
///
/// # Arguments
///
/// - `&mut DisplayList` - Target draw command buffer.
/// - `&[Point]` - Ordered polyline vertices.
/// - `Color` - Stroke color.
/// - `f32` - Stroke width.
/// - `bool` - When `true`, strokes with dashes.
pub(crate) fn draw_polyline(
    display_list: &mut DisplayList,
    pts: &[Point],
    color: Color,
    width: f32,
    dashed: bool,
) {
    if pts.len() < 2 {
        return;
    }
    for item_index in 0..(pts.len() - 1) {
        if dashed {
            draw_dashed_line(
                display_list,
                pts[item_index],
                pts[item_index + 1],
                color,
                width,
                DRAW_DASH_LEN,
                DRAW_GAP_LEN,
            );
        } else {
            display_list.push(DrawCommand::Line {
                from: pts[item_index],
                to: pts[item_index + 1],
                color,
                width,
            });
        }
    }
}

/// Samples a smooth Catmull-Rom spline while clamping every interpolated Y coordinate into `[y_min, y_max]`.
///
/// # Arguments
///
/// - `&[Point]` - Control vertices.
/// - `usize` - Subdivision steps per span.
/// - `f32` - Inclusive minimum Y boundary (top of plot in screen space).
/// - `f32` - Inclusive maximum Y boundary (bottom or zero-baseline of plot in screen space).
///
/// # Returns
///
/// - `Vec<Point>` - Dense sampled curve points guaranteed to stay within `[y_min, y_max]`.
#[must_use]
pub(crate) fn sample_catmull_rom_clamped(
    pts: &[Point],
    steps: usize,
    y_min: f32,
    y_max: f32,
) -> Vec<Point> {
    if pts.len() <= 2 {
        return pts.to_vec();
    }
    let lo_y: f32 = y_min.min(y_max);
    let hi_y: f32 = y_min.max(y_max);
    let segs: usize = steps.max(2);
    let item_count: usize = pts.len();
    let mut out: Vec<Point> = Vec::with_capacity((item_count - 1) * segs + 1);
    for item_index in 0..(item_count - 1) {
        let p0: Point = if item_index == 0 {
            pts[0]
        } else {
            pts[item_index - 1]
        };
        let p1: Point = pts[item_index];
        let p2: Point = pts[item_index + 1];
        let p3: Point = if item_index + 2 < item_count {
            pts[item_index + 2]
        } else {
            pts[item_count - 1]
        };
        for source_val in 0..segs {
            let blend_factor: f32 = (source_val as f32) / (segs as f32);
            let t2: f32 = blend_factor * blend_factor;
            let t3: f32 = t2 * blend_factor;
            let pos_x: f32 = 0.5
                * ((2.0 * p1.get_x())
                    + (-p0.get_x() + p2.get_x()) * blend_factor
                    + (2.0 * p0.get_x() - 5.0 * p1.get_x() + 4.0 * p2.get_x() - p3.get_x()) * t2
                    + (-p0.get_x() + 3.0 * p1.get_x() - 3.0 * p2.get_x() + p3.get_x()) * t3);
            let raw_y: f32 = 0.5
                * ((2.0 * p1.get_y())
                    + (-p0.get_y() + p2.get_y()) * blend_factor
                    + (2.0 * p0.get_y() - 5.0 * p1.get_y() + 4.0 * p2.get_y() - p3.get_y()) * t2
                    + (-p0.get_y() + 3.0 * p1.get_y() - 3.0 * p2.get_y() + p3.get_y()) * t3);
            let pos_y: f32 = raw_y.clamp(lo_y, hi_y);
            out.push(Point::new(pos_x, pos_y));
        }
    }
    if let Some(&last) = pts.last() {
        out.push(Point::new(last.get_x(), last.get_y().clamp(lo_y, hi_y)));
    }
    out
}

/// Samples a cubic Bézier curve `(p0, c1, c2, p3)`.
///
/// # Arguments
///
/// - `Point` - Start point.
/// - `Point` - First control point.
/// - `Point` - Second control point.
/// - `Point` - End point.
/// - `usize` - Subdivision count.
///
/// # Returns
///
/// - `Vec<Point>` - Sampled curve points.
#[must_use]
pub(crate) fn sample_cubic_bezier(
    p0: Point,
    c1: Point,
    c2: Point,
    p3: Point,
    steps: usize,
) -> Vec<Point> {
    let segs: usize = steps.max(4);
    let mut out: Vec<Point> = Vec::with_capacity(segs + 1);
    for item_index in 0..=segs {
        let blend_factor: f32 = (item_index as f32) / (segs as f32);
        let tex_u: f32 = 1.0 - blend_factor;
        let u2: f32 = tex_u * tex_u;
        let t2: f32 = blend_factor * blend_factor;
        let pos_x: f32 = u2 * tex_u * p0.get_x()
            + 3.0 * u2 * blend_factor * c1.get_x()
            + 3.0 * tex_u * t2 * c2.get_x()
            + t2 * blend_factor * p3.get_x();
        let pos_y: f32 = u2 * tex_u * p0.get_y()
            + 3.0 * u2 * blend_factor * c1.get_y()
            + 3.0 * tex_u * t2 * c2.get_y()
            + t2 * blend_factor * p3.get_y();
        out.push(Point::new(pos_x, pos_y));
    }
    out
}

/// Fills a closed polygon via ear-clipping triangulation (handles both convex and concave vector map/radar shapes).
///
/// # Arguments
///
/// - `&mut DisplayList` - Target draw command buffer.
/// - `&[Point]` - Closed polygon perimeter vertices.
/// - `Color` - Interior fill color.
pub(crate) fn draw_polygon_fill(display_list: &mut DisplayList, poly: &[Point], color: Color) {
    if poly.len() < 3 {
        return;
    }
    let mut pts: Vec<Point> = poly.to_vec();
    if pts.len() >= 2 {
        let first: Point = pts[0];
        let last: Point = pts[pts.len() - 1];
        if (first.get_x() - last.get_x()).abs() < 1e-3
            && (first.get_y() - last.get_y()).abs() < 1e-3
        {
            let _: Option<Point> = pts.pop();
        }
    }
    if pts.len() < 3 {
        return;
    }
    let mut signed_area: f32 = 0.0;
    for item_index in 0..pts.len() {
        let point_coords: Point = pts[item_index];
        let cursor_point: Point = pts[(item_index + 1) % pts.len()];
        signed_area += point_coords.get_x() * cursor_point.get_y()
            - cursor_point.get_x() * point_coords.get_y();
    }
    if signed_area < 0.0 {
        pts.reverse();
    }
    let mut guard: usize = 0;
    let max_iters: usize = pts.len() * pts.len() + 4;
    while pts.len() > 3 && guard < max_iters {
        guard += 1;
        let len: usize = pts.len();
        let mut clipped: bool = false;
        for outer_index in 0..len {
            let prev: Point = pts[(outer_index + len - 1) % len];
            let curr: Point = pts[outer_index];
            let next: Point = pts[(outer_index + 1) % len];
            let cross: f32 = (curr.get_x() - prev.get_x()) * (next.get_y() - prev.get_y())
                - (curr.get_y() - prev.get_y()) * (next.get_x() - prev.get_x());
            if cross <= 1e-5 {
                continue;
            }
            let mut has_inside: bool = false;
            for (inner_index, &probe) in pts.iter().enumerate() {
                if inner_index == outer_index
                    || inner_index == (outer_index + len - 1) % len
                    || inner_index == (outer_index + 1) % len
                {
                    continue;
                }
                if point_in_triangle(probe, prev, curr, next) {
                    has_inside = true;
                    break;
                }
            }
            if !has_inside {
                display_list.push(DrawCommand::Triangle {
                    p0: prev,
                    p1: curr,
                    p2: next,
                    color,
                });
                let _: Point = pts.remove(outer_index);
                clipped = true;
                break;
            }
        }
        if !clipped {
            break;
        }
    }
    if pts.len() >= 3 {
        let anchor: Point = pts[0];
        for step_index in 1..(pts.len() - 1) {
            display_list.push(DrawCommand::Triangle {
                p0: anchor,
                p1: pts[step_index],
                p2: pts[step_index + 1],
                color,
            });
        }
    }
}

/// Tests whether `p` lies strictly inside or on the boundary of triangle `(a, b, c)`.
///
/// # Arguments
///
/// - `Point` - Probe point.
/// - `Point` - Triangle vertex A.
/// - `Point` - Triangle vertex B.
/// - `Point` - Triangle vertex C.
///
/// # Returns
///
/// - `bool` - True if `p` lies within the triangle.
#[must_use]
fn point_in_triangle(
    point_coords: Point,
    cursor_point: Point,
    sample_point: Point,
    char_item: Point,
) -> bool {
    let c1: f32 = (sample_point.get_x() - cursor_point.get_x())
        * (point_coords.get_y() - cursor_point.get_y())
        - (sample_point.get_y() - cursor_point.get_y())
            * (point_coords.get_x() - cursor_point.get_x());
    let c2: f32 = (char_item.get_x() - sample_point.get_x())
        * (point_coords.get_y() - sample_point.get_y())
        - (char_item.get_y() - sample_point.get_y())
            * (point_coords.get_x() - sample_point.get_x());
    let c3: f32 = (cursor_point.get_x() - char_item.get_x())
        * (point_coords.get_y() - char_item.get_y())
        - (cursor_point.get_y() - char_item.get_y()) * (point_coords.get_x() - char_item.get_x());
    let has_neg: bool = (c1 < -1e-4) || (c2 < -1e-4) || (c3 < -1e-4);
    let has_pos: bool = (c1 > 1e-4) || (c2 > 1e-4) || (c3 > 1e-4);
    !(has_neg && has_pos)
}

/// Strokes the perimeter of a closed polygon.
///
/// # Arguments
///
/// - `&mut DisplayList` - Target draw command buffer.
/// - `&[Point]` - Closed polygon vertices.
/// - `Color` - Stroke color.
/// - `f32` - Stroke width in logical pixels.
pub(crate) fn draw_polygon_stroke(
    display_list: &mut DisplayList,
    poly: &[Point],
    color: Color,
    width: f32,
) {
    if poly.len() < 2 {
        return;
    }
    for item_index in 0..poly.len() {
        display_list.push(DrawCommand::Line {
            from: poly[item_index],
            to: poly[(item_index + 1) % poly.len()],
            color,
            width,
        });
    }
}

/// Fills a vertical strip or ribbon between upper polyline `top` and lower polyline `bottom`.
///
/// # Arguments
///
/// - `&mut DisplayList` - Target draw command buffer.
/// - `&[Point]` - Upper boundary vertices.
/// - `&[Point]` - Lower boundary vertices (same length as `top`).
/// - `Color` - Ribbon fill color.
pub(crate) fn draw_ribbon_fill(
    display_list: &mut DisplayList,
    top: &[Point],
    bottom: &[Point],
    color: Color,
) {
    let item_count: usize = top.len().min(bottom.len());
    if item_count < 2 {
        return;
    }
    for item_index in 0..(item_count - 1) {
        let t0: Point = top[item_index];
        let t1: Point = top[item_index + 1];
        let b0: Point = bottom[item_index];
        let b1: Point = bottom[item_index + 1];
        display_list.push(DrawCommand::Triangle {
            p0: t0,
            p1: t1,
            p2: b1,
            color,
        });
        display_list.push(DrawCommand::Triangle {
            p0: t0,
            p1: b1,
            p2: b0,
            color,
        });
    }
}

/// Fills a circular wedge or annular ring sector centered at `center` from `start_rad` to `end_rad`.
///
/// # Arguments
///
/// - `&mut DisplayList` - Target draw command buffer.
/// - `Point` - Circle center.
/// - `f32` - Inner radius (`0.0` for solid pie slice).
/// - `f32` - Outer radius.
/// - `f32` - Start angle in radians (standard screen math coordinates: `0` = east, `-PI/2` = north).
/// - `f32` - End angle in radians.
/// - `Color` - Fill color.
pub(crate) fn draw_annular_sector(
    display_list: &mut DisplayList,
    center: Point,
    inner_r: f32,
    outer_r: f32,
    start_rad: f32,
    end_rad: f32,
    color: Color,
) {
    let sweep: f32 = end_rad - start_rad;
    if sweep.abs() < 1e-4 || outer_r <= inner_r.max(0.0) {
        return;
    }
    let steps: usize = ((sweep.abs() / TAU) * (DRAW_ARC_FULL_STEPS as f32))
        .ceil()
        .max(6.0) as usize;
    let r_in: f32 = inner_r.max(0.0);
    for item_index in 0..steps {
        let a0: f32 = start_rad + sweep * ((item_index as f32) / (steps as f32));
        let a1: f32 = start_rad + sweep * (((item_index + 1) as f32) / (steps as f32));
        let o0: Point = Point::new(
            center.get_x() + outer_r * a0.cos(),
            center.get_y() + outer_r * a0.sin(),
        );
        let o1: Point = Point::new(
            center.get_x() + outer_r * a1.cos(),
            center.get_y() + outer_r * a1.sin(),
        );
        if r_in < 0.5 {
            display_list.push(DrawCommand::Triangle {
                p0: center,
                p1: o0,
                p2: o1,
                color,
            });
        } else {
            let i0: Point = Point::new(
                center.get_x() + r_in * a0.cos(),
                center.get_y() + r_in * a0.sin(),
            );
            let i1: Point = Point::new(
                center.get_x() + r_in * a1.cos(),
                center.get_y() + r_in * a1.sin(),
            );
            display_list.push(DrawCommand::Triangle {
                p0: i0,
                p1: o0,
                p2: o1,
                color,
            });
            display_list.push(DrawCommand::Triangle {
                p0: i0,
                p1: o1,
                p2: i1,
                color,
            });
        }
    }
}

/// Renders a true analytical circle centered at `center` with exact uniform radius `radius`.
///
/// # Arguments
///
/// - `&mut DisplayList` - Target draw command buffer.
/// - `Point` - Circle center `(cx, cy)`.
/// - `f32` - Uniform circle radius `rx == ry`.
/// - `Color` - Fill color.
/// - `Border` - Optional circular stroke border.
pub(crate) fn draw_exact_circle(
    display_list: &mut DisplayList,
    center: Point,
    radius: f32,
    color: Color,
    border: Border,
) {
    let red_val: f32 = radius.max(0.0);
    if red_val <= 0.25 {
        return;
    }
    let dia: f32 = red_val * 2.0;
    display_list.push(DrawCommand::FillRoundedRect {
        rect: Rect::new(center.get_x() - red_val, center.get_y() - red_val, dia, dia),
        color,
        radius: CornerRadius::all(red_val),
        border,
    });
}

/// Strokes a circular arc centered at `center` from `start_rad` to `end_rad`.
///
/// # Arguments
///
/// - `&mut DisplayList` - Target draw command buffer.
/// - `Point` - Arc center.
/// - `f32` - Arc radius.
/// - `f32` - Start angle in radians.
/// - `f32` - End angle in radians.
/// - `Color` - Stroke color.
/// - `f32` - Stroke width in logical pixels.
pub(crate) fn draw_arc_stroke(
    display_list: &mut DisplayList,
    center: Point,
    radius: f32,
    start_rad: f32,
    end_rad: f32,
    color: Color,
    width: f32,
) {
    let sweep: f32 = end_rad - start_rad;
    if sweep.abs() < 1e-4 || radius <= 0.5 {
        return;
    }
    if sweep.abs() >= TAU - 1e-3 {
        draw_exact_circle(
            display_list,
            center,
            radius,
            COLOR_TRANSPARENT,
            Border::new(width.max(0.75), color),
        );
        return;
    }
    let steps: usize = ((sweep.abs() / TAU) * (DRAW_ARC_FULL_STEPS as f32))
        .ceil()
        .max(6.0) as usize;
    let mut prev: Point = Point::new(
        center.get_x() + radius * start_rad.cos(),
        center.get_y() + radius * start_rad.sin(),
    );
    for item_index in 1..=steps {
        let alpha_val: f32 = start_rad + sweep * ((item_index as f32) / (steps as f32));
        let cur: Point = Point::new(
            center.get_x() + radius * alpha_val.cos(),
            center.get_y() + radius * alpha_val.sin(),
        );
        display_list.push(DrawCommand::Line {
            from: prev,
            to: cur,
            color,
            width,
        });
        prev = cur;
    }
}

/// Draws a vector data marker symbol (`Circle`, `Rect`, `RoundRect`, `Triangle`, `Diamond`, `Pin`).
///
/// # Arguments
///
/// - `&mut DisplayList` - Target draw command buffer.
/// - `EuvChartSymbol` - Symbol shape.
/// - `Point` - Symbol center point.
/// - `f32` - Symbol radius in logical pixels.
/// - `Color` - Fill color.
/// - `Color` - Subtle outline / contrast halo color.
pub(crate) fn draw_symbol(
    display_list: &mut DisplayList,
    symbol: EuvChartSymbol,
    center: Point,
    radius: f32,
    fill: Color,
    halo: Color,
) {
    let red_val: f32 = radius.max(1.5);
    let cx: f32 = center.get_x();
    let cy: f32 = center.get_y();
    match symbol {
        EuvChartSymbol::None => {}
        EuvChartSymbol::Circle => {
            display_list.push(DrawCommand::Circle {
                center,
                radius: red_val + 1.0,
                color: halo,
            });
            display_list.push(DrawCommand::Circle {
                center,
                radius: red_val,
                color: fill,
            });
        }
        EuvChartSymbol::Rect => {
            display_list.push(DrawCommand::FillRoundedRect {
                rect: Rect::new(cx - red_val, cy - red_val, red_val * 2.0, red_val * 2.0),
                color: fill,
                radius: CornerRadius::all(0.0),
                border: Border::new(1.0, halo),
            });
        }
        EuvChartSymbol::RoundRect => {
            display_list.push(DrawCommand::FillRoundedRect {
                rect: Rect::new(
                    cx - red_val,
                    cy - red_val * 0.72,
                    red_val * 2.0,
                    red_val * 1.44,
                ),
                color: fill,
                radius: CornerRadius::all((red_val * 0.45).max(2.0)),
                border: Border::new(1.0, halo),
            });
        }
        EuvChartSymbol::Triangle => {
            display_list.push(DrawCommand::Triangle {
                p0: Point::new(cx, cy - red_val * 1.2),
                p1: Point::new(cx + red_val * 1.1, cy + red_val * 0.9),
                p2: Point::new(cx - red_val * 1.1, cy + red_val * 0.9),
                color: fill,
            });
        }
        EuvChartSymbol::Diamond => {
            let top: Point = Point::new(cx, cy - red_val * 1.25);
            let right: Point = Point::new(cx + red_val * 1.25, cy);
            let bottom: Point = Point::new(cx, cy + red_val * 1.25);
            let left: Point = Point::new(cx - red_val * 1.25, cy);
            display_list.push(DrawCommand::Triangle {
                p0: top,
                p1: right,
                p2: bottom,
                color: fill,
            });
            display_list.push(DrawCommand::Triangle {
                p0: top,
                p1: bottom,
                p2: left,
                color: fill,
            });
        }
        EuvChartSymbol::Pin => {
            let head: Point = Point::new(cx, cy - red_val * 1.3);
            display_list.push(DrawCommand::Triangle {
                p0: Point::new(cx - red_val * 0.75, cy - red_val * 0.9),
                p1: Point::new(cx + red_val * 0.75, cy - red_val * 0.9),
                p2: Point::new(cx, cy),
                color: fill,
            });
            display_list.push(DrawCommand::Circle {
                center: head,
                radius: red_val,
                color: fill,
            });
            display_list.push(DrawCommand::Circle {
                center: head,
                radius: (red_val * 0.42).max(1.2),
                color: halo,
            });
        }
        EuvChartSymbol::Custom(svg_path) => {
            if !svg_path.trim().is_empty() {
                draw_euv_icon(
                    EuvIconName::Custom(svg_path),
                    Rect::new(cx - red_val, cy - red_val, red_val * 2.0, red_val * 2.0),
                    display_list,
                    fill,
                );
            } else {
                display_list.push(DrawCommand::Circle {
                    center,
                    radius: red_val + 1.0,
                    color: halo,
                });
                display_list.push(DrawCommand::Circle {
                    center,
                    radius: red_val,
                    color: fill,
                });
            }
        }
    }
}

/// Computes triangular arrowhead vertices `[tip, left_barb, right_barb]` pointing from `from` into `tip`.
///
/// # Arguments
///
/// - `Point` - Approach point preceding `tip`.
/// - `Point` - Arrowhead tip coordinate.
/// - `f32` - Arrowhead barb length in logical pixels.
///
/// # Returns
///
/// - `Option<[Point; 3]>` - Triangle vertices when approach direction is well-defined.
#[must_use]
pub(crate) fn compute_arrow_triangle(from: Point, tip: Point, size: f32) -> Option<[Point; 3]> {
    let dx: f32 = tip.get_x() - from.get_x();
    let dy: f32 = tip.get_y() - from.get_y();
    let len: f32 = (dx * dx + dy * dy).sqrt();
    if !len.is_finite() || len < 1e-3 {
        return None;
    }
    let angle: f32 = dy.atan2(dx);
    let left: Point = Point::new(
        tip.get_x() - size * (angle - DRAW_ARROW_ANGLE_RAD).cos(),
        tip.get_y() - size * (angle - DRAW_ARROW_ANGLE_RAD).sin(),
    );
    let right: Point = Point::new(
        tip.get_x() - size * (angle + DRAW_ARROW_ANGLE_RAD).cos(),
        tip.get_y() - size * (angle + DRAW_ARROW_ANGLE_RAD).sin(),
    );
    Some([tip, left, right])
}

/// Draws a filled triangular arrowhead pointing from `from` into `tip`.
///
/// # Arguments
///
/// - `&mut DisplayList` - Target draw command buffer.
/// - `Point` - Approach point preceding `tip`.
/// - `Point` - Arrowhead tip coordinate.
/// - `f32` - Arrowhead barb length in logical pixels.
/// - `Color` - Fill color.
pub(crate) fn draw_arrow_head(
    display_list: &mut DisplayList,
    from: Point,
    tip: Point,
    size: f32,
    color: Color,
) {
    if let Some([p0, p1, p2]) = compute_arrow_triangle(from, tip, size) {
        display_list.push(DrawCommand::Triangle { p0, p1, p2, color });
    }
}

/// Evaluates a quadratic Bézier curve `(p0, ctrl, p2)` at parameter `t`.
///
/// # Arguments
///
/// - `Point` - Curve start point.
/// - `Point` - Quadratic control point.
/// - `Point` - Curve end point.
/// - `f32` - Normalized curve parameter in `[0.0, 1.0]`.
///
/// # Returns
///
/// - `Point` - Evaluated point on the quadratic curve.
#[must_use]
pub(crate) fn eval_quad_bezier(p0: Point, ctrl: Point, p2: Point, blend_factor: f32) -> Point {
    let tex_u: f32 = 1.0 - blend_factor;
    let pos_x: f32 = tex_u * tex_u * p0.get_x()
        + 2.0 * tex_u * blend_factor * ctrl.get_x()
        + blend_factor * blend_factor * p2.get_x();
    let pos_y: f32 = tex_u * tex_u * p0.get_y()
        + 2.0 * tex_u * blend_factor * ctrl.get_y()
        + blend_factor * blend_factor * p2.get_y();
    Point::new(pos_x, pos_y)
}

/// Samples a quadratic Bézier curve trimmed cleanly outside circular endpoints of radii `start_r` and `end_r`.
///
/// # Arguments
///
/// - `Point` - Source node center.
/// - `Point` - Quadratic control point.
/// - `Point` - Target node center.
/// - `f32` - Trim clearance radius around `p0`.
/// - `f32` - Trim clearance radius around `p2`.
/// - `usize` - Subdivision count across the visible span.
///
/// # Returns
///
/// - `Vec<Point>` - Sampled visible curve points strictly outside both endpoint discs.
#[must_use]
pub(crate) fn sample_trimmed_quad_bezier(
    p0: Point,
    ctrl: Point,
    p2: Point,
    start_r: f32,
    end_r: f32,
    steps: usize,
) -> Vec<Point> {
    let probe_steps: usize = 32;
    let mut t_start: f32 = 0.0;
    if start_r > 0.25 {
        let mut prev_t: f32 = 0.0;
        for step_idx in 1..=probe_steps {
            let cur_t: f32 = (step_idx as f32) / (probe_steps as f32);
            let pt: Point = eval_quad_bezier(p0, ctrl, p2, cur_t);
            let dist: f32 =
                ((pt.get_x() - p0.get_x()).powi(2) + (pt.get_y() - p0.get_y()).powi(2)).sqrt();
            if dist >= start_r {
                let mut lo: f32 = prev_t;
                let mut hi: f32 = cur_t;
                for _ in 0..8 {
                    let mid: f32 = (lo + hi) * 0.5;
                    let mpt: Point = eval_quad_bezier(p0, ctrl, p2, mid);
                    let md: f32 = ((mpt.get_x() - p0.get_x()).powi(2)
                        + (mpt.get_y() - p0.get_y()).powi(2))
                    .sqrt();
                    if md >= start_r {
                        hi = mid;
                    } else {
                        lo = mid;
                    }
                }
                t_start = hi;
                break;
            }
            prev_t = cur_t;
        }
    }
    let mut t_end: f32 = 1.0;
    if end_r > 0.25 {
        let mut prev_t: f32 = 1.0;
        for step_idx in (0..probe_steps).rev() {
            let cur_t: f32 = (step_idx as f32) / (probe_steps as f32);
            let pt: Point = eval_quad_bezier(p0, ctrl, p2, cur_t);
            let dist: f32 =
                ((pt.get_x() - p2.get_x()).powi(2) + (pt.get_y() - p2.get_y()).powi(2)).sqrt();
            if dist >= end_r {
                let mut lo: f32 = cur_t;
                let mut hi: f32 = prev_t;
                for _ in 0..8 {
                    let mid: f32 = (lo + hi) * 0.5;
                    let mpt: Point = eval_quad_bezier(p0, ctrl, p2, mid);
                    let md: f32 = ((mpt.get_x() - p2.get_x()).powi(2)
                        + (mpt.get_y() - p2.get_y()).powi(2))
                    .sqrt();
                    if md >= end_r {
                        lo = mid;
                    } else {
                        hi = mid;
                    }
                }
                t_end = lo;
                break;
            }
            prev_t = cur_t;
        }
    }
    if t_end <= t_start + 1e-3 {
        return Vec::new();
    }
    let segs: usize = steps.max(4);
    let mut out: Vec<Point> = Vec::with_capacity(segs + 1);
    for idx in 0..=segs {
        let frac: f32 = (idx as f32) / (segs as f32);
        let t_val: f32 = t_start + (t_end - t_start) * frac;
        out.push(eval_quad_bezier(p0, ctrl, p2, t_val));
    }
    out
}

/// Trims `pullback` logical pixels off the end of a polyline so a stroked shaft never pokes through an arrowhead tip.
///
/// # Arguments
///
/// - `&[Point]` - Full polyline ending at the arrowhead tip.
/// - `f32` - Arc-length pullback distance in logical pixels.
///
/// # Returns
///
/// - `Vec<Point>` - Shortened shaft polyline ending inside the arrowhead base.
#[must_use]
pub(crate) fn trim_polyline_tail(pts: &[Point], pullback: f32) -> Vec<Point> {
    if pts.len() < 2 || pullback <= 0.1 {
        return pts.to_vec();
    }
    let mut rem: f32 = pullback;
    let mut end_idx: usize = pts.len() - 1;
    while end_idx > 0 {
        let a_pt: Point = pts[end_idx - 1];
        let b_pt: Point = pts[end_idx];
        let dx: f32 = b_pt.get_x() - a_pt.get_x();
        let dy: f32 = b_pt.get_y() - a_pt.get_y();
        let seg_len: f32 = (dx * dx + dy * dy).sqrt();
        if seg_len >= rem && seg_len > 1e-4 {
            let keep_frac: f32 = ((seg_len - rem) / seg_len).clamp(0.0, 1.0);
            let mut out: Vec<Point> = pts[..end_idx].to_vec();
            out.push(Point::new(
                a_pt.get_x() + dx * keep_frac,
                a_pt.get_y() + dy * keep_frac,
            ));
            return out;
        }
        rem -= seg_len;
        end_idx -= 1;
    }
    Vec::new()
}

/// Computes deterministic single-line logical width for `text` using the renderer's exact CJK-aware glyph advance metrics.
///
/// # Arguments
///
/// - `&str` - Single-line text string to measure.
/// - `f32` - Font size in logical pixels.
/// - `FontWeight` - Typography weight.
///
/// # Returns
///
/// - `f32` - Measured horizontal advance width in logical pixels.
#[must_use]
pub(crate) fn measure_chart_text_width(text: &str, font_size: f32, weight: FontWeight) -> f32 {
    if text.is_empty() {
        return 0.0;
    }
    let mut style: TextStyle = TextStyle::default();
    let _: &mut TextStyle = style.set_font_size(font_size).set_weight(weight);
    let mut total: f32 = 0.0;
    for ch in text.chars() {
        total += GlyphKey::measure_char_advance(ch, style);
    }
    total.ceil()
}

/// Computes unclipped single-line bounding height for `font_size`.
///
/// # Arguments
///
/// - `f32` - Font size in logical pixels.
///
/// # Returns
///
/// - `f32` - Bounding box height in logical pixels (`>= 1.15 * font_size`).
#[must_use]
pub(crate) fn measure_chart_text_height(font_size: f32) -> f32 {
    (font_size * DRAW_TEXT_HEIGHT_RATIO)
        .ceil()
        .max(font_size + 3.0)
}

/// Measures the exact unclipped single-line bounding `Size` (width + safety pad, height) for `text`.
///
/// # Arguments
///
/// - `&str` - Single-line text string.
/// - `f32` - Font size in logical pixels.
/// - `FontWeight` - Typography weight.
///
/// # Returns
///
/// - `Size` - Bounding dimensions in logical pixels.
#[must_use]
pub(crate) fn measure_chart_text_size(text: &str, font_size: f32, weight: FontWeight) -> Size {
    let text_w: f32 = measure_chart_text_width(text, font_size, weight);
    let box_w: f32 = if text.is_empty() {
        0.0
    } else {
        text_w + DRAW_TEXT_PAD_X
    };
    Size::new(box_w, measure_chart_text_height(font_size))
}

/// Fits `text` strictly inside `max_width` using deterministic CJK-aware glyph advances, appending `...` when truncated.
///
/// # Arguments
///
/// - `&str` - Source label string.
/// - `f32` - Maximum allowed logical width in pixels.
/// - `f32` - Font size in logical pixels.
/// - `FontWeight` - Typography weight.
///
/// # Returns
///
/// - `Option<String>` - Fitted text string, or `None` when even a single character plus ellipsis cannot fit.
#[must_use]
pub(crate) fn fit_chart_text_to_width(
    text: &str,
    max_width: f32,
    font_size: f32,
    weight: FontWeight,
) -> Option<String> {
    if text.is_empty() || max_width <= 2.0 {
        return None;
    }
    let budget: f32 = (max_width - DRAW_TEXT_PAD_X).max(0.0);
    if measure_chart_text_width(text, font_size, weight) <= budget {
        return Some(text.to_string());
    }
    let ell_w: f32 = measure_chart_text_width(DRAW_ELLIPSIS, font_size, weight);
    if ell_w > budget {
        return None;
    }
    let mut style: TextStyle = TextStyle::default();
    let _: &mut TextStyle = style.set_font_size(font_size).set_weight(weight);
    let mut acc_w: f32 = 0.0;
    let mut kept_bytes: usize = 0;
    let mut kept_chars: usize = 0;
    for (byte_idx, ch) in text.char_indices() {
        let adv: f32 = GlyphKey::measure_char_advance(ch, style);
        if (acc_w + adv).ceil() + ell_w > budget {
            break;
        }
        acc_w += adv;
        kept_bytes = byte_idx + ch.len_utf8();
        kept_chars += 1;
    }
    if kept_chars == 0 {
        return None;
    }
    Some(format!("{}{}", &text[..kept_bytes], DRAW_ELLIPSIS))
}

/// Measures the exact bounding `Size` of a compact pill badge for `text`.
///
/// # Arguments
///
/// - `&str` - Short badge caption.
///
/// # Returns
///
/// - `Size` - Measured `(width, height)` in logical pixels.
#[must_use]
pub(crate) fn measure_pill_badge_size(text: &str) -> Size {
    let text_w: f32 = measure_chart_text_width(text, 9.5, FontWeight::SemiBold);
    Size::new((text_w + 14.0).clamp(24.0, 168.0), 16.0)
}

/// Resolves deterministic non-overlapping vertical positions `(top_y, height)` within `[min_y, max_y]` preserving sort order.
///
/// # Arguments
///
/// - `&mut [(f32, f32)]` - Ordered `(desired_top_y, item_height)` entries mutated in-place.
/// - `f32` - Upper vertical ceiling in logical pixels.
/// - `f32` - Lower vertical floor in logical pixels.
/// - `f32` - Minimum vertical gap between adjacent items in logical pixels.
pub(crate) fn relax_vertical_column(items: &mut [(f32, f32)], min_y: f32, max_y: f32, gap: f32) {
    if items.is_empty() {
        return;
    }
    items[0].0 = items[0].0.max(min_y);
    for idx in 1..items.len() {
        let min_next: f32 = items[idx - 1].0 + items[idx - 1].1 + gap;
        if items[idx].0 < min_next {
            items[idx].0 = min_next;
        }
    }
    let last_idx: usize = items.len() - 1;
    let max_last: f32 = (max_y - items[last_idx].1).max(min_y);
    if items[last_idx].0 > max_last {
        items[last_idx].0 = max_last;
    }
    for idx in (0..last_idx).rev() {
        let max_prev: f32 = items[idx + 1].0 - items[idx].1 - gap;
        if items[idx].0 > max_prev {
            items[idx].0 = max_prev;
        }
    }
    if items[0].0 < min_y {
        items[0].0 = min_y;
        for idx in 1..items.len() {
            let min_next: f32 = items[idx - 1].0 + items[idx - 1].1 + gap;
            if items[idx].0 < min_next {
                items[idx].0 = min_next;
            }
        }
    }
}

/// Tests whether an axis-aligned rectangle fits completely inside an annular sector `[r0, r1] x [a0, a1]`.
///
/// # Arguments
///
/// - `Rect` - Candidate text bounding rectangle.
/// - `Point` - Annular sector center point.
/// - `f32` - Inner radius bound.
/// - `f32` - Outer radius bound.
/// - `f32` - Start angle in radians.
/// - `f32` - End angle in radians (`>= start_rad`).
///
/// # Returns
///
/// - `bool` - True when all corners and edge midpoints lie strictly inside the sector.
#[must_use]
pub(crate) fn rect_fits_in_annular_sector(
    rect: Rect,
    center: Point,
    r0: f32,
    r1: f32,
    a0: f32,
    a1: f32,
) -> bool {
    let sweep: f32 = a1 - a0;
    if sweep <= 1e-3 || r1 <= r0 + 2.0 {
        return false;
    }
    let mid_x: f32 = rect.get_x() + rect.get_width() * 0.5;
    let mid_y: f32 = rect.get_y() + rect.get_height() * 0.5;
    let probes: [Point; 8] = [
        Point::new(rect.get_x(), rect.get_y()),
        Point::new(rect.right(), rect.get_y()),
        Point::new(rect.right(), rect.bottom()),
        Point::new(rect.get_x(), rect.bottom()),
        Point::new(mid_x, rect.get_y()),
        Point::new(mid_x, rect.bottom()),
        Point::new(rect.get_x(), mid_y),
        Point::new(rect.right(), mid_y),
    ];
    for pt in probes.iter() {
        let dx: f32 = pt.get_x() - center.get_x();
        let dy: f32 = pt.get_y() - center.get_y();
        let rad: f32 = (dx * dx + dy * dy).sqrt();
        if rad < r0 + 1.5 || rad > r1 - 1.5 {
            return false;
        }
        let mut rel: f32 = (dy.atan2(dx) - a0).rem_euclid(TAU);
        if rel > TAU - 1e-4 {
            rel = 0.0;
        }
        if rel > sweep {
            return false;
        }
    }
    true
}

/// Emits a single-line text label inside `rect` with explicit alignment, weight, and size.
///
/// # Arguments
///
/// - `&mut DisplayList` - Target draw command buffer.
/// - `Rect` - Bounding text rectangle.
/// - `String` - Text string to render.
/// - `f32` - Font size in logical pixels.
/// - `FontWeight` - Font weight.
/// - `TextAlign` - Horizontal alignment.
/// - `Color` - Ink color.
pub(crate) fn draw_label(
    display_list: &mut DisplayList,
    rect: Rect,
    text: String,
    font_size: f32,
    weight: FontWeight,
    align: TextAlign,
    color: Color,
) {
    if text.is_empty() || rect.get_width() <= 1.0 || rect.get_height() <= 1.0 {
        return;
    }
    let mut style: TextStyle = TextStyle::default();
    let _: &mut TextStyle = style
        .set_font_size(font_size)
        .set_weight(weight)
        .set_align(align)
        .set_overflow(TextOverflow::Clip)
        .set_color(color);
    display_list.push(DrawCommand::TextRun { rect, text, style });
}

/// Emits a crisp compact pill badge inside an already-resolved bounding `rect`.
///
/// # Arguments
///
/// - `&mut DisplayList` - Target draw command buffer.
/// - `Rect` - Resolved non-overlapping pill rectangle.
/// - `&str` - Short badge caption.
/// - `Color` - Pill background color.
pub(crate) fn draw_pill_badge_in_rect(
    display_list: &mut DisplayList,
    rect: Rect,
    text: &str,
    bg: Color,
) {
    if text.is_empty() || rect.get_width() <= 6.0 || rect.get_height() <= 6.0 {
        return;
    }
    let fitted: String =
        fit_chart_text_to_width(text, rect.get_width() - 6.0, 9.5, FontWeight::SemiBold)
            .unwrap_or_else(|| text.to_string());
    display_list.push(DrawCommand::FillRoundedRect {
        rect,
        color: bg,
        radius: CornerRadius::all(rect.get_height() * 0.5),
        border: Border::default(),
    });
    let text_h: f32 = measure_chart_text_height(9.5).min(rect.get_height() - 1.0);
    draw_label(
        display_list,
        Rect::new(
            rect.get_x() + 3.0,
            rect.get_y() + ((rect.get_height() - text_h) * 0.5).max(0.5),
            (rect.get_width() - 6.0).max(2.0),
            text_h,
        ),
        fitted,
        9.5,
        FontWeight::SemiBold,
        TextAlign::Center,
        contrast_ink_for(bg),
    );
}

/// Tests whether two axis-aligned rectangles overlap when expanded by `pad` logical pixels.
///
/// # Arguments
///
/// - `Rect` - First rectangle.
/// - `Rect` - Second rectangle.
/// - `f32` - Extra clearance margin in logical pixels.
///
/// # Returns
///
/// - `bool` - `true` when the expanded rectangles overlap.
#[must_use]
pub(crate) fn rect_overlaps_rect(first: Rect, second: Rect, pad: f32) -> bool {
    first.get_x() < second.right() + pad
        && first.right() + pad > second.get_x()
        && first.get_y() < second.bottom() + pad
        && first.bottom() + pad > second.get_y()
}

/// Tests via Liang-Barsky parametric clipping whether finite segment `[seg_a, seg_b]` intersects `rect` expanded by `pad` pixels on all four sides.
///
/// # Arguments
///
/// - `Point` - Segment starting endpoint.
/// - `Point` - Segment ending endpoint.
/// - `Rect` - Target axis-aligned rectangle.
/// - `f32` - Clearance margin around `rect` in logical pixels.
///
/// # Returns
///
/// - `bool` - `true` when any point along `[seg_a, seg_b]` enters the expanded rectangle.
#[must_use]
pub(crate) fn segment_intersects_rect(seg_a: Point, seg_b: Point, rect: Rect, pad: f32) -> bool {
    let min_x: f32 = rect.get_x() - pad;
    let max_x: f32 = rect.right() + pad;
    let min_y: f32 = rect.get_y() - pad;
    let max_y: f32 = rect.bottom() + pad;
    let seg_dx: f32 = seg_b.get_x() - seg_a.get_x();
    let seg_dy: f32 = seg_b.get_y() - seg_a.get_y();
    let mut t_enter: f32 = 0.0;
    let mut t_exit: f32 = 1.0;
    let clip_planes: [(f32, f32); 4] = [
        (-seg_dx, seg_a.get_x() - min_x),
        (seg_dx, max_x - seg_a.get_x()),
        (-seg_dy, seg_a.get_y() - min_y),
        (seg_dy, max_y - seg_a.get_y()),
    ];
    for &(proj_p, proj_q) in clip_planes.iter() {
        if proj_p.abs() <= 1.0e-6 {
            if proj_q < 0.0 {
                return false;
            }
        } else {
            let ratio: f32 = proj_q / proj_p;
            if proj_p < 0.0 {
                if ratio > t_exit {
                    return false;
                }
                if ratio > t_enter {
                    t_enter = ratio;
                }
            } else {
                if ratio < t_enter {
                    return false;
                }
                if ratio < t_exit {
                    t_exit = ratio;
                }
            }
        }
    }
    t_enter <= t_exit
}

/// Counts how many polyline segments across `polylines` intersect `cand` expanded by `pad` logical pixels.
///
/// # Arguments
///
/// - `Rect` - Candidate label or badge rectangle.
/// - `&[Vec<Point>]` - Plotted curve, edge, or arc polylines.
/// - `f32` - Extra clearance halo around `cand` in logical pixels.
///
/// # Returns
///
/// - `usize` - Total count of intersecting polyline segments.
#[must_use]
pub(crate) fn rect_polylines_hit_count(cand: Rect, polylines: &[Vec<Point>], pad: f32) -> usize {
    let mut hits: usize = 0;
    for poly in polylines.iter() {
        for seg in poly.windows(2) {
            if segment_intersects_rect(seg[0], seg[1], cand, pad) {
                hits += 1;
            }
        }
    }
    hits
}
