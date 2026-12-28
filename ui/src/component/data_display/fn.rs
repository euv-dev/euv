use super::*;

/// Scales normalized 16x16 icon coordinates into logical screen coordinates.
///
/// # Arguments
///
/// - `f32` - Icon box origin X in logical pixels.
/// - `f32` - Icon box origin Y in logical pixels.
/// - `f32` - Unit scale factor (`side / 16.0`).
/// - `f32` - Normalized X coordinate in `[0.0, 16.0]`.
/// - `f32` - Normalized Y coordinate in `[0.0, 16.0]`.
///
/// # Returns
///
/// - `Point` - Scaled logical point.
#[inline(always)]
fn icon_pt(ox: f32, oy: f32, tex_u: f32, px: f32, py: f32) -> Point {
    Point::new(ox + px * tex_u, oy + py * tex_u)
}

/// Appends a single vector stroke line segment into `dl`.
///
/// # Arguments
///
/// - `&mut DisplayList` - Destination vector draw command list.
/// - `Point` - Segment start point.
/// - `Point` - Segment end point.
/// - `Color` - Stroke color.
/// - `f32` - Stroke thickness in logical pixels.
#[inline(always)]
fn icon_line(display_list: &mut DisplayList, from: Point, to: Point, color: Color, width: f32) {
    display_list.push(DrawCommand::Line {
        from,
        to,
        color,
        width,
    });
}

/// Draws a crisp native vector icon glyph for `name` directly into `dl` inside `bounds` with zero font-rasterization overhead.
///
/// # Arguments
///
/// - `EuvIconName` - Built-in vector icon variant to render.
/// - `Rect` - Target logical bounding box.
/// - `&mut DisplayList` - Destination vector draw command list.
/// - `Color` - Foreground stroke and accent fill color.
pub(crate) fn draw_euv_icon(
    name: EuvIconName,
    bounds: Rect,
    display_list: &mut DisplayList,
    color: Color,
) {
    let width_val: f32 = bounds.get_width().max(6.0);
    let height_val: f32 = bounds.get_height().max(6.0);
    let side: f32 = width_val.min(height_val);
    let ox: f32 = bounds.get_x() + (width_val - side) * 0.5;
    let oy: f32 = bounds.get_y() + (height_val - side) * 0.5;
    let tex_u: f32 = side / 16.0;
    let stroke_width: f32 = (side * 0.11).clamp(1.3, 2.2);
    match name {
        EuvIconName::Copy => {
            display_list.push(DrawCommand::FillRoundedRect {
                rect: Rect::new(ox + 5.5 * tex_u, oy + 5.5 * tex_u, 8.0 * tex_u, 8.0 * tex_u),
                color: COLOR_TRANSPARENT,
                radius: CornerRadius::all((1.8 * tex_u).max(1.0)),
                border: Border::new(stroke_width, color),
            });
            icon_line(
                display_list,
                icon_pt(ox, oy, tex_u, 10.5, 5.5),
                icon_pt(ox, oy, tex_u, 10.5, 2.5),
                color,
                stroke_width,
            );
            icon_line(
                display_list,
                icon_pt(ox, oy, tex_u, 10.5, 2.5),
                icon_pt(ox, oy, tex_u, 2.5, 2.5),
                color,
                stroke_width,
            );
            icon_line(
                display_list,
                icon_pt(ox, oy, tex_u, 2.5, 2.5),
                icon_pt(ox, oy, tex_u, 2.5, 10.5),
                color,
                stroke_width,
            );
            icon_line(
                display_list,
                icon_pt(ox, oy, tex_u, 2.5, 10.5),
                icon_pt(ox, oy, tex_u, 5.5, 10.5),
                color,
                stroke_width,
            );
        }
        EuvIconName::Check => {
            icon_line(
                display_list,
                icon_pt(ox, oy, tex_u, 3.0, 8.4),
                icon_pt(ox, oy, tex_u, 6.6, 12.0),
                color,
                stroke_width,
            );
            icon_line(
                display_list,
                icon_pt(ox, oy, tex_u, 6.6, 12.0),
                icon_pt(ox, oy, tex_u, 13.2, 4.4),
                color,
                stroke_width,
            );
        }
        EuvIconName::Maximize => {
            let x0: f32 = 2.0;
            let y0: f32 = 2.0;
            let x1: f32 = 14.0;
            let y1: f32 = 14.0;
            let arm: f32 = 4.2;
            icon_line(
                display_list,
                icon_pt(ox, oy, tex_u, x0, y0 + arm),
                icon_pt(ox, oy, tex_u, x0, y0),
                color,
                stroke_width,
            );
            icon_line(
                display_list,
                icon_pt(ox, oy, tex_u, x0, y0),
                icon_pt(ox, oy, tex_u, x0 + arm, y0),
                color,
                stroke_width,
            );
            icon_line(
                display_list,
                icon_pt(ox, oy, tex_u, x1 - arm, y0),
                icon_pt(ox, oy, tex_u, x1, y0),
                color,
                stroke_width,
            );
            icon_line(
                display_list,
                icon_pt(ox, oy, tex_u, x1, y0),
                icon_pt(ox, oy, tex_u, x1, y0 + arm),
                color,
                stroke_width,
            );
            icon_line(
                display_list,
                icon_pt(ox, oy, tex_u, x0, y1 - arm),
                icon_pt(ox, oy, tex_u, x0, y1),
                color,
                stroke_width,
            );
            icon_line(
                display_list,
                icon_pt(ox, oy, tex_u, x0, y1),
                icon_pt(ox, oy, tex_u, x0 + arm, y1),
                color,
                stroke_width,
            );
            icon_line(
                display_list,
                icon_pt(ox, oy, tex_u, x1 - arm, y1),
                icon_pt(ox, oy, tex_u, x1, y1),
                color,
                stroke_width,
            );
            icon_line(
                display_list,
                icon_pt(ox, oy, tex_u, x1, y1),
                icon_pt(ox, oy, tex_u, x1, y1 - arm),
                color,
                stroke_width,
            );
        }
        EuvIconName::Minimize => {
            let arm: f32 = 3.8;
            icon_line(
                display_list,
                icon_pt(ox, oy, tex_u, 2.2, 6.0),
                icon_pt(ox, oy, tex_u, 6.0, 6.0),
                color,
                stroke_width,
            );
            icon_line(
                display_list,
                icon_pt(ox, oy, tex_u, 6.0, 6.0),
                icon_pt(ox, oy, tex_u, 6.0, 2.2),
                color,
                stroke_width,
            );
            icon_line(
                display_list,
                icon_pt(ox, oy, tex_u, 10.0, 2.2),
                icon_pt(ox, oy, tex_u, 10.0, 6.0),
                color,
                stroke_width,
            );
            icon_line(
                display_list,
                icon_pt(ox, oy, tex_u, 10.0, 6.0),
                icon_pt(ox, oy, tex_u, 13.8, 6.0),
                color,
                stroke_width,
            );
            icon_line(
                display_list,
                icon_pt(ox, oy, tex_u, 2.2, 10.0),
                icon_pt(ox, oy, tex_u, 6.0, 10.0),
                color,
                stroke_width,
            );
            icon_line(
                display_list,
                icon_pt(ox, oy, tex_u, 6.0, 10.0),
                icon_pt(ox, oy, tex_u, 6.0, 13.8),
                color,
                stroke_width,
            );
            icon_line(
                display_list,
                icon_pt(ox, oy, tex_u, 10.0, 13.8),
                icon_pt(ox, oy, tex_u, 10.0, 10.0),
                color,
                stroke_width,
            );
            icon_line(
                display_list,
                icon_pt(ox, oy, tex_u, 10.0, 10.0),
                icon_pt(ox, oy, tex_u, 10.0 + arm, 10.0),
                color,
                stroke_width,
            );
        }
        EuvIconName::Close => {
            icon_line(
                display_list,
                icon_pt(ox, oy, tex_u, 3.5, 3.5),
                icon_pt(ox, oy, tex_u, 12.5, 12.5),
                color,
                stroke_width,
            );
            icon_line(
                display_list,
                icon_pt(ox, oy, tex_u, 12.5, 3.5),
                icon_pt(ox, oy, tex_u, 3.5, 12.5),
                color,
                stroke_width,
            );
        }
        EuvIconName::Search => {
            let delta_val: f32 = 8.4 * tex_u;
            display_list.push(DrawCommand::FillRoundedRect {
                rect: Rect::new(ox + 2.4 * tex_u, oy + 2.4 * tex_u, delta_val, delta_val),
                color: COLOR_TRANSPARENT,
                radius: CornerRadius::all(RADIUS_PILL),
                border: Border::new(stroke_width, color),
            });
            icon_line(
                display_list,
                icon_pt(ox, oy, tex_u, 9.3, 9.3),
                icon_pt(ox, oy, tex_u, 13.8, 13.8),
                color,
                stroke_width,
            );
        }
        EuvIconName::Sun => {
            let distance_val: f32 = 5.6 * tex_u;
            display_list.push(DrawCommand::FillRoundedRect {
                rect: Rect::new(
                    ox + 5.2 * tex_u,
                    oy + 5.2 * tex_u,
                    distance_val,
                    distance_val,
                ),
                color: COLOR_TRANSPARENT,
                radius: CornerRadius::all(RADIUS_PILL),
                border: Border::new(stroke_width, color),
            });
            icon_line(
                display_list,
                icon_pt(ox, oy, tex_u, 8.0, 1.6),
                icon_pt(ox, oy, tex_u, 8.0, 3.3),
                color,
                stroke_width,
            );
            icon_line(
                display_list,
                icon_pt(ox, oy, tex_u, 8.0, 12.7),
                icon_pt(ox, oy, tex_u, 8.0, 14.4),
                color,
                stroke_width,
            );
            icon_line(
                display_list,
                icon_pt(ox, oy, tex_u, 1.6, 8.0),
                icon_pt(ox, oy, tex_u, 3.3, 8.0),
                color,
                stroke_width,
            );
            icon_line(
                display_list,
                icon_pt(ox, oy, tex_u, 12.7, 8.0),
                icon_pt(ox, oy, tex_u, 14.4, 8.0),
                color,
                stroke_width,
            );
            icon_line(
                display_list,
                icon_pt(ox, oy, tex_u, 3.5, 3.5),
                icon_pt(ox, oy, tex_u, 4.8, 4.8),
                color,
                stroke_width,
            );
            icon_line(
                display_list,
                icon_pt(ox, oy, tex_u, 11.2, 11.2),
                icon_pt(ox, oy, tex_u, 12.5, 12.5),
                color,
                stroke_width,
            );
            icon_line(
                display_list,
                icon_pt(ox, oy, tex_u, 12.5, 3.5),
                icon_pt(ox, oy, tex_u, 11.2, 4.8),
                color,
                stroke_width,
            );
            icon_line(
                display_list,
                icon_pt(ox, oy, tex_u, 4.8, 11.2),
                icon_pt(ox, oy, tex_u, 3.5, 12.5),
                color,
                stroke_width,
            );
        }
        EuvIconName::Moon => {
            let c1x: f32 = 8.0;
            let c1y: f32 = 8.4;
            let r1: f32 = 5.4;
            let c2x: f32 = 11.0;
            let c2y: f32 = 5.6;
            let r2: f32 = 4.4;
            let dx: f32 = c2x - c1x;
            let dy: f32 = c2y - c1y;
            let dist: f32 = (dx * dx + dy * dy).sqrt();
            let base_ang: f32 = dy.atan2(dx);
            let a_dist: f32 = (r1 * r1 - r2 * r2 + dist * dist) / (2.0 * dist);
            let alpha1: f32 = (a_dist / r1).clamp(-1.0, 1.0).acos();
            let theta1_top: f32 = base_ang - alpha1;
            let theta1_bot: f32 = base_ang + alpha1;
            let theta1_end: f32 = theta1_top + TAU;
            let p_top: Point = icon_pt(
                ox,
                oy,
                tex_u,
                c1x + r1 * theta1_top.cos(),
                c1y + r1 * theta1_top.sin(),
            );
            let p_bot: Point = icon_pt(
                ox,
                oy,
                tex_u,
                c1x + r1 * theta1_bot.cos(),
                c1y + r1 * theta1_bot.sin(),
            );
            let outer_steps: usize = 18;
            let mut prev_outer: Point = p_bot;
            for step in 1..=outer_steps {
                let next_pt: Point = if step == outer_steps {
                    p_top
                } else {
                    let blend_factor: f32 = (step as f32) / (outer_steps as f32);
                    let ang: f32 = theta1_bot + (theta1_end - theta1_bot) * blend_factor;
                    icon_pt(ox, oy, tex_u, c1x + r1 * ang.cos(), c1y + r1 * ang.sin())
                };
                icon_line(display_list, prev_outer, next_pt, color, stroke_width);
                prev_outer = next_pt;
            }
            let p_top_x: f32 = c1x + r1 * theta1_top.cos();
            let p_top_y: f32 = c1y + r1 * theta1_top.sin();
            let p_bot_x: f32 = c1x + r1 * theta1_bot.cos();
            let p_bot_y: f32 = c1y + r1 * theta1_bot.sin();
            let mut theta2_top: f32 = (p_top_y - c2y).atan2(p_top_x - c2x);
            let theta2_bot: f32 = (p_bot_y - c2y).atan2(p_bot_x - c2x);
            if theta2_top < theta2_bot {
                theta2_top += TAU;
            }
            let inner_steps: usize = 12;
            let mut prev_inner: Point = p_top;
            for step in 1..=inner_steps {
                let next_pt: Point = if step == inner_steps {
                    p_bot
                } else {
                    let time_step: f32 = (step as f32) / (inner_steps as f32);
                    let ang: f32 = theta2_top + (theta2_bot - theta2_top) * time_step;
                    icon_pt(ox, oy, tex_u, c2x + r2 * ang.cos(), c2y + r2 * ang.sin())
                };
                icon_line(display_list, prev_inner, next_pt, color, stroke_width);
                prev_inner = next_pt;
            }
        }
        EuvIconName::Palette => {
            let depth_val: f32 = 11.6 * tex_u;
            display_list.push(DrawCommand::FillRoundedRect {
                rect: Rect::new(ox + 2.2 * tex_u, oy + 2.2 * tex_u, depth_val, depth_val),
                color: COLOR_TRANSPARENT,
                radius: CornerRadius::all(RADIUS_PILL),
                border: Border::new(stroke_width, color),
            });
            let dot_r: f32 = (1.35 * tex_u).max(1.2);
            display_list.push(DrawCommand::Circle {
                center: icon_pt(ox, oy, tex_u, 6.0, 6.2),
                radius: dot_r,
                color,
            });
            display_list.push(DrawCommand::Circle {
                center: icon_pt(ox, oy, tex_u, 10.0, 6.2),
                radius: dot_r,
                color,
            });
            display_list.push(DrawCommand::Circle {
                center: icon_pt(ox, oy, tex_u, 8.0, 10.2),
                radius: dot_r,
                color,
            });
        }
        EuvIconName::Menu => {
            icon_line(
                display_list,
                icon_pt(ox, oy, tex_u, 2.5, 4.2),
                icon_pt(ox, oy, tex_u, 13.5, 4.2),
                color,
                stroke_width,
            );
            icon_line(
                display_list,
                icon_pt(ox, oy, tex_u, 2.5, 8.0),
                icon_pt(ox, oy, tex_u, 13.5, 8.0),
                color,
                stroke_width,
            );
            icon_line(
                display_list,
                icon_pt(ox, oy, tex_u, 2.5, 11.8),
                icon_pt(ox, oy, tex_u, 13.5, 11.8),
                color,
                stroke_width,
            );
        }
        EuvIconName::Play => {
            display_list.push(DrawCommand::Triangle {
                p0: icon_pt(ox, oy, tex_u, 4.6, 3.0),
                p1: icon_pt(ox, oy, tex_u, 13.0, 8.0),
                p2: icon_pt(ox, oy, tex_u, 4.6, 13.0),
                color,
            });
        }
        EuvIconName::Pause => {
            let bar_w: f32 = (2.6 * tex_u).max(2.0);
            let bar_h: f32 = 9.6 * tex_u;
            display_list.push(DrawCommand::FillRoundedRect {
                rect: Rect::new(ox + 4.0 * tex_u, oy + 3.2 * tex_u, bar_w, bar_h),
                color,
                radius: CornerRadius::all(1.0),
                border: Border::default(),
            });
            display_list.push(DrawCommand::FillRoundedRect {
                rect: Rect::new(ox + 9.4 * tex_u, oy + 3.2 * tex_u, bar_w, bar_h),
                color,
                radius: CornerRadius::all(1.0),
                border: Border::default(),
            });
        }
        EuvIconName::Refresh => {
            let red_val: f32 = 5.0;
            let start_ang: f32 = -0.45;
            let sweep: f32 = -4.95;
            let steps: usize = 20;
            let head_pt: Point = icon_pt(
                ox,
                oy,
                tex_u,
                8.0 + red_val * start_ang.cos(),
                8.0 + red_val * start_ang.sin(),
            );
            let mut prev: Point = head_pt;
            for step in 1..=steps {
                let token_val: f32 = (step as f32) / (steps as f32);
                let ang: f32 = start_ang + sweep * token_val;
                let cur: Point = icon_pt(
                    ox,
                    oy,
                    tex_u,
                    8.0 + red_val * ang.cos(),
                    8.0 + red_val * ang.sin(),
                );
                icon_line(display_list, prev, cur, color, stroke_width);
                prev = cur;
            }
            icon_line(
                display_list,
                head_pt,
                icon_pt(ox, oy, tex_u, 12.6, 2.8),
                color,
                stroke_width,
            );
            icon_line(
                display_list,
                head_pt,
                icon_pt(ox, oy, tex_u, 9.6, 5.9),
                color,
                stroke_width,
            );
        }
        EuvIconName::Trash => {
            icon_line(
                display_list,
                icon_pt(ox, oy, tex_u, 2.8, 4.4),
                icon_pt(ox, oy, tex_u, 13.2, 4.4),
                color,
                stroke_width,
            );
            icon_line(
                display_list,
                icon_pt(ox, oy, tex_u, 5.8, 4.4),
                icon_pt(ox, oy, tex_u, 5.8, 2.4),
                color,
                stroke_width,
            );
            icon_line(
                display_list,
                icon_pt(ox, oy, tex_u, 5.8, 2.4),
                icon_pt(ox, oy, tex_u, 10.2, 2.4),
                color,
                stroke_width,
            );
            icon_line(
                display_list,
                icon_pt(ox, oy, tex_u, 10.2, 2.4),
                icon_pt(ox, oy, tex_u, 10.2, 4.4),
                color,
                stroke_width,
            );
            icon_line(
                display_list,
                icon_pt(ox, oy, tex_u, 4.4, 4.4),
                icon_pt(ox, oy, tex_u, 5.0, 13.2),
                color,
                stroke_width,
            );
            icon_line(
                display_list,
                icon_pt(ox, oy, tex_u, 5.0, 13.2),
                icon_pt(ox, oy, tex_u, 11.0, 13.2),
                color,
                stroke_width,
            );
            icon_line(
                display_list,
                icon_pt(ox, oy, tex_u, 11.0, 13.2),
                icon_pt(ox, oy, tex_u, 11.6, 4.4),
                color,
                stroke_width,
            );
            icon_line(
                display_list,
                icon_pt(ox, oy, tex_u, 6.8, 6.8),
                icon_pt(ox, oy, tex_u, 6.8, 11.0),
                color,
                stroke_width,
            );
            icon_line(
                display_list,
                icon_pt(ox, oy, tex_u, 9.2, 6.8),
                icon_pt(ox, oy, tex_u, 9.2, 11.0),
                color,
                stroke_width,
            );
        }
        EuvIconName::ChevronDown => {
            icon_line(
                display_list,
                icon_pt(ox, oy, tex_u, 3.6, 5.8),
                icon_pt(ox, oy, tex_u, 8.0, 10.6),
                color,
                stroke_width,
            );
            icon_line(
                display_list,
                icon_pt(ox, oy, tex_u, 8.0, 10.6),
                icon_pt(ox, oy, tex_u, 12.4, 5.8),
                color,
                stroke_width,
            );
        }
        EuvIconName::ChevronUp => {
            icon_line(
                display_list,
                icon_pt(ox, oy, tex_u, 3.6, 10.6),
                icon_pt(ox, oy, tex_u, 8.0, 5.8),
                color,
                stroke_width,
            );
            icon_line(
                display_list,
                icon_pt(ox, oy, tex_u, 8.0, 5.8),
                icon_pt(ox, oy, tex_u, 12.4, 10.6),
                color,
                stroke_width,
            );
        }
        EuvIconName::ChevronRight => {
            icon_line(
                display_list,
                icon_pt(ox, oy, tex_u, 5.8, 3.6),
                icon_pt(ox, oy, tex_u, 10.6, 8.0),
                color,
                stroke_width,
            );
            icon_line(
                display_list,
                icon_pt(ox, oy, tex_u, 10.6, 8.0),
                icon_pt(ox, oy, tex_u, 5.8, 12.4),
                color,
                stroke_width,
            );
        }
        EuvIconName::ArrowLeft => {
            icon_line(
                display_list,
                icon_pt(ox, oy, tex_u, 12.6, 8.0),
                icon_pt(ox, oy, tex_u, 3.6, 8.0),
                color,
                stroke_width,
            );
            icon_line(
                display_list,
                icon_pt(ox, oy, tex_u, 7.4, 4.2),
                icon_pt(ox, oy, tex_u, 3.6, 8.0),
                color,
                stroke_width,
            );
            icon_line(
                display_list,
                icon_pt(ox, oy, tex_u, 3.6, 8.0),
                icon_pt(ox, oy, tex_u, 7.4, 11.8),
                color,
                stroke_width,
            );
        }
        EuvIconName::ArrowRight => {
            icon_line(
                display_list,
                icon_pt(ox, oy, tex_u, 3.4, 8.0),
                icon_pt(ox, oy, tex_u, 12.4, 8.0),
                color,
                stroke_width,
            );
            icon_line(
                display_list,
                icon_pt(ox, oy, tex_u, 8.6, 4.2),
                icon_pt(ox, oy, tex_u, 12.4, 8.0),
                color,
                stroke_width,
            );
            icon_line(
                display_list,
                icon_pt(ox, oy, tex_u, 12.4, 8.0),
                icon_pt(ox, oy, tex_u, 8.6, 11.8),
                color,
                stroke_width,
            );
        }
        EuvIconName::ArrowUp => {
            icon_line(
                display_list,
                icon_pt(ox, oy, tex_u, 8.0, 12.6),
                icon_pt(ox, oy, tex_u, 8.0, 3.6),
                color,
                stroke_width,
            );
            icon_line(
                display_list,
                icon_pt(ox, oy, tex_u, 4.2, 7.4),
                icon_pt(ox, oy, tex_u, 8.0, 3.6),
                color,
                stroke_width,
            );
            icon_line(
                display_list,
                icon_pt(ox, oy, tex_u, 8.0, 3.6),
                icon_pt(ox, oy, tex_u, 11.8, 7.4),
                color,
                stroke_width,
            );
        }
        EuvIconName::ArrowDown => {
            icon_line(
                display_list,
                icon_pt(ox, oy, tex_u, 8.0, 3.4),
                icon_pt(ox, oy, tex_u, 8.0, 12.4),
                color,
                stroke_width,
            );
            icon_line(
                display_list,
                icon_pt(ox, oy, tex_u, 4.2, 8.6),
                icon_pt(ox, oy, tex_u, 8.0, 12.4),
                color,
                stroke_width,
            );
            icon_line(
                display_list,
                icon_pt(ox, oy, tex_u, 8.0, 12.4),
                icon_pt(ox, oy, tex_u, 11.8, 8.6),
                color,
                stroke_width,
            );
        }
        EuvIconName::Custom(svg_path) => {
            draw_custom_svg_icon(svg_path, bounds, display_list, color, stroke_width);
        }
    }
}

/// Parses floating-point numbers from a custom SVG path data string token stream.
///
/// # Arguments
///
/// - `&[u8]` - Raw ASCII SVG path bytes.
/// - `&mut usize` - Cursor byte offset updated past the parsed number.
///
/// # Returns
///
/// - `Option<f32>` - Parsed coordinate when present.
fn parse_svg_path_number(bytes: &[u8], cursor: &mut usize) -> Option<f32> {
    let len: usize = bytes.len();
    while *cursor < len && (bytes[*cursor].is_ascii_whitespace() || bytes[*cursor] == b',') {
        *cursor += 1;
    }
    if *cursor >= len {
        return None;
    }
    let start: usize = *cursor;
    if bytes[*cursor] == b'+' || bytes[*cursor] == b'-' {
        *cursor += 1;
    }
    let mut saw_digit: bool = false;
    while *cursor < len && bytes[*cursor].is_ascii_digit() {
        saw_digit = true;
        *cursor += 1;
    }
    if *cursor < len && bytes[*cursor] == b'.' {
        *cursor += 1;
        while *cursor < len && bytes[*cursor].is_ascii_digit() {
            saw_digit = true;
            *cursor += 1;
        }
    }
    if !saw_digit {
        *cursor = start;
        return None;
    }
    if *cursor < len && (bytes[*cursor] == b'e' || bytes[*cursor] == b'E') {
        let exp_start: usize = *cursor;
        *cursor += 1;
        if *cursor < len && (bytes[*cursor] == b'+' || bytes[*cursor] == b'-') {
            *cursor += 1;
        }
        let mut exp_digits: bool = false;
        while *cursor < len && bytes[*cursor].is_ascii_digit() {
            exp_digits = true;
            *cursor += 1;
        }
        if !exp_digits {
            *cursor = exp_start;
        }
    }
    let slice: &str = from_utf8(&bytes[start..*cursor]).ok()?;
    slice
        .parse::<f32>()
        .ok()
        .filter(|val: &f32| val.is_finite())
}

/// Renders a custom SVG path `d` attribute (or `<svg ...>` markup) inside `bounds` into `display_list`.
///
/// # Arguments
///
/// - `&str` - SVG path `d` string or `<svg ...>` document.
/// - `Rect` - Target logical bounding box.
/// - `&mut DisplayList` - Destination vector draw command list.
/// - `Color` - Stroke / fill color.
/// - `f32` - Stroke width in logical pixels.
fn draw_custom_svg_icon(
    svg_path: &str,
    bounds: Rect,
    display_list: &mut DisplayList,
    color: Color,
    stroke_width: f32,
) {
    let trimmed: &str = svg_path.trim();
    if trimmed.is_empty() {
        return;
    }
    let width_val: f32 = bounds.get_width().max(6.0);
    let height_val: f32 = bounds.get_height().max(6.0);
    let side: f32 = width_val.min(height_val);
    let ox: f32 = bounds.get_x() + (width_val - side) * 0.5;
    let oy: f32 = bounds.get_y() + (height_val - side) * 0.5;
    if trimmed.starts_with('<') {
        let opts: Options = Options::default();
        let resolvers: Resolvers<'_> = Resolvers::default();
        if let Ok(tree) = Tree::from_str(trimmed, &opts, &resolvers) {
            let px_side: u32 = (side.ceil() as u32).clamp(8, 256);
            if let Some(mut pixmap) = Pixmap::new(px_side, px_side) {
                let tree_sz: f32 = tree.size().width().max(tree.size().height()).max(1.0);
                let scale: f32 = (px_side as f32) / tree_sz;
                let transform: Transform = Transform::from_scale(scale, scale);
                render(&tree, transform, &mut pixmap.as_mut());
                let buf: ImageBuffer = ImageBuffer::new(px_side, px_side, pixmap.data().to_vec());
                display_list.push(DrawCommand::Image {
                    rect: Rect::new(ox, oy, side, side),
                    buffer: buf,
                    radius: CornerRadius::default(),
                    opacity: 1.0,
                });
                return;
            }
        }
    }
    let bytes: &[u8] = trimmed.as_bytes();
    let len: usize = bytes.len();
    let mut cursor: usize = 0;
    let mut cmd: u8 = 0;
    let mut cur_x: f32 = 0.0;
    let mut cur_y: f32 = 0.0;
    let mut start_x: f32 = 0.0;
    let mut start_y: f32 = 0.0;
    let mut segments: Vec<(f32, f32, f32, f32)> = Vec::new();
    let mut max_coord: f32 = 16.0;
    while cursor < len {
        while cursor < len && (bytes[cursor].is_ascii_whitespace() || bytes[cursor] == b',') {
            cursor += 1;
        }
        if cursor >= len {
            break;
        }
        if bytes[cursor].is_ascii_alphabetic() {
            cmd = bytes[cursor];
            cursor += 1;
        }
        match cmd {
            b'M' | b'm' => {
                let Some(nx) = parse_svg_path_number(bytes, &mut cursor) else {
                    break;
                };
                let Some(ny) = parse_svg_path_number(bytes, &mut cursor) else {
                    break;
                };
                if cmd == b'm' {
                    cur_x += nx;
                    cur_y += ny;
                } else {
                    cur_x = nx;
                    cur_y = ny;
                }
                start_x = cur_x;
                start_y = cur_y;
                max_coord = max_coord.max(cur_x).max(cur_y);
                cmd = if cmd == b'm' { b'l' } else { b'L' };
            }
            b'L' | b'l' => {
                let Some(nx) = parse_svg_path_number(bytes, &mut cursor) else {
                    break;
                };
                let Some(ny) = parse_svg_path_number(bytes, &mut cursor) else {
                    break;
                };
                let (tx, ty): (f32, f32) = if cmd == b'l' {
                    (cur_x + nx, cur_y + ny)
                } else {
                    (nx, ny)
                };
                segments.push((cur_x, cur_y, tx, ty));
                cur_x = tx;
                cur_y = ty;
                max_coord = max_coord.max(cur_x).max(cur_y);
            }
            b'H' | b'h' => {
                let Some(nx) = parse_svg_path_number(bytes, &mut cursor) else {
                    break;
                };
                let tx: f32 = if cmd == b'h' { cur_x + nx } else { nx };
                segments.push((cur_x, cur_y, tx, cur_y));
                cur_x = tx;
                max_coord = max_coord.max(cur_x);
            }
            b'V' | b'v' => {
                let Some(ny) = parse_svg_path_number(bytes, &mut cursor) else {
                    break;
                };
                let ty: f32 = if cmd == b'v' { cur_y + ny } else { ny };
                segments.push((cur_x, cur_y, cur_x, ty));
                cur_y = ty;
                max_coord = max_coord.max(cur_y);
            }
            b'Q' | b'q' => {
                let Some(cx) = parse_svg_path_number(bytes, &mut cursor) else {
                    break;
                };
                let Some(cy) = parse_svg_path_number(bytes, &mut cursor) else {
                    break;
                };
                let Some(ex) = parse_svg_path_number(bytes, &mut cursor) else {
                    break;
                };
                let Some(ey) = parse_svg_path_number(bytes, &mut cursor) else {
                    break;
                };
                let (cpx, cpy, tx, ty): (f32, f32, f32, f32) = if cmd == b'q' {
                    (cur_x + cx, cur_y + cy, cur_x + ex, cur_y + ey)
                } else {
                    (cx, cy, ex, ey)
                };
                let mut prev_x: f32 = cur_x;
                let mut prev_y: f32 = cur_y;
                for step in 1..=6 {
                    let t: f32 = (step as f32) / 6.0;
                    let inv: f32 = 1.0 - t;
                    let px: f32 = inv * inv * cur_x + 2.0 * inv * t * cpx + t * t * tx;
                    let py: f32 = inv * inv * cur_y + 2.0 * inv * t * cpy + t * t * ty;
                    segments.push((prev_x, prev_y, px, py));
                    prev_x = px;
                    prev_y = py;
                    max_coord = max_coord.max(px).max(py);
                }
                cur_x = tx;
                cur_y = ty;
            }
            b'C' | b'c' => {
                let Some(x1) = parse_svg_path_number(bytes, &mut cursor) else {
                    break;
                };
                let Some(y1) = parse_svg_path_number(bytes, &mut cursor) else {
                    break;
                };
                let Some(x2) = parse_svg_path_number(bytes, &mut cursor) else {
                    break;
                };
                let Some(y2) = parse_svg_path_number(bytes, &mut cursor) else {
                    break;
                };
                let Some(ex) = parse_svg_path_number(bytes, &mut cursor) else {
                    break;
                };
                let Some(ey) = parse_svg_path_number(bytes, &mut cursor) else {
                    break;
                };
                let (c1x, c1y, c2x, c2y, tx, ty): (f32, f32, f32, f32, f32, f32) = if cmd == b'c' {
                    (
                        cur_x + x1,
                        cur_y + y1,
                        cur_x + x2,
                        cur_y + y2,
                        cur_x + ex,
                        cur_y + ey,
                    )
                } else {
                    (x1, y1, x2, y2, ex, ey)
                };
                let mut prev_x: f32 = cur_x;
                let mut prev_y: f32 = cur_y;
                for step in 1..=8 {
                    let t: f32 = (step as f32) / 8.0;
                    let inv: f32 = 1.0 - t;
                    let px: f32 = inv * inv * inv * cur_x
                        + 3.0 * inv * inv * t * c1x
                        + 3.0 * inv * t * t * c2x
                        + t * t * t * tx;
                    let py: f32 = inv * inv * inv * cur_y
                        + 3.0 * inv * inv * t * c1y
                        + 3.0 * inv * t * t * c2y
                        + t * t * t * ty;
                    segments.push((prev_x, prev_y, px, py));
                    prev_x = px;
                    prev_y = py;
                    max_coord = max_coord.max(px).max(py);
                }
                cur_x = tx;
                cur_y = ty;
            }
            b'Z' | b'z' => {
                if (cur_x - start_x).abs() > 0.001 || (cur_y - start_y).abs() > 0.001 {
                    segments.push((cur_x, cur_y, start_x, start_y));
                }
                cur_x = start_x;
                cur_y = start_y;
                cmd = 0;
            }
            _ => {
                if parse_svg_path_number(bytes, &mut cursor).is_none() {
                    cursor += 1;
                }
            }
        }
    }
    let view_extent: f32 = if max_coord > 16.5 {
        max_coord.max(24.0)
    } else {
        16.0
    };
    let scale_u: f32 = side / view_extent;
    for (x0, y0, x1, y1) in segments.into_iter() {
        icon_line(
            display_list,
            icon_pt(ox, oy, scale_u, x0, y0),
            icon_pt(ox, oy, scale_u, x1, y1),
            color,
            stroke_width,
        );
    }
}

/// Draws a crisp VS Code Codicon-style disclosure chevron (`›` collapsed, `⌄` expanded) mathematically centered at the exact vertical and horizontal midpoint of `bounds`.
///
/// # Arguments
///
/// - `bool` - `true` for expanded down-pointing chevron, `false` for collapsed right-pointing chevron.
/// - `Rect` - Target logical bounding box.
/// - `&mut DisplayList` - Destination vector draw command list.
/// - `Color` - Foreground stroke color.
pub(crate) fn draw_disclosure_chevron(
    expanded: bool,
    bounds: Rect,
    display_list: &mut DisplayList,
    color: Color,
) {
    let width_val: f32 = bounds.get_width().max(8.0);
    let height_val: f32 = bounds.get_height().max(8.0);
    let side: f32 = width_val.min(height_val);
    let origin_left: f32 = bounds.get_x() + (width_val - side) * 0.5;
    let origin_top: f32 = bounds.get_y() + (height_val - side) * 0.5;
    let unit_scale: f32 = side / 16.0;
    let stroke_width: f32 = (side * 0.095).clamp(1.25, 1.85);
    if expanded {
        icon_line(
            display_list,
            icon_pt(origin_left, origin_top, unit_scale, 4.2, 6.0),
            icon_pt(origin_left, origin_top, unit_scale, 8.0, 10.0),
            color,
            stroke_width,
        );
        icon_line(
            display_list,
            icon_pt(origin_left, origin_top, unit_scale, 8.0, 10.0),
            icon_pt(origin_left, origin_top, unit_scale, 11.8, 6.0),
            color,
            stroke_width,
        );
    } else {
        icon_line(
            display_list,
            icon_pt(origin_left, origin_top, unit_scale, 6.0, 4.2),
            icon_pt(origin_left, origin_top, unit_scale, 10.0, 8.0),
            color,
            stroke_width,
        );
        icon_line(
            display_list,
            icon_pt(origin_left, origin_top, unit_scale, 10.0, 8.0),
            icon_pt(origin_left, origin_top, unit_scale, 6.0, 11.8),
            color,
            stroke_width,
        );
    }
}
