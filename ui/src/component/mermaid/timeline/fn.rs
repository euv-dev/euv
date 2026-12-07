use super::*;

/// Builds local-space zero-overlap vector draw commands for a Mermaid `gantt` chart.
///
/// # Arguments
///
/// - `&MermaidGanttChart` - Parsed Gantt chart AST.
/// - `ThemeTokens` - Active theme tokens.
/// - `CodeThemePalette` - Resolved Eva palette.
///
/// # Returns
///
/// - `Vec<DrawCommand>` - Local-space draw commands ready for exact union-bounds normalization.
#[must_use]
pub(crate) fn build_gantt_commands(
    gantt: &MermaidGanttChart,
    tokens: ThemeTokens,
    eva: CodeThemePalette,
) -> Vec<DrawCommand> {
    let palette: ThemePalette = tokens.get_palette();
    if gantt.get_tasks().is_empty() {
        return Vec::new();
    }
    let mut task_wrapped: Vec<MermaidWrappedText> = Vec::with_capacity(gantt.get_tasks().len());
    let mut max_left_w: f32 = 120.0;
    for task in gantt.get_tasks().iter() {
        let sec_w: f32 =
            mermaid_measure_line_width(task.get_section(), TL_SECTION_FONT, FontWeight::Bold);
        max_left_w = max_left_w.max(sec_w);
        let wt: MermaidWrappedText = mermaid_wrap_text(
            task.get_label(),
            TL_ITEM_FONT,
            FontWeight::Medium,
            GANTT_LABEL_WRAP_W,
        );
        max_left_w = max_left_w.max(wt.get_max_line_w() + 10.0);
        task_wrapped.push(wt);
    }
    let label_col_w: f32 = (max_left_w + 24.0).ceil();
    let track_x: f32 = label_col_w + 18.0;
    let track_w: f32 = GANTT_TRACK_MIN_W;
    let max_end: f32 = gantt
        .get_tasks()
        .iter()
        .map(|task: &MermaidGanttTask| task.get_start_unit() + task.get_duration_unit().max(0.5))
        .fold(1.0_f32, f32::max);
    let mut local_dl: DisplayList = DisplayList::default();
    let mut cursor_y: f32 = 0.0;
    if !gantt.get_title().is_empty() {
        let title_wrap: MermaidWrappedText = mermaid_wrap_text(
            gantt.get_title(),
            TL_TITLE_FONT,
            FontWeight::Bold,
            label_col_w + track_w,
        );
        draw_mermaid_wrapped_text(
            &mut local_dl,
            Rect::new(
                0.0,
                cursor_y,
                label_col_w + track_w,
                title_wrap.get_total_h(),
            ),
            &title_wrap,
            TL_TITLE_FONT,
            FontWeight::Bold,
            palette.get_foreground(),
            TextAlign::Left,
        );
        cursor_y += title_wrap.get_total_h() + 14.0;
    }
    let axis_header_y: f32 = cursor_y;
    let tick_count: usize = 5;
    let mut tick_xs: Vec<f32> = Vec::with_capacity(tick_count);
    let mut last_tick_right: f32 = f32::NEG_INFINITY;
    for tick in 0..tick_count {
        let frac: f32 = (tick as f32) / ((tick_count - 1) as f32);
        let tx: f32 = track_x + frac * track_w;
        tick_xs.push(tx);
        let day_val: f32 = frac * max_end;
        let lbl: String = format!("Day {:.0}", day_val.round());
        let lw: f32 = mermaid_measure_line_width(&lbl, TL_SMALL_FONT, FontWeight::Medium);
        let lx: f32 = if tick == 0 {
            tx
        } else if tick + 1 == tick_count {
            tx - lw
        } else {
            tx - lw * 0.5
        };
        if lx >= last_tick_right + GANTT_TICK_MIN_GAP {
            let drawn: Rect = draw_mermaid_single_line(
                &mut local_dl,
                Rect::new(lx, axis_header_y, lw, 16.0),
                &lbl,
                TL_SMALL_FONT,
                FontWeight::Medium,
                eva.get_line_number(),
                TextAlign::Left,
            );
            last_tick_right = drawn.right();
        }
    }
    let grid_top_y: f32 = axis_header_y + 22.0;
    local_dl.push(DrawCommand::Line {
        from: Point::new(track_x, grid_top_y),
        to: Point::new(track_x + track_w, grid_top_y),
        color: eva.get_border(),
        width: 1.2,
    });
    let mut row_positions: Vec<(Option<String>, f32, f32)> =
        Vec::with_capacity(gantt.get_tasks().len());
    let mut scan_y: f32 = grid_top_y + 10.0;
    let mut last_sec: &str = "";
    for (idx, task) in gantt.get_tasks().iter().enumerate() {
        let sec_header: Option<String> = if task.get_section().as_str() != last_sec {
            last_sec = task.get_section().as_str();
            let header_y: f32 = scan_y;
            scan_y += 24.0;
            let _: f32 = header_y;
            Some(task.get_section().clone())
        } else {
            None
        };
        let row_h: f32 = (task_wrapped[idx].get_total_h() + 12.0).max(32.0);
        row_positions.push((sec_header, scan_y, row_h));
        scan_y += row_h + 4.0;
    }
    let grid_bottom_y: f32 = scan_y;
    for &tx in tick_xs.iter() {
        local_dl.push(DrawCommand::Line {
            from: Point::new(tx, grid_top_y),
            to: Point::new(tx, grid_bottom_y),
            color: eva.get_border().with_alpha(115),
            width: 1.0,
        });
    }
    for (idx, task) in gantt.get_tasks().iter().enumerate() {
        let (sec_opt, row_y, row_h): &(Option<String>, f32, f32) = &row_positions[idx];
        if let Some(sec_name) = sec_opt {
            let _: Rect = draw_mermaid_single_line(
                &mut local_dl,
                Rect::new(0.0, *row_y - 24.0, label_col_w, 20.0),
                sec_name,
                TL_SECTION_FONT,
                FontWeight::Bold,
                eva.get_keyword(),
                TextAlign::Left,
            );
        }
        draw_mermaid_wrapped_text(
            &mut local_dl,
            Rect::new(10.0, *row_y, label_col_w - 14.0, *row_h),
            &task_wrapped[idx],
            TL_ITEM_FONT,
            FontWeight::Medium,
            eva.get_foreground(),
            TextAlign::Left,
        );
        let bar_cy: f32 = *row_y + *row_h * 0.5;
        let bx: f32 = track_x + (task.get_start_unit() / max_end) * track_w;
        if task.get_status() == MermaidGanttStatus::Milestone {
            let mx: f32 = bx.max(track_x + 9.0);
            let pts: [Point; 4] = [
                Point::new(mx, bar_cy - 8.5),
                Point::new(mx + 8.5, bar_cy),
                Point::new(mx, bar_cy + 8.5),
                Point::new(mx - 8.5, bar_cy),
            ];
            mermaid_draw_polygon(
                &mut local_dl,
                &pts,
                eva.get_control(),
                eva.get_control(),
                1.2,
            );
            let ms_w: f32 = mermaid_measure_line_width(
                GANTT_MILESTONE_TAG,
                TL_SMALL_FONT,
                FontWeight::SemiBold,
            );
            let ms_pill: Rect = Rect::new(mx + 12.0, bar_cy - 9.0, ms_w + 10.0, 18.0);
            local_dl.push(DrawCommand::FillRoundedRect {
                rect: ms_pill,
                color: eva.get_background(),
                radius: CornerRadius::all(4.0),
                border: Border::default(),
            });
            let _: Rect = draw_mermaid_single_line(
                &mut local_dl,
                Rect::new(mx + 17.0, bar_cy - 8.0, ms_w + 4.0, 16.0),
                GANTT_MILESTONE_TAG,
                TL_SMALL_FONT,
                FontWeight::SemiBold,
                eva.get_control(),
                TextAlign::Left,
            );
        } else {
            let bar_w: f32 = ((task.get_duration_unit() / max_end) * track_w).max(22.0);
            let bar_h: f32 = 22.0;
            let bar_r: Rect = Rect::new(bx, bar_cy - bar_h * 0.5, bar_w, bar_h);
            let bar_col: Color = match task.get_status() {
                MermaidGanttStatus::Done => eva.get_diff_add(),
                MermaidGanttStatus::Active => eva.get_function(),
                MermaidGanttStatus::Critical => eva.get_diff_del(),
                MermaidGanttStatus::Normal | MermaidGanttStatus::Milestone => eva.get_operator(),
            };
            local_dl.push(DrawCommand::FillRoundedRect {
                rect: bar_r,
                color: bar_col,
                radius: CornerRadius::all(5.0),
                border: Border::default(),
            });
            let dur_tag: String = format!("{:.0}d", task.get_duration_unit().max(1.0).round());
            let tag_w: f32 = mermaid_measure_line_width(&dur_tag, TL_SMALL_FONT, FontWeight::Bold);
            if tag_w + 12.0 <= bar_w {
                let text_col: Color = mermaid_contrast_text_color(
                    bar_col,
                    Color::rgb(250, 250, 252),
                    Color::rgb(15, 23, 42),
                );
                let _: Rect = draw_mermaid_single_line(
                    &mut local_dl,
                    bar_r,
                    &dur_tag,
                    TL_SMALL_FONT,
                    FontWeight::Bold,
                    text_col,
                    TextAlign::Center,
                );
            } else {
                let tag_pill: Rect = Rect::new(
                    bar_r.right() + 5.0,
                    bar_r.get_y() + 2.0,
                    tag_w + 10.0,
                    bar_h - 4.0,
                );
                local_dl.push(DrawCommand::FillRoundedRect {
                    rect: tag_pill,
                    color: eva.get_background(),
                    radius: CornerRadius::all(4.0),
                    border: Border::default(),
                });
                let _: Rect = draw_mermaid_single_line(
                    &mut local_dl,
                    Rect::new(bar_r.right() + 9.0, bar_r.get_y(), tag_w + 4.0, bar_h),
                    &dur_tag,
                    TL_SMALL_FONT,
                    FontWeight::SemiBold,
                    eva.get_foreground(),
                    TextAlign::Left,
                );
            }
        }
    }
    take(local_dl.get_mut_commands())
}

/// Builds local-space zero-overlap vector draw commands for a Mermaid `timeline` diagram.
///
/// # Arguments
///
/// - `&MermaidTimeline` - Parsed timeline diagram AST.
/// - `ThemeTokens` - Active theme tokens.
/// - `CodeThemePalette` - Resolved Eva palette.
///
/// # Returns
///
/// - `Vec<DrawCommand>` - Local-space draw commands ready for exact union-bounds normalization.
#[must_use]
pub(crate) fn build_timeline_commands(
    tl: &MermaidTimeline,
    tokens: ThemeTokens,
    eva: CodeThemePalette,
) -> Vec<DrawCommand> {
    let palette: ThemePalette = tokens.get_palette();
    let count: usize = tl.get_events().len();
    if count == 0 {
        return Vec::new();
    }
    let mut cols: Vec<TimelineColMetrics> = Vec::with_capacity(count);
    let mut period_h: f32 = 36.0;
    let mut has_sections: bool = false;
    for ev in tl.get_events().iter() {
        if !ev.get_section().is_empty() {
            has_sections = true;
        }
        let pw: MermaidWrappedText = mermaid_wrap_text(
            ev.get_period(),
            TL_SECTION_FONT,
            FontWeight::Bold,
            TIMELINE_COL_WRAP_W,
        );
        period_h = period_h.max((pw.get_total_h() + 16.0).ceil());
        let mut max_w: f32 = pw.get_max_line_w();
        let mut iw_vec: Vec<MermaidWrappedText> = Vec::with_capacity(ev.get_items().len());
        let mut ih_vec: Vec<f32> = Vec::with_capacity(ev.get_items().len());
        for item in ev.get_items().iter() {
            let iw: MermaidWrappedText =
                mermaid_wrap_text(item, TL_ITEM_FONT, FontWeight::Normal, TIMELINE_COL_WRAP_W);
            max_w = max_w.max(iw.get_max_line_w());
            ih_vec.push((iw.get_total_h() + 14.0).max(28.0).ceil());
            iw_vec.push(iw);
        }
        let mut m: TimelineColMetrics = TimelineColMetrics::default();
        m.set_col_w((max_w + 26.0).max(138.0).ceil())
            .set_period_wrapped(pw)
            .set_item_wrapped(iw_vec)
            .set_item_heights(ih_vec);
        cols.push(m);
    }
    let mut col_xs: Vec<f32> = Vec::with_capacity(count);
    let mut cur_x: f32 = 0.0;
    for (idx, col) in cols.iter().enumerate() {
        col_xs.push(cur_x);
        cur_x += col.get_col_w();
        if idx + 1 < count {
            cur_x += TIMELINE_COL_GAP;
        }
    }
    let total_w: f32 = cur_x;
    let mut local_dl: DisplayList = DisplayList::default();
    let mut cursor_y: f32 = 0.0;
    if !tl.get_title().is_empty() {
        let title_wrap: MermaidWrappedText = mermaid_wrap_text(
            tl.get_title(),
            TL_TITLE_FONT,
            FontWeight::Bold,
            total_w.max(240.0),
        );
        draw_mermaid_wrapped_text(
            &mut local_dl,
            Rect::new(0.0, cursor_y, total_w, title_wrap.get_total_h()),
            &title_wrap,
            TL_TITLE_FONT,
            FontWeight::Bold,
            palette.get_foreground(),
            TextAlign::Center,
        );
        cursor_y += title_wrap.get_total_h() + 14.0;
    }
    if has_sections {
        let mut sec_spans: Vec<(usize, f32, f32, MermaidWrappedText)> = Vec::new();
        let mut sec_h: f32 = 24.0;
        let mut idx: usize = 0;
        while idx < count {
            let sec_name: &str = tl.get_events()[idx].get_section().as_str();
            let mut end_idx: usize = idx;
            while end_idx + 1 < count
                && tl.get_events()[end_idx + 1].get_section().as_str() == sec_name
            {
                end_idx += 1;
            }
            if !sec_name.is_empty() {
                let sx: f32 = col_xs[idx];
                let sr: f32 = col_xs[end_idx] + cols[end_idx].get_col_w();
                let sec_wrap: MermaidWrappedText = mermaid_wrap_text(
                    sec_name,
                    TL_SMALL_FONT,
                    FontWeight::Bold,
                    (sr - sx - 16.0).max(40.0),
                );
                sec_h = sec_h.max((sec_wrap.get_total_h() + 10.0).ceil());
                sec_spans.push((idx, sx, sr, sec_wrap));
            }
            idx = end_idx + 1;
        }
        for (start_i, sx, sr, sec_wrap) in sec_spans.into_iter() {
            let sec_col: Color =
                Color::hex(MERMAID_PIE_PALETTE[start_i % MERMAID_PIE_PALETTE.len()]);
            let pill_r: Rect = Rect::new(sx, cursor_y, sr - sx, sec_h);
            local_dl.push(DrawCommand::FillRoundedRect {
                rect: pill_r,
                color: sec_col.with_alpha(26),
                radius: CornerRadius::all(6.0),
                border: Border::new(1.1, sec_col.with_alpha(160)),
            });
            draw_mermaid_wrapped_text(
                &mut local_dl,
                pill_r,
                &sec_wrap,
                TL_SMALL_FONT,
                FontWeight::Bold,
                sec_col,
                TextAlign::Center,
            );
        }
        cursor_y += sec_h + 12.0;
    }
    let period_y: f32 = cursor_y;
    let spine_y: f32 = period_y + period_h + 18.0;
    let first_cx: f32 = col_xs[0] + cols[0].get_col_w() * 0.5;
    let last_cx: f32 = col_xs[count - 1] + cols[count - 1].get_col_w() * 0.5;
    if count > 1 {
        local_dl.push(DrawCommand::Line {
            from: Point::new(first_cx, spine_y),
            to: Point::new(last_cx, spine_y),
            color: eva.get_border(),
            width: 2.0,
        });
    }
    for (idx, col) in cols.iter().enumerate() {
        let col_col: Color = Color::hex(MERMAID_PIE_PALETTE[idx % MERMAID_PIE_PALETTE.len()]);
        let px: f32 = col_xs[idx];
        let pw: f32 = col.get_col_w();
        let cx: f32 = px + pw * 0.5;
        let period_r: Rect = Rect::new(px, period_y, pw, period_h);
        local_dl.push(DrawCommand::FillRoundedRect {
            rect: period_r,
            color: col_col.with_alpha(38),
            radius: CornerRadius::all(8.0),
            border: Border::new(1.5, col_col),
        });
        draw_mermaid_wrapped_text(
            &mut local_dl,
            Rect::new(px + 8.0, period_y, pw - 16.0, period_h),
            col.get_period_wrapped(),
            TL_SECTION_FONT,
            FontWeight::Bold,
            palette.get_foreground(),
            TextAlign::Center,
        );
        local_dl.push(DrawCommand::Line {
            from: Point::new(cx, period_r.bottom()),
            to: Point::new(cx, spine_y - 5.0),
            color: col_col.with_alpha(180),
            width: 1.4,
        });
        local_dl.push(DrawCommand::Circle {
            center: Point::new(cx, spine_y),
            radius: 5.0,
            color: col_col,
        });
        let mut item_y: f32 = spine_y + 18.0;
        if !col.get_item_wrapped().is_empty() {
            local_dl.push(DrawCommand::Line {
                from: Point::new(cx, spine_y + 5.0),
                to: Point::new(cx, item_y),
                color: col_col.with_alpha(150),
                width: 1.2,
            });
        }
        for (ii, iw) in col.get_item_wrapped().iter().enumerate() {
            let ih: f32 = col.get_item_heights()[ii];
            let card_r: Rect = Rect::new(px, item_y, pw, ih);
            local_dl.push(DrawCommand::FillRoundedRect {
                rect: card_r,
                color: palette.get_card(),
                radius: CornerRadius::all(6.0),
                border: Border::new(1.0, eva.get_border()),
            });
            draw_mermaid_wrapped_text(
                &mut local_dl,
                Rect::new(px + 8.0, item_y, pw - 16.0, ih),
                iw,
                TL_ITEM_FONT,
                FontWeight::Normal,
                eva.get_foreground(),
                TextAlign::Center,
            );
            item_y += ih + TIMELINE_ITEM_GAP;
        }
    }
    take(local_dl.get_mut_commands())
}

/// Recursively computes exact vertical subtree span for each node in a Mindmap tree.
///
/// # Arguments
///
/// - `usize` - Current node index.
/// - `&mut [MindmapTreeNode]` - Mutable Mindmap tree table.
///
/// # Returns
///
/// - `f32` - Total vertical height span owned by subtree `idx`.
fn compute_mindmap_subtree_span(idx: usize, tree: &mut [MindmapTreeNode]) -> f32 {
    let children: Vec<usize> = tree[idx].get_children().clone();
    if children.is_empty() {
        let h: f32 = tree[idx].get_height();
        tree[idx].set_subtree_span(h);
        return h;
    }
    let mut sum_h: f32 = 0.0;
    for (pos, &child_idx) in children.iter().enumerate() {
        sum_h += compute_mindmap_subtree_span(child_idx, tree);
        if pos + 1 < children.len() {
            sum_h += MINDMAP_ROW_GAP;
        }
    }
    let span: f32 = sum_h.max(tree[idx].get_height());
    tree[idx].set_subtree_span(span);
    span
}

/// Assigns disjoint vertical positions top-down to every Mindmap node centered over its children.
///
/// # Arguments
///
/// - `usize` - Current node index.
/// - `f32` - Top Y coordinate of the vertical band assigned to `idx`.
/// - `&[MindmapTreeNode]` - Measured Mindmap tree table.
/// - `&[f32]` - Column X coordinate indexed by node depth.
/// - `&[MermaidMindmapNode]` - Original parsed Mindmap nodes.
/// - `&mut [Rect]` - Output per-node bounding rectangles.
fn assign_mindmap_rects(
    idx: usize,
    band_top: f32,
    tree: &[MindmapTreeNode],
    depth_xs: &[f32],
    nodes: &[MermaidMindmapNode],
    rects: &mut [Rect],
) {
    let node_info: &MindmapTreeNode = &tree[idx];
    let depth: usize = nodes[idx].get_depth();
    let x: f32 = depth_xs[depth];
    let w: f32 = node_info.get_width();
    let h: f32 = node_info.get_height();
    let children: &[usize] = node_info.get_children();
    if children.is_empty() {
        let cy: f32 = band_top + node_info.get_subtree_span() * 0.5;
        rects[idx] = Rect::new(x, cy - h * 0.5, w, h);
        return;
    }
    let children_total: f32 = children
        .iter()
        .map(|&c_idx: &usize| tree[c_idx].get_subtree_span())
        .sum::<f32>()
        + (children.len().saturating_sub(1) as f32) * MINDMAP_ROW_GAP;
    let mut child_cursor: f32 = band_top + (node_info.get_subtree_span() - children_total) * 0.5;
    for &c_idx in children.iter() {
        assign_mindmap_rects(c_idx, child_cursor, tree, depth_xs, nodes, rects);
        child_cursor += tree[c_idx].get_subtree_span() + MINDMAP_ROW_GAP;
    }
    let first_r: Rect = rects[children[0]];
    let last_r: Rect = rects[children[children.len() - 1]];
    let first_cy: f32 = first_r.get_y() + first_r.get_height() * 0.5;
    let last_cy: f32 = last_r.get_y() + last_r.get_height() * 0.5;
    let parent_cy: f32 = (first_cy + last_cy) * 0.5;
    rects[idx] = Rect::new(x, parent_cy - h * 0.5, w, h);
}

/// Builds local-space zero-overlap vector draw commands for a Mermaid `mindmap` diagram.
///
/// # Arguments
///
/// - `&MermaidMindmap` - Parsed mindmap AST.
/// - `ThemeTokens` - Active theme tokens.
/// - `CodeThemePalette` - Resolved Eva palette.
///
/// # Returns
///
/// - `Vec<DrawCommand>` - Local-space draw commands ready for exact union-bounds normalization.
#[must_use]
pub(crate) fn build_mindmap_commands(
    mm: &MermaidMindmap,
    tokens: ThemeTokens,
    eva: CodeThemePalette,
) -> Vec<DrawCommand> {
    let palette: ThemePalette = tokens.get_palette();
    let count: usize = mm.get_nodes().len();
    if count == 0 {
        return Vec::new();
    }
    let mut max_depth: usize = 0;
    let mut tree: Vec<MindmapTreeNode> = Vec::with_capacity(count);
    let mut parent_stack: Vec<(usize, usize)> = Vec::new();
    let mut roots: Vec<usize> = Vec::new();
    for (idx, node) in mm.get_nodes().iter().enumerate() {
        let depth: usize = node.get_depth();
        max_depth = max_depth.max(depth);
        let eff_shape: MermaidNodeShape = if depth == 0 && node.get_shape() == MermaidNodeShape::Box
        {
            MermaidNodeShape::Stadium
        } else {
            node.get_shape()
        };
        let (sz, wrapped): (Size, MermaidWrappedText) = if depth == 0 {
            let (base_sz, _): (Size, MermaidWrappedText) =
                mermaid_measure_node_box(eff_shape, node.get_label());
            let root_wrap: MermaidWrappedText = mermaid_wrap_text(
                node.get_label(),
                12.0,
                FontWeight::Bold,
                mermaid_node_wrap_width(eff_shape),
            );
            let mut w: f32 = base_sz
                .get_width()
                .max((root_wrap.get_max_line_w() + 34.0).ceil());
            let mut h: f32 = base_sz
                .get_height()
                .max((root_wrap.get_total_h() + 20.0).ceil());
            if matches!(
                eff_shape,
                MermaidNodeShape::Circle | MermaidNodeShape::DoubleCircle
            ) {
                let diag: f32 =
                    (root_wrap.get_max_line_w() + 22.0).hypot(root_wrap.get_total_h() + 22.0);
                let diam: f32 = w.max(h).max(diag.ceil());
                w = diam;
                h = diam;
            }
            (Size::new(w, h), root_wrap)
        } else {
            mermaid_measure_node_box(eff_shape, node.get_label())
        };
        while let Some(&(pd, _)) = parent_stack.last() {
            if pd >= depth {
                let _: Option<(usize, usize)> = parent_stack.pop();
            } else {
                break;
            }
        }
        let parent_idx: Option<usize> = parent_stack.last().map(|&(_, pidx): &(usize, usize)| pidx);
        let mut tn: MindmapTreeNode = MindmapTreeNode::default();
        tn.set_parent(parent_idx)
            .set_width(sz.get_width())
            .set_height(sz.get_height())
            .set_wrapped(wrapped);
        tree.push(tn);
        if let Some(pidx) = parent_idx {
            tree[pidx].get_mut_children().push(idx);
        } else {
            roots.push(idx);
        }
        parent_stack.push((depth, idx));
    }
    let mut depth_max_w: Vec<f32> = vec![0.0; max_depth + 1];
    for (idx, node) in mm.get_nodes().iter().enumerate() {
        let d: usize = node.get_depth();
        depth_max_w[d] = depth_max_w[d].max(tree[idx].get_width());
    }
    let mut depth_xs: Vec<f32> = vec![0.0; max_depth + 1];
    let mut cur_x: f32 = 0.0;
    for d in 0..=max_depth {
        depth_xs[d] = cur_x;
        cur_x += depth_max_w[d] + MINDMAP_COL_GAP;
    }
    let mut rects: Vec<Rect> = vec![Rect::default(); count];
    let mut root_y: f32 = 0.0;
    for &r_idx in roots.iter() {
        let span: f32 = compute_mindmap_subtree_span(r_idx, &mut tree);
        assign_mindmap_rects(r_idx, root_y, &tree, &depth_xs, mm.get_nodes(), &mut rects);
        root_y += span + MINDMAP_ROW_GAP * 2.0;
    }
    let mut local_dl: DisplayList = DisplayList::default();
    for (p_idx, tn) in tree.iter().enumerate() {
        if tn.get_children().is_empty() {
            continue;
        }
        let p_rect: Rect = rects[p_idx];
        let p_depth: usize = mm.get_nodes()[p_idx].get_depth();
        let bus_x: f32 = depth_xs[p_depth] + depth_max_w[p_depth] + MINDMAP_COL_GAP * 0.45;
        let p_cy: f32 = p_rect.get_y() + p_rect.get_height() * 0.5;
        let trunk_col: Color = Color::hex(MERMAID_PIE_PALETTE[p_depth % MERMAID_PIE_PALETTE.len()]);
        local_dl.push(DrawCommand::Line {
            from: Point::new(p_rect.right(), p_cy),
            to: Point::new(bus_x, p_cy),
            color: trunk_col,
            width: 1.6,
        });
        let first_c: Rect = rects[tn.get_children()[0]];
        let last_c: Rect = rects[tn.get_children()[tn.get_children().len() - 1]];
        let min_y: f32 = (first_c.get_y() + first_c.get_height() * 0.5).min(p_cy);
        let max_y: f32 = (last_c.get_y() + last_c.get_height() * 0.5).max(p_cy);
        if (max_y - min_y).abs() > 0.5 {
            local_dl.push(DrawCommand::Line {
                from: Point::new(bus_x, min_y),
                to: Point::new(bus_x, max_y),
                color: trunk_col,
                width: 1.6,
            });
        }
        for &c_idx in tn.get_children().iter() {
            let c_rect: Rect = rects[c_idx];
            let c_cy: f32 = c_rect.get_y() + c_rect.get_height() * 0.5;
            let branch_col: Color =
                Color::hex(MERMAID_PIE_PALETTE[(p_depth + 1) % MERMAID_PIE_PALETTE.len()]);
            local_dl.push(DrawCommand::Line {
                from: Point::new(bus_x, c_cy),
                to: Point::new(c_rect.get_x(), c_cy),
                color: branch_col,
                width: 1.6,
            });
        }
    }
    for (idx, node) in mm.get_nodes().iter().enumerate() {
        let nr: Rect = rects[idx];
        let depth: usize = node.get_depth();
        let accent: Color = Color::hex(MERMAID_PIE_PALETTE[depth % MERMAID_PIE_PALETTE.len()]);
        let fill: Color = if depth == 0 {
            accent.with_alpha(44)
        } else {
            palette.get_card()
        };
        let font_sz: f32 = if depth == 0 {
            12.0
        } else {
            mermaid_node_font_size(node.get_shape())
        };
        let weight: FontWeight = if depth == 0 {
            FontWeight::Bold
        } else {
            FontWeight::SemiBold
        };
        match node.get_shape() {
            MermaidNodeShape::Circle | MermaidNodeShape::DoubleCircle => {
                let cx: f32 = nr.get_x() + nr.get_width() * 0.5;
                let cy: f32 = nr.get_y() + nr.get_height() * 0.5;
                let rad: f32 = nr.get_width().min(nr.get_height()) * 0.5;
                local_dl.push(DrawCommand::Circle {
                    center: Point::new(cx, cy),
                    radius: rad,
                    color: accent,
                });
                local_dl.push(DrawCommand::Circle {
                    center: Point::new(cx, cy),
                    radius: (rad - 1.8).max(2.0),
                    color: fill,
                });
                if node.get_shape() == MermaidNodeShape::DoubleCircle {
                    local_dl.push(DrawCommand::Circle {
                        center: Point::new(cx, cy),
                        radius: (rad - 4.6).max(2.0),
                        color: accent,
                    });
                    local_dl.push(DrawCommand::Circle {
                        center: Point::new(cx, cy),
                        radius: (rad - 6.1).max(1.5),
                        color: fill,
                    });
                }
            }
            MermaidNodeShape::Hexagon | MermaidNodeShape::Diamond => {
                let poly: Vec<Point> = mermaid_shape_polygon(nr, node.get_shape());
                mermaid_draw_polygon(&mut local_dl, &poly, fill, accent, 1.5);
            }
            _ => {
                let rad: f32 = if depth == 0 || node.get_shape() == MermaidNodeShape::Stadium {
                    nr.get_height() * 0.5
                } else {
                    8.0
                };
                local_dl.push(DrawCommand::FillRoundedRect {
                    rect: nr,
                    color: fill,
                    radius: CornerRadius::all(rad),
                    border: Border::new(1.5, accent),
                });
            }
        }
        draw_mermaid_wrapped_text(
            &mut local_dl,
            nr,
            tree[idx].get_wrapped(),
            font_sz,
            weight,
            palette.get_foreground(),
            TextAlign::Center,
        );
    }
    let _: CodeThemePalette = eva;
    take(local_dl.get_mut_commands())
}

/// Builds local-space zero-overlap vector draw commands for a Mermaid `gitGraph` diagram.
///
/// # Arguments
///
/// - `&MermaidGitGraph` - Parsed git branch history AST.
/// - `ThemeTokens` - Active theme tokens.
/// - `CodeThemePalette` - Resolved Eva palette.
///
/// # Returns
///
/// - `Vec<DrawCommand>` - Local-space draw commands ready for exact union-bounds normalization.
#[must_use]
pub(crate) fn build_gitgraph_commands(
    git: &MermaidGitGraph,
    tokens: ThemeTokens,
    eva: CodeThemePalette,
) -> Vec<DrawCommand> {
    let palette: ThemePalette = tokens.get_palette();
    let b_cnt: usize = git.get_branches().len();
    if b_cnt == 0 {
        return Vec::new();
    }
    let mut max_branch_w: f32 = 64.0;
    for bname in git.get_branches().iter() {
        let bw: f32 = mermaid_measure_line_width(bname, GIT_BRANCH_FONT, FontWeight::Bold);
        max_branch_w = max_branch_w.max(bw);
    }
    let branch_pill_w: f32 = (max_branch_w + 22.0).max(84.0).ceil();
    let branch_pill_h: f32 = 24.0;
    let rail_start_x: f32 = branch_pill_w + 26.0;
    let c_cnt: usize = git.get_commits().len();
    let mut id_widths: Vec<f32> = Vec::with_capacity(c_cnt);
    let mut tag_widths: Vec<f32> = Vec::with_capacity(c_cnt);
    let mut half_extents: Vec<f32> = Vec::with_capacity(c_cnt);
    let mut lane_has_tag: Vec<bool> = vec![false; b_cnt];
    for commit in git.get_commits().iter() {
        let id_w: f32 =
            mermaid_measure_line_width(commit.get_id(), TL_SMALL_FONT, FontWeight::Medium);
        let tag_w: f32 = if commit.get_tag().is_empty() {
            0.0
        } else {
            (mermaid_measure_line_width(commit.get_tag(), GIT_TAG_FONT, FontWeight::Bold) + 14.0)
                .max(36.0)
        };
        if tag_w > 0.0 && commit.get_lane() < b_cnt {
            lane_has_tag[commit.get_lane()] = true;
        }
        let half_e: f32 = (id_w * 0.5 + 8.0)
            .max(tag_w * 0.5 + 8.0)
            .max(GIT_COMMIT_HL_RADIUS + 6.0);
        id_widths.push(id_w);
        tag_widths.push(tag_w);
        half_extents.push(half_e);
    }
    let mut commit_xs: Vec<f32> = Vec::with_capacity(c_cnt);
    for ci in 0..c_cnt {
        let cx: f32 = if ci == 0 {
            rail_start_x + half_extents[0] + 10.0
        } else {
            let step: f32 =
                (half_extents[ci - 1] + half_extents[ci] + 16.0).max(GIT_MIN_COMMIT_STEP);
            commit_xs[ci - 1] + step
        };
        commit_xs.push(cx);
    }
    let track_end_x: f32 = commit_xs
        .last()
        .copied()
        .map(|last_x: f32| last_x + half_extents[c_cnt - 1] + 18.0)
        .unwrap_or(rail_start_x + 120.0);
    let mut lane_ys: Vec<f32> = Vec::with_capacity(b_cnt);
    let mut cursor_y: f32 = 0.0;
    for &has_tag in lane_has_tag.iter() {
        let above_pad: f32 = if has_tag { 36.0 } else { 18.0 };
        let below_pad: f32 = 34.0;
        let ly: f32 = cursor_y + above_pad;
        lane_ys.push(ly);
        cursor_y = ly + below_pad + 12.0;
    }
    let mut positions: Vec<Point> = Vec::with_capacity(c_cnt);
    let mut lane_min_x: Vec<f32> = vec![f32::INFINITY; b_cnt];
    let mut lane_max_x: Vec<f32> = vec![f32::NEG_INFINITY; b_cnt];
    for (ci, commit) in git.get_commits().iter().enumerate() {
        let lane_idx: usize = commit.get_lane().min(b_cnt - 1);
        let pt: Point = Point::new(commit_xs[ci], lane_ys[lane_idx]);
        positions.push(pt);
        lane_min_x[lane_idx] = lane_min_x[lane_idx].min(pt.get_x());
        lane_max_x[lane_idx] = lane_max_x[lane_idx].max(pt.get_x());
    }
    let mut fork_slots: Vec<usize> = vec![0; c_cnt];
    let mut merge_slots: Vec<usize> = vec![0; c_cnt];
    let mut fork_elbows: Vec<Option<(usize, f32)>> = vec![None; c_cnt];
    let mut merge_joins: Vec<Option<(usize, usize, f32)>> = vec![None; c_cnt];
    for (ci, commit) in git.get_commits().iter().enumerate() {
        let lane_idx: usize = commit.get_lane().min(b_cnt - 1);
        let pt: Point = positions[ci];
        if let Some(pidx) = commit.get_parent_idx()
            && let Some(&prev_pt) = positions.get(pidx)
            && (prev_pt.get_y() - pt.get_y()).abs() >= 0.5
        {
            let next_i: usize = (pidx + 1).min(ci);
            let gap_l: f32 = commit_xs[pidx] + half_extents[pidx] + 2.0;
            let gap_r: f32 = commit_xs[next_i] - half_extents[next_i] - 2.0;
            let slot: usize = fork_slots[pidx];
            fork_slots[pidx] += 1;
            let elbow_x: f32 = if gap_r > gap_l {
                let mid: f32 = (gap_l + gap_r) * 0.5;
                let off: f32 = ((slot as f32) * 3.0).min((gap_r - gap_l) * 0.4);
                (mid + off).clamp(gap_l, gap_r)
            } else {
                (prev_pt.get_x() + commit_xs[next_i]) * 0.5
            };
            lane_min_x[lane_idx] = lane_min_x[lane_idx].min(elbow_x);
            fork_elbows[ci] = Some((pidx, elbow_x));
        }
        if let Some(src_lane) = commit.get_merge_from_lane()
            && let Some(src_i) = (0..ci)
                .rev()
                .find(|&prev_i: &usize| git.get_commits()[prev_i].get_lane() == src_lane)
        {
            let prev_i: usize = ci.saturating_sub(1);
            let gap_l: f32 = commit_xs[prev_i] + half_extents[prev_i] + 2.0;
            let gap_r: f32 = commit_xs[ci] - half_extents[ci] - 2.0;
            let slot: usize = merge_slots[ci];
            merge_slots[ci] += 1;
            let join_x: f32 = if gap_r > gap_l {
                let mid: f32 = (gap_l + gap_r) * 0.5;
                let off: f32 = ((slot as f32) * 3.0).min((gap_r - gap_l) * 0.4);
                (mid - off).clamp(gap_l, gap_r)
            } else {
                (positions[src_i].get_x() + pt.get_x()) * 0.5
            };
            if src_lane < b_cnt {
                lane_max_x[src_lane] = lane_max_x[src_lane].max(join_x);
            }
            merge_joins[ci] = Some((src_lane, src_i, join_x));
        }
    }
    let mut local_dl: DisplayList = DisplayList::default();
    for (bi, bname) in git.get_branches().iter().enumerate() {
        let ly: f32 = lane_ys[bi];
        let col: Color = Color::hex(MERMAID_PIE_PALETTE[bi % MERMAID_PIE_PALETTE.len()]);
        let pill_r: Rect = Rect::new(0.0, ly - branch_pill_h * 0.5, branch_pill_w, branch_pill_h);
        local_dl.push(DrawCommand::FillRoundedRect {
            rect: pill_r,
            color: col.with_alpha(36),
            radius: CornerRadius::all(6.0),
            border: Border::new(1.2, col),
        });
        let _: Rect = draw_mermaid_single_line(
            &mut local_dl,
            Rect::new(6.0, pill_r.get_y(), branch_pill_w - 12.0, branch_pill_h),
            bname,
            GIT_BRANCH_FONT,
            FontWeight::Bold,
            palette.get_foreground(),
            TextAlign::Center,
        );
        if bi == 0 {
            local_dl.push(DrawCommand::Line {
                from: Point::new(rail_start_x - 10.0, ly),
                to: Point::new(track_end_x, ly),
                color: col.with_alpha(110),
                width: 2.0,
            });
        } else if lane_min_x[bi].is_finite() && lane_max_x[bi] >= lane_min_x[bi] {
            let lead_end: f32 = lane_min_x[bi].max(rail_start_x - 10.0);
            if lead_end > rail_start_x - 10.0 {
                local_dl.push(DrawCommand::Line {
                    from: Point::new(rail_start_x - 10.0, ly),
                    to: Point::new(lead_end, ly),
                    color: col.with_alpha(36),
                    width: 1.0,
                });
            }
            local_dl.push(DrawCommand::Line {
                from: Point::new(lane_min_x[bi], ly),
                to: Point::new(lane_max_x[bi], ly),
                color: col.with_alpha(115),
                width: 2.0,
            });
        }
    }
    for (ci, commit) in git.get_commits().iter().enumerate() {
        let lane_idx: usize = commit.get_lane().min(b_cnt - 1);
        let pt: Point = positions[ci];
        let col: Color = Color::hex(MERMAID_PIE_PALETTE[lane_idx % MERMAID_PIE_PALETTE.len()]);
        if let Some((pidx, elbow_x)) = fork_elbows[ci] {
            let prev_pt: Point = positions[pidx];
            local_dl.push(DrawCommand::Line {
                from: prev_pt,
                to: Point::new(elbow_x, prev_pt.get_y()),
                color: col,
                width: 2.2,
            });
            local_dl.push(DrawCommand::Line {
                from: Point::new(elbow_x, prev_pt.get_y()),
                to: Point::new(elbow_x, pt.get_y()),
                color: col,
                width: 2.2,
            });
            local_dl.push(DrawCommand::Line {
                from: Point::new(elbow_x, pt.get_y()),
                to: pt,
                color: col,
                width: 2.2,
            });
        } else if let Some(pidx) = commit.get_parent_idx()
            && let Some(&prev_pt) = positions.get(pidx)
        {
            local_dl.push(DrawCommand::Line {
                from: prev_pt,
                to: pt,
                color: col,
                width: 2.4,
            });
        }
        if let Some((src_lane, src_i, join_x)) = merge_joins[ci] {
            let src_pt: Point = positions[src_i];
            let merge_col: Color =
                Color::hex(MERMAID_PIE_PALETTE[src_lane % MERMAID_PIE_PALETTE.len()]);
            mermaid_draw_dashed_line(
                &mut local_dl,
                src_pt,
                Point::new(join_x, src_pt.get_y()),
                merge_col,
                2.0,
            );
            mermaid_draw_dashed_line(
                &mut local_dl,
                Point::new(join_x, src_pt.get_y()),
                Point::new(join_x, pt.get_y()),
                merge_col,
                2.0,
            );
            mermaid_draw_dashed_line(
                &mut local_dl,
                Point::new(join_x, pt.get_y()),
                pt,
                merge_col,
                2.0,
            );
        }
    }
    for (ci, commit) in git.get_commits().iter().enumerate() {
        let pt: Point = positions[ci];
        let lane_idx: usize = commit.get_lane().min(b_cnt - 1);
        let col: Color = Color::hex(MERMAID_PIE_PALETTE[lane_idx % MERMAID_PIE_PALETTE.len()]);
        let is_hl: bool = commit
            .get_commit_type()
            .eq_ignore_ascii_case(MERMAID_GIT_HIGHLIGHT);
        let is_rev: bool = commit
            .get_commit_type()
            .eq_ignore_ascii_case(MERMAID_GIT_REVERSE);
        let rad: f32 = if is_hl {
            GIT_COMMIT_HL_RADIUS
        } else {
            GIT_COMMIT_RADIUS
        };
        local_dl.push(DrawCommand::Circle {
            center: pt,
            radius: rad,
            color: col,
        });
        if is_rev {
            local_dl.push(DrawCommand::Circle {
                center: pt,
                radius: 4.5,
                color: eva.get_background(),
            });
        }
        let id_w: f32 = id_widths[ci].max(16.0);
        let id_r: Rect = Rect::new(pt.get_x() - id_w * 0.5, pt.get_y() + rad + 6.0, id_w, 15.0);
        local_dl.push(DrawCommand::FillRoundedRect {
            rect: Rect::new(
                id_r.get_x() - 3.0,
                id_r.get_y() - 1.0,
                id_r.get_width() + 6.0,
                17.0,
            ),
            color: eva.get_background(),
            radius: CornerRadius::all(3.0),
            border: Border::default(),
        });
        let _: Rect = draw_mermaid_single_line(
            &mut local_dl,
            id_r,
            commit.get_id(),
            TL_SMALL_FONT,
            FontWeight::Medium,
            eva.get_foreground(),
            TextAlign::Center,
        );
        if tag_widths[ci] > 0.0 {
            let tw: f32 = tag_widths[ci];
            let th: f32 = 18.0;
            let tag_r: Rect = Rect::new(pt.get_x() - tw * 0.5, pt.get_y() - rad - th - 6.0, tw, th);
            local_dl.push(DrawCommand::FillRoundedRect {
                rect: tag_r,
                color: eva.get_header_bg(),
                radius: CornerRadius::all(4.0),
                border: Border::new(1.1, palette.get_warning()),
            });
            let _: Rect = draw_mermaid_single_line(
                &mut local_dl,
                tag_r,
                commit.get_tag(),
                GIT_TAG_FONT,
                FontWeight::Bold,
                palette.get_foreground(),
                TextAlign::Center,
            );
        }
    }
    take(local_dl.get_mut_commands())
}
