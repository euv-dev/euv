use super::*;

/// Returns `true` when `rect` has non-finite extents or is smaller than the minimum 4x4 logical pixel draw threshold.
///
/// # Arguments
///
/// - `Rect` - Candidate chart plot or clip rectangle.
///
/// # Returns
///
/// - `bool` - `true` when drawing should be skipped for degenerate bounds.
#[must_use]
fn is_degenerate_bounds(rect: Rect) -> bool {
    let width: f32 = rect.get_width();
    let height: f32 = rect.get_height();
    !(width.is_finite() && height.is_finite() && width >= 4.0 && height >= 4.0)
}

/// Returns `true` when either the plot rectangle or visible clip rectangle in `ctx` is degenerate.
///
/// # Arguments
///
/// - `&CartesianRenderContext<'_>` - Active Cartesian projection context.
///
/// # Returns
///
/// - `bool` - `true` when series rendering should be skipped.
#[must_use]
fn has_degenerate_context(ctx: &CartesianRenderContext<'_>) -> bool {
    is_degenerate_bounds(ctx.get_plot_rect()) || is_degenerate_bounds(ctx.get_visible_clip())
}

/// Renders background Cartesian grid split areas, split lines, and optional outer plot border (drawn BEFORE series).
///
/// # Arguments
///
/// - `&mut DisplayList` - Target draw command buffer.
/// - `Rect` - Active plot rectangle.
/// - `&CartesianAxesBundle<'_>` - Configured axes and computed scales.
/// - `ThemeTokens` - Active UI theme tokens.
pub(crate) fn render_cartesian_grid_backdrop(
    display_list: &mut DisplayList,
    plot: Rect,
    bundle: &CartesianAxesBundle<'_>,
    tokens: ThemeTokens,
) {
    if is_degenerate_bounds(plot) {
        return;
    }
    display_list.push(DrawCommand::PushClip(plot));
    let theme_palette: ThemePalette = tokens.get_palette();
    let grid_col: Color = theme_palette.get_border().multiply_alpha(0.55);
    let area_col: Color = theme_palette.get_muted().multiply_alpha(0.35);
    let x0: f32 = plot.get_x();
    let y0: f32 = plot.get_y();
    let x1: f32 = x0 + plot.get_width();
    let y1: f32 = y0 + plot.get_height();
    for (idx, (y_axis, y_scale)) in bundle.y_axes.iter().zip(bundle.y_scales.iter()).enumerate() {
        let ticks: &[f32] = y_scale.get_ticks().as_slice();
        if idx == 0 && y_axis.get_show_split_area() && ticks.len() >= 2 {
            for t_i in 0..(ticks.len() - 1) {
                if t_i % 2 == 1 {
                    let ya: f32 = y_scale.map_y(ticks[t_i], plot);
                    let yb: f32 = y_scale.map_y(ticks[t_i + 1], plot);
                    let top_y: f32 = ya.min(yb);
                    let height_val: f32 = (ya - yb).abs();
                    display_list.push(DrawCommand::FillRoundedRect {
                        rect: Rect::new(x0, top_y, plot.get_width(), height_val),
                        color: area_col,
                        radius: CornerRadius::all(0.0),
                        border: Border::default(),
                    });
                }
            }
        }
        if idx == 0 && y_axis.get_show_split_line() {
            for &tv in ticks.iter() {
                let py: f32 = y_scale.map_y(tv, plot);
                draw_dashed_line(
                    display_list,
                    Point::new(x0, py),
                    Point::new(x1, py),
                    grid_col,
                    1.0,
                    3.0,
                    3.0,
                );
            }
        }
    }
    for (idx, (x_axis, x_scale)) in bundle.x_axes.iter().zip(bundle.x_scales.iter()).enumerate() {
        if idx == 0 && x_axis.get_show_split_line() {
            for &tv in x_scale.get_ticks().iter() {
                let px: f32 = x_scale.map_x(tv, plot);
                draw_dashed_line(
                    display_list,
                    Point::new(px, y0),
                    Point::new(px, y1),
                    grid_col,
                    1.0,
                    3.0,
                    3.0,
                );
            }
        }
    }
    display_list.push(DrawCommand::PopClip);
}

/// Measures exact non-overlapping `(left, right, top, bottom)` margins for one Cartesian subplot from its formatted tick labels, axis names, and series headroom.
///
/// # Arguments
///
/// - `&EuvChartGrid` - Grid margin preferences.
/// - `Rect` - Outer bounds allocated to this subplot band.
/// - `f32` - Minimum top headroom required by series marks, ripples, and data labels.
/// - `&CartesianAxesBundle<'_>` - Configured axes and resolved scales for this subplot.
///
/// # Returns
///
/// - `(f32, f32, f32, f32)` - Tuple `(left_margin, right_margin, top_margin, bottom_margin)`.
#[must_use]
pub(crate) fn measure_cartesian_subplot_margins(
    grid: &EuvChartGrid,
    sub_bounds: Rect,
    required_top: f32,
    bundle: &CartesianAxesBundle<'_>,
) -> (f32, f32, f32, f32) {
    let tick_h: f32 = measure_chart_text_height(9.5);
    let mut left_y_w: f32 = 0.0;
    let mut right_y_w: f32 = 0.0;
    let mut has_left_y: bool = false;
    let mut has_right_y: bool = false;
    let mut has_y_name: bool = false;
    for (idx, (y_axis, y_scale)) in bundle.y_axes.iter().zip(bundle.y_scales.iter()).enumerate() {
        let side: EuvChartPosition = y_axis.position_opt().unwrap_or(if idx == 0 {
            EuvChartPosition::Left
        } else {
            EuvChartPosition::Right
        });
        if !y_axis.get_name().is_empty() {
            has_y_name = true;
        }
        let mut max_lbl_w: f32 = 0.0;
        if y_axis.get_show_axis_label() {
            for lbl in y_scale.get_labels().iter() {
                max_lbl_w = max_lbl_w.max(
                    measure_chart_text_size(lbl.as_str(), 9.5, FontWeight::Normal).get_width(),
                );
            }
        }
        let needed: f32 = if max_lbl_w > 0.5 {
            max_lbl_w + CARTESIAN_TICK_LEN + 8.0
        } else {
            10.0
        };
        if side == EuvChartPosition::Right {
            has_right_y = true;
            right_y_w = right_y_w.max(needed);
        } else {
            has_left_y = true;
            left_y_w = left_y_w.max(needed);
        }
    }
    let mut first_x_overhang: f32 = 0.0;
    let mut last_x_overhang: f32 = 0.0;
    let mut bot_x_h: f32 = tick_h * 0.5 + 3.0;
    let mut top_x_h: f32 = 0.0;
    for (idx, (x_axis, x_scale)) in bundle.x_axes.iter().zip(bundle.x_scales.iter()).enumerate() {
        let side: EuvChartPosition = x_axis.position_opt().unwrap_or(if idx == 0 {
            EuvChartPosition::Bottom
        } else {
            EuvChartPosition::Top
        });
        if x_axis.get_show_axis_label() {
            if let Some(first_lbl) = x_scale.get_labels().first() {
                let w: f32 = measure_chart_text_size(first_lbl.as_str(), 9.5, FontWeight::Normal)
                    .get_width();
                first_x_overhang = first_x_overhang.max((w * 0.5 + 2.0).min(36.0));
            }
            if let Some(last_lbl) = x_scale.get_labels().last() {
                let w: f32 =
                    measure_chart_text_size(last_lbl.as_str(), 9.5, FontWeight::Normal).get_width();
                last_x_overhang = last_x_overhang.max((w * 0.5 + 2.0).min(36.0));
            }
        }
        let ticks_band: f32 = if x_axis.get_show_axis_label() {
            CARTESIAN_TICK_LEN + 3.0 + tick_h + 2.0
        } else if x_axis.get_show_axis_tick() {
            CARTESIAN_TICK_LEN + 4.0
        } else {
            4.0
        };
        let name_band: f32 = if !x_axis.get_name().is_empty() {
            tick_h + 4.0
        } else {
            0.0
        };
        let total_band: f32 = ticks_band + name_band;
        if side == EuvChartPosition::Top {
            top_x_h = top_x_h.max(total_band);
        } else {
            bot_x_h = bot_x_h.max(total_band);
        }
    }
    let min_left: f32 = if has_left_y {
        left_y_w.max(if grid.get_contain_label() { 38.0 } else { 24.0 })
    } else {
        first_x_overhang.max(8.0)
    };
    let min_right: f32 = if has_right_y {
        right_y_w.max(38.0)
    } else {
        last_x_overhang.max(8.0)
    };
    let y_name_band: f32 = if has_y_name { tick_h + 7.0 } else { 0.0 };
    let min_top: f32 = required_top
        .max(top_x_h)
        .max(y_name_band)
        .max(tick_h * 0.5 + 4.0);
    let max_left: f32 = (sub_bounds.get_width() * 0.36).max(24.0);
    let max_right: f32 = (sub_bounds.get_width() * 0.32).max(12.0);
    let max_vert: f32 = (sub_bounds.get_height() * 0.38).max(22.0);
    let left_m: f32 = grid.get_left().max(min_left).min(max_left);
    let right_m: f32 = grid.get_right().max(min_right).min(max_right);
    let top_m: f32 = grid.get_top().max(min_top).min(max_vert);
    let bot_m: f32 = grid.get_bottom().max(bot_x_h).min(max_vert);
    (left_m, right_m, top_m, bot_m)
}

/// Computes the visible plot clip rectangle intersected with `visible_viewport`, pinned left/right Y-axis margins, and an upper headroom ceiling `top_headroom_y` so peak symbols, labels, and mark badges remain unclipped inside the subplot margin.
///
/// # Arguments
///
/// - `Rect` - Full logical subplot rectangle.
/// - `Rect` - Active visible scroll viewport in canvas coordinates.
/// - `&[EuvChartAxis]` - Configured Y axes for this subplot.
/// - `f32` - Upper vertical clip ceiling in canvas coordinates (`<= plot.get_y()`).
/// - `(f32, f32)` - Measured `(left_axis_w, right_axis_w)` strip widths in logical pixels.
///
/// # Returns
///
/// - `Rect` - Clipped visible plot rectangle keeping series points, labels, and annotations strictly inside the visible scroll window and subplot headroom.
#[must_use]
pub(crate) fn compute_visible_plot_clip(
    plot: Rect,
    visible_viewport: Rect,
    y_axes: &[EuvChartAxis],
    top_headroom_y: f32,
    axis_widths: (f32, f32),
) -> Rect {
    let (left_axis_w, right_axis_w): (f32, f32) = axis_widths;
    let x0: f32 = plot.get_x();
    let x1: f32 = plot.right();
    let has_left_y: bool = y_axes
        .iter()
        .enumerate()
        .any(|(idx, ax): (usize, &EuvChartAxis)| {
            ax.position_opt()
                .map(|pos: EuvChartPosition| pos != EuvChartPosition::Right)
                .unwrap_or(idx == 0)
        });
    let has_right_y: bool = y_axes
        .iter()
        .enumerate()
        .any(|(idx, ax): (usize, &EuvChartAxis)| {
            ax.position_opt()
                .map(|pos: EuvChartPosition| pos == EuvChartPosition::Right)
                .unwrap_or(idx > 0)
        });
    let safe_x1: f32 = x1.max(x0);
    let vis_left: f32 = if has_left_y {
        (visible_viewport.get_x() + left_axis_w).clamp(x0, safe_x1)
    } else {
        visible_viewport.get_x().clamp(x0, safe_x1)
    };
    let vis_right: f32 = if has_right_y {
        (visible_viewport.right() - right_axis_w).clamp(vis_left, safe_x1)
    } else {
        visible_viewport.right().clamp(vis_left, safe_x1)
    };
    let top_floor: f32 = top_headroom_y.min(plot.get_y());
    let safe_bot: f32 = plot.bottom().max(top_floor);
    let vis_top: f32 = visible_viewport
        .get_y()
        .max(top_floor)
        .clamp(top_floor, safe_bot);
    let vis_bot: f32 = visible_viewport.bottom().clamp(vis_top, safe_bot);
    Rect::new(
        vis_left,
        vis_top,
        (vis_right - vis_left).max(0.0),
        (vis_bot - vis_top).max(0.0),
    )
}

/// Plans all Cartesian X-axis and Y-axis tick labels and axis names upfront and claims them in `OccupiedLabels` so series labels and mark annotations never collide with axes.
///
/// # Arguments
///
/// - `Rect` - Active plot rectangle.
/// - `Rect` - Full subplot band bounds.
/// - `Rect` - Visible scroll viewport in canvas coordinates.
/// - `(f32, f32)` - Measured `(left_axis_w, right_axis_w)` strip widths in logical pixels.
/// - `&CartesianAxesBundle<'_>` - Configured axes and computed scales.
/// - `&ChartDrawFrame<'_>` - Active chart frame with shared `OccupiedLabels`.
///
/// # Returns
///
/// - `Vec<PlannedAxisLabel>` - Committed non-overlapping axis labels deferred until foreground paint.
#[must_use]
pub(crate) fn plan_cartesian_axes_labels(
    plot: Rect,
    sub_bounds: Rect,
    visible_viewport: Rect,
    axis_widths: (f32, f32),
    bundle: &CartesianAxesBundle<'_>,
    frame: &ChartDrawFrame<'_>,
) -> Vec<PlannedAxisLabel> {
    let (left_axis_w, right_axis_w): (f32, f32) = axis_widths;
    let mut planned: Vec<PlannedAxisLabel> = Vec::new();
    let safe_canvas: Rect = frame.safe_canvas();
    let label_clip: Rect = sub_bounds.intersect(safe_canvas).unwrap_or(sub_bounds);
    let x0: f32 = plot.get_x();
    let y0: f32 = plot.get_y();
    let x1: f32 = plot.right();
    let y1: f32 = plot.bottom();
    let tick_h: f32 = measure_chart_text_height(9.5);
    let vis_left_axis_x: f32 =
        (visible_viewport.get_x() + left_axis_w).clamp(x0, (x1 - 24.0).max(x0));
    let vis_right_axis_x: f32 =
        (visible_viewport.right() - right_axis_w).clamp((x0 + 24.0).min(x1), x1);
    let left_scrolled: bool = vis_left_axis_x > x0 + 0.5;
    let right_scrolled: bool = vis_right_axis_x < x1 - 0.5;
    let vis_plot_clip: Rect =
        compute_visible_plot_clip(plot, visible_viewport, bundle.y_axes, y0, axis_widths);
    let vis_x0: f32 = vis_plot_clip.get_x();
    let vis_x1: f32 = vis_plot_clip.right();
    let vis_outer_left: f32 = visible_viewport.get_x().max(label_clip.get_x());
    let vis_outer_right: f32 = visible_viewport.right().min(label_clip.right());
    for (idx, (y_axis, _)) in bundle.y_axes.iter().zip(bundle.y_scales.iter()).enumerate() {
        if y_axis.get_name().is_empty() {
            continue;
        }
        let side: EuvChartPosition = y_axis.position_opt().unwrap_or(if idx == 0 {
            EuvChartPosition::Left
        } else {
            EuvChartPosition::Right
        });
        let max_name_w: f32 = ((vis_outer_right - vis_outer_left) * 0.44).max(32.0);
        let Some(fitted) = fit_chart_text_to_width(
            y_axis.get_name().as_str(),
            max_name_w,
            9.5,
            FontWeight::SemiBold,
        ) else {
            continue;
        };
        let name_w: f32 = measure_chart_text_size(fitted.as_str(), 9.5, FontWeight::SemiBold)
            .get_width()
            .min(max_name_w);
        let name_y: f32 = (y0 - tick_h - 6.0).clamp(
            label_clip.get_y() + 1.0,
            (y0 - tick_h - 1.0).max(label_clip.get_y() + 1.0),
        );
        let (nx, align): (f32, TextAlign) = if side == EuvChartPosition::Right {
            (
                (vis_outer_right - name_w).max(vis_outer_left),
                TextAlign::Right,
            )
        } else {
            (vis_outer_left, TextAlign::Left)
        };
        let rect: Rect = Rect::new(nx, name_y, name_w, tick_h);
        if frame.try_claim_label(rect, label_clip, 2.0) {
            planned.push(PlannedAxisLabel {
                rect,
                text: fitted,
                font_size: 9.5,
                weight: FontWeight::SemiBold,
                align,
            });
        }
    }
    for (idx, (x_axis, _)) in bundle.x_axes.iter().zip(bundle.x_scales.iter()).enumerate() {
        if x_axis.get_name().is_empty() || vis_x1 <= vis_x0 {
            continue;
        }
        let side: EuvChartPosition = x_axis.position_opt().unwrap_or(if idx == 0 {
            EuvChartPosition::Bottom
        } else {
            EuvChartPosition::Top
        });
        let max_name_w: f32 = ((vis_x1 - vis_x0) * 0.48).max(32.0);
        let Some(fitted) = fit_chart_text_to_width(
            x_axis.get_name().as_str(),
            max_name_w,
            9.5,
            FontWeight::SemiBold,
        ) else {
            continue;
        };
        let name_w: f32 = measure_chart_text_size(fitted.as_str(), 9.5, FontWeight::SemiBold)
            .get_width()
            .min(max_name_w);
        let name_y: f32 = if side == EuvChartPosition::Top {
            label_clip.get_y() + 1.0
        } else {
            (y1 + CARTESIAN_TICK_LEN + 3.0 + tick_h + 2.0)
                .min((label_clip.bottom() - tick_h).max(y1 + 2.0))
        };
        let centered_x: f32 = (vis_x0 + (vis_x1 - vis_x0 - name_w) * 0.5).clamp(
            label_clip.get_x(),
            (label_clip.right() - name_w).max(label_clip.get_x()),
        );
        let right_x: f32 = (vis_x1 - name_w).clamp(
            label_clip.get_x(),
            (label_clip.right() - name_w).max(label_clip.get_x()),
        );
        let cands: [Rect; 2] = [
            Rect::new(centered_x, name_y, name_w, tick_h),
            Rect::new(right_x, name_y, name_w, tick_h),
        ];
        if let Some(claimed) = frame.try_place_label_candidates(&cands, label_clip, 2.0) {
            let align: TextAlign = if (claimed.get_x() - right_x).abs() < 0.5 {
                TextAlign::Right
            } else {
                TextAlign::Center
            };
            planned.push(PlannedAxisLabel {
                rect: claimed,
                text: fitted,
                font_size: 9.5,
                weight: FontWeight::SemiBold,
                align,
            });
        }
    }
    for (idx, (y_axis, y_scale)) in bundle.y_axes.iter().zip(bundle.y_scales.iter()).enumerate() {
        if !y_axis.get_show_axis_label() {
            continue;
        }
        let side: EuvChartPosition = y_axis.position_opt().unwrap_or(if idx == 0 {
            EuvChartPosition::Left
        } else {
            EuvChartPosition::Right
        });
        let axis_x: f32 = if side == EuvChartPosition::Right {
            if right_scrolled { vis_right_axis_x } else { x1 }
        } else if left_scrolled {
            vis_left_axis_x
        } else {
            x0
        };
        let ticks: &[f32] = y_scale.get_ticks().as_slice();
        let labels: &[String] = y_scale.get_labels().as_slice();
        let avail_w: f32 = if side == EuvChartPosition::Right {
            (vis_outer_right - (axis_x + CARTESIAN_TICK_LEN + 3.0)).max(14.0)
        } else {
            (axis_x - CARTESIAN_TICK_LEN - 3.0 - vis_outer_left).max(14.0)
        };
        for (t_i, &tv) in ticks.iter().enumerate() {
            let Some(caption_label) = labels.get(t_i) else {
                continue;
            };
            let Some(fitted) =
                fit_chart_text_to_width(caption_label.as_str(), avail_w, 9.5, FontWeight::Normal)
            else {
                continue;
            };
            let lbl_w: f32 = measure_chart_text_size(fitted.as_str(), 9.5, FontWeight::Normal)
                .get_width()
                .min(avail_w);
            let py: f32 = y_scale.map_y(tv, plot);
            let ly: f32 = (py - tick_h * 0.5).clamp(
                label_clip.get_y() + 1.0,
                (label_clip.bottom() - tick_h).max(label_clip.get_y() + 1.0),
            );
            let (lx, align): (f32, TextAlign) = if side == EuvChartPosition::Right {
                (axis_x + CARTESIAN_TICK_LEN + 3.0, TextAlign::Left)
            } else {
                (
                    (axis_x - CARTESIAN_TICK_LEN - 3.0 - lbl_w).max(vis_outer_left),
                    TextAlign::Right,
                )
            };
            let rect: Rect = Rect::new(lx, ly, lbl_w, tick_h);
            if frame.try_claim_label(rect, label_clip, 2.0) {
                planned.push(PlannedAxisLabel {
                    rect,
                    text: fitted,
                    font_size: 9.5,
                    weight: FontWeight::Normal,
                    align,
                });
            }
        }
    }
    for (idx, (x_axis, x_scale)) in bundle.x_axes.iter().zip(bundle.x_scales.iter()).enumerate() {
        if !x_axis.get_show_axis_label() {
            continue;
        }
        let side: EuvChartPosition = x_axis.position_opt().unwrap_or(if idx == 0 {
            EuvChartPosition::Bottom
        } else {
            EuvChartPosition::Top
        });
        let axis_y: f32 = if side == EuvChartPosition::Top {
            y0
        } else {
            y1
        };
        let ly: f32 = if side == EuvChartPosition::Top {
            (axis_y - CARTESIAN_TICK_LEN - 2.0 - tick_h).clamp(
                label_clip.get_y() + 1.0,
                (axis_y - tick_h - 1.0).max(label_clip.get_y() + 1.0),
            )
        } else {
            (axis_y + CARTESIAN_TICK_LEN + 2.0)
                .min((label_clip.bottom() - tick_h).max(axis_y + 1.0))
        };
        let ticks: &[f32] = x_scale.get_ticks().as_slice();
        let labels: &[String] = x_scale.get_labels().as_slice();
        let mut visible_ticks: Vec<(usize, f32, &str)> = Vec::new();
        for (t_i, &tv) in ticks.iter().enumerate() {
            let px: f32 = x_scale.map_x(tv, plot);
            if px < vis_x0 - 1.0 || px > vis_x1 + 1.0 {
                continue;
            }
            if let Some(label_text) = labels.get(t_i)
                && !label_text.is_empty()
            {
                visible_ticks.push((t_i, px, label_text.as_str()));
            }
        }
        if visible_ticks.is_empty() {
            continue;
        }
        let max_slot_w: f32 =
            ((vis_x1 - vis_x0) / (visible_ticks.len().min(3) as f32)).clamp(32.0, 96.0);
        let mut max_measured_w: f32 = 24.0;
        for &(_, _, raw) in visible_ticks.iter() {
            let w: f32 = measure_chart_text_size(raw, 9.5, FontWeight::Normal)
                .get_width()
                .min(max_slot_w);
            max_measured_w = max_measured_w.max(w);
        }
        let min_step: f32 = (max_measured_w + 8.0).max(CARTESIAN_MIN_X_LABEL_STEP * 0.72);
        let max_labels: usize = (((vis_x1 - vis_x0) / min_step).floor() as usize).max(1);
        let stride: usize = if visible_ticks.len() > max_labels {
            visible_ticks.len().div_ceil(max_labels)
        } else {
            1
        };
        let min_lx: f32 = label_clip.get_x();
        let max_rx: f32 = label_clip.right();
        for (vis_i, &(_, px, raw)) in visible_ticks.iter().enumerate() {
            if vis_i % stride != 0 {
                continue;
            }
            let Some(fitted) = fit_chart_text_to_width(raw, max_slot_w, 9.5, FontWeight::Normal)
            else {
                continue;
            };
            let lbl_w: f32 = measure_chart_text_size(fitted.as_str(), 9.5, FontWeight::Normal)
                .get_width()
                .min(max_slot_w)
                .min((max_rx - min_lx).max(4.0));
            let lx: f32 = (px - lbl_w * 0.5).clamp(min_lx, (max_rx - lbl_w).max(min_lx));
            let rect: Rect = Rect::new(lx, ly, lbl_w, tick_h);
            if frame.try_claim_label(rect, label_clip, 4.0) {
                planned.push(PlannedAxisLabel {
                    rect,
                    text: fitted,
                    font_size: 9.5,
                    weight: FontWeight::Normal,
                    align: TextAlign::Center,
                });
            }
        }
    }
    planned
}

/// Computes pinned left/right Y-axis X coordinates and whether each gutter is currently scrolled past `plot`.
///
/// # Arguments
///
/// - `Rect` - Active plot rectangle.
/// - `Rect` - Visible horizontal viewport in canvas coordinates.
/// - `(f32, f32)` - Left and right Y-axis gutter widths.
///
/// # Returns
///
/// - `((f32, f32), (bool, bool))` - `((vis_left_axis_x, vis_right_axis_x), (left_scrolled, right_scrolled))`.
#[must_use]
fn compute_pinned_y_axis_bounds(
    plot: Rect,
    visible_viewport: Rect,
    axis_widths: (f32, f32),
) -> ((f32, f32), (bool, bool)) {
    let (left_axis_w, right_axis_w): (f32, f32) = axis_widths;
    let plot_x0: f32 = plot.get_x();
    let plot_x1: f32 = plot_x0 + plot.get_width();
    let vis_left_axis_x: f32 =
        (visible_viewport.get_x() + left_axis_w).clamp(plot_x0, (plot_x1 - 24.0).max(plot_x0));
    let vis_right_axis_x: f32 =
        (visible_viewport.right() - right_axis_w).clamp((plot_x0 + 24.0).min(plot_x1), plot_x1);
    (
        (vis_left_axis_x, vis_right_axis_x),
        (
            vis_left_axis_x > plot_x0 + 0.5,
            vis_right_axis_x < plot_x1 - 0.5,
        ),
    )
}

/// Resolves the rendered side (`Left` or `Right`) for a Y axis entry.
///
/// # Arguments
///
/// - `&EuvChartAxis` - Y-axis configuration.
/// - `usize` - Zero-based Y-axis index.
///
/// # Returns
///
/// - `EuvChartPosition` - Effective axis side.
#[must_use]
fn resolve_y_axis_side(y_axis: &EuvChartAxis, axis_idx: usize) -> EuvChartPosition {
    y_axis.position_opt().unwrap_or(if axis_idx == 0 {
        EuvChartPosition::Left
    } else {
        EuvChartPosition::Right
    })
}

/// Draws a single Y-axis spine and its outward tick stubs at `axis_x`.
///
/// # Arguments
///
/// - `&mut DisplayList` - Target draw command buffer.
/// - `Rect` - Active plot rectangle.
/// - `&EuvChartAxis` - Y-axis configuration.
/// - `&EuvChartAxisScale` - Computed Y-axis scale.
/// - `(f32, EuvChartPosition, Color)` - Tuple of `(axis_x, side, axis_color)`.
fn draw_y_axis_line_and_ticks(
    display_list: &mut DisplayList,
    plot: Rect,
    y_axis: &EuvChartAxis,
    y_scale: &EuvChartAxisScale,
    style: (f32, EuvChartPosition, Color),
) {
    let (axis_x, side, axis_col): (f32, EuvChartPosition, Color) = style;
    let plot_y0: f32 = plot.get_y();
    let plot_y1: f32 = plot_y0 + plot.get_height();
    if y_axis.get_show_axis_line() {
        display_list.push(DrawCommand::Line {
            from: Point::new(axis_x, plot_y0),
            to: Point::new(axis_x, plot_y1),
            color: axis_col,
            width: 1.0,
        });
    }
    if y_axis.get_show_axis_tick() {
        let tick_dx: f32 = if side == EuvChartPosition::Right {
            CARTESIAN_TICK_LEN
        } else {
            -CARTESIAN_TICK_LEN
        };
        for &tick_val in y_scale.get_ticks().iter() {
            let tick_y: f32 = y_scale.map_y(tick_val, plot);
            display_list.push(DrawCommand::Line {
                from: Point::new(axis_x, tick_y),
                to: Point::new(axis_x + tick_dx, tick_y),
                color: axis_col,
                width: 1.0,
            });
        }
    }
}

/// Renders Cartesian X-axis lines/ticks, optional plot border, and non-scrolled Y-axis lines/ticks BEFORE foreground symbol overlays.
///
/// # Arguments
///
/// - `&mut DisplayList` - Target draw command buffer.
/// - `Rect` - Active plot rectangle.
/// - `(f32, f32)` - Left and right Y-axis gutter widths.
/// - `Rect` - Visible horizontal viewport in canvas coordinates.
/// - `&CartesianAxesBundle<'_>` - Configured axes and computed scales.
/// - `ThemeTokens` - Active UI theme tokens.
pub(crate) fn render_cartesian_axes_lines_and_ticks(
    display_list: &mut DisplayList,
    plot: Rect,
    axis_widths: (f32, f32),
    visible_viewport: Rect,
    bundle: &CartesianAxesBundle<'_>,
    tokens: ThemeTokens,
) {
    if is_degenerate_bounds(plot) || is_degenerate_bounds(visible_viewport) {
        return;
    }
    let axis_col: Color = tokens.get_palette().get_border();
    let plot_x0: f32 = plot.get_x();
    let plot_y0: f32 = plot.get_y();
    let plot_x1: f32 = plot_x0 + plot.get_width();
    let plot_y1: f32 = plot_y0 + plot.get_height();
    let (_, (left_scrolled, right_scrolled)): ((f32, f32), (bool, bool)) =
        compute_pinned_y_axis_bounds(plot, visible_viewport, axis_widths);
    let vis_plot_clip: Rect =
        compute_visible_plot_clip(plot, visible_viewport, bundle.y_axes, plot_y0, axis_widths);
    let vis_x0: f32 = vis_plot_clip.get_x();
    let vis_x1: f32 = vis_plot_clip.right();
    display_list.push(DrawCommand::PushClip(visible_viewport));
    for (axis_idx, (x_axis, x_scale)) in
        bundle.x_axes.iter().zip(bundle.x_scales.iter()).enumerate()
    {
        let side: EuvChartPosition = x_axis.position_opt().unwrap_or(if axis_idx == 0 {
            EuvChartPosition::Bottom
        } else {
            EuvChartPosition::Top
        });
        let axis_y: f32 = if side == EuvChartPosition::Top {
            plot_y0
        } else {
            plot_y1
        };
        if x_axis.get_show_axis_line() && vis_x1 > vis_x0 {
            display_list.push(DrawCommand::Line {
                from: Point::new(vis_x0, axis_y),
                to: Point::new(vis_x1, axis_y),
                color: axis_col,
                width: 1.0,
            });
        }
        if x_axis.get_show_axis_tick() {
            let tick_dy: f32 = if side == EuvChartPosition::Top {
                -CARTESIAN_TICK_LEN
            } else {
                CARTESIAN_TICK_LEN
            };
            for &tick_val in x_scale.get_ticks().iter() {
                let tick_x: f32 = x_scale.map_x(tick_val, plot);
                if tick_x < vis_x0 - 1.0 || tick_x > vis_x1 + 1.0 {
                    continue;
                }
                display_list.push(DrawCommand::Line {
                    from: Point::new(tick_x, axis_y),
                    to: Point::new(tick_x, axis_y + tick_dy),
                    color: axis_col,
                    width: 1.0,
                });
            }
        }
    }
    if bundle.show_border && vis_plot_clip.get_width() > 0.0 && vis_plot_clip.get_height() > 0.0 {
        display_list.push(DrawCommand::FillRoundedRect {
            rect: vis_plot_clip,
            color: COLOR_TRANSPARENT,
            radius: CornerRadius::all(0.0),
            border: Border::new(1.0, axis_col),
        });
    }
    for (axis_idx, (y_axis, y_scale)) in
        bundle.y_axes.iter().zip(bundle.y_scales.iter()).enumerate()
    {
        let side: EuvChartPosition = resolve_y_axis_side(y_axis, axis_idx);
        let is_right: bool = side == EuvChartPosition::Right;
        let is_scrolled: bool = if is_right {
            right_scrolled
        } else {
            left_scrolled
        };
        if is_scrolled {
            continue;
        }
        let axis_x: f32 = if is_right { plot_x1 } else { plot_x0 };
        draw_y_axis_line_and_ticks(
            display_list,
            plot,
            y_axis,
            y_scale,
            (axis_x, side, axis_col),
        );
    }
    display_list.push(DrawCommand::PopClip);
}

/// Renders horizontally-scrolled pinned Y-axis gutter masks/lines and all pre-planned axis labels at the highest foreground Z-order.
///
/// # Arguments
///
/// - `&mut DisplayList` - Target draw command buffer.
/// - `Rect` - Active plot rectangle.
/// - `((f32, f32), (f32, f32))` - `((subplot_top, subplot_bottom), (left_axis_width, right_axis_width))`.
/// - `Rect` - Visible horizontal viewport in canvas coordinates used to pin Y-axis strips during scroll.
/// - `&CartesianAxesBundle<'_>` - Configured axes and computed scales.
/// - `&[PlannedAxisLabel]` - Pre-planned collision-free tick and axis-name labels.
/// - `(ThemeTokens, Color)` - Active UI theme tokens and resolved opaque backing card color.
pub(crate) fn render_cartesian_axes_labels_foreground(
    display_list: &mut DisplayList,
    plot: Rect,
    subplot_metrics: ((f32, f32), (f32, f32)),
    visible_viewport: Rect,
    bundle: &CartesianAxesBundle<'_>,
    planned_labels: &[PlannedAxisLabel],
    theme_style: (ThemeTokens, Color),
) {
    if is_degenerate_bounds(plot) || is_degenerate_bounds(visible_viewport) {
        return;
    }
    let ((subplot_top, _subplot_bottom), axis_widths): ((f32, f32), (f32, f32)) = subplot_metrics;
    let (left_axis_w, right_axis_w): (f32, f32) = axis_widths;
    let (tokens, backing_bg): (ThemeTokens, Color) = theme_style;
    let theme_palette: ThemePalette = tokens.get_palette();
    let axis_col: Color = theme_palette.get_border();
    let label_col: Color = theme_palette.get_muted_foreground();
    let plot_y0: f32 = plot.get_y();
    let plot_y1: f32 = plot_y0 + plot.get_height();
    let ((vis_left_axis_x, vis_right_axis_x), (left_scrolled, right_scrolled)): (
        (f32, f32),
        (bool, bool),
    ) = compute_pinned_y_axis_bounds(plot, visible_viewport, axis_widths);
    display_list.push(DrawCommand::PushClip(visible_viewport));
    for (axis_idx, (y_axis, y_scale)) in
        bundle.y_axes.iter().zip(bundle.y_scales.iter()).enumerate()
    {
        let side: EuvChartPosition = resolve_y_axis_side(y_axis, axis_idx);
        let is_right: bool = side == EuvChartPosition::Right;
        let is_scrolled: bool = if is_right {
            right_scrolled
        } else {
            left_scrolled
        };
        if !is_scrolled {
            continue;
        }
        let axis_x: f32 = if is_right {
            vis_right_axis_x
        } else {
            vis_left_axis_x
        };
        let corner_clearance: f32 = tokens.get_geometry().get_radius_lg().max(6.0);
        let strip_top: f32 = (plot_y0 - 28.0).max(subplot_top.max(visible_viewport.get_y()));
        let strip_bot: f32 = (plot_y1 + 28.0)
            .min((visible_viewport.bottom() - corner_clearance).max(strip_top + 16.0));
        let strip_h: f32 = (strip_bot - strip_top).max(16.0);
        let (strip_x, strip_w): (f32, f32) = if is_right {
            (
                axis_x,
                (visible_viewport.right() - axis_x).max(right_axis_w),
            )
        } else {
            let sx: f32 = visible_viewport.get_x().min(axis_x - left_axis_w);
            (sx, (axis_x - sx).max(left_axis_w))
        };
        display_list.push(DrawCommand::FillRoundedRect {
            rect: Rect::new(strip_x, strip_top, strip_w, strip_h),
            color: backing_bg,
            radius: CornerRadius::all(0.0),
            border: Border::default(),
        });
        draw_y_axis_line_and_ticks(
            display_list,
            plot,
            y_axis,
            y_scale,
            (axis_x, side, axis_col),
        );
    }
    for item in planned_labels.iter() {
        draw_label(
            display_list,
            item.get_rect(),
            item.get_text().clone(),
            item.get_font_size(),
            item.get_weight(),
            item.get_align(),
            label_col,
        );
    }
    display_list.push(DrawCommand::PopClip);
}

/// Resolves nullable category-aligned numeric values for a line series from inline data or `Dataset`.
///
/// # Arguments
///
/// - `&EuvChartLineSeries` - Line series configuration.
/// - `Option<&EuvChartDataset>` - Optional shared dataset.
///
/// # Returns
///
/// - `Vec<Option<f32>>` - Resolved nullable values.
#[must_use]
pub(crate) fn resolve_line_values(
    line: &EuvChartLineSeries,
    dataset: Option<&EuvChartDataset>,
) -> Vec<Option<f32>> {
    if !line.get_values().is_empty() {
        return line.get_values().clone();
    }
    if let Some(ds) = dataset
        && let Some(enc) = line.encode_opt()
        && let Some(dim) = enc.y_dimension_opt().or_else(|| enc.value_opt())
    {
        return dataset_extract_numbers(ds, dim);
    }
    Vec::new()
}

/// Resolves nullable numeric values for a bar series from inline data or `Dataset`.
///
/// # Arguments
///
/// - `&EuvChartBarSeries` - Bar series configuration.
/// - `Option<&EuvChartDataset>` - Optional shared dataset.
///
/// # Returns
///
/// - `Vec<Option<f32>>` - Resolved nullable values.
#[must_use]
pub(crate) fn resolve_bar_values(
    bar: &EuvChartBarSeries,
    dataset: Option<&EuvChartDataset>,
) -> Vec<Option<f32>> {
    if !bar.get_values().is_empty() {
        return bar.get_values().clone();
    }
    if let Some(ds) = dataset
        && let Some(enc) = bar.encode_opt()
        && let Some(dim) = enc.y_dimension_opt().or_else(|| enc.value_opt())
    {
        return dataset_extract_numbers(ds, dim);
    }
    Vec::new()
}

/// Resolves scatter points from inline points or `Dataset`.
///
/// # Arguments
///
/// - `&EuvChartScatterSeries` - Scatter series configuration.
/// - `Option<&EuvChartDataset>` - Optional shared dataset.
///
/// # Returns
///
/// - `Vec<EuvChartScatterPoint>` - Resolved scatter points.
#[must_use]
pub(crate) fn resolve_scatter_points(
    scatter: &EuvChartScatterSeries,
    dataset: Option<&EuvChartDataset>,
) -> Vec<EuvChartScatterPoint> {
    if !scatter.get_points().is_empty() {
        return scatter.get_points().clone();
    }
    if let Some(ds) = dataset
        && let Some(enc) = scatter.encode_opt()
    {
        return dataset_extract_scatter(ds, enc, scatter.get_default_size());
    }
    Vec::new()
}

/// Computes a marker-padded clip rectangle intersected with `ctx.get_symbol_clip()`, falling back to `ctx.get_visible_clip()`.
///
/// # Arguments
///
/// - `&CartesianRenderContext<'_>` - Active Cartesian projection context.
/// - `f32` - Symmetric expansion padding in logical pixels around `visible_clip`.
///
/// # Returns
///
/// - `Rect` - Bounded symbol overlay clip rectangle.
#[must_use]
fn compute_padded_symbol_clip(ctx: &CartesianRenderContext<'_>, marker_pad: f32) -> Rect {
    let vis_c: Rect = ctx.get_visible_clip();
    let padded_clip: Rect = Rect::new(
        vis_c.get_x() - marker_pad,
        vis_c.get_y() - marker_pad,
        vis_c.get_width() + marker_pad * 2.0,
        vis_c.get_height() + marker_pad * 2.0,
    );
    padded_clip
        .intersect(ctx.get_symbol_clip())
        .unwrap_or(vis_c)
}

/// Renders one Cartesian `Line` series (straight, smooth Catmull-Rom, stepped, stacked, area fill, dashed, symbols, null gaps, and annotations).
///
/// # Arguments
///
/// - `&mut DisplayList` - Target draw command buffer.
/// - `SeriesMeta<'_>` - Series index, name, and color.
/// - `&EuvChartLineSeries` - Line series descriptor.
/// - `&CartesianRenderContext<'_>` - Active Cartesian projection context.
/// - `&mut HashMap<(String, usize), f32>` - Cumulative stack heights keyed by `(stack_key, visible_idx)`.
/// - `&mut Vec<EuvChartDatumHit>` - Hit-test output list.
pub(crate) fn render_line_series(
    display_list: &mut DisplayList,
    meta: SeriesMeta<'_>,
    line: &EuvChartLineSeries,
    ctx: &CartesianRenderContext<'_>,
    line_stacks: &mut HashMap<(String, usize), f32>,
    hits: &mut Vec<EuvChartDatumHit>,
) {
    if has_degenerate_context(ctx) {
        return;
    }
    let halo: Color = ctx.get_frame().get_tokens().get_palette().get_card();
    let label_col: Color = ctx.get_frame().get_tokens().get_palette().get_foreground();
    let base_y: f32 = ctx.get_y_scale().baseline_y(ctx.get_plot_rect());
    let mut runs: Vec<Vec<LineRunPoint>> = Vec::new();
    let mut cur_run: Vec<LineRunPoint> = Vec::new();
    let mut sample_values: Vec<(f32, f32)> = Vec::new();
    if !line.get_xy_points().is_empty() {
        for (idx, &(xv, yv)) in line.get_xy_points().iter().enumerate() {
            if !xv.is_finite() || !yv.is_finite() {
                continue;
            }
            let px: f32 = ctx.get_x_scale().map_x(xv, ctx.get_plot_rect());
            let py: f32 = ctx.get_y_scale().map_y(yv, ctx.get_plot_rect());
            let point_coords: Point = Point::new(px, py);
            let bpt: Point = Point::new(px, base_y);
            let cat: String = format_chart_number(xv, "");
            sample_values.push((xv, yv));
            cur_run.push(LineRunPoint {
                top: point_coords,
                bot: bpt,
                idx,
                cat,
                val: yv,
            });
        }
        if !cur_run.is_empty() {
            runs.push(cur_run);
        }
    } else {
        let all_vals: Vec<Option<f32>> =
            resolve_line_values(line, *ctx.get_frame().try_get_dataset());
        let (r_start, r_end): (usize, usize) = ctx.get_zoom().render_index_range(all_vals.len());
        for (global_i, opt_v) in all_vals.iter().enumerate().take(r_end).skip(r_start) {
            let Some(raw_v) = *opt_v else {
                if !line.get_connect_nulls() && !cur_run.is_empty() {
                    runs.push(take(&mut cur_run));
                }
                continue;
            };
            let (prev_stack, stacked_v): (f32, f32) = if let Some(st_key) = line.stack_opt() {
                let entry: &mut f32 = line_stacks
                    .entry((st_key.to_string(), global_i))
                    .or_insert(0.0);
                let prev: f32 = *entry;
                *entry = prev + raw_v;
                (prev, *entry)
            } else {
                (0.0, raw_v)
            };
            let px: f32 = ctx
                .get_x_scale()
                .map_x(global_i as f32, ctx.get_plot_rect());
            let py: f32 = ctx.get_y_scale().map_y(stacked_v, ctx.get_plot_rect());
            let by: f32 = if line.stack_opt().is_some() {
                ctx.get_y_scale().map_y(prev_stack, ctx.get_plot_rect())
            } else {
                base_y
            };
            let cat: String = ctx
                .get_x_scale()
                .category_label_at(global_i)
                .map(str::to_string)
                .unwrap_or_else(|| format!("{}", global_i));
            sample_values.push((global_i as f32, stacked_v));
            cur_run.push(LineRunPoint {
                top: Point::new(px, py),
                bot: Point::new(px, by),
                idx: global_i,
                cat,
                val: raw_v,
            });
        }
        if !cur_run.is_empty() {
            runs.push(cur_run);
        }
    }
    display_list.push(DrawCommand::PushClip(ctx.get_visible_clip()));
    for run in runs.iter() {
        let raw_top: Vec<Point> = run
            .iter()
            .map(|cursor_point: &LineRunPoint| cursor_point.top)
            .collect();
        let raw_bot: Vec<Point> = run
            .iter()
            .map(|sample_point: &LineRunPoint| sample_point.bot)
            .collect();
        let (curve_top, curve_bot): (Vec<Point>, Vec<Point>) =
            if line.get_step() != EuvChartStepMode::None {
                build_step_polyline(&raw_top, &raw_bot, line.get_step())
            } else if line.get_smooth() && raw_top.len() >= 3 {
                let plot_rect: Rect = ctx.get_plot_rect();
                let all_non_negative: bool = run.iter().all(|pt: &LineRunPoint| pt.val >= 0.0);
                let top_max_y: f32 = if all_non_negative {
                    base_y.min(plot_rect.bottom())
                } else {
                    plot_rect.bottom()
                };
                (
                    sample_catmull_rom_clamped(
                        &raw_top,
                        DRAW_CURVE_SEGMENTS,
                        plot_rect.get_y(),
                        top_max_y,
                    ),
                    sample_catmull_rom_clamped(
                        &raw_bot,
                        DRAW_CURVE_SEGMENTS,
                        plot_rect.get_y(),
                        plot_rect.bottom(),
                    ),
                )
            } else {
                (raw_top.clone(), raw_bot.clone())
            };
        if line.get_area_opacity() > 0.01 && curve_top.len() >= 2 {
            let alpha: f32 = line.get_area_opacity();
            if line.get_area_gradient() {
                let bands: usize = CARTESIAN_AREA_GRADIENT_BANDS;
                for blue_val in 0..bands {
                    let f0: f32 = (blue_val as f32) / (bands as f32);
                    let f1: f32 = ((blue_val + 1) as f32) / (bands as f32);
                    let band_alpha: f32 = alpha * (1.0 - (f0 + f1) * 0.45).max(0.05);
                    let mut band_top: Vec<Point> = Vec::with_capacity(curve_top.len());
                    let mut band_bot: Vec<Point> = Vec::with_capacity(curve_top.len());
                    for entry_index in 0..curve_top.len().min(curve_bot.len()) {
                        let t_pt: Point = curve_top[entry_index];
                        let b_pt: Point = curve_bot[entry_index];
                        band_top.push(Point::new(
                            t_pt.get_x(),
                            t_pt.get_y() + (b_pt.get_y() - t_pt.get_y()) * f0,
                        ));
                        band_bot.push(Point::new(
                            t_pt.get_x(),
                            t_pt.get_y() + (b_pt.get_y() - t_pt.get_y()) * f1,
                        ));
                    }
                    draw_ribbon_fill(
                        display_list,
                        &band_top,
                        &band_bot,
                        meta.get_color().multiply_alpha(band_alpha),
                    );
                }
            } else {
                draw_ribbon_fill(
                    display_list,
                    &curve_top,
                    &curve_bot,
                    meta.get_color().multiply_alpha(alpha),
                );
            }
        }
        draw_polyline(
            display_list,
            &curve_top,
            meta.get_color(),
            line.get_line_width().max(1.0),
            line.get_dashed(),
        );
        if curve_top.len() >= 2
            && let Ok(mut polys) = ctx.get_overlays().get_series_polylines().try_borrow_mut()
        {
            polys.push(curve_top);
        }
        if line.get_symbol() != EuvChartSymbol::None
            && !run.is_empty()
            && let Ok(mut sym_dl) = ctx.get_overlays().get_symbol_overlay().try_borrow_mut()
        {
            let sym_clip: Rect = compute_padded_symbol_clip(ctx, line.get_symbol_size() + 2.5);
            let sym_radius: f32 = line.get_symbol_size() + 1.5;
            if let Ok(mut sym_rects) = ctx
                .get_overlays()
                .get_series_symbol_rects()
                .try_borrow_mut()
            {
                for rp in run.iter() {
                    sym_rects.push(Rect::new(
                        rp.top.get_x() - sym_radius,
                        rp.top.get_y() - sym_radius,
                        sym_radius * 2.0,
                        sym_radius * 2.0,
                    ));
                }
            }
            sym_dl.push(DrawCommand::PushClip(sym_clip));
            for rp in run.iter() {
                draw_symbol(
                    &mut sym_dl,
                    line.get_symbol(),
                    rp.top,
                    line.get_symbol_size(),
                    meta.get_color(),
                    halo,
                );
            }
            sym_dl.push(DrawCommand::PopClip);
        }
        for rp in run.iter() {
            let target_point: Point = rp.top;
            if line.get_show_labels() {
                let txt: String = format_chart_number(rp.val, "");
                let sz: Size = measure_chart_text_size(txt.as_str(), 9.5, FontWeight::Medium);
                let sym_clear: f32 = if line.get_symbol() != EuvChartSymbol::None {
                    line.get_symbol_size() + 3.0
                } else {
                    4.0
                };
                let origins: [Point; 4] = [
                    Point::new(
                        target_point.get_x() - sz.get_width() * 0.5,
                        target_point.get_y() - sym_clear - sz.get_height(),
                    ),
                    Point::new(
                        target_point.get_x() - sz.get_width() * 0.5,
                        target_point.get_y() + sym_clear,
                    ),
                    Point::new(
                        target_point.get_x() + sym_clear,
                        target_point.get_y() - sz.get_height() * 0.5,
                    ),
                    Point::new(
                        target_point.get_x() - sym_clear - sz.get_width(),
                        target_point.get_y() - sz.get_height() * 0.5,
                    ),
                ];
                if let Some(claimed) = ctx.get_frame().try_place_label_clamped(
                    &origins,
                    sz,
                    ctx.get_visible_clip(),
                    2.0,
                ) {
                    draw_label(
                        display_list,
                        claimed,
                        txt,
                        9.5,
                        FontWeight::Medium,
                        TextAlign::Center,
                        label_col,
                    );
                }
            }
            hits.push(EuvChartDatumHit::point_hit(
                (meta.get_index(), meta.get_name().to_string(), rp.idx),
                (rp.cat.clone(), rp.val, format_chart_number(rp.val, "")),
                meta.get_color(),
                target_point,
                (line.get_symbol_size() + 8.0).max(11.0),
            ));
        }
    }
    render_cartesian_annotations(
        display_list,
        line.get_annotations(),
        &sample_values,
        meta.get_color(),
        ctx,
    );
    display_list.push(DrawCommand::PopClip);
}

/// Expands paired top/bottom polylines into stepped orthogonal segments for `Start`, `Middle`, or `End` step mode.
///
/// # Arguments
///
/// - `&[Point]` - Upper polyline vertices.
/// - `&[Point]` - Lower baseline vertices.
/// - `EuvChartStepMode` - Step interpolation rule.
///
/// # Returns
///
/// - `(Vec<Point>, Vec<Point>)` - Stepped `(top, bottom)` vertex lists.
#[must_use]
fn build_step_polyline(
    top: &[Point],
    bot: &[Point],
    mode: EuvChartStepMode,
) -> (Vec<Point>, Vec<Point>) {
    let item_count: usize = top.len().min(bot.len());
    if item_count < 2 {
        return (top.to_vec(), bot.to_vec());
    }
    let mut out_t: Vec<Point> = Vec::with_capacity(item_count * 3);
    let mut out_b: Vec<Point> = Vec::with_capacity(item_count * 3);
    out_t.push(top[0]);
    out_b.push(bot[0]);
    for item_index in 0..(item_count - 1) {
        let t0: Point = top[item_index];
        let t1: Point = top[item_index + 1];
        let b0: Point = bot[item_index];
        let b1: Point = bot[item_index + 1];
        match mode {
            EuvChartStepMode::Start => {
                out_t.push(Point::new(t0.get_x(), t1.get_y()));
                out_b.push(Point::new(b0.get_x(), b1.get_y()));
            }
            EuvChartStepMode::Middle => {
                let mx: f32 = (t0.get_x() + t1.get_x()) * 0.5;
                out_t.push(Point::new(mx, t0.get_y()));
                out_b.push(Point::new(mx, b0.get_y()));
                out_t.push(Point::new(mx, t1.get_y()));
                out_b.push(Point::new(mx, b1.get_y()));
            }
            EuvChartStepMode::End | EuvChartStepMode::None => {
                out_t.push(Point::new(t1.get_x(), t0.get_y()));
                out_b.push(Point::new(b1.get_x(), b0.get_y()));
            }
        }
        out_t.push(t1);
        out_b.push(b1);
    }
    (out_t, out_b)
}

/// Builds rounded corner radii for the leading cap of a horizontal or vertical bar.
///
/// # Arguments
///
/// - `f32` - Clamped corner radius in logical pixels.
/// - `bool` - `true` for a horizontal bar; `false` for a vertical bar.
/// - `bool` - `true` for a positive-direction cap; `false` for a negative-direction cap.
///
/// # Returns
///
/// - `CornerRadius` - Directional cap corner radius.
#[must_use]
fn bar_cap_radius(radius: f32, horizontal: bool, positive: bool) -> CornerRadius {
    match (horizontal, positive) {
        (true, true) => CornerRadius::new(0.0, radius, radius, 0.0),
        (true, false) => CornerRadius::new(radius, 0.0, 0.0, radius),
        (false, true) => CornerRadius::new(radius, radius, 0.0, 0.0),
        (false, false) => CornerRadius::new(0.0, 0.0, radius, radius),
    }
}

/// Pushes a borderless rounded bar or background track rectangle onto `display_list`.
///
/// # Arguments
///
/// - `&mut DisplayList` - Target draw command buffer.
/// - `Rect` - Bar rectangle in logical coordinates.
/// - `Color` - Fill color.
/// - `CornerRadius` - Corner radii for the filled rectangle.
fn push_filled_bar_rect(
    display_list: &mut DisplayList,
    rect: Rect,
    color: Color,
    radius: CornerRadius,
) {
    display_list.push(DrawCommand::FillRoundedRect {
        rect,
        color,
        radius,
        border: Border::default(),
    });
}

/// Computes `(single_thickness, slot_origin)` for one grouped bar slot along its category axis.
///
/// # Arguments
///
/// - `(f32, f32, f32)` - Tuple of `(axis_len, vis_slots, bar_width_ratio)`.
/// - `(usize, usize)` - Tuple of `(total_slots, slot_pos)`.
/// - `f32` - Category slot center coordinate.
///
/// # Returns
///
/// - `(f32, f32)` - Rounded `(single_thickness, slot_origin)`.
#[must_use]
fn compute_bar_slot(band: (f32, f32, f32), group: (usize, usize), center: f32) -> (f32, f32) {
    let (axis_len, vis_slots, width_ratio): (f32, f32, f32) = band;
    let (total_slots, slot_pos): (usize, usize) = group;
    let group_span: f32 = (axis_len / vis_slots) * width_ratio.clamp(0.15, 0.92);
    let slot_step: f32 = group_span / (total_slots as f32);
    let single: f32 = (slot_step - 2.0).max(3.0).round();
    let origin: f32 = (center - group_span * 0.5 + (slot_pos as f32) * slot_step + 1.0).round();
    (single, origin)
}

/// Pushes a grouped or stacked bar's background track and value bar rectangle and returns `(bar_rect, tip_coord)`.
///
/// # Arguments
///
/// - `&mut DisplayList` - Target draw command buffer.
/// - `&CartesianRenderContext<'_>` - Active Cartesian projection context.
/// - `(f32, f32, f32, f32)` - Tuple of `(base_v, top_v, val, bar_radius)`.
/// - `(f32, f32)` - Tuple of `(single_thickness, slot_origin)`.
/// - `(Color, Option<Color>)` - Tuple of `(fill_color, optional_background_track_color)`.
/// - `(bool, bool)` - Tuple of `(horizontal, is_outer_cap)`.
///
/// # Returns
///
/// - `(Rect, f32)` - Rendered bar rectangle and value-axis tip coordinate.
fn draw_bar_segment(
    display_list: &mut DisplayList,
    ctx: &CartesianRenderContext<'_>,
    values: (f32, f32, f32, f32),
    slot: (f32, f32),
    colors: (Color, Option<Color>),
    flags: (bool, bool),
) -> (Rect, f32) {
    let (base_v, top_v, val, rad): (f32, f32, f32, f32) = values;
    let (single, origin): (f32, f32) = slot;
    let (fill, bg_track_opt): (Color, Option<Color>) = colors;
    let (horizontal, is_outer_cap): (bool, bool) = flags;
    let plot: Rect = ctx.get_plot_rect();
    let val_scale: &EuvChartAxisScale = if horizontal {
        ctx.get_x_scale()
    } else {
        ctx.get_y_scale()
    };
    if let Some(bg_track) = bg_track_opt {
        let (p0, p1): (f32, f32) = if horizontal {
            (
                plot.get_x().round(),
                (plot.get_x() + plot.get_width()).round(),
            )
        } else {
            (
                plot.get_y().round(),
                (plot.get_y() + plot.get_height()).round(),
            )
        };
        let track_len: f32 = (p1 - p0).max(2.0);
        let r_bg: f32 = rad.min(single * 0.5).min(track_len * 0.5);
        let bg_cr: CornerRadius = if val_scale.get_min() >= 0.0 {
            bar_cap_radius(r_bg, horizontal, true)
        } else if val_scale.get_max() <= 0.0 {
            bar_cap_radius(r_bg, horizontal, false)
        } else {
            CornerRadius::all(r_bg)
        };
        let track_rect: Rect = if horizontal {
            Rect::new(p0, origin, track_len, single)
        } else {
            Rect::new(origin, p0, single, track_len)
        };
        push_filled_bar_rect(display_list, track_rect, bg_track, bg_cr);
    }
    let (c_a, c_b): (f32, f32) = if horizontal {
        (
            val_scale.map_x(base_v, plot).round(),
            val_scale.map_x(top_v, plot).round(),
        )
    } else {
        (
            val_scale.map_y(base_v, plot).round(),
            val_scale.map_y(top_v, plot).round(),
        )
    };
    let start: f32 = c_a.min(c_b);
    let span: f32 = (c_a.max(c_b) - start).max(if val.abs() > 0.0 { 2.0 } else { 0.0 });
    let cr: CornerRadius = if !is_outer_cap {
        CornerRadius::all(0.0)
    } else {
        let r_cap: f32 = rad.min(single * 0.5).min(span * 0.5);
        bar_cap_radius(r_cap, horizontal, val >= 0.0)
    };
    let rect: Rect = if horizontal {
        Rect::new(start, origin, span, single)
    } else {
        Rect::new(origin, start, single, span)
    };
    push_filled_bar_rect(display_list, rect, fill, cr);
    (rect, c_b)
}

/// Renders one Cartesian `Bar` series supporting vertical, horizontal, grouped, stacked, rounded caps, background tracks, and annotations.
///
/// # Arguments
///
/// - `&mut DisplayList` - Target draw command buffer.
/// - `SeriesMeta<'_>` - Series index, name, and color.
/// - `&EuvChartBarSeries` - Bar series descriptor.
/// - `&CartesianRenderContext<'_>` - Active Cartesian projection context.
/// - `&mut BarSlotLayout` - Shared grouped/stacked bar slot tracker.
/// - `&mut Vec<EuvChartDatumHit>` - Hit-test output list.
pub(crate) fn render_bar_series(
    display_list: &mut DisplayList,
    meta: SeriesMeta<'_>,
    bar: &EuvChartBarSeries,
    ctx: &CartesianRenderContext<'_>,
    slots: &mut BarSlotLayout,
    hits: &mut Vec<EuvChartDatumHit>,
) {
    if has_degenerate_context(ctx) {
        return;
    }
    let horizontal: bool = ctx.get_y_scale().get_axis_type() == EuvChartAxisType::Category
        && ctx.get_x_scale().get_axis_type() != EuvChartAxisType::Category;
    let all_vals: Vec<Option<f32>> = resolve_bar_values(bar, *ctx.get_frame().try_get_dataset());
    let (r_start, r_end): (usize, usize) = if horizontal {
        (0, all_vals.len())
    } else {
        ctx.get_zoom().render_index_range(all_vals.len())
    };
    let slot_key: String = bar
        .stack_opt()
        .map(str::to_string)
        .unwrap_or_else(|| format!("s_{}", meta.get_index()));
    let slot_pos: usize = slots
        .get_slot_keys()
        .iter()
        .position(|entry_index: &String| entry_index == &slot_key)
        .unwrap_or(0);
    let total_slots: usize = slots.get_slot_keys().len().max(1);
    let vis_slots: f32 = if horizontal {
        (ctx.get_y_scale()
            .get_categories()
            .len()
            .max(all_vals.len())
            .max(1)) as f32
    } else {
        ctx.get_x_scale().visible_slot_count().max(1.0)
    };
    let bg_track: Color = ctx
        .get_frame()
        .get_tokens()
        .get_palette()
        .get_muted()
        .multiply_alpha(0.55);
    let label_col: Color = ctx.get_frame().get_tokens().get_palette().get_foreground();
    let rad: f32 = bar.get_bar_radius();
    let mut sample_values: Vec<(f32, f32)> = Vec::new();
    display_list.push(DrawCommand::PushClip(ctx.get_visible_clip()));
    for (global_i, opt_v) in all_vals.iter().enumerate().take(r_end).skip(r_start) {
        let Some(val) = *opt_v else {
            continue;
        };
        if !val.is_finite() {
            continue;
        }
        let fill: Color = (*ctx.get_frame().try_get_visual_eval())
            .map(|vm: &EuvChartVisualEvaluator| vm.map_color(val))
            .unwrap_or(meta.get_color());
        let (base_v, top_v): (f32, f32) = if bar.stack_opt().is_some() {
            let acc_map: &mut HashMap<(String, usize), f32> = if val >= 0.0 {
                slots.get_mut_pos_acc()
            } else {
                slots.get_mut_neg_acc()
            };
            let entry: &mut f32 = acc_map.entry((slot_key.clone(), global_i)).or_insert(0.0);
            let prev: f32 = *entry;
            *entry = prev + val;
            (prev, *entry)
        } else {
            (0.0, val)
        };
        let is_outer_cap: bool = if bar.stack_opt().is_none() {
            true
        } else {
            let last_map: &HashMap<(String, usize), usize> = if val >= 0.0 {
                slots.get_last_pos_series()
            } else {
                slots.get_last_neg_series()
            };
            last_map.get(&(slot_key.clone(), global_i)).copied() == Some(meta.get_index())
        };
        let plot: Rect = ctx.get_plot_rect();
        let (axis_len, center): (f32, f32) = if horizontal {
            (
                plot.get_height(),
                ctx.get_y_scale().map_y(global_i as f32, plot),
            )
        } else {
            (
                plot.get_width(),
                ctx.get_x_scale().map_x(global_i as f32, plot),
            )
        };
        let (single, origin): (f32, f32) = compute_bar_slot(
            (axis_len, vis_slots, bar.get_bar_width_ratio()),
            (total_slots, slot_pos),
            center,
        );
        let draw_bg: Option<Color> = if bar.get_show_background()
            && slots
                .get_mut_bg_drawn()
                .insert((slot_key.clone(), global_i), true)
                .is_none()
        {
            Some(bg_track)
        } else {
            None
        };
        let (rect, tip_coord): (Rect, f32) = draw_bar_segment(
            display_list,
            ctx,
            (base_v, top_v, val, rad),
            (single, origin),
            (fill, draw_bg),
            (horizontal, is_outer_cap),
        );
        if bar.get_show_labels() {
            let txt: String = format_chart_number(val, "");
            let sz: Size = measure_chart_text_size(txt.as_str(), 9.5, FontWeight::Medium);
            let vc: Rect = ctx.get_visible_clip();
            let lbl_clip: Rect = Rect::new(
                vc.get_x() + 1.5,
                vc.get_y() + 1.5,
                (vc.get_width() - 3.0).max(0.0),
                (vc.get_height() - 3.0).max(0.0),
            );
            let (outside_rect, out_align, inside_fits, inside_rect, in_align): (
                Rect,
                TextAlign,
                bool,
                Rect,
                TextAlign,
            ) = if horizontal {
                let cy_lbl: f32 = origin + (single - sz.get_height()) * 0.5;
                (
                    Rect::new(rect.right() + 4.0, cy_lbl, sz.get_width(), sz.get_height()),
                    TextAlign::Left,
                    rect.get_width() >= sz.get_width() + 8.0 && single >= sz.get_height() + 2.0,
                    Rect::new(
                        rect.right() - sz.get_width() - 4.0,
                        cy_lbl,
                        sz.get_width(),
                        sz.get_height(),
                    ),
                    TextAlign::Right,
                )
            } else {
                let cx_lbl: f32 = origin + (single - sz.get_width()) * 0.5;
                let outside_y: f32 = if val >= 0.0 {
                    rect.get_y() - sz.get_height() - 3.0
                } else {
                    rect.bottom() + 3.0
                };
                let outside_x: f32 = cx_lbl.clamp(
                    lbl_clip.get_x(),
                    (lbl_clip.right() - sz.get_width()).max(lbl_clip.get_x()),
                );
                (
                    Rect::new(outside_x, outside_y, sz.get_width(), sz.get_height()),
                    TextAlign::Center,
                    single >= sz.get_width() + 4.0 && rect.get_height() >= sz.get_height() + 3.0,
                    Rect::new(
                        cx_lbl,
                        rect.get_y() + (rect.get_height() - sz.get_height()) * 0.5,
                        sz.get_width(),
                        sz.get_height(),
                    ),
                    TextAlign::Center,
                )
            };
            if is_outer_cap && ctx.get_frame().try_claim_label(outside_rect, lbl_clip, 2.0) {
                draw_label(
                    display_list,
                    outside_rect,
                    txt,
                    9.5,
                    FontWeight::Medium,
                    out_align,
                    label_col,
                );
            } else if inside_fits && ctx.get_frame().try_claim_label(inside_rect, lbl_clip, 2.0) {
                draw_label(
                    display_list,
                    inside_rect,
                    txt,
                    9.5,
                    FontWeight::Medium,
                    in_align,
                    contrast_ink_for(fill),
                );
            }
        }
        let cat_scale: &EuvChartAxisScale = if horizontal {
            ctx.get_y_scale()
        } else {
            ctx.get_x_scale()
        };
        let cat: String = cat_scale
            .category_label_at(global_i)
            .map(str::to_string)
            .unwrap_or_else(|| format!("{}", global_i));
        let (sample, anchor_pt): ((f32, f32), Point) = if horizontal {
            (
                (top_v, global_i as f32),
                Point::new(tip_coord, origin + single * 0.5),
            )
        } else {
            (
                (global_i as f32, top_v),
                Point::new(origin + single * 0.5, tip_coord),
            )
        };
        sample_values.push(sample);
        hits.push(EuvChartDatumHit::rect_hit(
            (meta.get_index(), meta.get_name().to_string(), global_i),
            (cat, val, format_chart_number(val, "")),
            fill,
            anchor_pt,
            rect,
        ));
    }
    if !horizontal {
        render_cartesian_annotations(
            display_list,
            bar.get_annotations(),
            &sample_values,
            meta.get_color(),
            ctx,
        );
    }
    display_list.push(DrawCommand::PopClip);
}

/// Renders Cartesian `Scatter` or `EffectScatter` (with concentric translucent ripple rings).
///
/// # Arguments
///
/// - `&mut DisplayList` - Target draw command buffer.
/// - `SeriesMeta<'_>` - Series index, name, and color.
/// - `&EuvChartScatterSeries` - Scatter descriptor.
/// - `bool` - When `true`, draws concentric ripple rings around each marker (`EffectScatter`).
/// - `&CartesianRenderContext<'_>` - Active Cartesian projection context.
/// - `&mut Vec<EuvChartDatumHit>` - Hit-test output list.
pub(crate) fn render_scatter_series(
    display_list: &mut DisplayList,
    meta: SeriesMeta<'_>,
    scatter: &EuvChartScatterSeries,
    is_effect: bool,
    ctx: &CartesianRenderContext<'_>,
    hits: &mut Vec<EuvChartDatumHit>,
) {
    if has_degenerate_context(ctx) {
        return;
    }
    let points: Vec<EuvChartScatterPoint> =
        resolve_scatter_points(scatter, *ctx.get_frame().try_get_dataset());
    let halo: Color = ctx.get_frame().get_tokens().get_palette().get_card();
    let label_col: Color = ctx.get_frame().get_tokens().get_palette().get_foreground();
    let mut sample_values: Vec<(f32, f32)> = Vec::new();
    let mut pending_labels: Vec<(Rect, String)> = Vec::new();
    display_list.push(DrawCommand::PushClip(ctx.get_visible_clip()));
    for (idx, sample_point) in points.iter().enumerate() {
        let px: f32 = ctx
            .get_x_scale()
            .map_x(sample_point.get_x(), ctx.get_plot_rect());
        let py: f32 = ctx
            .get_y_scale()
            .map_y(sample_point.get_y(), ctx.get_plot_rect());
        let center: Point = Point::new(px, py);
        let red_val: f32 = if sample_point.get_size() > 0.5 {
            sample_point.get_size().clamp(2.5, 34.0)
        } else {
            scatter.get_default_size().clamp(2.5, 24.0)
        };
        let fill: Color = match (
            *ctx.get_frame().try_get_visual_eval(),
            sample_point.value_opt(),
        ) {
            (Some(vm), Some(mv)) => vm.map_color(mv),
            (Some(vm), None) => vm.map_color(sample_point.get_y()),
            _ => meta.get_color(),
        };
        if is_effect {
            let rings: usize = scatter.get_ripple_rings().clamp(1, 5);
            let max_scale: f32 = scatter.get_ripple_scale().clamp(1.4, 4.0);
            let vis_c: Rect = ctx.get_visible_clip();
            let max_edge_rr: f32 = (py - vis_c.get_y() - 1.5)
                .min(vis_c.bottom() - py - 1.5)
                .min(px - vis_c.get_x() - 1.5)
                .min(vis_c.right() - px - 1.5)
                .max(red_val);
            for ring in (1..=rings).rev() {
                let frac: f32 = (ring as f32) / (rings as f32);
                let rr: f32 = (red_val * (1.0 + (max_scale - 1.0) * frac)).min(max_edge_rr);
                let alpha: f32 = (0.34 * (1.0 - frac * 0.72)).max(0.06);
                draw_arc_stroke(
                    display_list,
                    center,
                    rr,
                    0.0,
                    TAU,
                    fill.multiply_alpha(alpha),
                    1.6,
                );
            }
        }
        draw_symbol(
            display_list,
            scatter.get_symbol(),
            center,
            red_val,
            fill.multiply_alpha(0.86),
            halo,
        );
        if let Ok(mut sym_rects) = ctx
            .get_overlays()
            .get_series_symbol_rects()
            .try_borrow_mut()
        {
            let sym_radius: f32 = red_val + 1.5;
            sym_rects.push(Rect::new(
                center.get_x() - sym_radius,
                center.get_y() - sym_radius,
                sym_radius * 2.0,
                sym_radius * 2.0,
            ));
        }
        if scatter.get_show_labels() && !sample_point.get_label().is_empty() {
            let raw_lbl: &str = sample_point.get_label().as_str();
            let sz: Size = measure_chart_text_size(raw_lbl, 9.5, FontWeight::Medium);
            let gap: f32 = red_val + 3.0;
            let origins: [Point; 4] = [
                Point::new(px - sz.get_width() * 0.5, py - gap - sz.get_height()),
                Point::new(px - sz.get_width() * 0.5, py + gap),
                Point::new(px + gap, py - sz.get_height() * 0.5),
                Point::new(px - gap - sz.get_width(), py - sz.get_height() * 0.5),
            ];
            if let Some(claimed) =
                ctx.get_frame()
                    .try_place_label_clamped(&origins, sz, ctx.get_visible_clip(), 2.0)
            {
                pending_labels.push((claimed, raw_lbl.to_string()));
            }
        }
        let cat: String = if sample_point.get_label().is_empty() {
            format!(
                "({}, {})",
                format_chart_number(sample_point.get_x(), ""),
                format_chart_number(sample_point.get_y(), "")
            )
        } else {
            sample_point.get_label().clone()
        };
        sample_values.push((sample_point.get_x(), sample_point.get_y()));
        hits.push(EuvChartDatumHit::point_hit(
            (meta.get_index(), meta.get_name().to_string(), idx),
            (
                cat,
                sample_point.value_opt().unwrap_or(sample_point.get_y()),
                format!(
                    "x: {}  y: {}",
                    format_chart_number(sample_point.get_x(), ""),
                    format_chart_number(sample_point.get_y(), "")
                ),
            ),
            fill,
            center,
            (red_val + 6.0).max(10.0),
        ));
    }
    if !pending_labels.is_empty()
        && let Ok(mut overlay_dl) = ctx.get_overlays().get_annotation_overlay().try_borrow_mut()
    {
        let vis_clip: Rect = ctx.get_visible_clip();
        overlay_dl.push(DrawCommand::PushClip(vis_clip));
        for (label_rect, label_text) in pending_labels {
            draw_label(
                &mut overlay_dl,
                label_rect,
                label_text,
                9.5,
                FontWeight::Medium,
                TextAlign::Center,
                label_col,
            );
        }
        overlay_dl.push(DrawCommand::PopClip);
    }
    render_cartesian_annotations(
        display_list,
        scatter.get_annotations(),
        &sample_values,
        meta.get_color(),
        ctx,
    );
    display_list.push(DrawCommand::PopClip);
}

/// Renders an OHLC financial `Candlestick` (K-Line) series composable with moving-average line series.
///
/// # Arguments
///
/// - `&mut DisplayList` - Target draw command buffer.
/// - `SeriesMeta<'_>` - Series index, name, and color.
/// - `&EuvChartCandlestickSeries` - Candlestick descriptor.
/// - `&CartesianRenderContext<'_>` - Active Cartesian projection context.
/// - `&mut Vec<EuvChartDatumHit>` - Hit-test output list.
pub(crate) fn render_candlestick_series(
    display_list: &mut DisplayList,
    meta: SeriesMeta<'_>,
    candle_s: &EuvChartCandlestickSeries,
    ctx: &CartesianRenderContext<'_>,
    hits: &mut Vec<EuvChartDatumHit>,
) {
    let all: &[EuvChartOhlcPoint] = candle_s.get_candles().as_slice();
    if all.is_empty() || has_degenerate_context(ctx) {
        return;
    }
    let (r_start, r_end): (usize, usize) = ctx.get_zoom().render_index_range(all.len());
    let bull: Color = candle_s.resolved_bull_color();
    let bear: Color = candle_s.resolved_bear_color();
    let slot_w: f32 =
        ctx.get_plot_rect().get_width() / ctx.get_x_scale().visible_slot_count().max(1.0);
    let body_w: f32 = (slot_w * 0.58).clamp(3.0, 24.0);
    let mut sample_values: Vec<(f32, f32)> = Vec::with_capacity(r_end.saturating_sub(r_start));
    display_list.push(DrawCommand::PushClip(ctx.get_visible_clip()));
    for (global_i, char_item) in all.iter().enumerate().take(r_end).skip(r_start) {
        let cx: f32 = ctx
            .get_x_scale()
            .map_x(global_i as f32, ctx.get_plot_rect());
        let y_open: f32 = ctx
            .get_y_scale()
            .map_y(char_item.get_open(), ctx.get_plot_rect());
        let y_close: f32 = ctx
            .get_y_scale()
            .map_y(char_item.get_close(), ctx.get_plot_rect());
        let y_high: f32 = ctx
            .get_y_scale()
            .map_y(char_item.get_high(), ctx.get_plot_rect());
        let y_low: f32 = ctx
            .get_y_scale()
            .map_y(char_item.get_low(), ctx.get_plot_rect());
        let col: Color = if char_item.get_close() >= char_item.get_open() {
            bull
        } else {
            bear
        };
        display_list.push(DrawCommand::Line {
            from: Point::new(cx, y_high),
            to: Point::new(cx, y_low),
            color: col,
            width: 1.4,
        });
        let top_y: f32 = y_open.min(y_close);
        let body_h: f32 = (y_open - y_close).abs().max(CARTESIAN_CANDLE_MIN_BODY);
        let rect: Rect = Rect::new(cx - body_w * 0.5, top_y, body_w, body_h);
        display_list.push(DrawCommand::FillRoundedRect {
            rect,
            color: col,
            radius: CornerRadius::all(1.0),
            border: Border::default(),
        });
        let cat: String = ctx
            .get_x_scale()
            .category_label_at(global_i)
            .map(str::to_string)
            .unwrap_or_else(|| format!("{}", global_i));
        let detail: String = format!(
            "O:{} C:{} L:{} H:{}",
            format_chart_number(char_item.get_open(), ""),
            format_chart_number(char_item.get_close(), ""),
            format_chart_number(char_item.get_low(), ""),
            format_chart_number(char_item.get_high(), ""),
        );
        sample_values.push((global_i as f32, char_item.get_close()));
        if cx >= ctx.get_plot_rect().get_x() - body_w && cx <= ctx.get_plot_rect().right() + body_w
        {
            hits.push(EuvChartDatumHit::rect_hit(
                (meta.get_index(), meta.get_name().to_string(), global_i),
                (cat, char_item.get_close(), detail),
                col,
                Point::new(cx, y_close),
                Rect::new(
                    cx - body_w * 0.6,
                    y_high.min(y_low),
                    body_w * 1.2,
                    (y_low - y_high).abs().max(8.0),
                ),
            ));
        }
    }
    render_cartesian_annotations(
        display_list,
        candle_s.get_annotations(),
        &sample_values,
        bull,
        ctx,
    );
    display_list.push(DrawCommand::PopClip);
}

/// Renders a statistical five-number `Boxplot` series with whiskers, IQR boxes, median bars, and outlier dots.
///
/// # Arguments
///
/// - `&mut DisplayList` - Target draw command buffer.
/// - `SeriesMeta<'_>` - Series index, name, and color.
/// - `&EuvChartBoxplotSeries` - Boxplot descriptor.
/// - `&CartesianRenderContext<'_>` - Active Cartesian projection context.
/// - `&mut Vec<EuvChartDatumHit>` - Hit-test output list.
pub(crate) fn render_boxplot_series(
    display_list: &mut DisplayList,
    meta: SeriesMeta<'_>,
    box_s: &EuvChartBoxplotSeries,
    ctx: &CartesianRenderContext<'_>,
    hits: &mut Vec<EuvChartDatumHit>,
) {
    let items: &[EuvChartBoxplotItem] = box_s.get_items().as_slice();
    if items.is_empty() || has_degenerate_context(ctx) {
        return;
    }
    let (r_start, r_end): (usize, usize) = ctx.get_zoom().render_index_range(items.len());
    let slot_w: f32 =
        ctx.get_plot_rect().get_width() / ctx.get_x_scale().visible_slot_count().max(1.0);
    let box_w: f32 = (slot_w * 0.44).clamp(10.0, 42.0);
    let cap_w: f32 = box_w * 0.56;
    let fill_col: Color = meta.get_color().multiply_alpha(0.22);
    let mut sample_values: Vec<(f32, f32)> = Vec::with_capacity(r_end.saturating_sub(r_start));
    let mut outlier_points: Vec<Point> = Vec::new();
    display_list.push(DrawCommand::PushClip(ctx.get_visible_clip()));
    for (idx, item) in items.iter().enumerate().take(r_end).skip(r_start) {
        let cx: f32 = ctx.get_x_scale().map_x(idx as f32, ctx.get_plot_rect());
        let y_min: f32 = ctx.get_y_scale().map_y(item.get_min(), ctx.get_plot_rect());
        let y_q1: f32 = ctx.get_y_scale().map_y(item.get_q1(), ctx.get_plot_rect());
        let y_med: f32 = ctx
            .get_y_scale()
            .map_y(item.get_median(), ctx.get_plot_rect());
        let y_q3: f32 = ctx.get_y_scale().map_y(item.get_q3(), ctx.get_plot_rect());
        let y_max: f32 = ctx.get_y_scale().map_y(item.get_max(), ctx.get_plot_rect());
        display_list.push(DrawCommand::Line {
            from: Point::new(cx, y_max),
            to: Point::new(cx, y_q3),
            color: meta.get_color(),
            width: 1.5,
        });
        display_list.push(DrawCommand::Line {
            from: Point::new(cx, y_q1),
            to: Point::new(cx, y_min),
            color: meta.get_color(),
            width: 1.5,
        });
        display_list.push(DrawCommand::Line {
            from: Point::new(cx - cap_w * 0.5, y_max),
            to: Point::new(cx + cap_w * 0.5, y_max),
            color: meta.get_color(),
            width: 1.6,
        });
        display_list.push(DrawCommand::Line {
            from: Point::new(cx - cap_w * 0.5, y_min),
            to: Point::new(cx + cap_w * 0.5, y_min),
            color: meta.get_color(),
            width: 1.6,
        });
        let top_y: f32 = y_q3.min(y_q1);
        let box_h: f32 = (y_q1 - y_q3).abs().max(2.0);
        let rect: Rect = Rect::new(cx - box_w * 0.5, top_y, box_w, box_h);
        display_list.push(DrawCommand::FillRoundedRect {
            rect,
            color: fill_col,
            radius: CornerRadius::all(2.0),
            border: Border::new(1.6, meta.get_color()),
        });
        display_list.push(DrawCommand::Line {
            from: Point::new(cx - box_w * 0.5, y_med),
            to: Point::new(cx + box_w * 0.5, y_med),
            color: meta.get_color(),
            width: 2.4,
        });
        for &out_v in item.get_outliers().iter() {
            let oy: f32 = ctx.get_y_scale().map_y(out_v, ctx.get_plot_rect());
            outlier_points.push(Point::new(cx, oy));
        }
        let cat: String = ctx
            .get_x_scale()
            .get_categories()
            .get(idx)
            .cloned()
            .unwrap_or_else(|| format!("{}", idx));
        let detail: String = format!(
            "Min:{} Q1:{} Med:{} Q3:{} Max:{}",
            format_chart_number(item.get_min(), ""),
            format_chart_number(item.get_q1(), ""),
            format_chart_number(item.get_median(), ""),
            format_chart_number(item.get_q3(), ""),
            format_chart_number(item.get_max(), ""),
        );
        sample_values.push((idx as f32, item.get_median()));
        hits.push(EuvChartDatumHit::rect_hit(
            (meta.get_index(), meta.get_name().to_string(), idx),
            (cat, item.get_median(), detail),
            meta.get_color(),
            Point::new(cx, y_med),
            rect,
        ));
    }
    if !outlier_points.is_empty()
        && let Ok(mut sym_dl) = ctx.get_overlays().get_symbol_overlay().try_borrow_mut()
    {
        let sym_clip: Rect = compute_padded_symbol_clip(ctx, 5.0);
        sym_dl.push(DrawCommand::PushClip(sym_clip));
        for pt in outlier_points.into_iter() {
            sym_dl.push(DrawCommand::Circle {
                center: pt,
                radius: 3.2,
                color: meta.get_color(),
            });
        }
        sym_dl.push(DrawCommand::PopClip);
    }
    render_cartesian_annotations(
        display_list,
        box_s.get_annotations(),
        &sample_values,
        meta.get_color(),
        ctx,
    );
    display_list.push(DrawCommand::PopClip);
}

/// Renders a Cartesian 2D matrix `Heatmap` colored through `VisualMap`.
///
/// # Arguments
///
/// - `&mut DisplayList` - Target draw command buffer.
/// - `SeriesMeta<'_>` - Series index, name, and color.
/// - `&EuvChartHeatmapSeries` - Heatmap descriptor.
/// - `&CartesianRenderContext<'_>` - Active Cartesian projection context.
/// - `&EuvChartVisualEvaluator` - Active color mapper.
/// - `&mut Vec<EuvChartDatumHit>` - Hit-test output list.
pub(crate) fn render_cartesian_heatmap(
    display_list: &mut DisplayList,
    meta: SeriesMeta<'_>,
    heat: &EuvChartHeatmapSeries,
    ctx: &CartesianRenderContext<'_>,
    visual_eval: &EuvChartVisualEvaluator,
    hits: &mut Vec<EuvChartDatumHit>,
) {
    if has_degenerate_context(ctx) {
        return;
    }
    let max_x: usize = heat
        .get_cells()
        .iter()
        .map(EuvChartHeatmapCell::get_x_index)
        .max()
        .map(|matrix_elems: usize| matrix_elems + 1)
        .unwrap_or(1)
        .max(ctx.get_x_scale().get_categories().len());
    let max_y: usize = heat
        .get_cells()
        .iter()
        .map(EuvChartHeatmapCell::get_y_index)
        .max()
        .map(|metric_val: usize| metric_val + 1)
        .unwrap_or(1)
        .max(ctx.get_y_scale().get_categories().len());
    let cell_w: f32 = ctx.get_plot_rect().get_width() / (max_x as f32);
    let cell_h: f32 = ctx.get_plot_rect().get_height() / (max_y as f32);
    let gap: f32 = heat.get_cell_gap().clamp(0.0, cell_w.min(cell_h) * 0.25);
    display_list.push(DrawCommand::PushClip(ctx.get_visible_clip()));
    for (idx, cell) in heat.get_cells().iter().enumerate() {
        let rx: f32 =
            ctx.get_plot_rect().get_x() + (cell.get_x_index() as f32) * cell_w + gap * 0.5;
        let ry: f32 = ctx.get_plot_rect().get_y()
            + ((max_y.saturating_sub(1).saturating_sub(cell.get_y_index())) as f32) * cell_h
            + gap * 0.5;
        let rw: f32 = (cell_w - gap).max(2.0);
        let rh: f32 = (cell_h - gap).max(2.0);
        let fill: Color = visual_eval.map_color(cell.get_value());
        let rect: Rect = Rect::new(rx, ry, rw, rh);
        display_list.push(DrawCommand::FillRoundedRect {
            rect,
            color: fill,
            radius: CornerRadius::all(2.0),
            border: Border::default(),
        });
        if heat.get_show_labels() {
            let txt: String = if cell.get_label().is_empty() {
                format_chart_number(cell.get_value(), "")
            } else {
                cell.get_label().clone()
            };
            let sz: Size = measure_chart_text_size(txt.as_str(), 9.5, FontWeight::SemiBold);
            if sz.get_width() + 4.0 <= rw && sz.get_height() + 2.0 <= rh {
                let lbl_rect: Rect = Rect::new(
                    rx + (rw - sz.get_width()) * 0.5,
                    ry + (rh - sz.get_height()) * 0.5,
                    sz.get_width(),
                    sz.get_height(),
                );
                if ctx
                    .get_frame()
                    .try_claim_label(lbl_rect, ctx.get_visible_clip(), 1.0)
                {
                    draw_label(
                        display_list,
                        lbl_rect,
                        txt,
                        9.5,
                        FontWeight::SemiBold,
                        TextAlign::Center,
                        contrast_ink_for(fill),
                    );
                }
            }
        }
        let x_lbl: String = ctx
            .get_x_scale()
            .get_categories()
            .get(cell.get_x_index())
            .cloned()
            .unwrap_or_else(|| format!("{}", cell.get_x_index()));
        let y_lbl: String = ctx
            .get_y_scale()
            .get_categories()
            .get(cell.get_y_index())
            .cloned()
            .unwrap_or_else(|| format!("{}", cell.get_y_index()));
        hits.push(EuvChartDatumHit::rect_hit(
            (meta.get_index(), meta.get_name().to_string(), idx),
            (
                format!("{} / {}", x_lbl, y_lbl),
                cell.get_value(),
                format_chart_number(cell.get_value(), ""),
            ),
            fill,
            Point::new(rx + rw * 0.5, ry + rh * 0.5),
            rect,
        ));
    }
    display_list.push(DrawCommand::PopClip);
}

/// Renders a Calendar week-by-day matrix heatmap with month and weekday captions.
///
/// # Arguments
///
/// - `&mut DisplayList` - Target draw command buffer.
/// - `Rect` - Available plot rectangle.
/// - `&EuvChartCalendar` - Calendar coordinate configuration.
/// - `SeriesMeta<'_>` - Series index, name, and color.
/// - `&EuvChartHeatmapSeries` - Calendar heatmap cell values.
/// - `(&EuvChartVisualEvaluator, &ChartDrawFrame<'_>)` - Active visual-map color evaluator and chart frame context.
/// - `&mut Vec<EuvChartDatumHit>` - Hit-test output list.
pub(crate) fn render_calendar_heatmap(
    display_list: &mut DisplayList,
    plot: Rect,
    calendar: &EuvChartCalendar,
    meta: SeriesMeta<'_>,
    heat: &EuvChartHeatmapSeries,
    eval_frame: (&EuvChartVisualEvaluator, &ChartDrawFrame<'_>),
    hits: &mut Vec<EuvChartDatumHit>,
) {
    if is_degenerate_bounds(plot) {
        return;
    }
    let (visual_eval, frame): (&EuvChartVisualEvaluator, &ChartDrawFrame<'_>) = eval_frame;
    let weeks: usize = calendar.get_weeks().max(4);
    let year_text: String = format!("{}", calendar.get_year());
    let year_sz: Size = measure_chart_text_size(year_text.as_str(), 10.0, FontWeight::Bold);
    let mut max_day_w: f32 = 0.0;
    for day_name in SCALE_WEEKDAY_NAMES.iter() {
        max_day_w =
            max_day_w.max(measure_chart_text_size(day_name, 9.0, FontWeight::Normal).get_width());
    }
    let month_h: f32 = measure_chart_text_height(9.5);
    let day_h: f32 = measure_chart_text_height(9.0);
    let left_pad: f32 = year_sz.get_width().max(max_day_w) + 8.0;
    let top_pad: f32 = year_sz.get_height().max(month_h) + 8.0;
    let grid_w: f32 = (plot.get_width() - left_pad - 4.0).max(28.0);
    let grid_h: f32 = (plot.get_height() - top_pad - 4.0).max(28.0);
    let cell_w: f32 = (grid_w / (weeks as f32))
        .min((grid_h / 7.0) * 1.35)
        .max(3.0);
    let cell_h: f32 = (grid_h / 7.0).min(cell_w).max(3.0);
    let gap: f32 = calendar.get_cell_gap().clamp(0.5, cell_h * 0.25);
    let origin_x: f32 = plot.get_x() + left_pad;
    let origin_y: f32 = plot.get_y() + top_pad;
    let label_col: Color = frame.get_tokens().get_palette().get_muted_foreground();
    let empty_col: Color = meta.get_color().multiply_alpha(0.12);
    display_list.push(DrawCommand::PushClip(plot));
    let year_rect: Rect = Rect::new(
        plot.get_x(),
        plot.get_y() + 2.0,
        year_sz.get_width(),
        year_sz.get_height(),
    );
    if frame.try_claim_label(year_rect, plot, 2.0) {
        draw_label(
            display_list,
            year_rect,
            year_text,
            10.0,
            FontWeight::Bold,
            TextAlign::Left,
            meta.get_color(),
        );
    }
    let months: Vec<String> = if calendar.get_month_labels().is_empty() {
        let count: usize = (weeks / 4).clamp(1, 12);
        SCALE_MONTH_NAMES[..count]
            .iter()
            .map(|matrix_elems: &&str| (*matrix_elems).to_string())
            .collect()
    } else {
        calendar.get_month_labels().clone()
    };
    let total_grid_w: f32 = (weeks as f32) * cell_w;
    let month_span: f32 = total_grid_w / (months.len().max(1) as f32);
    for (m_i, m_lbl) in months.iter().enumerate() {
        let m_sz: Size = measure_chart_text_size(m_lbl.as_str(), 9.5, FontWeight::Medium);
        let mx: f32 = (origin_x + (m_i as f32) * month_span)
            .min((plot.right() - m_sz.get_width()).max(origin_x));
        let m_rect: Rect = Rect::new(mx, plot.get_y() + 2.0, m_sz.get_width(), month_h);
        if frame.try_claim_label(m_rect, plot, 4.0) {
            draw_label(
                display_list,
                m_rect,
                m_lbl.clone(),
                9.5,
                FontWeight::Medium,
                TextAlign::Left,
                label_col,
            );
        }
    }
    for (d_i, day_name) in SCALE_WEEKDAY_NAMES.iter().enumerate() {
        if d_i % 2 == 0 {
            let d_w: f32 = measure_chart_text_size(day_name, 9.0, FontWeight::Normal).get_width();
            let dy: f32 = (origin_y + (d_i as f32) * cell_h + (cell_h - day_h) * 0.5)
                .clamp(origin_y, (plot.bottom() - day_h).max(origin_y));
            let d_rect: Rect = Rect::new(plot.get_x(), dy, d_w, day_h);
            if frame.try_claim_label(d_rect, plot, 1.5) {
                draw_label(
                    display_list,
                    d_rect,
                    (*day_name).to_string(),
                    9.0,
                    FontWeight::Normal,
                    TextAlign::Left,
                    label_col,
                );
            }
        }
    }
    let mut cell_map: HashMap<(usize, usize), &EuvChartHeatmapCell> = HashMap::new();
    for cell in heat.get_cells().iter() {
        let _: Option<&EuvChartHeatmapCell> =
            cell_map.insert((cell.get_x_index(), cell.get_y_index() % 7), cell);
    }
    for width_val in 0..weeks {
        for (delta_val, day_name) in SCALE_WEEKDAY_NAMES.iter().enumerate() {
            let rx: f32 = origin_x + (width_val as f32) * cell_w + gap * 0.5;
            let ry: f32 = origin_y + (delta_val as f32) * cell_h + gap * 0.5;
            let rw: f32 = (cell_w - gap).max(2.0);
            let rh: f32 = (cell_h - gap).max(2.0);
            let rect: Rect = Rect::new(rx, ry, rw, rh);
            if let Some(cell) = cell_map.get(&(width_val, delta_val)) {
                let fill: Color = visual_eval.map_color(cell.get_value());
                display_list.push(DrawCommand::FillRoundedRect {
                    rect,
                    color: fill,
                    radius: CornerRadius::all(2.5),
                    border: Border::default(),
                });
                if heat.get_show_labels() {
                    let c_txt: String = if cell.get_label().is_empty() {
                        format_chart_number(cell.get_value(), "")
                    } else {
                        cell.get_label().clone()
                    };
                    let c_sz: Size =
                        measure_chart_text_size(c_txt.as_str(), 8.5, FontWeight::SemiBold);
                    if c_sz.get_width() + 3.0 <= rw && c_sz.get_height() + 2.0 <= rh {
                        let c_rect: Rect = Rect::new(
                            rx + (rw - c_sz.get_width()) * 0.5,
                            ry + (rh - c_sz.get_height()) * 0.5,
                            c_sz.get_width(),
                            c_sz.get_height(),
                        );
                        if frame.try_claim_label(c_rect, plot, 1.0) {
                            draw_label(
                                display_list,
                                c_rect,
                                c_txt,
                                8.5,
                                FontWeight::SemiBold,
                                TextAlign::Center,
                                contrast_ink_for(fill),
                            );
                        }
                    }
                }
                hits.push(EuvChartDatumHit::rect_hit(
                    (
                        meta.get_index(),
                        meta.get_name().to_string(),
                        width_val * 7 + delta_val,
                    ),
                    (
                        format!("W{} {}", width_val + 1, day_name),
                        cell.get_value(),
                        format_chart_number(cell.get_value(), ""),
                    ),
                    fill,
                    Point::new(rx + rw * 0.5, ry + rh * 0.5),
                    rect,
                ));
            } else {
                display_list.push(DrawCommand::FillRoundedRect {
                    rect,
                    color: empty_col,
                    radius: CornerRadius::all(2.5),
                    border: Border::default(),
                });
            }
        }
    }
    display_list.push(DrawCommand::PopClip);
}

/// Renders a stacked symbol `PictorialBar` series.
///
/// # Arguments
///
/// - `&mut DisplayList` - Target draw command buffer.
/// - `SeriesMeta<'_>` - Series index, name, and color.
/// - `&EuvChartPictorialBarSeries` - Pictorial bar descriptor.
/// - `&CartesianRenderContext<'_>` - Active Cartesian projection context.
/// - `&mut Vec<EuvChartDatumHit>` - Hit-test output list.
pub(crate) fn render_pictorial_bar_series(
    display_list: &mut DisplayList,
    meta: SeriesMeta<'_>,
    pic: &EuvChartPictorialBarSeries,
    ctx: &CartesianRenderContext<'_>,
    hits: &mut Vec<EuvChartDatumHit>,
) {
    let vals: &[f32] = pic.get_values().as_slice();
    if vals.is_empty() || has_degenerate_context(ctx) {
        return;
    }
    let (r_start, r_end): (usize, usize) = ctx.get_zoom().render_index_range(vals.len());
    let base_y: f32 = ctx.get_y_scale().baseline_y(ctx.get_plot_rect());
    let halo: Color = ctx.get_frame().get_tokens().get_palette().get_card();
    let sym_r: f32 = (pic.get_symbol_size() * 0.5).clamp(3.0, 14.0);
    let step_y: f32 = sym_r * 2.25;
    let vis_slots: f32 = ctx.get_x_scale().visible_slot_count().max(1.0);
    let outer_r: f32 = sym_r + 1.2;
    display_list.push(DrawCommand::PushClip(ctx.get_visible_clip()));
    for (idx, &val) in vals.iter().enumerate().take(r_end).skip(r_start) {
        let cx: f32 = ctx.get_x_scale().map_x(idx as f32, ctx.get_plot_rect());
        let top_y: f32 = ctx.get_y_scale().map_y(val, ctx.get_plot_rect());
        let span_h: f32 = (base_y - top_y).abs().max(2.0);
        let fill: Color = (*ctx.get_frame().try_get_visual_eval())
            .map(|vm: &EuvChartVisualEvaluator| vm.map_color(val))
            .unwrap_or(meta.get_color());
        if pic.get_symbol_repeat() {
            let count: usize =
                ((((span_h - outer_r * 2.0).max(0.0)) / step_y).floor() as usize + 1).clamp(1, 32);
            let dir: f32 = if top_y <= base_y { -1.0 } else { 1.0 };
            for source_val in 0..count {
                let cy: f32 = if count == 1 && span_h < outer_r * 2.0 {
                    (base_y + top_y) * 0.5
                } else {
                    base_y + dir * (outer_r + (source_val as f32) * step_y)
                };
                draw_symbol(
                    display_list,
                    pic.get_symbol(),
                    Point::new(cx, cy),
                    sym_r,
                    fill,
                    halo,
                );
            }
        } else {
            let half_w: f32 = (ctx.get_plot_rect().get_width() / vis_slots * 0.28).clamp(6.0, 26.0);
            display_list.push(DrawCommand::Triangle {
                p0: Point::new(cx, top_y),
                p1: Point::new(cx + half_w, base_y),
                p2: Point::new(cx - half_w, base_y),
                color: fill,
            });
        }
        let cat: String = ctx
            .get_x_scale()
            .get_categories()
            .get(idx)
            .cloned()
            .unwrap_or_else(|| format!("{}", idx));
        hits.push(EuvChartDatumHit::rect_hit(
            (meta.get_index(), meta.get_name().to_string(), idx),
            (cat, val, format_chart_number(val, "")),
            fill,
            Point::new(cx, top_y),
            Rect::new(cx - sym_r * 1.4, top_y.min(base_y), sym_r * 2.8, span_h),
        ));
    }
    display_list.push(DrawCommand::PopClip);
}

/// Invokes a caller-provided `EuvChartCustomSeries` vector painter hook safely inside the clipped plot region.
///
/// # Arguments
///
/// - `&mut DisplayList` - Target draw command buffer.
/// - `&EuvChartCustomSeries` - Custom painter series descriptor.
/// - `&CartesianRenderContext<'_>` - Active Cartesian projection context.
pub(crate) fn render_custom_series(
    display_list: &mut DisplayList,
    custom: &EuvChartCustomSeries,
    ctx: &CartesianRenderContext<'_>,
) {
    if has_degenerate_context(ctx) {
        return;
    }
    let Some(painter) = custom.painter_opt() else {
        return;
    };
    let draw_ctx: EuvChartCustomDrawContext = EuvChartCustomDrawContext {
        plot_rect: ctx.get_plot_rect(),
        x_min: ctx.get_x_scale().get_min(),
        x_max: ctx.get_x_scale().get_max(),
        y_min: ctx.get_y_scale().get_min(),
        y_max: ctx.get_y_scale().get_max(),
        palette: ctx.get_frame().get_palette().to_vec(),
        tokens: ctx.get_frame().get_tokens(),
        hover_pos: *ctx.get_frame().try_get_hover_pos(),
    };
    display_list.push(DrawCommand::PushClip(ctx.get_visible_clip()));
    painter(ctx.get_plot_rect(), &draw_ctx, display_list);
    display_list.push(DrawCommand::PopClip);
}

/// Renders directional quadratic curved `Lines` arcs over Cartesian axes.
///
/// # Arguments
///
/// - `&mut DisplayList` - Target draw command buffer.
/// - `SeriesMeta<'_>` - Series index, name, and color.
/// - `&EuvChartLinesSeries` - Lines series descriptor.
/// - `&CartesianRenderContext<'_>` - Active Cartesian projection context.
/// - `&mut Vec<EuvChartDatumHit>` - Hit-test output list.
pub(crate) fn render_cartesian_lines_series(
    display_list: &mut DisplayList,
    meta: SeriesMeta<'_>,
    lines: &EuvChartLinesSeries,
    ctx: &CartesianRenderContext<'_>,
    hits: &mut Vec<EuvChartDatumHit>,
) {
    if has_degenerate_context(ctx) {
        return;
    }
    let halo: Color = ctx.get_frame().get_tokens().get_palette().get_card();
    display_list.push(DrawCommand::PushClip(ctx.get_visible_clip()));
    for (idx, arc) in lines.get_arcs().iter().enumerate() {
        let p0: Point = Point::new(
            ctx.get_x_scale()
                .map_x(arc.get_from_x(), ctx.get_plot_rect()),
            ctx.get_y_scale()
                .map_y(arc.get_from_y(), ctx.get_plot_rect()),
        );
        let p2: Point = Point::new(
            ctx.get_x_scale().map_x(arc.get_to_x(), ctx.get_plot_rect()),
            ctx.get_y_scale().map_y(arc.get_to_y(), ctx.get_plot_rect()),
        );
        let dx: f32 = p2.get_x() - p0.get_x();
        let dy: f32 = p2.get_y() - p0.get_y();
        let ctrl: Point = Point::new(
            (p0.get_x() + p2.get_x()) * 0.5 - dy * lines.get_curveness(),
            (p0.get_y() + p2.get_y()) * 0.5 + dx * lines.get_curveness(),
        );
        let stroke: Color = arc.color_opt().unwrap_or(meta.get_color());
        let arrow_len: f32 = 8.0;
        let end_trim: f32 = if lines.get_show_arrows() { 4.5 } else { 0.0 };
        let sampled: Vec<Point> =
            sample_trimmed_quad_bezier(p0, ctrl, p2, 4.0, end_trim, DRAW_BEZIER_SEGMENTS);
        let shaft: Vec<Point> = if lines.get_show_arrows() {
            trim_polyline_tail(&sampled, arrow_len * DRAW_ARROW_SHAFT_PULLBACK)
        } else {
            sampled.clone()
        };
        draw_polyline(
            display_list,
            &shaft,
            stroke,
            lines.get_line_width().max(1.2),
            false,
        );
        draw_symbol(display_list, EuvChartSymbol::Circle, p0, 3.0, stroke, halo);
        if lines.get_show_arrows() && sampled.len() >= 2 {
            let approach: Point = sampled[sampled.len() - 2];
            let tip: Point = sampled[sampled.len() - 1];
            draw_arrow_head(display_list, approach, tip, arrow_len, stroke);
        }
        let mid: Point = if sampled.is_empty() {
            ctrl
        } else {
            sampled[sampled.len() / 2]
        };
        hits.push(EuvChartDatumHit::point_hit(
            (meta.get_index(), meta.get_name().to_string(), idx),
            (
                format!("{} -> {}", arc.get_from_name(), arc.get_to_name()),
                arc.get_value(),
                format_chart_number(arc.get_value(), ""),
            ),
            stroke,
            mid,
            12.0,
        ));
    }
    display_list.push(DrawCommand::PopClip);
}

/// Renders a centered stacked `ThemeRiver` streamgraph over sorted timestamps.
///
/// # Arguments
///
/// - `&mut DisplayList` - Target draw command buffer.
/// - `Rect` - Active plot rectangle.
/// - `SeriesMeta<'_>` - Series index, name, and color.
/// - `&EuvChartThemeRiverSeries` - ThemeRiver descriptor.
/// - `&ChartDrawFrame<'_>` - Active chart frame context.
/// - `&mut Vec<EuvChartDatumHit>` - Hit-test output list.
pub(crate) fn render_themeriver_series(
    display_list: &mut DisplayList,
    plot: Rect,
    meta: SeriesMeta<'_>,
    river: &EuvChartThemeRiverSeries,
    frame: &ChartDrawFrame<'_>,
    hits: &mut Vec<EuvChartDatumHit>,
) {
    let pts: &[EuvChartThemeRiverPoint] = river.get_points().as_slice();
    if pts.is_empty() || is_degenerate_bounds(plot) {
        return;
    }
    let mut times: Vec<f32> = Vec::new();
    let mut themes: Vec<String> = Vec::new();
    for sample_point in pts.iter() {
        if !times
            .iter()
            .any(|&blend_factor: &f32| (blend_factor - sample_point.get_time()).abs() < 1e-4)
        {
            times.push(sample_point.get_time());
        }
        if !themes
            .iter()
            .any(|th: &String| th == sample_point.get_theme())
        {
            themes.push(sample_point.get_theme().clone());
        }
    }
    times.sort_by(|alpha_val: &f32, blue_val: &f32| alpha_val.total_cmp(blue_val));
    if times.len() < 2 || themes.is_empty() {
        return;
    }
    let mut grid: Vec<Vec<f32>> = vec![vec![0.0; times.len()]; themes.len()];
    for target_point in pts.iter() {
        if let Some(ti) = times
            .iter()
            .position(|&time_step: &f32| (time_step - target_point.get_time()).abs() < 1e-4)
            && let Some(thi) = themes
                .iter()
                .position(|th: &String| th == target_point.get_theme())
        {
            grid[thi][ti] += target_point.get_value().max(0.0);
        }
    }
    let mut col_totals: Vec<f32> = vec![0.0; times.len()];
    let mut max_total: f32 = 1e-4;
    for t_i in 0..times.len() {
        let mut sum: f32 = 0.0;
        for row in grid.iter() {
            sum += row[t_i];
        }
        col_totals[t_i] = sum;
        max_total = max_total.max(sum);
    }
    let x_min: f32 = times[0];
    let x_max: f32 = times[times.len() - 1];
    let x_span: f32 = (x_max - x_min).max(1e-4);
    let tick_h: f32 = measure_chart_text_height(9.0);
    let axis_band_h: f32 = tick_h + 7.0;
    let axis_y: f32 = (plot.bottom() - axis_band_h + 2.0).max(plot.get_y() + 24.0);
    let river_top: f32 = plot.get_y() + 4.0;
    let river_bot: f32 = (axis_y - 4.0).max(river_top + 16.0);
    let cy: f32 = (river_top + river_bot) * 0.5;
    let usable_h: f32 = (river_bot - river_top) * 0.88;
    let mut running: Vec<f32> = col_totals.iter().map(|&tot: &f32| -tot * 0.5).collect();
    let pal_len: usize = frame.get_palette().len().max(1);
    let label_col: Color = frame.get_tokens().get_palette().get_muted_foreground();
    display_list.push(DrawCommand::PushClip(plot));
    display_list.push(DrawCommand::Line {
        from: Point::new(plot.get_x(), axis_y),
        to: Point::new(plot.get_x() + plot.get_width(), axis_y),
        color: frame.get_tokens().get_palette().get_border(),
        width: 1.0,
    });
    let mut time_labels: Vec<(Rect, String)> = Vec::new();
    for &tv in times.iter() {
        let px: f32 = plot.get_x() + ((tv - x_min) / x_span) * plot.get_width();
        let lbl: String = format_chart_number(tv, "");
        let sz: Size = measure_chart_text_size(lbl.as_str(), 9.0, FontWeight::Normal);
        let lx: f32 = (px - sz.get_width() * 0.5).clamp(
            plot.get_x(),
            (plot.right() - sz.get_width()).max(plot.get_x()),
        );
        let t_rect: Rect = Rect::new(
            lx,
            (axis_y + 3.0).min((plot.bottom() - tick_h).max(axis_y + 1.0)),
            sz.get_width(),
            tick_h,
        );
        if frame.try_claim_label(t_rect, plot, 6.0) {
            time_labels.push((t_rect, lbl));
        }
    }
    display_list.push(DrawCommand::PushClip(Rect::new(
        plot.get_x(),
        river_top,
        plot.get_width(),
        (river_bot - river_top).max(1.0),
    )));
    for (th_i, theme_name) in themes.iter().enumerate() {
        let col: Color = frame.get_palette()[th_i % pal_len];
        let mut bot_pts: Vec<Point> = Vec::with_capacity(times.len());
        let mut top_pts: Vec<Point> = Vec::with_capacity(times.len());
        for (t_i, &tv) in times.iter().enumerate() {
            let px: f32 = plot.get_x() + ((tv - x_min) / x_span) * plot.get_width();
            let lo: f32 = running[t_i];
            let hi: f32 = lo + grid[th_i][t_i];
            running[t_i] = hi;
            let y_lo: f32 = cy - (lo / max_total) * usable_h;
            let y_hi: f32 = cy - (hi / max_total) * usable_h;
            bot_pts.push(Point::new(px, y_lo));
            top_pts.push(Point::new(px, y_hi));
            hits.push(EuvChartDatumHit::point_hit(
                (
                    meta.get_index(),
                    meta.get_name().to_string(),
                    th_i * times.len() + t_i,
                ),
                (
                    format!("{} @ {}", theme_name, format_chart_number(tv, "")),
                    grid[th_i][t_i],
                    format_chart_number(grid[th_i][t_i], ""),
                ),
                col,
                Point::new(px, (y_lo + y_hi) * 0.5),
                12.0,
            ));
        }
        let (draw_top, draw_bot): (Vec<Point>, Vec<Point>) =
            if river.get_smooth() && times.len() >= 3 {
                (
                    sample_catmull_rom_clamped(&top_pts, DRAW_CURVE_SEGMENTS, river_top, river_bot),
                    sample_catmull_rom_clamped(&bot_pts, DRAW_CURVE_SEGMENTS, river_top, river_bot),
                )
            } else {
                (top_pts.clone(), bot_pts.clone())
            };
        draw_ribbon_fill(display_list, &draw_top, &draw_bot, col.multiply_alpha(0.84));
        if river.get_show_labels() && !top_pts.is_empty() {
            let mut best_t: usize = times.len() / 2;
            let mut best_h: f32 = 0.0;
            for t_i in 0..top_pts.len() {
                let bh: f32 = (bot_pts[t_i].get_y() - top_pts[t_i].get_y()).abs();
                if bh > best_h {
                    best_h = bh;
                    best_t = t_i;
                }
            }
            let sz: Size = measure_chart_text_size(theme_name.as_str(), 9.5, FontWeight::SemiBold);
            if best_h >= sz.get_height() + 4.0 {
                let mid_y: f32 = (top_pts[best_t].get_y() + bot_pts[best_t].get_y()) * 0.5;
                let lx: f32 = (top_pts[best_t].get_x() - sz.get_width() * 0.5).clamp(
                    plot.get_x() + 2.0,
                    (plot.right() - sz.get_width() - 2.0).max(plot.get_x() + 2.0),
                );
                let l_rect: Rect = Rect::new(
                    lx,
                    mid_y - sz.get_height() * 0.5,
                    sz.get_width(),
                    sz.get_height(),
                );
                let river_clip: Rect = Rect::new(
                    plot.get_x(),
                    river_top,
                    plot.get_width(),
                    (river_bot - river_top).max(1.0),
                );
                if frame.try_claim_label(l_rect, river_clip, 2.0) {
                    draw_label(
                        display_list,
                        l_rect,
                        theme_name.clone(),
                        9.5,
                        FontWeight::SemiBold,
                        TextAlign::Center,
                        contrast_ink_for(col),
                    );
                }
            }
        }
    }
    display_list.push(DrawCommand::PopClip);
    for (t_rect, lbl) in time_labels.into_iter() {
        draw_label(
            display_list,
            t_rect,
            lbl,
            9.0,
            FontWeight::Normal,
            TextAlign::Center,
            label_col,
        );
    }
    display_list.push(DrawCommand::PopClip);
}

/// Renders a 1D `SingleAxis` track and any `Scatter` / `EffectScatter` series bound to `SingleAxis`.
///
/// # Arguments
///
/// - `&mut DisplayList` - Target draw command buffer.
/// - `Rect` - Active plot rectangle.
/// - `&EuvChartSingleAxis` - Single-axis coordinate configuration.
/// - `&[EuvChartSeries]` - All chart series.
/// - `&[bool]` - Visibility flags aligned with `series`.
/// - `&ChartDrawFrame<'_>` - Active chart frame context.
/// - `&mut Vec<EuvChartDatumHit>` - Hit-test output list.
pub(crate) fn render_single_axis_system(
    display_list: &mut DisplayList,
    plot: Rect,
    single: &EuvChartSingleAxis,
    series: &[EuvChartSeries],
    visible: &[bool],
    frame: &ChartDrawFrame<'_>,
    hits: &mut Vec<EuvChartDatumHit>,
) {
    if is_degenerate_bounds(plot) {
        return;
    }
    let theme_palette: ThemePalette = frame.get_tokens().get_palette();
    let tick_h: f32 = measure_chart_text_height(9.5);
    let mut x_min: f32 = f32::INFINITY;
    let mut x_max: f32 = f32::NEG_INFINITY;
    let mut max_bubble_r: f32 = 8.0;
    for (s_i, source_val) in series.iter().enumerate() {
        if !visible.get(s_i).copied().unwrap_or(true) {
            continue;
        }
        if let EuvChartSeriesData::Scatter(scale_factor)
        | EuvChartSeriesData::EffectScatter(scale_factor) = source_val.get_data()
            && scale_factor.get_coordinate_system() == EuvChartCoordinateSystem::SingleAxis
        {
            let is_eff: bool =
                matches!(source_val.get_data(), EuvChartSeriesData::EffectScatter(_));
            for sample_point in scale_factor.get_points().iter() {
                x_min = x_min.min(sample_point.get_x());
                x_max = x_max.max(sample_point.get_x());
                let raw_r: f32 = if sample_point.get_size() > 0.5 {
                    sample_point.get_size().clamp(3.0, 24.0)
                } else {
                    scale_factor.get_default_size().clamp(3.0, 18.0)
                };
                let eff_r: f32 = if is_eff { raw_r * 1.65 } else { raw_r };
                max_bubble_r = max_bubble_r.max(eff_r);
            }
        }
    }
    if !x_min.is_finite() {
        x_min = 0.0;
        x_max = 10.0;
    }
    let max_fit_r: f32 = ((plot.get_height() - tick_h - 18.0) * 0.45).max(6.0);
    let eff_bubble_pad: f32 = max_bubble_r.min(max_fit_r);
    let pad_x: f32 = (eff_bubble_pad + 6.0).min(plot.get_width() * 0.22);
    let track_rect: Rect = Rect::new(
        plot.get_x() + pad_x,
        plot.get_y(),
        (plot.get_width() - pad_x * 2.0).max(24.0),
        plot.get_height(),
    );
    let min_cy: f32 = plot.get_y() + eff_bubble_pad + 4.0;
    let max_cy: f32 = (plot.bottom() - tick_h - eff_bubble_pad - 10.0).max(min_cy);
    let cy: f32 = (plot.get_y() + plot.get_height() * single.get_center_y_ratio().clamp(0.2, 0.85))
        .clamp(min_cy, max_cy);
    let x_scale: EuvChartAxisScale = build_axis_scale(single.get_axis(), x_min, x_max, false, None);
    let halo: Color = theme_palette.get_card();
    let pal_len: usize = frame.get_palette().len().max(1);
    display_list.push(DrawCommand::PushClip(plot));
    display_list.push(DrawCommand::Line {
        from: Point::new(track_rect.get_x(), cy),
        to: Point::new(track_rect.right(), cy),
        color: theme_palette.get_border(),
        width: 1.2,
    });
    for (s_i, scale_val) in series.iter().enumerate() {
        if !visible.get(s_i).copied().unwrap_or(true) {
            continue;
        }
        let col: Color = scale_val
            .color_opt()
            .unwrap_or(frame.get_palette()[s_i % pal_len]);
        if let EuvChartSeriesData::Scatter(dpi_scale) | EuvChartSeriesData::EffectScatter(dpi_scale) =
            scale_val.get_data()
            && dpi_scale.get_coordinate_system() == EuvChartCoordinateSystem::SingleAxis
        {
            let is_effect: bool =
                matches!(scale_val.get_data(), EuvChartSeriesData::EffectScatter(_));
            for (idx, target_point) in dpi_scale.get_points().iter().enumerate() {
                let px: f32 = x_scale.map_x(target_point.get_x(), track_rect);
                let red_val: f32 = if target_point.get_size() > 0.5 {
                    target_point.get_size().clamp(3.0, max_fit_r.min(24.0))
                } else {
                    dpi_scale.get_default_size().clamp(3.0, max_fit_r.min(18.0))
                };
                let fill: Color = match (*frame.try_get_visual_eval(), target_point.value_opt()) {
                    (Some(vm), Some(mv)) => vm.map_color(mv),
                    _ => col,
                };
                let center: Point = Point::new(px, cy);
                if is_effect {
                    let ring_r: f32 = (red_val * 1.65)
                        .min(cy - plot.get_y() - 2.0)
                        .min(plot.bottom() - tick_h - 6.0 - cy)
                        .max(red_val);
                    draw_arc_stroke(
                        display_list,
                        center,
                        ring_r,
                        0.0,
                        TAU,
                        fill.multiply_alpha(0.32),
                        1.5,
                    );
                }
                draw_symbol(
                    display_list,
                    dpi_scale.get_symbol(),
                    center,
                    red_val,
                    fill.multiply_alpha(0.86),
                    halo,
                );
                hits.push(EuvChartDatumHit::point_hit(
                    (s_i, scale_val.get_name().clone(), idx),
                    (
                        if target_point.get_label().is_empty() {
                            format_chart_number(target_point.get_x(), "")
                        } else {
                            target_point.get_label().clone()
                        },
                        target_point.value_opt().unwrap_or(target_point.get_y()),
                        format_chart_number(
                            target_point.value_opt().unwrap_or(target_point.get_y()),
                            "",
                        ),
                    ),
                    fill,
                    center,
                    (red_val + 6.0).max(10.0),
                ));
            }
        }
    }
    let tick_y: f32 = (cy + eff_bubble_pad + 6.0).min((plot.bottom() - tick_h).max(cy + 6.0));
    for (item_index, &tv) in x_scale.get_ticks().iter().enumerate() {
        let px: f32 = x_scale.map_x(tv, track_rect);
        display_list.push(DrawCommand::Line {
            from: Point::new(px, cy - 4.0),
            to: Point::new(px, cy + 4.0),
            color: theme_palette.get_border(),
            width: 1.0,
        });
        if let Some(label_text) = x_scale.get_labels().get(item_index) {
            let sz: Size = measure_chart_text_size(label_text.as_str(), 9.5, FontWeight::Normal);
            let lx: f32 = (px - sz.get_width() * 0.5).clamp(
                plot.get_x(),
                (plot.right() - sz.get_width()).max(plot.get_x()),
            );
            let rect: Rect = Rect::new(lx, tick_y, sz.get_width(), tick_h);
            if frame.try_claim_label(rect, plot, 4.0) {
                draw_label(
                    display_list,
                    rect,
                    label_text.clone(),
                    9.5,
                    FontWeight::Normal,
                    TextAlign::Center,
                    theme_palette.get_muted_foreground(),
                );
            }
        }
    }
    display_list.push(DrawCommand::PopClip);
}

/// Paints immediate `MarkArea` background fills and queues foreground `MarkPoint`, `MarkLine`, and `MarkArea` label overlays so they are placed with full visibility of every sibling series curve.
///
/// # Arguments
///
/// - `&mut DisplayList` - Target draw command buffer.
/// - `&EuvChartAnnotations` - Series mark annotations.
/// - `&[(f32, f32)]` - Observed `(x, y)` series coordinates for `Min`/`Max`/`Average` evaluation.
/// - `Color` - Default series color.
/// - `&CartesianRenderContext<'_>` - Active Cartesian projection context.
pub(crate) fn render_cartesian_annotations(
    display_list: &mut DisplayList,
    ann: &EuvChartAnnotations,
    samples: &[(f32, f32)],
    series_color: Color,
    ctx: &CartesianRenderContext<'_>,
) {
    if has_degenerate_context(ctx)
        || (ann.get_mark_areas().is_empty()
            && ann.get_mark_points().is_empty()
            && ann.get_mark_lines().is_empty())
    {
        return;
    }
    let plot: Rect = ctx.get_plot_rect();
    let mut deferred_area_labels: Vec<(Rect, String, Color)> = Vec::new();
    for area in ann.get_mark_areas().iter() {
        let (sx, ex, sy, ey): (Option<f32>, Option<f32>, Option<f32>, Option<f32>) =
            area.bounds_opt();
        let x0: f32 = sx
            .map(|item_val: f32| ctx.get_x_scale().map_x(item_val, plot))
            .unwrap_or(plot.get_x());
        let x1: f32 = ex
            .map(|tex_v: f32| ctx.get_x_scale().map_x(tex_v, plot))
            .unwrap_or(plot.get_x() + plot.get_width());
        let y0: f32 = sy
            .map(|bary_v: f32| ctx.get_y_scale().map_y(bary_v, plot))
            .unwrap_or(plot.get_y());
        let y1: f32 = ey
            .map(|sample_val: f32| ctx.get_y_scale().map_y(sample_val, plot))
            .unwrap_or(plot.get_y() + plot.get_height());
        let rx: f32 = x0.min(x1);
        let ry: f32 = y0.min(y1);
        let rw: f32 = (x1 - x0).abs().max(2.0);
        let rh: f32 = (y1 - y0).abs().max(2.0);
        let area_rect: Rect = Rect::new(rx, ry, rw, rh);
        let tint: Color = area.color_opt().unwrap_or(series_color);
        display_list.push(DrawCommand::FillRoundedRect {
            rect: area_rect,
            color: tint.multiply_alpha(0.14),
            radius: CornerRadius::all(2.0),
            border: Border::default(),
        });
        if let Ok(mut area_rects) = ctx.get_overlays().get_mark_area_rects().try_borrow_mut() {
            area_rects.push(area_rect);
        }
        if !area.get_name().is_empty() {
            deferred_area_labels.push((
                Rect::new(
                    rx + 4.0,
                    ry + 4.0,
                    (rw - 8.0).max(24.0),
                    (rh - 8.0).max(14.0),
                ),
                area.get_name().clone(),
                tint,
            ));
        }
    }
    if let Ok(mut queued) = ctx
        .get_overlays()
        .get_deferred_annotations()
        .try_borrow_mut()
    {
        queued.push(DeferredCartesianAnnotation {
            annotations: ann.clone(),
            samples: samples.to_vec(),
            series_color,
            plot_rect: plot,
            visible_clip: ctx.get_visible_clip(),
            x_scale: ctx.get_x_scale().clone(),
            y_scale: ctx.get_y_scale().clone(),
            area_labels: deferred_area_labels,
        });
    }
}

/// Picks and claims the highest-scoring clamped pill rectangle avoiding plotted series curves, mark lines, series symbols, `MarkArea` boxes, and optional extra obstacles.
///
/// # Arguments
///
/// - `&ChartDrawFrame<'_>` - Active chart frame label collision registry.
/// - `&[Point]` - Priority-ordered candidate top-left origins.
/// - `Size` - Measured pill size in logical pixels.
/// - `Rect` - Containment clip rectangle for clamping.
/// - `AnnotationObstacles<'_>` - Recorded screen-space series curves, mark lines, symbols, and mark areas to avoid.
/// - `Option<Rect>` - Optional extra obstacle (such as a `MarkPoint` pin silhouette).
///
/// # Returns
///
/// - `Option<Rect>` - Claimed pill rectangle, or `None` when every candidate collides with existing labels.
#[must_use]
fn place_annotation_pill_avoiding_curves(
    frame: &ChartDrawFrame<'_>,
    origins: &[Point],
    pill_sz: Size,
    pill_clip: Rect,
    obstacles: AnnotationObstacles<'_>,
    extra_obstacle: Option<Rect>,
) -> Option<Rect> {
    let min_x: f32 = pill_clip.get_x();
    let max_x: f32 = (pill_clip.right() - pill_sz.get_width()).max(min_x);
    let min_y: f32 = pill_clip.get_y();
    let max_y: f32 = (pill_clip.bottom() - pill_sz.get_height()).max(min_y);
    let mut best_choice: Option<(Rect, usize)> = None;
    for &origin in origins.iter() {
        let cand: Rect = Rect::new(
            origin.get_x().clamp(min_x, max_x),
            origin.get_y().clamp(min_y, max_y),
            pill_sz.get_width(),
            pill_sz.get_height(),
        );
        if let Some(obs) = extra_obstacle
            && rect_overlaps_rect(cand, obs, 2.0)
        {
            continue;
        }
        if !frame.can_claim_label(cand, pill_clip, 2.0) {
            continue;
        }
        let curve_hits: usize =
            rect_polylines_hit_count(cand, obstacles.get_series_polylines(), 4.5);
        let mark_line_hits: usize =
            rect_polylines_hit_count(cand, obstacles.get_mark_line_polylines(), 4.5);
        let symbol_hits: usize = obstacles
            .get_series_symbol_rects()
            .iter()
            .filter(|&&sym_rect: &&Rect| rect_overlaps_rect(cand, sym_rect, 4.0))
            .count();
        let area_hits: usize = obstacles
            .get_mark_area_rects()
            .iter()
            .filter(|&&area_rect: &&Rect| rect_overlaps_rect(cand, area_rect, 4.5))
            .count();
        let penalty: usize = curve_hits
            .saturating_mul(32)
            .saturating_add(mark_line_hits.saturating_mul(24))
            .saturating_add(symbol_hits.saturating_mul(20))
            .saturating_add(area_hits.saturating_mul(18));
        if best_choice.is_none_or(|(_, prev_pen): (Rect, usize)| penalty < prev_pen) {
            best_choice = Some((cand, penalty));
            if penalty == 0 {
                break;
            }
        }
    }
    if let Some((best_rect, _)) = best_choice
        && frame.try_claim_label(best_rect, pill_clip, 2.0)
    {
        return Some(best_rect);
    }
    frame.try_place_label_clamped(origins, pill_sz, pill_clip, 2.0)
}

/// Flushes all deferred Cartesian `MarkPoint`, `MarkLine`, and `MarkArea` label overlays using global series curve, mark-line, symbol, and `MarkArea` collision avoidance.
///
/// # Arguments
///
/// - `&CartesianOverlayBuffers` - Shared frame overlay display lists and collected series geometry.
/// - `&ChartDrawFrame<'_>` - Active chart frame context and label collision registry.
pub(crate) fn flush_deferred_cartesian_annotations(
    overlays: &CartesianOverlayBuffers,
    frame: &ChartDrawFrame<'_>,
) {
    let Ok(mut overlay_dl) = overlays.get_annotation_overlay().try_borrow_mut() else {
        return;
    };
    let Ok(queued) = overlays.get_deferred_annotations().try_borrow() else {
        return;
    };
    if queued.is_empty() {
        return;
    }
    let Ok(polylines_guard) = overlays.get_series_polylines().try_borrow() else {
        return;
    };
    let Ok(symbols_guard) = overlays.get_series_symbol_rects().try_borrow() else {
        return;
    };
    let Ok(areas_guard) = overlays.get_mark_area_rects().try_borrow() else {
        return;
    };
    let mut mark_line_polylines: Vec<Vec<Point>> = Vec::new();
    for item in queued.iter() {
        let plot: Rect = item.get_plot_rect();
        let stats: Option<SampleExtrema> = compute_sample_extrema(item.get_samples().as_slice());
        for mline in item.get_annotations().get_mark_lines().iter() {
            match mline.get_kind() {
                EuvChartMarkLineKind::XAxis(xv) => {
                    let line_x: f32 = item.get_x_scale().map_x(xv, plot);
                    mark_line_polylines.push(vec![
                        Point::new(line_x, plot.get_y()),
                        Point::new(line_x, plot.bottom()),
                    ]);
                }
                other => {
                    let yv_opt: Option<f32> = match other {
                        EuvChartMarkLineKind::Average => stats.map(|ext: SampleExtrema| ext.mean_y),
                        EuvChartMarkLineKind::Min => stats.map(|ext: SampleExtrema| ext.min_pt.1),
                        EuvChartMarkLineKind::Max => stats.map(|ext: SampleExtrema| ext.max_pt.1),
                        EuvChartMarkLineKind::YAxis(axis_val) => Some(axis_val),
                        EuvChartMarkLineKind::XAxis(_) => None,
                    };
                    if let Some(yv) = yv_opt {
                        let line_y: f32 = item.get_y_scale().map_y(yv, plot);
                        mark_line_polylines.push(vec![
                            Point::new(plot.get_x(), line_y),
                            Point::new(plot.right(), line_y),
                        ]);
                    }
                }
            }
        }
    }
    let obstacles: AnnotationObstacles<'_> = AnnotationObstacles {
        series_polylines: polylines_guard.as_slice(),
        mark_line_polylines: mark_line_polylines.as_slice(),
        series_symbol_rects: symbols_guard.as_slice(),
        mark_area_rects: areas_guard.as_slice(),
    };
    let target_dl: &mut DisplayList = &mut overlay_dl;
    let halo: Color = frame.get_tokens().get_palette().get_card();
    for item in queued.iter() {
        let plot: Rect = item.get_plot_rect();
        let vis_clip: Rect = item.get_visible_clip();
        if is_degenerate_bounds(plot) || is_degenerate_bounds(vis_clip) {
            continue;
        }
        let ann: &EuvChartAnnotations = item.get_annotations();
        let samples: &[(f32, f32)] = item.get_samples().as_slice();
        let series_color: Color = item.get_series_color();
        let stats: Option<SampleExtrema> = compute_sample_extrema(samples);
        target_dl.push(DrawCommand::PushClip(vis_clip));
        let pill_clip: Rect = Rect::new(
            vis_clip.get_x() + 1.0,
            vis_clip.get_y() + 1.0,
            (vis_clip.get_width() - 2.0).max(4.0),
            (plot.bottom() - vis_clip.get_y() - 2.0).max(4.0),
        );
        for mpt in ann.get_mark_points().iter() {
            let target: Option<(f32, f32)> = match mpt.get_kind() {
                EuvChartMarkPointKind::Min => stats.map(|ext: SampleExtrema| ext.min_pt),
                EuvChartMarkPointKind::Max => stats.map(|ext: SampleExtrema| ext.max_pt),
                EuvChartMarkPointKind::Average => {
                    if let Some(ext) = stats
                        && !samples.is_empty()
                    {
                        let mid_x: f32 = samples[samples.len() / 2].0;
                        Some((mid_x, ext.mean_y))
                    } else {
                        None
                    }
                }
                EuvChartMarkPointKind::Coord(cx, cy) => Some((cx, cy)),
            };
            if let Some((dx, dy)) = target {
                let col: Color = mpt.color_opt().unwrap_or(series_color);
                let pin_size: f32 = 6.5;
                let raw_x: f32 = item.get_x_scale().map_x(dx, plot);
                let raw_y: f32 = item.get_y_scale().map_y(dy, plot);
                let min_pin_y: f32 = vis_clip.get_y() + pin_size * 2.3 + 2.0;
                let anchor: Point = Point::new(
                    raw_x.clamp(
                        vis_clip.get_x() + pin_size + 1.0,
                        (vis_clip.right() - pin_size - 1.0).max(vis_clip.get_x() + pin_size + 1.0),
                    ),
                    raw_y.clamp(min_pin_y.min(plot.bottom() - 4.0), plot.bottom() - 2.0),
                );
                draw_symbol(target_dl, EuvChartSymbol::Pin, anchor, pin_size, col, halo);
                let pin_obs: Rect = Rect::new(
                    anchor.get_x() - pin_size - 1.5,
                    anchor.get_y() - pin_size * 2.3 - 1.5,
                    (pin_size + 1.5) * 2.0,
                    pin_size * 2.3 + 3.0,
                );
                let txt: String = if mpt.get_name().is_empty() {
                    format_chart_number(dy, "")
                } else {
                    format!("{} {}", mpt.get_name(), format_chart_number(dy, ""))
                };
                let pill_sz: Size = measure_pill_badge_size(txt.as_str());
                let pill_w: f32 = pill_sz.get_width();
                let pill_h: f32 = pill_sz.get_height();
                let pin_h: f32 = pin_size * 2.3;
                let x_shifts: [f32; 7] = [
                    0.0,
                    -pill_w * 0.45,
                    pill_w * 0.45,
                    -pill_w * 0.9,
                    pill_w * 0.9,
                    -pill_w * 1.35,
                    pill_w * 1.35,
                ];
                let y_offsets: [f32; 11] = [
                    -pin_h - pill_h - 5.0,
                    -pin_h - pill_h * 0.5,
                    -pin_h - pill_h - 15.0,
                    -pin_h - pill_h - 27.0,
                    -pill_h * 0.5,
                    8.0,
                    18.0,
                    30.0,
                    44.0,
                    60.0,
                    76.0,
                ];
                let mut origins: Vec<Point> = Vec::with_capacity(
                    x_shifts.len() * y_offsets.len()
                        + obstacles.get_mark_area_rects().len() * y_offsets.len() * 2
                        + 12,
                );
                origins.push(Point::new(
                    anchor.get_x() - pill_w * 0.5,
                    anchor.get_y() - pin_h - pill_h - 5.0,
                ));
                origins.push(Point::new(
                    anchor.get_x() - pill_w * 0.5,
                    anchor.get_y() - pin_h - pill_h - 10.0,
                ));
                origins.push(Point::new(
                    anchor.get_x() - pill_w * 0.5,
                    anchor.get_y() - pin_h - pill_h - 16.0,
                ));
                origins.push(Point::new(
                    anchor.get_x() - pill_w * 0.5 - pill_w * 0.45,
                    anchor.get_y() - pin_h - pill_h - 5.0,
                ));
                origins.push(Point::new(
                    anchor.get_x() - pill_w * 0.5 + pill_w * 0.45,
                    anchor.get_y() - pin_h - pill_h - 5.0,
                ));
                origins.push(Point::new(
                    anchor.get_x() - pin_size - 6.0 - pill_w,
                    anchor.get_y() - pin_h - pill_h * 0.5,
                ));
                origins.push(Point::new(
                    anchor.get_x() + pin_size + 6.0,
                    anchor.get_y() - pin_h - pill_h * 0.5,
                ));
                origins.push(Point::new(
                    anchor.get_x() - pin_size - 6.0 - pill_w,
                    anchor.get_y() - pill_h * 0.5,
                ));
                origins.push(Point::new(
                    anchor.get_x() + pin_size + 6.0,
                    anchor.get_y() - pill_h * 0.5,
                ));
                for &y_off in y_offsets.iter() {
                    for &x_shift in x_shifts.iter() {
                        origins.push(Point::new(
                            anchor.get_x() - pill_w * 0.5 + x_shift,
                            anchor.get_y() + y_off,
                        ));
                    }
                    origins.push(Point::new(
                        pill_clip.right() - pill_w,
                        anchor.get_y() + y_off,
                    ));
                    for &area_rect in obstacles.get_mark_area_rects().iter() {
                        origins.push(Point::new(area_rect.right() + 5.5, anchor.get_y() + y_off));
                        origins.push(Point::new(
                            area_rect.get_x() - pill_w - 5.5,
                            anchor.get_y() + y_off,
                        ));
                    }
                }
                if let Some(pill_rect) = place_annotation_pill_avoiding_curves(
                    frame,
                    origins.as_slice(),
                    pill_sz,
                    pill_clip,
                    obstacles,
                    Some(pin_obs),
                ) {
                    draw_pill_badge_in_rect(target_dl, pill_rect, txt.as_str(), col);
                }
            }
        }
        for mline in ann.get_mark_lines().iter() {
            let col: Color = mline.color_opt().unwrap_or(series_color);
            match mline.get_kind() {
                EuvChartMarkLineKind::XAxis(xv) => {
                    let line_x: f32 = item.get_x_scale().map_x(xv, plot);
                    if mline.get_dashed() {
                        draw_dashed_line(
                            target_dl,
                            Point::new(line_x, plot.get_y()),
                            Point::new(line_x, plot.get_y() + plot.get_height()),
                            col,
                            1.4,
                            DRAW_DASH_LEN,
                            DRAW_GAP_LEN,
                        );
                    } else {
                        target_dl.push(DrawCommand::Line {
                            from: Point::new(line_x, plot.get_y()),
                            to: Point::new(line_x, plot.get_y() + plot.get_height()),
                            color: col,
                            width: 1.4,
                        });
                    }
                    let txt: String = if mline.get_name().is_empty() {
                        format_chart_number(xv, "")
                    } else {
                        mline.get_name().clone()
                    };
                    let pill_sz: Size = measure_pill_badge_size(txt.as_str());
                    let pill_w: f32 = pill_sz.get_width();
                    let pill_h: f32 = pill_sz.get_height();
                    let origins: [Point; 6] = [
                        Point::new(line_x + 5.5, plot.get_y() + 4.0),
                        Point::new(line_x - pill_w - 5.5, plot.get_y() + 4.0),
                        Point::new(line_x + 5.5, plot.get_y() + 22.0),
                        Point::new(line_x - pill_w - 5.5, plot.get_y() + 22.0),
                        Point::new(line_x + 5.5, plot.bottom() - pill_h - 6.0),
                        Point::new(line_x - pill_w - 5.5, plot.bottom() - pill_h - 6.0),
                    ];
                    if let Some(pill_rect) = place_annotation_pill_avoiding_curves(
                        frame, &origins, pill_sz, pill_clip, obstacles, None,
                    ) {
                        draw_pill_badge_in_rect(target_dl, pill_rect, txt.as_str(), col);
                    }
                }
                other => {
                    let yv_opt: Option<f32> = match other {
                        EuvChartMarkLineKind::Average => stats.map(|ext: SampleExtrema| ext.mean_y),
                        EuvChartMarkLineKind::Min => stats.map(|ext: SampleExtrema| ext.min_pt.1),
                        EuvChartMarkLineKind::Max => stats.map(|ext: SampleExtrema| ext.max_pt.1),
                        EuvChartMarkLineKind::YAxis(axis_val) => Some(axis_val),
                        EuvChartMarkLineKind::XAxis(_) => None,
                    };
                    if let Some(yv) = yv_opt {
                        let line_y: f32 = item.get_y_scale().map_y(yv, plot);
                        if mline.get_dashed() {
                            draw_dashed_line(
                                target_dl,
                                Point::new(plot.get_x(), line_y),
                                Point::new(plot.get_x() + plot.get_width(), line_y),
                                col,
                                1.4,
                                DRAW_DASH_LEN,
                                DRAW_GAP_LEN,
                            );
                        } else {
                            target_dl.push(DrawCommand::Line {
                                from: Point::new(plot.get_x(), line_y),
                                to: Point::new(plot.get_x() + plot.get_width(), line_y),
                                color: col,
                                width: 1.4,
                            });
                        }
                        let txt: String = if mline.get_name().is_empty() {
                            format!("{}: {}", CARTESIAN_MARK_AVG, format_chart_number(yv, ""))
                        } else {
                            format!("{}: {}", mline.get_name(), format_chart_number(yv, ""))
                        };
                        let pill_sz: Size = measure_pill_badge_size(txt.as_str());
                        let free_w: f32 =
                            (vis_clip.get_width() - pill_sz.get_width() - 8.0).max(0.0);
                        let lx_edge: f32 = vis_clip.get_x() + 4.0;
                        let above_y: f32 = line_y - pill_sz.get_height() - 5.0;
                        let below_y: f32 = line_y + 5.5;
                        let x_fracs: [f32; 13] = [
                            1.0, 0.0, 0.92, 0.08, 0.84, 0.16, 0.76, 0.24, 0.68, 0.32, 0.60, 0.40,
                            0.50,
                        ];
                        let y_bands: [f32; 6] = [
                            above_y,
                            below_y,
                            above_y - 9.0,
                            below_y + 9.0,
                            above_y - 19.0,
                            below_y + 19.0,
                        ];
                        let mut origins: Vec<Point> =
                            Vec::with_capacity(x_fracs.len() * y_bands.len());
                        for &band_y in y_bands.iter() {
                            for &x_frac in x_fracs.iter() {
                                origins.push(Point::new(lx_edge + free_w * x_frac, band_y));
                            }
                        }
                        if let Some(pill_rect) = place_annotation_pill_avoiding_curves(
                            frame,
                            origins.as_slice(),
                            pill_sz,
                            pill_clip,
                            obstacles,
                            None,
                        ) {
                            draw_pill_badge_in_rect(target_dl, pill_rect, txt.as_str(), col);
                        }
                    }
                }
            }
        }
        let area_obstacles: AnnotationObstacles<'_> = AnnotationObstacles {
            series_polylines: polylines_guard.as_slice(),
            mark_line_polylines: mark_line_polylines.as_slice(),
            series_symbol_rects: symbols_guard.as_slice(),
            mark_area_rects: &[],
        };
        for (lbl_rect, lbl_text, tint) in item.get_area_labels().iter() {
            let Some(fitted) = fit_chart_text_to_width(
                lbl_text.as_str(),
                lbl_rect.get_width(),
                9.5,
                FontWeight::SemiBold,
            ) else {
                continue;
            };
            let sz: Size = measure_chart_text_size(fitted.as_str(), 9.5, FontWeight::SemiBold);
            let avail_w: f32 = (lbl_rect.get_width() - sz.get_width()).max(0.0);
            let avail_h: f32 = (lbl_rect.get_height() - sz.get_height()).max(0.0);
            let x_fracs: [f32; 5] = [0.5, 0.15, 0.85, 0.0, 1.0];
            let y_fracs: [f32; 11] = [
                0.0, 0.08, 0.18, 0.30, 0.42, 0.55, 0.68, 0.80, 0.90, 1.0, 0.24,
            ];
            let mut area_origins: Vec<Point> = Vec::with_capacity(x_fracs.len() * y_fracs.len());
            for &y_frac in y_fracs.iter() {
                for &x_frac in x_fracs.iter() {
                    area_origins.push(Point::new(
                        lbl_rect.get_x() + avail_w * x_frac,
                        lbl_rect.get_y() + avail_h * y_frac,
                    ));
                }
            }
            let clip_left: f32 = lbl_rect.get_x().max(vis_clip.get_x() + 1.0);
            let clip_top: f32 = lbl_rect.get_y().max(vis_clip.get_y() + 1.0);
            let clip_right: f32 = lbl_rect.right().min(vis_clip.right() - 1.0);
            let clip_bottom: f32 = lbl_rect.bottom().min(plot.bottom() - 2.0);
            let area_clip: Rect = if clip_right - clip_left >= sz.get_width()
                && clip_bottom - clip_top >= sz.get_height()
            {
                Rect::new(
                    clip_left,
                    clip_top,
                    clip_right - clip_left,
                    clip_bottom - clip_top,
                )
            } else {
                pill_clip
            };
            if let Some(claimed) = place_annotation_pill_avoiding_curves(
                frame,
                area_origins.as_slice(),
                sz,
                area_clip,
                area_obstacles,
                None,
            ) {
                draw_label(
                    target_dl,
                    claimed,
                    fitted,
                    9.5,
                    FontWeight::SemiBold,
                    TextAlign::Center,
                    *tint,
                );
            }
        }
        target_dl.push(DrawCommand::PopClip);
    }
}

/// Computes `(min_xy, max_xy, mean_y)` across a slice of Cartesian sample points.
///
/// # Arguments
///
/// - `&[(f32, f32)]` - Sample points.
///
/// # Returns
///
/// - `Option<SampleExtrema>` - Extrema and arithmetic mean when non-empty.
#[must_use]
fn compute_sample_extrema(samples: &[(f32, f32)]) -> Option<SampleExtrema> {
    let first: (f32, f32) = *samples.first()?;
    let mut min_pt: (f32, f32) = first;
    let mut max_pt: (f32, f32) = first;
    let mut sum_y: f32 = 0.0;
    for &(pos_x, pos_y) in samples.iter() {
        if pos_y < min_pt.1 {
            min_pt = (pos_x, pos_y);
        }
        if pos_y > max_pt.1 {
            max_pt = (pos_x, pos_y);
        }
        sum_y += pos_y;
    }
    Some(SampleExtrema {
        min_pt,
        max_pt,
        mean_y: sum_y / (samples.len() as f32),
    })
}
