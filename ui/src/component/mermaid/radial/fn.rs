use super::*;

/// Runs deterministic 1D monotonic vertical collision relaxation on one pie callout column.
///
/// # Arguments
///
/// - `&mut [PieCalloutItem]` - Callout items pre-sorted ascending by `desired_y`.
/// - `f32` - Minimum allowed top edge (`min_y`, strictly below any chart title).
/// - `f32` - Preferred vertical center of the pie circle.
fn relax_pie_callout_column(items: &mut [PieCalloutItem], min_y: f32, center_y: f32) {
    let count: usize = items.len();
    if count == 0 {
        return;
    }
    for item in items.iter_mut() {
        item.set_settled_y(item.get_desired_y());
    }
    let first_min: f32 = min_y + items[0].get_box_h() * 0.5;
    if items[0].get_settled_y() < first_min {
        items[0].set_settled_y(first_min);
    }
    for idx in 1..count {
        let prev_bot: f32 = items[idx - 1].get_settled_y() + items[idx - 1].get_box_h() * 0.5;
        let min_cur: f32 = prev_bot + PIE_CALLOUT_GAP_Y + items[idx].get_box_h() * 0.5;
        if items[idx].get_settled_y() < min_cur {
            items[idx].set_settled_y(min_cur);
        }
    }
    let top_edge: f32 = items[0].get_settled_y() - items[0].get_box_h() * 0.5;
    let bot_edge: f32 = items[count - 1].get_settled_y() + items[count - 1].get_box_h() * 0.5;
    let span_mid: f32 = (top_edge + bot_edge) * 0.5;
    let desired_shift: f32 = center_y - span_mid;
    let max_up_shift: f32 = (min_y - top_edge).min(0.0);
    let clamped_shift: f32 = if desired_shift < 0.0 {
        desired_shift.max(max_up_shift)
    } else {
        0.0
    };
    if clamped_shift.abs() > 0.5 {
        for item in items.iter_mut() {
            let shifted: f32 = item.get_settled_y() + clamped_shift;
            item.set_settled_y(shifted);
        }
    }
}

/// Assigns disjoint monotonic vertical bus lane indices separating falling and rising pie leader elbows so vertical drops never collide.
///
/// # Arguments
///
/// - `&[PieCalloutItem]` - Top-to-bottom sorted callout items for one side column.
/// - `f32` - Pie center Y coordinate.
/// - `f32` - Pie outer radius.
///
/// # Returns
///
/// - `Vec<usize>` - Unique vertical lane index per callout item in `[0, items.len())`.
#[must_use]
fn assign_pie_column_lanes(items: &[PieCalloutItem], cy: f32, base_radius: f32) -> Vec<usize> {
    let mut falling: Vec<usize> = Vec::new();
    let mut rising: Vec<usize> = Vec::new();
    for (idx, item) in items.iter().enumerate() {
        let p1_y: f32 = cy + item.get_mid_angle().sin() * (base_radius + PIE_LEADER_RADIAL_OUT);
        if item.get_settled_y() > p1_y + 0.5 {
            falling.push(idx);
        } else if item.get_settled_y() < p1_y - 0.5 {
            rising.push(idx);
        }
    }
    let mut lanes: Vec<usize> = vec![0; items.len()];
    let f_cnt: usize = falling.len();
    for (rank, &idx) in falling.iter().enumerate() {
        lanes[idx] = f_cnt.saturating_sub(1).saturating_sub(rank);
    }
    for (rank, &idx) in rising.iter().enumerate() {
        lanes[idx] = f_cnt + rank;
    }
    lanes
}

/// Builds local-space zero-overlap vector draw commands for a Mermaid `pie` chart with exterior relaxed callouts and non-crossing elbow leaders.
///
/// # Arguments
///
/// - `&MermaidPieChart` - Parsed pie chart AST.
/// - `ThemeTokens` - Active theme tokens.
/// - `CodeThemePalette` - Resolved Eva palette.
///
/// # Returns
///
/// - `Vec<DrawCommand>` - Local-space draw commands ready for exact union-bounds normalization.
#[must_use]
pub(crate) fn build_pie_commands(
    pie: &MermaidPieChart,
    tokens: ThemeTokens,
    eva: CodeThemePalette,
) -> Vec<DrawCommand> {
    let palette: ThemePalette = tokens.get_palette();
    if pie.get_slices().is_empty() {
        return Vec::new();
    }
    let total: f32 = pie
        .get_slices()
        .iter()
        .map(|slice: &MermaidPieSlice| slice.get_value().max(0.0))
        .sum::<f32>()
        .max(0.001);
    let has_title: bool = !pie.get_title().is_empty();
    let title_wrapped: MermaidWrappedText = if has_title {
        mermaid_wrap_text(pie.get_title(), RADIAL_TITLE_FONT, FontWeight::Bold, 420.0)
    } else {
        MermaidWrappedText::default()
    };
    let title_bottom: f32 = if has_title {
        title_wrapped.get_total_h() + 18.0
    } else {
        0.0
    };
    let slice_count: usize = pie.get_slices().len();
    let base_radius: f32 = if slice_count >= 7 { 88.0 } else { 82.0 };
    let mut left_items: Vec<PieCalloutItem> = Vec::new();
    let mut right_items: Vec<PieCalloutItem> = Vec::new();
    let mut start_angle: f32 = -FRAC_PI_2;
    let mut slice_angles: Vec<(f32, f32, Color)> = Vec::with_capacity(slice_count);
    for (idx, slice) in pie.get_slices().iter().enumerate() {
        let frac: f32 = slice.get_value().max(0.0) / total;
        let sweep: f32 = frac * TAU;
        let mid_angle: f32 = start_angle + sweep * 0.5;
        let col: Color = Color::hex(MERMAID_PIE_PALETTE[idx % MERMAID_PIE_PALETTE.len()]);
        slice_angles.push((start_angle, sweep, col));
        start_angle += sweep;
        let label_txt: String = format!("{} ({:.1}%)", slice.get_label(), frac * 100.0);
        let wrapped: MermaidWrappedText = mermaid_wrap_text(
            &label_txt,
            PIE_LABEL_FONT,
            FontWeight::Medium,
            PIE_CALLOUT_WRAP_W,
        );
        let box_w: f32 = wrapped.get_max_line_w() + PIE_SWATCH_SIZE + 10.0;
        let box_h: f32 = wrapped.get_total_h().max(PIE_SWATCH_SIZE + 4.0);
        let mut item: PieCalloutItem = PieCalloutItem::default();
        item.set_slice_idx(idx)
            .set_mid_angle(mid_angle)
            .set_box_w(box_w)
            .set_box_h(box_h)
            .set_wrapped(wrapped)
            .set_color(col);
        if mid_angle.cos() >= 0.0 {
            right_items.push(item);
        } else {
            left_items.push(item);
        }
    }
    let left_stack_h: f32 = left_items
        .iter()
        .map(|it: &PieCalloutItem| it.get_box_h())
        .sum::<f32>()
        + (left_items.len().saturating_sub(1) as f32) * PIE_CALLOUT_GAP_Y;
    let right_stack_h: f32 = right_items
        .iter()
        .map(|it: &PieCalloutItem| it.get_box_h())
        .sum::<f32>()
        + (right_items.len().saturating_sub(1) as f32) * PIE_CALLOUT_GAP_Y;
    let body_h: f32 = (base_radius * 2.0 + 36.0)
        .max(left_stack_h + 24.0)
        .max(right_stack_h + 24.0);
    let cy: f32 = title_bottom + body_h * 0.5;
    let left_col_w: f32 = left_items
        .iter()
        .map(|it: &PieCalloutItem| it.get_box_w())
        .fold(0.0_f32, f32::max);
    let right_col_w: f32 = right_items
        .iter()
        .map(|it: &PieCalloutItem| it.get_box_w())
        .fold(0.0_f32, f32::max);
    let lane_pitch: f32 = 5.0;
    let max_col_items: usize = left_items.len().max(right_items.len());
    let bus_span: f32 = ((max_col_items as f32) * lane_pitch + 12.0).max(PIE_LEADER_SHELF);
    let elbow_total: f32 = PIE_LEADER_RADIAL_OUT + bus_span + 8.0;
    let left_extent: f32 = if left_items.is_empty() {
        base_radius
    } else {
        base_radius + elbow_total + left_col_w + 8.0
    };
    let right_extent: f32 = if right_items.is_empty() {
        base_radius
    } else {
        base_radius + elbow_total + right_col_w + 8.0
    };
    let cx: f32 = left_extent;
    let total_w: f32 = left_extent + right_extent;
    let min_col_y: f32 = title_bottom + 6.0;
    for item in left_items.iter_mut() {
        let dy: f32 = cy + (base_radius + PIE_LEADER_RADIAL_OUT) * item.get_mid_angle().sin();
        item.set_desired_y(dy);
    }
    for item in right_items.iter_mut() {
        let dy: f32 = cy + (base_radius + PIE_LEADER_RADIAL_OUT) * item.get_mid_angle().sin();
        item.set_desired_y(dy);
    }
    left_items.sort_by(|lhs: &PieCalloutItem, rhs: &PieCalloutItem| {
        lhs.get_desired_y()
            .partial_cmp(&rhs.get_desired_y())
            .unwrap_or(Ordering::Equal)
            .then_with(|| lhs.get_slice_idx().cmp(&rhs.get_slice_idx()))
    });
    right_items.sort_by(|lhs: &PieCalloutItem, rhs: &PieCalloutItem| {
        lhs.get_desired_y()
            .partial_cmp(&rhs.get_desired_y())
            .unwrap_or(Ordering::Equal)
            .then_with(|| lhs.get_slice_idx().cmp(&rhs.get_slice_idx()))
    });
    relax_pie_callout_column(&mut left_items, min_col_y, cy);
    relax_pie_callout_column(&mut right_items, min_col_y, cy);
    let mut local_dl: DisplayList = DisplayList::default();
    if has_title {
        draw_mermaid_wrapped_text(
            &mut local_dl,
            Rect::new(0.0, 0.0, total_w, title_wrapped.get_total_h()),
            &title_wrapped,
            RADIAL_TITLE_FONT,
            FontWeight::Bold,
            palette.get_foreground(),
            TextAlign::Center,
        );
    }
    let center: Point = Point::new(cx, cy);
    for &(ang0, sweep, col) in slice_angles.iter() {
        let segs: usize = ((sweep / (PI / 24.0)).ceil() as usize).clamp(3, 64);
        let step: f32 = sweep / (segs as f32);
        for s_i in 0..segs {
            let a0: f32 = ang0 + (s_i as f32) * step;
            let a1: f32 = a0 + step;
            let p1: Point = Point::new(cx + a0.cos() * base_radius, cy + a0.sin() * base_radius);
            let p2: Point = Point::new(cx + a1.cos() * base_radius, cy + a1.sin() * base_radius);
            local_dl.push(DrawCommand::Triangle {
                p0: center,
                p1,
                p2,
                color: col,
            });
        }
    }
    local_dl.push(DrawCommand::Circle {
        center,
        radius: base_radius * 0.40,
        color: eva.get_background(),
    });
    let right_col_x: f32 = cx + base_radius + elbow_total;
    let right_lanes: Vec<usize> = assign_pie_column_lanes(&right_items, cy, base_radius);
    for (r_idx, item) in right_items.iter().enumerate() {
        let ang: f32 = item.get_mid_angle();
        let p0: Point = Point::new(cx + ang.cos() * base_radius, cy + ang.sin() * base_radius);
        let p1: Point = Point::new(
            cx + ang.cos() * (base_radius + PIE_LEADER_RADIAL_OUT),
            cy + ang.sin() * (base_radius + PIE_LEADER_RADIAL_OUT),
        );
        let lane_rank: usize = right_lanes[r_idx];
        let turn_x: f32 =
            cx + base_radius + PIE_LEADER_RADIAL_OUT + 6.0 + (lane_rank as f32) * lane_pitch;
        let p_mid: Point = Point::new(turn_x, p1.get_y());
        let p_drop: Point = Point::new(turn_x, item.get_settled_y());
        let p_end: Point = Point::new(right_col_x - 4.0, item.get_settled_y());
        local_dl.push(DrawCommand::Line {
            from: p0,
            to: p1,
            color: item.get_color(),
            width: 1.3,
        });
        local_dl.push(DrawCommand::Line {
            from: p1,
            to: p_mid,
            color: item.get_color(),
            width: 1.3,
        });
        if (p_drop.get_y() - p_mid.get_y()).abs() > 0.5 {
            local_dl.push(DrawCommand::Line {
                from: p_mid,
                to: p_drop,
                color: item.get_color(),
                width: 1.3,
            });
        }
        local_dl.push(DrawCommand::Line {
            from: p_drop,
            to: p_end,
            color: item.get_color(),
            width: 1.3,
        });
        let sw_y: f32 = item.get_settled_y() - PIE_SWATCH_SIZE * 0.5;
        local_dl.push(DrawCommand::FillRoundedRect {
            rect: Rect::new(right_col_x, sw_y, PIE_SWATCH_SIZE, PIE_SWATCH_SIZE),
            color: item.get_color(),
            radius: CornerRadius::all(3.0),
            border: Border::default(),
        });
        let text_r: Rect = Rect::new(
            right_col_x + PIE_SWATCH_SIZE + 6.0,
            item.get_settled_y() - item.get_box_h() * 0.5,
            item.get_wrapped().get_max_line_w(),
            item.get_box_h(),
        );
        draw_mermaid_wrapped_text(
            &mut local_dl,
            text_r,
            item.get_wrapped(),
            PIE_LABEL_FONT,
            FontWeight::Medium,
            eva.get_foreground(),
            TextAlign::Left,
        );
    }
    let left_col_end_x: f32 = cx - base_radius - elbow_total;
    let left_lanes: Vec<usize> = assign_pie_column_lanes(&left_items, cy, base_radius);
    for (l_idx, item) in left_items.iter().enumerate() {
        let ang: f32 = item.get_mid_angle();
        let p0: Point = Point::new(cx + ang.cos() * base_radius, cy + ang.sin() * base_radius);
        let p1: Point = Point::new(
            cx + ang.cos() * (base_radius + PIE_LEADER_RADIAL_OUT),
            cy + ang.sin() * (base_radius + PIE_LEADER_RADIAL_OUT),
        );
        let lane_rank: usize = left_lanes[l_idx];
        let turn_x: f32 =
            cx - base_radius - PIE_LEADER_RADIAL_OUT - 6.0 - (lane_rank as f32) * lane_pitch;
        let p_mid: Point = Point::new(turn_x, p1.get_y());
        let p_drop: Point = Point::new(turn_x, item.get_settled_y());
        let p_end: Point = Point::new(left_col_end_x + 4.0, item.get_settled_y());
        local_dl.push(DrawCommand::Line {
            from: p0,
            to: p1,
            color: item.get_color(),
            width: 1.3,
        });
        local_dl.push(DrawCommand::Line {
            from: p1,
            to: p_mid,
            color: item.get_color(),
            width: 1.3,
        });
        if (p_drop.get_y() - p_mid.get_y()).abs() > 0.5 {
            local_dl.push(DrawCommand::Line {
                from: p_mid,
                to: p_drop,
                color: item.get_color(),
                width: 1.3,
            });
        }
        local_dl.push(DrawCommand::Line {
            from: p_drop,
            to: p_end,
            color: item.get_color(),
            width: 1.3,
        });
        let sw_x: f32 = left_col_end_x - PIE_SWATCH_SIZE;
        let sw_y: f32 = item.get_settled_y() - PIE_SWATCH_SIZE * 0.5;
        local_dl.push(DrawCommand::FillRoundedRect {
            rect: Rect::new(sw_x, sw_y, PIE_SWATCH_SIZE, PIE_SWATCH_SIZE),
            color: item.get_color(),
            radius: CornerRadius::all(3.0),
            border: Border::default(),
        });
        let text_w: f32 = item.get_wrapped().get_max_line_w();
        let text_r: Rect = Rect::new(
            sw_x - 6.0 - text_w,
            item.get_settled_y() - item.get_box_h() * 0.5,
            text_w,
            item.get_box_h(),
        );
        draw_mermaid_wrapped_text(
            &mut local_dl,
            text_r,
            item.get_wrapped(),
            PIE_LABEL_FONT,
            FontWeight::Medium,
            eva.get_foreground(),
            TextAlign::Right,
        );
    }
    take(local_dl.get_mut_commands())
}

/// Formats a numeric XY chart Y-axis tick value cleanly without trailing fractional noise.
///
/// # Arguments
///
/// - `f32` - Numeric tick value.
///
/// # Returns
///
/// - `String` - Compact human-readable tick label.
#[must_use]
fn format_xy_tick_value(val: f32) -> String {
    let abs_v: f32 = val.abs();
    if abs_v >= 1_000_000.0 {
        format!("{:.1}M", val / 1_000_000.0)
    } else if abs_v >= 10_000.0 {
        format!("{:.1}k", val / 1_000.0)
    } else if (val - val.round()).abs() < 0.05 {
        format!("{:.0}", val.round())
    } else {
        format!("{val:.1}")
    }
}

/// Builds local-space zero-overlap vector draw commands for a Mermaid `xychart-beta` / `xychart` diagram.
///
/// # Arguments
///
/// - `&MermaidXyChart` - Parsed XY chart AST.
/// - `ThemeTokens` - Active theme tokens.
/// - `CodeThemePalette` - Resolved Eva palette.
///
/// # Returns
///
/// - `Vec<DrawCommand>` - Local-space draw commands ready for exact union-bounds normalization.
#[must_use]
pub(crate) fn build_xychart_commands(
    xy: &MermaidXyChart,
    tokens: ThemeTokens,
    eva: CodeThemePalette,
) -> Vec<DrawCommand> {
    let palette: ThemePalette = tokens.get_palette();
    let mut y_min: f32 = xy.get_y_min();
    let mut y_max: f32 = xy.get_y_max();
    for ser in xy.get_series().iter() {
        for &v_item in ser.get_values().iter() {
            y_min = y_min.min(v_item);
            y_max = y_max.max(v_item);
        }
    }
    if (y_max - y_min).abs() < 0.001 {
        y_max = y_min + 1.0;
    }
    let y_span: f32 = y_max - y_min;
    let tick_count: usize = 5;
    let mut y_tick_labels: Vec<String> = Vec::with_capacity(tick_count);
    let mut max_y_tick_w: f32 = 24.0;
    for tick in 0..tick_count {
        let frac: f32 = (tick as f32) / ((tick_count - 1) as f32);
        let label: String = format_xy_tick_value(y_min + frac * y_span);
        let lw: f32 = mermaid_measure_line_width(&label, XY_AXIS_FONT, FontWeight::Normal);
        max_y_tick_w = max_y_tick_w.max(lw);
        y_tick_labels.push(label);
    }
    let x_cnt: usize = xy
        .get_x_labels()
        .len()
        .max(
            xy.get_series()
                .iter()
                .map(|ser: &MermaidXySeries| ser.get_values().len())
                .max()
                .unwrap_or(1),
        )
        .max(1);
    let max_x_lbl_w: f32 = xy
        .get_x_labels()
        .iter()
        .map(|lbl: &String| mermaid_measure_line_width(lbl, XY_AXIS_FONT, FontWeight::Medium))
        .fold(32.0_f32, f32::max);
    let natural_step: f32 = (max_x_lbl_w + XY_TICK_MIN_GAP).clamp(58.0, 118.0);
    let plot_w: f32 = ((x_cnt as f32) * natural_step).max(340.0);
    let plot_l: f32 = max_y_tick_w + 16.0;
    let plot_r: f32 = plot_l + plot_w;
    let mut cursor_y: f32 = 0.0;
    let mut local_dl: DisplayList = DisplayList::default();
    if !xy.get_title().is_empty() {
        let title_wrap: MermaidWrappedText = mermaid_wrap_text(
            xy.get_title(),
            RADIAL_TITLE_FONT,
            FontWeight::Bold,
            (plot_r - 8.0).max(200.0),
        );
        draw_mermaid_wrapped_text(
            &mut local_dl,
            Rect::new(0.0, cursor_y, plot_r, title_wrap.get_total_h()),
            &title_wrap,
            RADIAL_TITLE_FONT,
            FontWeight::Bold,
            palette.get_foreground(),
            TextAlign::Center,
        );
        cursor_y += title_wrap.get_total_h() + 10.0;
    }
    if !xy.get_y_label().is_empty() {
        let y_wrap: MermaidWrappedText = mermaid_wrap_text(
            xy.get_y_label(),
            XY_AXIS_FONT,
            FontWeight::SemiBold,
            (plot_r - 8.0).max(160.0),
        );
        draw_mermaid_wrapped_text(
            &mut local_dl,
            Rect::new(0.0, cursor_y, plot_r, y_wrap.get_total_h()),
            &y_wrap,
            XY_AXIS_FONT,
            FontWeight::SemiBold,
            eva.get_line_number(),
            TextAlign::Left,
        );
        cursor_y += y_wrap.get_total_h() + 8.0;
    }
    let plot_t: f32 = cursor_y + 10.0;
    let plot_h: f32 = XY_PLOT_HEIGHT;
    let plot_b: f32 = plot_t + plot_h;
    for (tick, lbl) in y_tick_labels.iter().enumerate() {
        let frac: f32 = (tick as f32) / ((tick_count - 1) as f32);
        let ty: f32 = plot_b - frac * plot_h;
        local_dl.push(DrawCommand::Line {
            from: Point::new(plot_l, ty),
            to: Point::new(plot_r, ty),
            color: eva.get_border().with_alpha(120),
            width: 1.0,
        });
        let _: Rect = draw_mermaid_single_line(
            &mut local_dl,
            Rect::new(0.0, ty - 8.0, plot_l - 10.0, 16.0),
            lbl,
            XY_AXIS_FONT,
            FontWeight::Normal,
            eva.get_line_number(),
            TextAlign::Right,
        );
    }
    local_dl.push(DrawCommand::Line {
        from: Point::new(plot_l, plot_t),
        to: Point::new(plot_l, plot_b),
        color: eva.get_foreground(),
        width: 1.4,
    });
    local_dl.push(DrawCommand::Line {
        from: Point::new(plot_l, plot_b),
        to: Point::new(plot_r, plot_b),
        color: eva.get_foreground(),
        width: 1.4,
    });
    let step_x: f32 = plot_w / (x_cnt as f32);
    let stride: usize = ((max_x_lbl_w + XY_TICK_MIN_GAP) / step_x).ceil().max(1.0) as usize;
    let mut last_tick_right: f32 = f32::NEG_INFINITY;
    for (xi, label_text) in xy.get_x_labels().iter().enumerate() {
        if xi % stride != 0 {
            continue;
        }
        let cx: f32 = plot_l + (xi as f32 + 0.5) * step_x;
        let lw: f32 = mermaid_measure_line_width(label_text, XY_AXIS_FONT, FontWeight::Medium);
        let lx: f32 = cx - lw * 0.5;
        if lx < last_tick_right + XY_TICK_MIN_GAP * 0.5 {
            continue;
        }
        let tick_r: Rect = draw_mermaid_single_line(
            &mut local_dl,
            Rect::new(lx, plot_b + 10.0, lw, 18.0),
            label_text,
            XY_AXIS_FONT,
            FontWeight::Medium,
            eva.get_foreground(),
            TextAlign::Center,
        );
        last_tick_right = tick_r.right();
    }
    let bar_series_cnt: usize = xy
        .get_series()
        .iter()
        .filter(|ser: &&MermaidXySeries| ser.get_is_bar())
        .count();
    let mut bar_ordinal: usize = 0;
    for (s_idx, ser) in xy.get_series().iter().enumerate() {
        let col: Color = Color::hex(MERMAID_PIE_PALETTE[s_idx % MERMAID_PIE_PALETTE.len()]);
        if ser.get_is_bar() {
            let group_w: f32 = (step_x * 0.68).min(56.0 * (bar_series_cnt.max(1) as f32));
            let inner_gap: f32 = if bar_series_cnt > 1 { 4.0 } else { 0.0 };
            let single_w: f32 = ((group_w
                - inner_gap * ((bar_series_cnt.saturating_sub(1)) as f32))
                / (bar_series_cnt.max(1) as f32))
                .clamp(8.0, 44.0);
            let actual_group_w: f32 = single_w * (bar_series_cnt as f32)
                + inner_gap * ((bar_series_cnt.saturating_sub(1)) as f32);
            let bar_off: f32 =
                -actual_group_w * 0.5 + (bar_ordinal as f32) * (single_w + inner_gap);
            bar_ordinal += 1;
            for (vi, &val) in ser.get_values().iter().enumerate() {
                let cx: f32 = plot_l + (vi as f32 + 0.5) * step_x;
                let frac: f32 = ((val - y_min) / y_span).clamp(0.0, 1.0);
                let bh: f32 = (frac * plot_h).max(2.0);
                local_dl.push(DrawCommand::FillRoundedRect {
                    rect: Rect::new(cx + bar_off, plot_b - bh, single_w, bh),
                    color: col.with_alpha(210),
                    radius: CornerRadius::new(4.0, 4.0, 0.0, 0.0),
                    border: Border::default(),
                });
            }
        } else {
            let mut prev_pt: Option<Point> = None;
            for (vi, &val) in ser.get_values().iter().enumerate() {
                let cx: f32 = plot_l + (vi as f32 + 0.5) * step_x;
                let frac: f32 = ((val - y_min) / y_span).clamp(0.0, 1.0);
                let pt: Point = Point::new(cx, plot_b - frac * plot_h);
                if let Some(prev) = prev_pt {
                    local_dl.push(DrawCommand::Line {
                        from: prev,
                        to: pt,
                        color: col,
                        width: 2.2,
                    });
                }
                local_dl.push(DrawCommand::Circle {
                    center: pt,
                    radius: 4.0,
                    color: col,
                });
                prev_pt = Some(pt);
            }
        }
    }
    take(local_dl.get_mut_commands())
}
