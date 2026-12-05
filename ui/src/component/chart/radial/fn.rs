use super::*;

/// Emits one vertically relaxed column (`Left` or `Right`) of non-crossing pie callouts and leader lines.
///
/// # Arguments
///
/// - `&mut DisplayList` - Target draw command buffer.
/// - `Rect` - Active plot rectangle.
/// - `(Point, f32)` - Tuple `(pie_center, pie_clearance_radius)`.
/// - `(bool, f32, f32)` - Tuple `(is_right_side, elbow_len, tail_len)`.
/// - `bool` - Whether bent leader lines are drawn.
/// - `(Color, Color)` - Tuple `(label_color, line_color)`.
/// - `(&ChartDrawFrame<'_>, &mut Vec<PieCalloutCandidate>)` - Frame collision registry and mutable candidate column.
fn render_pie_callout_column(
    display_list: &mut DisplayList,
    plot: Rect,
    pie_geom: (Point, f32),
    side_cfg: (bool, f32, f32),
    show_leader: bool,
    colors: (Color, Color),
    ctx_items: (&ChartDrawFrame<'_>, &mut Vec<PieCalloutCandidate>),
) {
    let (center, pie_clear_r): (Point, f32) = pie_geom;
    let (is_right, elbow_len, tail_len): (bool, f32, f32) = side_cfg;
    let (label_col, line_col): (Color, Color) = colors;
    let (frame, items): (&ChartDrawFrame<'_>, &mut Vec<PieCalloutCandidate>) = ctx_items;
    if items.is_empty() {
        return;
    }
    let row_h: f32 = items[0].box_h;
    let row_gap: f32 = 3.0;
    let max_fit: usize = (((plot.get_height() - 4.0) / (row_h + row_gap)).floor() as usize).max(1);
    if items.len() > max_fit {
        items.sort_by(
            |a_item: &PieCalloutCandidate, b_item: &PieCalloutCandidate| {
                b_item
                    .pct
                    .partial_cmp(&a_item.pct)
                    .unwrap_or(Ordering::Equal)
            },
        );
        items.truncate(max_fit);
    }
    items.sort_by(
        |a_item: &PieCalloutCandidate, b_item: &PieCalloutCandidate| {
            a_item
                .natural_y
                .partial_cmp(&b_item.natural_y)
                .unwrap_or(Ordering::Equal)
                .then_with(|| {
                    if is_right {
                        a_item
                            .mid_rad
                            .partial_cmp(&b_item.mid_rad)
                            .unwrap_or(Ordering::Equal)
                    } else {
                        b_item
                            .mid_rad
                            .partial_cmp(&a_item.mid_rad)
                            .unwrap_or(Ordering::Equal)
                    }
                })
        },
    );
    let mut slots: Vec<(f32, f32)> = items
        .iter()
        .map(|cand: &PieCalloutCandidate| (cand.natural_y - cand.box_h * 0.5, cand.box_h))
        .collect();
    relax_vertical_column(
        slots.as_mut_slice(),
        plot.get_y() + 2.0,
        plot.bottom() - 2.0,
        row_gap,
    );
    let align: TextAlign = if is_right {
        TextAlign::Left
    } else {
        TextAlign::Right
    };
    for (idx, cand) in items.iter().enumerate() {
        let top_y: f32 = slots[idx].0;
        let mid_y: f32 = top_y + cand.box_h * 0.5;
        let dy: f32 = mid_y - center.get_y();
        let circle_dx: f32 = if dy.abs() < pie_clear_r {
            (pie_clear_r * pie_clear_r - dy * dy).max(0.0).sqrt()
        } else {
            0.0
        };
        let (elbow_x, tail_x, lbl_x, avail_w): (f32, f32, f32, f32) = if is_right {
            let min_clear_x: f32 = center.get_x() + circle_dx + 3.0;
            let ex: f32 = (cand.rim.get_x() + elbow_len * cand.mid_rad.cos().abs())
                .max(min_clear_x)
                .min((plot.right() - cand.box_w - 6.0).max(min_clear_x));
            let tx: f32 = (ex + tail_len).min((plot.right() - cand.box_w - 3.0).max(ex));
            let lx: f32 = tx + 3.0;
            let aw: f32 = (plot.right() - lx).max(0.0);
            (ex, tx, lx, aw)
        } else {
            let max_clear_x: f32 = center.get_x() - circle_dx - 3.0;
            let ex: f32 = (cand.rim.get_x() - elbow_len * cand.mid_rad.cos().abs())
                .min(max_clear_x)
                .max((plot.get_x() + cand.box_w + 6.0).min(max_clear_x));
            let tx: f32 = (ex - tail_len).max((plot.get_x() + cand.box_w + 3.0).min(ex));
            let aw: f32 = (tx - 3.0 - plot.get_x()).max(0.0);
            let lx: f32 = (tx - 3.0 - cand.box_w.min(aw)).max(plot.get_x());
            (ex, tx, lx, aw)
        };
        let Some(fitted) =
            fit_chart_text_to_width(cand.text.as_str(), avail_w, 9.5, FontWeight::Medium)
        else {
            continue;
        };
        let actual_w: f32 = measure_chart_text_size(fitted.as_str(), 9.5, FontWeight::Medium)
            .get_width()
            .min(avail_w);
        let final_x: f32 = if is_right {
            lbl_x
        } else {
            (tail_x - 3.0 - actual_w).max(plot.get_x())
        };
        let lbl_rect: Rect = Rect::new(final_x, top_y, actual_w, cand.box_h);
        if !frame.try_claim_label(lbl_rect, plot, 1.5) {
            continue;
        }
        if show_leader {
            let elbow: Point = Point::new(elbow_x, mid_y);
            let tail: Point = Point::new(tail_x, mid_y);
            display_list.push(DrawCommand::Line {
                from: cand.rim,
                to: elbow,
                color: line_col.multiply_alpha(0.7),
                width: 1.0,
            });
            if (tail.get_x() - elbow.get_x()).abs() > 0.5 {
                display_list.push(DrawCommand::Line {
                    from: elbow,
                    to: tail,
                    color: line_col.multiply_alpha(0.7),
                    width: 1.0,
                });
            }
        }
        draw_label(
            display_list,
            lbl_rect,
            fitted,
            9.5,
            FontWeight::Medium,
            align,
            label_col,
        );
    }
}

/// Renders a `Pie`, Donut, or Nightingale Rose series with dynamically sized radius, collision-relaxed exterior label columns, non-crossing leader lines, and clicked slice pop-out.
///
/// # Arguments
///
/// - `&mut DisplayList` - Target draw command buffer.
/// - `Rect` - Active plot rectangle.
/// - `SeriesMeta<'_>` - Series index, name, and color.
/// - `&EuvChartPieSeries` - Pie series configuration.
/// - `&ChartDrawFrame<'_>` - Active chart frame context.
/// - `&mut Vec<EuvChartDatumHit>` - Hit-test output list.
pub(crate) fn render_pie_series(
    display_list: &mut DisplayList,
    plot: Rect,
    meta: SeriesMeta<'_>,
    pie: &EuvChartPieSeries,
    frame: &ChartDrawFrame<'_>,
    hits: &mut Vec<EuvChartDatumHit>,
) {
    let slices: &[EuvChartPieSlice] = pie.get_slices().as_slice();
    if slices.is_empty() {
        return;
    }
    let total: f32 = slices
        .iter()
        .map(|source_val: &EuvChartPieSlice| source_val.get_value().max(0.0))
        .sum();
    if total <= 1e-6 {
        return;
    }
    let max_val: f32 = slices
        .iter()
        .map(|scale_val: &EuvChartPieSlice| scale_val.get_value().max(0.0))
        .fold(1e-6_f32, f32::max);
    let min_dim: f32 = plot.get_width().min(plot.get_height()).max(40.0);
    let max_pop: f32 = pie.get_selected_offset().max(0.0);
    let compact: bool = plot.get_width() < 360.0;
    let elbow_len: f32 = if compact {
        7.0
    } else {
        RADIAL_PIE_LEADER_ELBOW
    };
    let tail_len: f32 = if compact { 7.0 } else { RADIAL_PIE_LEADER_TAIL };
    let count_f: f32 = slices.len() as f32;
    let mut slice_angles: Vec<(f32, f32, f32, f32)> = Vec::with_capacity(slices.len());
    let mut probe_rad: f32 = -pie.get_start_angle_deg().to_radians();
    let pad_rad: f32 = pie.get_pad_angle_deg().to_radians() * 0.5;
    let mut left_max_w: f32 = 0.0;
    let mut right_max_w: f32 = 0.0;
    let min_pie_r: f32 = (min_dim * 0.23).clamp(22.0, 56.0);
    let side_cap_w: f32 =
        ((plot.get_width() - min_pie_r * 2.0 - (max_pop + elbow_len + tail_len + 6.0) * 2.0) * 0.5)
            .clamp(34.0, (plot.get_width() * 0.30).max(34.0));
    for sl in slices.iter() {
        let item_val: f32 = sl.get_value().max(0.0);
        let pct: f32 = (item_val / total) * 100.0;
        let sweep: f32 = match pie.get_rose_type() {
            EuvChartRoseType::Area => TAU / count_f,
            EuvChartRoseType::None | EuvChartRoseType::Radius => (item_val / total) * TAU,
        };
        let a0: f32 = probe_rad + pad_rad.min(sweep * 0.2);
        let a1: f32 = probe_rad + sweep - pad_rad.min(sweep * 0.2);
        let mid: f32 = probe_rad + sweep * 0.5;
        probe_rad += sweep;
        slice_angles.push((a0, a1, mid, pct));
        if pie.get_show_labels() && pct >= 1.5 {
            let lbl_text: String = format!("{} {:.0}%", sl.get_name(), pct);
            let w: f32 = measure_chart_text_size(lbl_text.as_str(), 9.5, FontWeight::Medium)
                .get_width()
                .min(side_cap_w);
            if mid.cos() >= 0.0 {
                right_max_w = right_max_w.max(w);
            } else {
                left_max_w = left_max_w.max(w);
            }
        }
    }
    let left_reserve: f32 = if left_max_w > 0.5 {
        max_pop + elbow_len + tail_len + 5.0 + left_max_w
    } else {
        max_pop + 4.0
    };
    let right_reserve: f32 = if right_max_w > 0.5 {
        max_pop + elbow_len + tail_len + 5.0 + right_max_w
    } else {
        max_pop + 4.0
    };
    let avail_x: f32 = (plot.get_width() - left_reserve - right_reserve).max(32.0);
    let balanced_cx: f32 = plot.get_x() + left_reserve + avail_x * 0.5;
    let raw_cx: f32 = plot.get_x() + plot.get_width() * pie.get_center_x_ratio();
    let cx: f32 = if (pie.get_center_x_ratio() - 0.5).abs() < 0.02 {
        balanced_cx
    } else {
        raw_cx.clamp(
            plot.get_x() + left_reserve + 16.0,
            (plot.right() - right_reserve - 16.0).max(plot.get_x() + left_reserve + 16.0),
        )
    };
    let cy: f32 = plot.get_y() + plot.get_height() * pie.get_center_y_ratio();
    let vert_clear: f32 = if pie.get_show_labels() {
        max_pop + elbow_len + 8.0
    } else {
        max_pop + 4.0
    };
    let max_rx: f32 = (cx - plot.get_x() - left_reserve)
        .min(plot.right() - cx - right_reserve)
        .max(16.0);
    let max_ry: f32 = (cy - plot.get_y() - vert_clear)
        .min(plot.bottom() - cy - vert_clear)
        .max(16.0);
    let outer_r: f32 = (min_dim * 0.5 * pie.get_outer_radius_ratio().clamp(0.25, 0.92))
        .min(max_rx)
        .min(max_ry)
        .max(16.0);
    let inner_r: f32 = outer_r * pie.get_inner_radius_ratio().clamp(0.0, 0.85);
    let center: Point = Point::new(cx, cy);
    let has_popped: bool =
        slices
            .iter()
            .enumerate()
            .any(|(item_index, sl): (usize, &EuvChartPieSlice)| {
                sl.get_selected() || *frame.try_get_selected_pie_slice() == Some(item_index)
            });
    let label_col: Color = frame.get_tokens().get_palette().get_foreground();
    let line_col: Color = frame.get_tokens().get_palette().get_muted_foreground();
    let card_bg: Color = frame.get_tokens().get_palette().get_card();
    let pal_len: usize = frame.get_palette().len().max(1);
    let mut right_callouts: Vec<PieCalloutCandidate> = Vec::new();
    let mut left_callouts: Vec<PieCalloutCandidate> = Vec::new();
    for (idx, sl) in slices.iter().enumerate() {
        let (a0, a1, mid, pct): (f32, f32, f32, f32) = slice_angles[idx];
        let item_val: f32 = sl.get_value().max(0.0);
        let slice_outer_r: f32 = match pie.get_rose_type() {
            EuvChartRoseType::None => outer_r,
            EuvChartRoseType::Radius | EuvChartRoseType::Area => {
                let ratio: f32 = (item_val / max_val).sqrt().clamp(0.25, 1.0);
                inner_r + (outer_r - inner_r) * ratio
            }
        };
        let is_popped: bool = sl.get_selected() || *frame.try_get_selected_pie_slice() == Some(idx);
        let pop: f32 = if is_popped {
            pie.get_selected_offset()
        } else {
            0.0
        };
        let point_coords: Point = Point::new(cx + pop * mid.cos(), cy + pop * mid.sin());
        let col: Color = sl.color_opt().unwrap_or(frame.get_palette()[idx % pal_len]);
        let draw_r0: f32 = if is_popped { inner_r } else { 0.0 };
        draw_annular_sector(
            display_list,
            point_coords,
            draw_r0,
            slice_outer_r,
            a0,
            a1,
            col,
        );
        let mid_r: f32 = (inner_r + slice_outer_r) * 0.5;
        let anchor: Point = Point::new(
            point_coords.get_x() + mid_r * mid.cos(),
            point_coords.get_y() + mid_r * mid.sin(),
        );
        hits.push(EuvChartDatumHit::point_hit(
            (meta.get_index(), meta.get_name().to_string(), idx),
            (
                sl.get_name().clone(),
                item_val,
                format!("{} ({:.1}%)", format_chart_number(item_val, ""), pct),
            ),
            col,
            anchor,
            ((slice_outer_r - inner_r) * 0.55).max(12.0),
        ));
        if pie.get_show_labels() && pct >= 1.5 {
            let rim: Point = Point::new(
                point_coords.get_x() + slice_outer_r * mid.cos(),
                point_coords.get_y() + slice_outer_r * mid.sin(),
            );
            let natural_y: f32 = point_coords.get_y() + (slice_outer_r + elbow_len) * mid.sin();
            let raw_text: String = format!("{} {:.0}%", sl.get_name(), pct);
            if let Some(fitted) =
                fit_chart_text_to_width(raw_text.as_str(), side_cap_w, 9.5, FontWeight::Medium)
            {
                let sz: Size = measure_chart_text_size(fitted.as_str(), 9.5, FontWeight::Medium);
                let cand: PieCalloutCandidate = PieCalloutCandidate {
                    pct,
                    mid_rad: mid,
                    rim,
                    natural_y,
                    text: fitted,
                    box_w: sz.get_width().min(side_cap_w),
                    box_h: sz.get_height(),
                };
                if mid.cos() >= 0.0 {
                    right_callouts.push(cand);
                } else {
                    left_callouts.push(cand);
                }
            }
        }
    }
    if inner_r >= 1.5 {
        let hole_r: f32 = if has_popped {
            (inner_r - 0.5).max(1.0)
        } else {
            inner_r
        };
        draw_exact_circle(display_list, center, hole_r, card_bg, Border::default());
    }
    let pie_clear_r: f32 = outer_r + max_pop + 2.0;
    render_pie_callout_column(
        display_list,
        plot,
        (center, pie_clear_r),
        (true, elbow_len, tail_len),
        pie.get_show_leader_lines(),
        (label_col, line_col),
        (frame, &mut right_callouts),
    );
    render_pie_callout_column(
        display_list,
        plot,
        (center, pie_clear_r),
        (false, elbow_len, tail_len),
        pie.get_show_leader_lines(),
        (label_col, line_col),
        (frame, &mut left_callouts),
    );
}

/// Solves the exact maximum safe radial polygon/circle radius and center `(cx, cy, radius)` so every spoke label sits strictly outside `radius + clearance` and strictly inside `plot`.
///
/// # Arguments
///
/// - `Rect` - Available plot rectangle.
/// - `&[(f32, f32, f32)]` - Spoke descriptors `(angle_rad, measured_label_w, measured_label_h)`.
/// - `f32` - Desired maximum radius before label containment clamping.
/// - `f32` - Required radial clearance in logical pixels between outer ring and labels (`>= 6.0`).
///
/// # Returns
///
/// - `(f32, f32, f32)` - Solved `(center_x, center_y, safe_radius)`.
#[must_use]
fn solve_radial_labels_fit(
    plot: Rect,
    spokes: &[(f32, f32, f32)],
    desired_r: f32,
    clearance: f32,
) -> (f32, f32, f32) {
    let margin: f32 = 2.0;
    let mut max_left_w: f32 = 0.0;
    let mut max_right_w: f32 = 0.0;
    let mut max_top_h: f32 = 0.0;
    let mut max_bot_h: f32 = 0.0;
    for &(ang, lw, lh) in spokes.iter() {
        let ux: f32 = ang.cos();
        let uy: f32 = ang.sin();
        if ux > 0.25 {
            max_right_w = max_right_w.max(lw);
        } else if ux < -0.25 {
            max_left_w = max_left_w.max(lw);
        } else {
            max_left_w = max_left_w.max(lw * 0.5);
            max_right_w = max_right_w.max(lw * 0.5);
        }
        if uy < -0.25 {
            max_top_h = max_top_h.max(lh);
        } else if uy > 0.25 {
            max_bot_h = max_bot_h.max(lh);
        }
    }
    let cx: f32 = plot.get_x()
        + ((plot.get_width() + max_left_w - max_right_w) * 0.5)
            .clamp(plot.get_width() * 0.30, plot.get_width() * 0.70);
    let cy: f32 = plot.get_y()
        + ((plot.get_height() + max_top_h - max_bot_h) * 0.5)
            .clamp(plot.get_height() * 0.35, plot.get_height() * 0.65);
    let mut safe_r: f32 = desired_r
        .min(cx - plot.get_x() - margin)
        .min(plot.right() - cx - margin)
        .min(cy - plot.get_y() - margin)
        .min(plot.bottom() - cy - margin);
    for &(ang, lw, lh) in spokes.iter() {
        let ux: f32 = ang.cos();
        let uy: f32 = ang.sin();
        if ux > 0.25 {
            let bound: f32 = (plot.right() - margin - cx - lw) / ux - clearance;
            safe_r = safe_r.min(bound);
        } else if ux < -0.25 {
            let bound: f32 = (cx - (plot.get_x() + margin) - lw) / (-ux) - clearance;
            safe_r = safe_r.min(bound);
        } else {
            let rx_lim: f32 =
                (plot.right() - margin - cx - lw * 0.5).min(cx - plot.get_x() - margin - lw * 0.5);
            if ux.abs() > 1e-3 {
                safe_r = safe_r.min(rx_lim / ux.abs() - clearance);
            }
        }
        if uy < -0.25 {
            let bound: f32 = (cy - (plot.get_y() + margin) - lh) / (-uy) - clearance;
            safe_r = safe_r.min(bound);
        } else if uy > 0.25 {
            let bound: f32 = (plot.bottom() - margin - cy - lh) / uy - clearance;
            safe_r = safe_r.min(bound);
        } else {
            let ry_lim: f32 =
                (plot.bottom() - margin - cy - lh * 0.5).min(cy - plot.get_y() - margin - lh * 0.5);
            if uy.abs() > 1e-3 {
                safe_r = safe_r.min(ry_lim / uy.abs() - clearance);
            }
        }
    }
    (cx, cy, safe_r.max(16.0))
}

/// Computes the exact non-overlapping label bounding rectangle and alignment for one radial spoke outside `radius + clearance`.
///
/// # Arguments
///
/// - `Point` - Radial center `(cx, cy)`.
/// - `f32` - Outer ring radius in logical pixels.
/// - `f32` - Radial clearance gap outside the ring (`>= 6.0`).
/// - `f32` - Spoke angle in radians.
/// - `Size` - Measured label dimensions.
/// - `Rect` - Enclosing plot rectangle for final safety clamping.
///
/// # Returns
///
/// - `(Rect, TextAlign)` - Resolved label rectangle and alignment.
#[must_use]
fn place_radial_spoke_label(
    center: Point,
    radius: f32,
    clearance: f32,
    ang: f32,
    sz: Size,
    plot: Rect,
) -> (Rect, TextAlign) {
    let ux: f32 = ang.cos();
    let uy: f32 = ang.sin();
    let anchor_x: f32 = center.get_x() + (radius + clearance) * ux;
    let anchor_y: f32 = center.get_y() + (radius + clearance) * uy;
    let (raw_x, align): (f32, TextAlign) = if ux > 0.25 {
        (anchor_x, TextAlign::Left)
    } else if ux < -0.25 {
        (anchor_x - sz.get_width(), TextAlign::Right)
    } else {
        (anchor_x - sz.get_width() * 0.5, TextAlign::Center)
    };
    let raw_y: f32 = if uy < -0.25 {
        anchor_y - sz.get_height()
    } else if uy > 0.25 {
        anchor_y
    } else {
        anchor_y - sz.get_height() * 0.5
    };
    let clamped_x: f32 = raw_x.clamp(
        plot.get_x() + 1.0,
        (plot.right() - sz.get_width() - 1.0).max(plot.get_x() + 1.0),
    );
    let clamped_y: f32 = raw_y.clamp(
        plot.get_y() + 1.0,
        (plot.bottom() - sz.get_height() - 1.0).max(plot.get_y() + 1.0),
    );
    (
        Rect::new(clamped_x, clamped_y, sz.get_width(), sz.get_height()),
        align,
    )
}

/// Renders a multivariate `Radar` web (polygon or circular rings) and all visible `Radar` series polygons.
///
/// # Arguments
///
/// - `&mut DisplayList` - Target draw command buffer.
/// - `Rect` - Active plot rectangle.
/// - `&EuvChartRadar` - Radar coordinate configuration.
/// - `&[EuvChartSeries]` - All chart series.
/// - `&[bool]` - Visibility flags aligned with `series`.
/// - `&ChartDrawFrame<'_>` - Active chart frame context.
/// - `&mut Vec<EuvChartDatumHit>` - Hit-test output list.
pub(crate) fn render_radar_system(
    display_list: &mut DisplayList,
    plot: Rect,
    radar: &EuvChartRadar,
    series: &[EuvChartSeries],
    visible: &[bool],
    frame: &ChartDrawFrame<'_>,
    hits: &mut Vec<EuvChartDatumHit>,
) {
    let inds: &[EuvChartRadarIndicator] = radar.get_indicators().as_slice();
    if inds.len() < 3 {
        return;
    }
    let palette: ThemePalette = frame.get_tokens().get_palette();
    let web_col: Color = palette.get_border();
    let label_col: Color = palette.get_muted_foreground();
    let halo: Color = palette.get_card();
    let item_count: usize = inds.len();
    let max_lbl_w: f32 = (plot.get_width() * 0.34).clamp(40.0, 128.0);
    let clearance: f32 = 8.0;
    let mut fitted_labels: Vec<(f32, String, Size)> = Vec::with_capacity(item_count);
    let mut spoke_specs: Vec<(f32, f32, f32)> = Vec::with_capacity(item_count);
    for (idx, ind) in inds.iter().enumerate() {
        let ang: f32 = -FRAC_PI_2 + TAU * ((idx as f32) / (item_count as f32));
        let fitted: String =
            fit_chart_text_to_width(ind.get_name().as_str(), max_lbl_w, 9.5, FontWeight::Medium)
                .unwrap_or_default();
        let sz: Size = measure_chart_text_size(fitted.as_str(), 9.5, FontWeight::Medium);
        spoke_specs.push((ang, sz.get_width(), sz.get_height()));
        fitted_labels.push((ang, fitted, sz));
    }
    let desired_r: f32 =
        plot.get_width().min(plot.get_height()) * 0.5 * radar.get_radius_ratio().clamp(0.3, 0.85);
    let (cx, cy, radius): (f32, f32, f32) =
        solve_radial_labels_fit(plot, &spoke_specs, desired_r, clearance);
    let rings: usize = radar.get_split_number().max(2);
    for r_i in 1..=rings {
        let rr: f32 = radius * ((r_i as f32) / (rings as f32));
        if radar.get_shape() == EuvChartRadarShape::Circle {
            draw_exact_circle(
                display_list,
                Point::new(cx, cy),
                rr,
                COLOR_TRANSPARENT,
                Border::new(1.0, web_col.multiply_alpha(0.65)),
            );
        } else {
            let mut ring_pts: Vec<Point> = Vec::with_capacity(item_count);
            for entry_index in 0..item_count {
                let ang: f32 = -FRAC_PI_2 + TAU * ((entry_index as f32) / (item_count as f32));
                ring_pts.push(Point::new(cx + rr * ang.cos(), cy + rr * ang.sin()));
            }
            draw_polygon_stroke(display_list, &ring_pts, web_col.multiply_alpha(0.65), 1.0);
        }
    }
    for (axis_index, _ind) in inds.iter().enumerate() {
        let ang: f32 = -FRAC_PI_2 + TAU * ((axis_index as f32) / (item_count as f32));
        let tip: Point = Point::new(cx + radius * ang.cos(), cy + radius * ang.sin());
        display_list.push(DrawCommand::Line {
            from: Point::new(cx, cy),
            to: tip,
            color: web_col.multiply_alpha(0.55),
            width: 1.0,
        });
    }
    let pal_len: usize = frame.get_palette().len().max(1);
    let mut item_color_cursor: usize = 0;
    for (s_i, source_val) in series.iter().enumerate() {
        if !visible.get(s_i).copied().unwrap_or(true) {
            continue;
        }
        let EuvChartSeriesData::Radar(rs) = source_val.get_data() else {
            continue;
        };
        for item in rs.get_items().iter() {
            let col: Color = item
                .color_opt()
                .or_else(|| source_val.color_opt())
                .unwrap_or(frame.get_palette()[item_color_cursor % pal_len]);
            item_color_cursor += 1;
            let mut poly: Vec<Point> = Vec::with_capacity(item_count);
            for (key_val, ind) in inds.iter().enumerate() {
                let raw_v: f32 = item
                    .get_values()
                    .get(key_val)
                    .copied()
                    .unwrap_or(ind.get_min());
                let span: f32 = (ind.get_max() - ind.get_min()).max(1e-5);
                let frac: f32 = ((raw_v - ind.get_min()) / span).clamp(0.0, 1.0);
                let ang: f32 = -FRAC_PI_2 + TAU * ((key_val as f32) / (item_count as f32));
                let point_coords: Point = Point::new(
                    cx + radius * frac * ang.cos(),
                    cy + radius * frac * ang.sin(),
                );
                poly.push(point_coords);
                hits.push(EuvChartDatumHit::point_hit(
                    (s_i, item.get_name().clone(), key_val),
                    (
                        ind.get_name().clone(),
                        raw_v,
                        format_chart_number(raw_v, ""),
                    ),
                    col,
                    point_coords,
                    10.0,
                ));
            }
            if rs.get_area_opacity() > 0.01 {
                draw_polygon_fill(
                    display_list,
                    &poly,
                    col.multiply_alpha(rs.get_area_opacity()),
                );
            }
            draw_polygon_stroke(display_list, &poly, col, rs.get_line_width().max(1.2));
            if rs.get_show_vertices() {
                for &vpt in poly.iter() {
                    draw_symbol(display_list, EuvChartSymbol::Circle, vpt, 3.2, col, halo);
                }
            }
        }
    }
    let center: Point = Point::new(cx, cy);
    for (ang, fitted, sz) in fitted_labels.into_iter() {
        if fitted.is_empty() {
            continue;
        }
        let (lbl_rect, align): (Rect, TextAlign) =
            place_radial_spoke_label(center, radius, clearance, ang, sz, plot);
        if frame.try_claim_label(lbl_rect, plot, 2.0) {
            draw_label(
                display_list,
                lbl_rect,
                fitted,
                9.5,
                FontWeight::Medium,
                align,
                label_col,
            );
        }
    }
}

/// Renders a `Polar` coordinate system and all visible Polar `Bar`, `Line`, `Scatter`, and `EffectScatter` series.
///
/// # Arguments
///
/// - `&mut DisplayList` - Target draw command buffer.
/// - `Rect` - Active plot rectangle.
/// - `&EuvChartPolar` - Polar coordinate configuration.
/// - `&[EuvChartSeries]` - All chart series.
/// - `&[bool]` - Visibility flags aligned with `series`.
/// - `&ChartDrawFrame<'_>` - Active chart frame context.
/// - `&mut Vec<EuvChartDatumHit>` - Hit-test output list.
pub(crate) fn render_polar_system(
    display_list: &mut DisplayList,
    plot: Rect,
    polar: &EuvChartPolar,
    series: &[EuvChartSeries],
    visible: &[bool],
    frame: &ChartDrawFrame<'_>,
    hits: &mut Vec<EuvChartDatumHit>,
) {
    let palette: ThemePalette = frame.get_tokens().get_palette();
    let cats: &[String] = polar.get_angle_axis().get_categories().as_slice();
    let spoke_cnt: usize = if cats.is_empty() { 8 } else { cats.len() };
    let max_lbl_w: f32 = (plot.get_width() * 0.28).clamp(32.0, 96.0);
    let clearance: f32 = 8.0;
    let mut spoke_labels: Vec<(f32, String, Size)> = Vec::with_capacity(spoke_cnt);
    let mut spoke_specs: Vec<(f32, f32, f32)> = Vec::with_capacity(spoke_cnt);
    for axis_index in 0..spoke_cnt {
        let ang: f32 = -FRAC_PI_2 + TAU * ((axis_index as f32) / (spoke_cnt as f32));
        let raw_text: String = cats
            .get(axis_index)
            .cloned()
            .unwrap_or_else(|| format!("{}°", (axis_index * 360) / spoke_cnt));
        let fitted: String =
            fit_chart_text_to_width(raw_text.as_str(), max_lbl_w, 9.0, FontWeight::Normal)
                .unwrap_or_default();
        let sz: Size = measure_chart_text_size(fitted.as_str(), 9.0, FontWeight::Normal);
        spoke_specs.push((ang, sz.get_width(), sz.get_height()));
        spoke_labels.push((ang, fitted, sz));
    }
    let desired_r: f32 =
        plot.get_width().min(plot.get_height()) * 0.5 * polar.get_radius_ratio().clamp(0.3, 0.88);
    let (solved_cx, solved_cy, max_r): (f32, f32, f32) =
        solve_radial_labels_fit(plot, &spoke_specs, desired_r, clearance);
    let cx: f32 = if (polar.get_center_x_ratio() - 0.5).abs() < 0.02 {
        solved_cx
    } else {
        plot.get_x() + plot.get_width() * polar.get_center_x_ratio()
    };
    let cy: f32 = if (polar.get_center_y_ratio() - 0.5).abs() < 0.02 {
        solved_cy
    } else {
        plot.get_y() + plot.get_height() * polar.get_center_y_ratio()
    };
    let center: Point = Point::new(cx, cy);
    let mut r_max_data: f32 = 1.0;
    for (s_i, source_val) in series.iter().enumerate() {
        if !visible.get(s_i).copied().unwrap_or(true) {
            continue;
        }
        match source_val.get_data() {
            EuvChartSeriesData::Bar(blue_val)
                if blue_val.get_coordinate_system() == EuvChartCoordinateSystem::Polar =>
            {
                for item_val in blue_val.get_values().iter().flatten() {
                    r_max_data = r_max_data.max(*item_val);
                }
            }
            EuvChartSeriesData::Line(line_item)
                if line_item.get_coordinate_system() == EuvChartCoordinateSystem::Polar =>
            {
                for tex_v in line_item.get_values().iter().flatten() {
                    r_max_data = r_max_data.max(*tex_v);
                }
                for &(_, pos_y) in line_item.get_xy_points().iter() {
                    r_max_data = r_max_data.max(pos_y);
                }
            }
            EuvChartSeriesData::Scatter(scale_factor)
            | EuvChartSeriesData::EffectScatter(scale_factor)
                if scale_factor.get_coordinate_system() == EuvChartCoordinateSystem::Polar =>
            {
                for sample_point in scale_factor.get_points().iter() {
                    r_max_data = r_max_data.max(sample_point.get_y());
                }
            }
            _ => {}
        }
    }
    let rad_scale: EuvChartAxisScale =
        build_axis_scale(polar.get_radius_axis(), 0.0, r_max_data, true, None);
    let rings: usize = rad_scale.get_ticks().len().clamp(2, 6);
    for item_index in 1..rings {
        let rr: f32 = max_r * ((item_index as f32) / ((rings - 1) as f32));
        draw_arc_stroke(
            display_list,
            center,
            rr,
            0.0,
            TAU,
            palette.get_border().multiply_alpha(0.6),
            1.0,
        );
    }
    for entry_index in 0..spoke_cnt {
        let ang: f32 = -FRAC_PI_2 + TAU * ((entry_index as f32) / (spoke_cnt as f32));
        display_list.push(DrawCommand::Line {
            from: center,
            to: Point::new(cx + max_r * ang.cos(), cy + max_r * ang.sin()),
            color: palette.get_border().multiply_alpha(0.45),
            width: 1.0,
        });
    }
    let halo: Color = palette.get_card();
    let pal_len: usize = frame.get_palette().len().max(1);
    for (s_i, scale_val) in series.iter().enumerate() {
        if !visible.get(s_i).copied().unwrap_or(true) {
            continue;
        }
        let col: Color = scale_val
            .color_opt()
            .unwrap_or(frame.get_palette()[s_i % pal_len]);
        match scale_val.get_data() {
            EuvChartSeriesData::Bar(byte_val)
                if byte_val.get_coordinate_system() == EuvChartCoordinateSystem::Polar =>
            {
                let item_count: usize = byte_val.get_values().len().max(1);
                let step_ang: f32 = TAU / (item_count as f32);
                for (outer_index, opt_v) in byte_val.get_values().iter().enumerate() {
                    let Some(bary_v) = *opt_v else {
                        continue;
                    };
                    let rr: f32 = max_r * rad_scale.normalize(bary_v).clamp(0.0, 1.0);
                    let a0: f32 = -FRAC_PI_2 + (outer_index as f32) * step_ang + 0.06;
                    let a1: f32 = -FRAC_PI_2 + ((outer_index + 1) as f32) * step_ang - 0.06;
                    draw_annular_sector(
                        display_list,
                        center,
                        6.0,
                        rr.max(8.0),
                        a0,
                        a1,
                        col.multiply_alpha(0.84),
                    );
                    let mid: f32 = (a0 + a1) * 0.5;
                    hits.push(EuvChartDatumHit::point_hit(
                        (s_i, scale_val.get_name().clone(), outer_index),
                        (
                            cats.get(outer_index)
                                .cloned()
                                .unwrap_or_else(|| format!("{}", outer_index)),
                            bary_v,
                            format_chart_number(bary_v, ""),
                        ),
                        col,
                        Point::new(cx + rr * 0.65 * mid.cos(), cy + rr * 0.65 * mid.sin()),
                        12.0,
                    ));
                }
            }
            EuvChartSeriesData::Line(left_val)
                if left_val.get_coordinate_system() == EuvChartCoordinateSystem::Polar =>
            {
                let node_entry: usize = left_val.get_values().len().max(1);
                let mut pts: Vec<Point> = Vec::with_capacity(node_entry + 1);
                for (step_index, opt_v) in left_val.get_values().iter().enumerate() {
                    let Some(sample_val) = *opt_v else {
                        continue;
                    };
                    let ang: f32 = -FRAC_PI_2 + TAU * ((step_index as f32) / (node_entry as f32));
                    let rr: f32 = max_r * rad_scale.normalize(sample_val).clamp(0.0, 1.0);
                    let point_coords: Point = Point::new(cx + rr * ang.cos(), cy + rr * ang.sin());
                    pts.push(point_coords);
                    hits.push(EuvChartDatumHit::point_hit(
                        (s_i, scale_val.get_name().clone(), step_index),
                        (
                            cats.get(step_index)
                                .cloned()
                                .unwrap_or_else(|| format!("{}", step_index)),
                            sample_val,
                            format_chart_number(sample_val, ""),
                        ),
                        col,
                        point_coords,
                        10.0,
                    ));
                }
                if let Some(&first) = pts.first()
                    && pts.len() >= 3
                {
                    pts.push(first);
                }
                draw_polyline(
                    display_list,
                    &pts,
                    col,
                    left_val.get_line_width().max(1.5),
                    left_val.get_dashed(),
                );
                for &target_point in pts.iter() {
                    draw_symbol(
                        display_list,
                        left_val.get_symbol(),
                        target_point,
                        left_val.get_symbol_size(),
                        col,
                        halo,
                    );
                }
            }
            EuvChartSeriesData::Scatter(dpi_scale)
            | EuvChartSeriesData::EffectScatter(dpi_scale)
                if dpi_scale.get_coordinate_system() == EuvChartCoordinateSystem::Polar =>
            {
                for (cursor_index, vertex_point) in dpi_scale.get_points().iter().enumerate() {
                    let ang: f32 = -FRAC_PI_2 + vertex_point.get_x().to_radians();
                    let rr: f32 = max_r * rad_scale.normalize(vertex_point.get_y()).clamp(0.0, 1.0);
                    let pos: Point = Point::new(cx + rr * ang.cos(), cy + rr * ang.sin());
                    let sz: f32 = if vertex_point.get_size() > 0.5 {
                        vertex_point.get_size()
                    } else {
                        dpi_scale.get_default_size()
                    };
                    draw_symbol(display_list, dpi_scale.get_symbol(), pos, sz, col, halo);
                    hits.push(EuvChartDatumHit::point_hit(
                        (s_i, scale_val.get_name().clone(), cursor_index),
                        (
                            format!("{}°", format_chart_number(vertex_point.get_x(), "")),
                            vertex_point.get_y(),
                            format_chart_number(vertex_point.get_y(), ""),
                        ),
                        col,
                        pos,
                        (sz + 6.0).max(10.0),
                    ));
                }
            }
            _ => {}
        }
    }
    for (ang, fitted, sz) in spoke_labels.into_iter() {
        if fitted.is_empty() {
            continue;
        }
        let (lbl_rect, align): (Rect, TextAlign) =
            place_radial_spoke_label(center, max_r, clearance, ang, sz, plot);
        if frame.try_claim_label(lbl_rect, plot, 2.0) {
            draw_label(
                display_list,
                lbl_rect,
                fitted,
                9.0,
                FontWeight::Normal,
                align,
                palette.get_muted_foreground(),
            );
        }
    }
}

/// Renders a circular instrument `Gauge` with multi-segment color ring, progress arc, major/minor ticks, pointer needle, and collision-free readout bands.
///
/// # Arguments
///
/// - `&mut DisplayList` - Target draw command buffer.
/// - `Rect` - Active plot rectangle.
/// - `SeriesMeta<'_>` - Series index, name, and color.
/// - `&EuvChartGaugeSeries` - Gauge descriptor.
/// - `&ChartDrawFrame<'_>` - Active chart frame context.
/// - `&mut Vec<EuvChartDatumHit>` - Hit-test output list.
pub(crate) fn render_gauge_series(
    display_list: &mut DisplayList,
    plot: Rect,
    meta: SeriesMeta<'_>,
    gauge: &EuvChartGaugeSeries,
    frame: &ChartDrawFrame<'_>,
    hits: &mut Vec<EuvChartDatumHit>,
) {
    let palette: ThemePalette = frame.get_tokens().get_palette();
    let readout: String = format!(
        "{}{}",
        format_chart_number(gauge.get_value(), ""),
        gauge.get_unit()
    );
    let readout_font: f32 = if plot.get_height() < 180.0 || plot.get_width() < 240.0 {
        13.5
    } else {
        18.0
    };
    let readout_sz: Size =
        measure_chart_text_size(readout.as_str(), readout_font, FontWeight::Bold);
    let has_title: bool = !gauge.get_title().is_empty();
    let title_sz: Size = if has_title {
        measure_chart_text_size(gauge.get_title().as_str(), 10.5, FontWeight::Medium)
    } else {
        Size::new(0.0, 0.0)
    };
    let hub_clear_y: f32 = 11.0;
    let below_hub_h: f32 = hub_clear_y
        + readout_sz.get_height()
        + if has_title {
            title_sz.get_height() + 4.0
        } else {
            0.0
        }
        + 4.0;
    let start_rad: f32 = -gauge.get_start_angle_deg().to_radians();
    let end_rad: f32 = -gauge.get_end_angle_deg().to_radians();
    let max_sin_down: f32 = start_rad.sin().max(end_rad.sin()).max(0.0);
    let cx: f32 = plot.get_x() + plot.get_width() * 0.5;
    let max_cy_for_text: f32 = (plot.bottom() - below_hub_h).max(plot.get_y() + 28.0);
    let cy: f32 = (plot.get_y() + plot.get_height() * 0.54).min(max_cy_for_text);
    let center: Point = Point::new(cx, cy);
    let max_r_top: f32 = (cy - plot.get_y() - 4.0).max(20.0);
    let max_r_side: f32 = (plot.get_width() * 0.5 - 4.0).max(20.0);
    let max_r_bot: f32 = if max_sin_down > 0.05 {
        ((plot.bottom() - cy - 4.0) / max_sin_down).max(20.0)
    } else {
        plot.get_height()
    };
    let outer_r: f32 = (plot.get_width().min(plot.get_height()) * 0.46)
        .min(max_r_top)
        .min(max_r_side)
        .min(max_r_bot)
        .max(24.0);
    let ring_w: f32 = RADIAL_GAUGE_RING_WIDTH.min(outer_r * 0.22);
    let inner_r: f32 = (outer_r - ring_w).max(6.0);
    let total_sweep: f32 = end_rad - start_rad;
    let span: f32 = (gauge.get_max() - gauge.get_min()).max(1e-5);
    let frac: f32 = ((gauge.get_value() - gauge.get_min()) / span).clamp(0.0, 1.0);
    if gauge.get_segments().is_empty() {
        draw_annular_sector(
            display_list,
            center,
            inner_r,
            outer_r,
            start_rad,
            end_rad,
            palette.get_muted(),
        );
    } else {
        let mut prev_ratio: f32 = 0.0;
        for seg in gauge.get_segments().iter() {
            let next_ratio: f32 = seg.get_ratio().clamp(prev_ratio, 1.0);
            let a0: f32 = start_rad + total_sweep * prev_ratio;
            let a1: f32 = start_rad + total_sweep * next_ratio;
            draw_annular_sector(
                display_list,
                center,
                inner_r,
                outer_r,
                a0,
                a1,
                seg.get_color().multiply_alpha(0.32),
            );
            prev_ratio = next_ratio;
        }
    }
    if gauge.get_show_progress() && frac > 0.005 {
        let val_rad: f32 = start_rad + total_sweep * frac;
        draw_annular_sector(
            display_list,
            center,
            inner_r,
            outer_r,
            start_rad,
            val_rad,
            meta.get_color(),
        );
    }
    let hub_obstacle: Rect = Rect::new(cx - 9.0, cy - 9.0, 18.0, 18.0);
    frame.register_label(hub_obstacle);
    let max_text_w: f32 = (plot.get_width() - 8.0).max(24.0);
    let fitted_readout: String =
        fit_chart_text_to_width(readout.as_str(), max_text_w, readout_font, FontWeight::Bold)
            .unwrap_or_else(|| readout.clone());
    let fitted_r_sz: Size =
        measure_chart_text_size(fitted_readout.as_str(), readout_font, FontWeight::Bold);
    let readout_y: f32 =
        (cy + hub_clear_y).min((plot.bottom() - fitted_r_sz.get_height() - 2.0).max(cy + 8.0));
    let readout_rect: Rect = Rect::new(
        (cx - fitted_r_sz.get_width() * 0.5).clamp(
            plot.get_x() + 2.0,
            (plot.right() - fitted_r_sz.get_width() - 2.0).max(plot.get_x() + 2.0),
        ),
        readout_y,
        fitted_r_sz.get_width(),
        fitted_r_sz.get_height(),
    );
    let draw_readout_ok: bool = frame.try_claim_label(readout_rect, plot, 1.5);
    let mut title_plan: Option<(Rect, String)> = None;
    if has_title
        && let Some(fitted_t) = fit_chart_text_to_width(
            gauge.get_title().as_str(),
            max_text_w,
            10.5,
            FontWeight::Medium,
        )
    {
        let f_t_sz: Size = measure_chart_text_size(fitted_t.as_str(), 10.5, FontWeight::Medium);
        let ty: f32 = readout_rect.bottom() + 3.0;
        let t_rect: Rect = Rect::new(
            (cx - f_t_sz.get_width() * 0.5).clamp(
                plot.get_x() + 2.0,
                (plot.right() - f_t_sz.get_width() - 2.0).max(plot.get_x() + 2.0),
            ),
            ty,
            f_t_sz.get_width(),
            f_t_sz.get_height(),
        );
        if frame.try_claim_label(t_rect, plot, 1.5) {
            title_plan = Some((t_rect, fitted_t));
        }
    }
    let splits: usize = gauge.get_split_number().max(2);
    let total_minor: usize = splits * RADIAL_GAUGE_MINOR_SUBDIVS;
    let tick_lbl_r: f32 = inner_r - 22.0;
    for blend_factor in 0..=total_minor {
        let tf: f32 = (blend_factor as f32) / (total_minor as f32);
        let ang: f32 = start_rad + total_sweep * tf;
        let is_major: bool = blend_factor % RADIAL_GAUGE_MINOR_SUBDIVS == 0;
        let tick_outer: f32 = inner_r - 2.0;
        let tick_inner: f32 = if is_major {
            inner_r - 10.0
        } else {
            inner_r - 6.0
        };
        display_list.push(DrawCommand::Line {
            from: Point::new(cx + tick_inner * ang.cos(), cy + tick_inner * ang.sin()),
            to: Point::new(cx + tick_outer * ang.cos(), cy + tick_outer * ang.sin()),
            color: palette
                .get_muted_foreground()
                .multiply_alpha(if is_major { 0.9 } else { 0.45 }),
            width: if is_major { 1.6 } else { 1.0 },
        });
        if is_major && tick_lbl_r >= 26.0 {
            let tv: f32 = gauge.get_min() + span * tf;
            let lbl: String = format_chart_number(tv, "");
            let sz: Size = measure_chart_text_size(lbl.as_str(), 9.0, FontWeight::Normal);
            let lx: f32 = cx + tick_lbl_r * ang.cos() - sz.get_width() * 0.5;
            let ly: f32 = cy + tick_lbl_r * ang.sin() - sz.get_height() * 0.5;
            let t_rect: Rect = Rect::new(lx, ly, sz.get_width(), sz.get_height());
            if frame.try_claim_label(t_rect, plot, 3.0) {
                draw_label(
                    display_list,
                    t_rect,
                    lbl,
                    9.0,
                    FontWeight::Normal,
                    TextAlign::Center,
                    palette.get_muted_foreground(),
                );
            }
        }
    }
    if gauge.get_show_pointer() {
        let val_rad: f32 = start_rad + total_sweep * frac;
        let tip: Point = Point::new(
            cx + (inner_r - 12.0).max(10.0) * val_rad.cos(),
            cy + (inner_r - 12.0).max(10.0) * val_rad.sin(),
        );
        let perp: f32 = val_rad + FRAC_PI_2;
        let base_l: Point = Point::new(cx + 4.0 * perp.cos(), cy + 4.0 * perp.sin());
        let base_r: Point = Point::new(cx - 4.0 * perp.cos(), cy - 4.0 * perp.sin());
        display_list.push(DrawCommand::Triangle {
            p0: tip,
            p1: base_l,
            p2: base_r,
            color: palette.get_foreground(),
        });
        draw_exact_circle(
            display_list,
            center,
            6.0,
            palette.get_foreground(),
            Border::default(),
        );
        draw_exact_circle(
            display_list,
            center,
            2.6,
            palette.get_card(),
            Border::default(),
        );
    }
    if draw_readout_ok {
        draw_label(
            display_list,
            readout_rect,
            fitted_readout,
            readout_font,
            FontWeight::Bold,
            TextAlign::Center,
            palette.get_foreground(),
        );
    }
    if let Some((t_rect, t_str)) = title_plan {
        draw_label(
            display_list,
            t_rect,
            t_str,
            10.5,
            FontWeight::Medium,
            TextAlign::Center,
            palette.get_muted_foreground(),
        );
    }
    hits.push(EuvChartDatumHit::point_hit(
        (meta.get_index(), meta.get_name().to_string(), 0),
        (
            if gauge.get_title().is_empty() {
                meta.get_name().to_string()
            } else {
                gauge.get_title().clone()
            },
            gauge.get_value(),
            readout,
        ),
        meta.get_color(),
        center,
        outer_r,
    ));
}

/// Renders a multi-ring concentric hierarchical `Sunburst` chart.
///
/// # Arguments
///
/// - `&mut DisplayList` - Target draw command buffer.
/// - `Rect` - Active plot rectangle.
/// - `SeriesMeta<'_>` - Series index, name, and color.
/// - `&EuvChartSunburstSeries` - Sunburst descriptor.
/// - `&ChartDrawFrame<'_>` - Active chart frame context.
/// - `&mut Vec<EuvChartDatumHit>` - Hit-test output list.
pub(crate) fn render_sunburst_series(
    display_list: &mut DisplayList,
    plot: Rect,
    meta: SeriesMeta<'_>,
    sun: &EuvChartSunburstSeries,
    frame: &ChartDrawFrame<'_>,
    hits: &mut Vec<EuvChartDatumHit>,
) {
    let roots: &[EuvChartHierarchyNode] = sun.get_nodes().as_slice();
    if roots.is_empty() {
        return;
    }
    let max_depth: usize = roots
        .iter()
        .map(EuvChartHierarchyNode::max_depth)
        .max()
        .unwrap_or(1)
        .max(1);
    let total: f32 = roots.iter().map(EuvChartHierarchyNode::total_value).sum();
    if total <= 1e-6 {
        return;
    }
    let cx: f32 = plot.get_x() + plot.get_width() * 0.5;
    let cy: f32 = plot.get_y() + plot.get_height() * 0.5;
    let bound_r: f32 = (plot.get_width() * 0.5 - 2.0)
        .min(plot.get_height() * 0.5 - 2.0)
        .max(16.0);
    let max_r: f32 = (plot.get_width().min(plot.get_height())
        * 0.5
        * sun.get_outer_radius_ratio().clamp(0.4, 0.94))
    .min(bound_r)
    .max(16.0);
    let inner_r: f32 = max_r * sun.get_inner_radius_ratio().clamp(0.0, 0.45);
    let ring_step: f32 = (max_r - inner_r) / (max_depth as f32);
    let center: Point = Point::new(cx, cy);
    let mut walk: SunburstWalk<'_> = SunburstWalk {
        plot,
        center,
        inner_r,
        ring_step,
        pad_rad: sun.get_pad_angle_deg().to_radians() * 0.5,
        show_labels: sun.get_show_labels(),
        meta,
        frame,
        hit_idx: 0,
        hits,
    };
    let pal_len: usize = frame.get_palette().len().max(1);
    let mut cursor: f32 = -FRAC_PI_2;
    for (r_i, node) in roots.iter().enumerate() {
        let width_val: f32 = node.total_value();
        let sweep: f32 = (width_val / total) * TAU;
        let col: Color = node
            .color_opt()
            .unwrap_or(frame.get_palette()[r_i % pal_len]);
        render_sunburst_branch(
            display_list,
            &mut walk,
            node,
            (0, cursor, cursor + sweep),
            col,
        );
        cursor += sweep;
    }
    if inner_r >= 1.5 {
        draw_exact_circle(
            display_list,
            center,
            inner_r + 0.5,
            frame.get_tokens().get_palette().get_card(),
            Border::default(),
        );
    }
}

/// Recursively renders one sunburst ring wedge and its proportional children in outer rings.
///
/// # Arguments
///
/// - `&mut DisplayList` - Target draw command buffer.
/// - `&mut SunburstWalk<'_>` - Mutable sunburst traversal context.
/// - `&EuvChartHierarchyNode` - Current hierarchy node.
/// - `(usize, f32, f32)` - Tuple `(ring_depth, start_rad, end_rad)`.
/// - `Color` - Inherited branch base color.
fn render_sunburst_branch(
    display_list: &mut DisplayList,
    walk: &mut SunburstWalk<'_>,
    node: &EuvChartHierarchyNode,
    arc: (usize, f32, f32),
    base_color: Color,
) {
    let (depth, start_rad, end_rad): (usize, f32, f32) = arc;
    let sweep: f32 = end_rad - start_rad;
    if sweep <= 1e-4 {
        return;
    }
    let r0: f32 = walk.inner_r + (depth as f32) * walk.ring_step + 1.0;
    let r1: f32 = (walk.inner_r + ((depth + 1) as f32) * walk.ring_step - 1.0).max(r0 + 2.0);
    let pad: f32 = walk.pad_rad.min(sweep * 0.18);
    let eff_a0: f32 = start_rad + pad;
    let eff_a1: f32 = end_rad - pad;
    let eff_sweep: f32 = (eff_a1 - eff_a0).max(0.0);
    let lighten: f32 = ((depth as f32) * 0.12).clamp(0.0, 0.36);
    let fill: Color = node
        .color_opt()
        .unwrap_or_else(|| base_color.lerp(Color::hex(0xFFFFFF), lighten));
    draw_annular_sector(display_list, walk.center, r0, r1, eff_a0, eff_a1, fill);
    let mid_ang: f32 = (eff_a0 + eff_a1) * 0.5;
    let mid_r: f32 = (r0 + r1) * 0.5;
    let anchor: Point = Point::new(
        walk.center.get_x() + mid_r * mid_ang.cos(),
        walk.center.get_y() + mid_r * mid_ang.sin(),
    );
    let val: f32 = node.total_value();
    let idx: usize = walk.hit_idx;
    walk.hit_idx += 1;
    walk.hits.push(EuvChartDatumHit::point_hit(
        (walk.meta.get_index(), walk.meta.get_name().to_string(), idx),
        (node.get_name().clone(), val, format_chart_number(val, "")),
        fill,
        anchor,
        ((r1 - r0) * 0.5).max(8.0),
    ));
    let lbl_h: f32 = measure_chart_text_height(9.0);
    if walk.show_labels && eff_sweep >= RADIAL_SUNBURST_LABEL_MIN_RAD && (r1 - r0) >= lbl_h + 3.0 {
        let max_chord_w: f32 = (2.0 * mid_r * ((eff_sweep * 0.5).min(FRAC_PI_2)).sin() - 4.0)
            .min(r1 - r0 + 24.0)
            .max(0.0);
        if let Some(fitted) = fit_chart_text_to_width(
            node.get_name().as_str(),
            max_chord_w,
            9.0,
            FontWeight::SemiBold,
        ) {
            let sz: Size = measure_chart_text_size(fitted.as_str(), 9.0, FontWeight::SemiBold);
            let cand: Rect = Rect::new(
                anchor.get_x() - sz.get_width() * 0.5,
                anchor.get_y() - sz.get_height() * 0.5,
                sz.get_width(),
                sz.get_height(),
            );
            if rect_fits_in_annular_sector(cand, walk.center, r0, r1, eff_a0, eff_a1)
                && walk.frame.try_claim_label(cand, walk.plot, 1.5)
            {
                draw_label(
                    display_list,
                    cand,
                    fitted,
                    9.0,
                    FontWeight::SemiBold,
                    TextAlign::Center,
                    contrast_ink_for(fill),
                );
            }
        }
    }
    let children: &[EuvChartHierarchyNode] = node.get_children().as_slice();
    if !children.is_empty() {
        let child_total: f32 = children
            .iter()
            .map(EuvChartHierarchyNode::total_value)
            .sum();
        if child_total > 1e-6 {
            let mut cur: f32 = start_rad;
            for ch in children.iter() {
                let cw: f32 = ch.total_value();
                let cs: f32 = (cw / child_total) * sweep;
                render_sunburst_branch(display_list, walk, ch, (depth + 1, cur, cur + cs), fill);
                cur += cs;
            }
        }
    }
}

/// Renders an ascending or descending conversion `Funnel` trapezoid series with automatic exterior right-column callouts for narrow stages.
///
/// # Arguments
///
/// - `&mut DisplayList` - Target draw command buffer.
/// - `Rect` - Active plot rectangle.
/// - `SeriesMeta<'_>` - Series index, name, and color.
/// - `&EuvChartFunnelSeries` - Funnel descriptor.
/// - `&ChartDrawFrame<'_>` - Active chart frame context.
/// - `&mut Vec<EuvChartDatumHit>` - Hit-test output list.
pub(crate) fn render_funnel_series(
    display_list: &mut DisplayList,
    plot: Rect,
    meta: SeriesMeta<'_>,
    funnel: &EuvChartFunnelSeries,
    frame: &ChartDrawFrame<'_>,
    hits: &mut Vec<EuvChartDatumHit>,
) {
    if funnel.get_stages().is_empty() {
        return;
    }
    let mut ordered: Vec<(usize, &EuvChartFunnelStage)> =
        funnel.get_stages().iter().enumerate().collect();
    match funnel.get_sort() {
        EuvChartFunnelSort::Descending => {
            ordered.sort_by(
                |alpha_val: &(usize, &EuvChartFunnelStage),
                 blue_val: &(usize, &EuvChartFunnelStage)| {
                    blue_val
                        .1
                        .get_value()
                        .partial_cmp(&alpha_val.1.get_value())
                        .unwrap_or(Ordering::Equal)
                },
            );
        }
        EuvChartFunnelSort::Ascending => {
            ordered.sort_by(
                |first_val: &(usize, &EuvChartFunnelStage),
                 byte_val: &(usize, &EuvChartFunnelStage)| {
                    first_val
                        .1
                        .get_value()
                        .partial_cmp(&byte_val.1.get_value())
                        .unwrap_or(Ordering::Equal)
                },
            );
        }
        EuvChartFunnelSort::None => {}
    }
    let max_val: f32 = ordered
        .iter()
        .map(|(_, node_style): &(usize, &EuvChartFunnelStage)| node_style.get_value().max(0.0))
        .fold(1e-6_f32, f32::max);
    let item_count: usize = ordered.len();
    let gap: f32 = funnel.get_gap().clamp(2.0, 12.0);
    let total_gap: f32 = gap * ((item_count.saturating_sub(1)) as f32);
    let usable_h: f32 = (plot.get_height() - 4.0).max(20.0);
    let row_h: f32 = ((usable_h - total_gap) / (item_count as f32)).max(6.0);
    let lbl_h: f32 = measure_chart_text_height(10.0);
    let stage_texts: Vec<(String, Size, f32, f32)> = ordered
        .iter()
        .enumerate()
        .map(
            |(row_i, &(_, stage)): (usize, &(usize, &EuvChartFunnelStage))| {
                let cur_frac: f32 = (stage.get_value().max(0.0) / max_val).clamp(0.08, 1.0);
                let next_frac: f32 = if row_i + 1 < item_count {
                    (ordered[row_i + 1].1.get_value().max(0.0) / max_val).clamp(0.08, 1.0)
                } else if funnel.get_sort() == EuvChartFunnelSort::Ascending {
                    cur_frac
                } else {
                    (cur_frac * 0.55).max(0.06)
                };
                let pct: f32 = (stage.get_value().max(0.0) / max_val) * 100.0;
                let text_value: String = if funnel.get_show_percent() {
                    format!("{} {:.0}%", stage.get_name(), pct)
                } else {
                    stage.get_name().clone()
                };
                let sz: Size =
                    measure_chart_text_size(text_value.as_str(), 10.0, FontWeight::SemiBold);
                (text_value, sz, cur_frac, next_frac)
            },
        )
        .collect();
    let probe_max_w: f32 = (plot.get_width() * 0.84).max(40.0);
    let mut needs_exterior: bool = false;
    let mut max_ext_w: f32 = 0.0;
    if funnel.get_show_labels() {
        for (txt, sz, cur_f, next_f) in stage_texts.iter() {
            let narrow_w: f32 = probe_max_w * cur_f.min(*next_f);
            if narrow_w < sz.get_width() + 12.0 || row_h < lbl_h + 3.0 {
                needs_exterior = true;
                max_ext_w = max_ext_w.max(
                    measure_chart_text_size(txt.as_str(), 9.5, FontWeight::Medium).get_width(),
                );
            }
        }
    }
    let ext_col_w: f32 = if needs_exterior {
        (max_ext_w + 18.0).min((plot.get_width() * 0.38).max(52.0))
    } else {
        0.0
    };
    let funnel_area_w: f32 = (plot.get_width() - ext_col_w).max(48.0);
    let max_w: f32 = (funnel_area_w * 0.90).max(32.0);
    let cx: f32 = plot.get_x() + funnel_area_w * 0.5;
    let pal_len: usize = frame.get_palette().len().max(1);
    let palette: ThemePalette = frame.get_tokens().get_palette();
    let mut exterior_callouts: Vec<FunnelCalloutCandidate> = Vec::new();
    for (row_i, &(orig_i, stage)) in ordered.iter().enumerate() {
        let (ref text_value, sz, cur_frac, next_frac): (String, Size, f32, f32) =
            stage_texts[row_i].clone();
        let top_w: f32 = max_w * cur_frac;
        let bot_w: f32 = max_w * next_frac;
        let y0: f32 = plot.get_y() + 2.0 + (row_i as f32) * (row_h + gap);
        let y1: f32 = (y0 + row_h).min(plot.bottom() - 2.0);
        if y1 <= y0 + 0.5 {
            continue;
        }
        let eff_h: f32 = y1 - y0;
        let poly: [Point; 4] = [
            Point::new(cx - top_w * 0.5, y0),
            Point::new(cx + top_w * 0.5, y0),
            Point::new(cx + bot_w * 0.5, y1),
            Point::new(cx - bot_w * 0.5, y1),
        ];
        let col: Color = stage
            .color_opt()
            .unwrap_or(frame.get_palette()[orig_i % pal_len]);
        draw_polygon_fill(display_list, &poly, col);
        let pct: f32 = (stage.get_value().max(0.0) / max_val) * 100.0;
        let detail: String = if funnel.get_show_percent() {
            format!(
                "{} ({:.0}%)",
                format_chart_number(stage.get_value(), ""),
                pct
            )
        } else {
            format_chart_number(stage.get_value(), "")
        };
        if funnel.get_show_labels() {
            let narrow_inner_w: f32 = top_w.min(bot_w);
            if narrow_inner_w >= sz.get_width() + 10.0 && eff_h >= lbl_h + 3.0 {
                let inner_rect: Rect = Rect::new(
                    cx - sz.get_width() * 0.5,
                    y0 + (eff_h - lbl_h) * 0.5,
                    sz.get_width(),
                    lbl_h,
                );
                if frame.try_claim_label(inner_rect, plot, 1.5) {
                    draw_label(
                        display_list,
                        inner_rect,
                        text_value.clone(),
                        10.0,
                        FontWeight::SemiBold,
                        TextAlign::Center,
                        contrast_ink_for(col),
                    );
                }
            } else {
                let avail_ext_w: f32 = (ext_col_w - 16.0).max(20.0);
                if let Some(fitted) = fit_chart_text_to_width(
                    text_value.as_str(),
                    avail_ext_w,
                    9.5,
                    FontWeight::Medium,
                ) {
                    let ext_sz: Size =
                        measure_chart_text_size(fitted.as_str(), 9.5, FontWeight::Medium);
                    let mid_w: f32 = (top_w + bot_w) * 0.5;
                    let mid_y: f32 = (y0 + y1) * 0.5;
                    exterior_callouts.push(FunnelCalloutCandidate {
                        anchor: Point::new(cx + mid_w * 0.5, mid_y),
                        natural_top_y: mid_y - ext_sz.get_height() * 0.5,
                        text: fitted,
                        box_w: ext_sz.get_width().min(avail_ext_w),
                        box_h: ext_sz.get_height(),
                    });
                }
            }
        }
        let hit_w: f32 = top_w.max(bot_w);
        hits.push(EuvChartDatumHit::rect_hit(
            (meta.get_index(), meta.get_name().to_string(), orig_i),
            (stage.get_name().clone(), stage.get_value(), detail),
            col,
            Point::new(cx, (y0 + y1) * 0.5),
            Rect::new(cx - hit_w * 0.5, y0, hit_w, eff_h),
        ));
    }
    if !exterior_callouts.is_empty() {
        let mut slots: Vec<(f32, f32)> = exterior_callouts
            .iter()
            .map(|cand: &FunnelCalloutCandidate| (cand.natural_top_y, cand.box_h))
            .collect();
        relax_vertical_column(
            slots.as_mut_slice(),
            plot.get_y() + 2.0,
            plot.bottom() - 2.0,
            2.5,
        );
        let callout_x: f32 = (plot.get_x() + funnel_area_w + 14.0).min(plot.right() - 20.0);
        let leader_col: Color = palette.get_muted_foreground().multiply_alpha(0.7);
        let fg: Color = palette.get_foreground();
        for (idx, cand) in exterior_callouts.iter().enumerate() {
            let top_y: f32 = slots[idx].0;
            let mid_y: f32 = top_y + cand.box_h * 0.5;
            let lbl_rect: Rect = Rect::new(
                callout_x,
                top_y,
                cand.box_w.min((plot.right() - callout_x).max(0.0)),
                cand.box_h,
            );
            if !frame.try_claim_label(lbl_rect, plot, 1.5) {
                continue;
            }
            let elbow_x: f32 = (callout_x - 6.0).max(cand.anchor.get_x() + 2.0);
            display_list.push(DrawCommand::Line {
                from: cand.anchor,
                to: Point::new(elbow_x, cand.anchor.get_y()),
                color: leader_col,
                width: 1.0,
            });
            display_list.push(DrawCommand::Line {
                from: Point::new(elbow_x, cand.anchor.get_y()),
                to: Point::new(callout_x - 3.0, mid_y),
                color: leader_col,
                width: 1.0,
            });
            draw_label(
                display_list,
                lbl_rect,
                cand.text.clone(),
                9.5,
                FontWeight::Medium,
                TextAlign::Left,
                fg,
            );
        }
    }
}
