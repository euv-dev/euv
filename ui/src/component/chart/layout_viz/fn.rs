use super::*;

/// Renders a squarified area-proportional hierarchical `Treemap` series with group headers and contrast-safe labels.
///
/// # Arguments
///
/// - `&mut DisplayList` - Target draw command buffer.
/// - `Rect` - Active plot rectangle.
/// - `SeriesMeta<'_>` - Series index, name, and color.
/// - `&EuvChartTreemapSeries` - Treemap descriptor.
/// - `&ChartDrawFrame<'_>` - Active chart frame context.
/// - `&mut Vec<EuvChartDatumHit>` - Hit-test output list.
pub(crate) fn render_treemap_series(
    display_list: &mut DisplayList,
    plot: Rect,
    meta: SeriesMeta<'_>,
    tm: &EuvChartTreemapSeries,
    frame: &ChartDrawFrame<'_>,
    hits: &mut Vec<EuvChartDatumHit>,
) {
    if tm.get_nodes().is_empty() {
        return;
    }
    let mut walk: TreemapWalk<'_> = TreemapWalk {
        plot,
        show_headers: tm.get_show_headers(),
        cell_gap: tm.get_cell_gap().clamp(0.0, 8.0),
        corner_radius: tm.get_corner_radius().clamp(0.0, 12.0),
        meta,
        frame,
        hit_idx: 0,
        hits,
    };
    render_treemap_level(
        display_list,
        &mut walk,
        tm.get_nodes(),
        plot,
        frame.get_palette(),
        None,
    );
}

/// Recursively lays out one level of treemap siblings using a squarified slice-and-dice partition.
///
/// # Arguments
///
/// - `&mut DisplayList` - Target draw command buffer.
/// - `&mut TreemapWalk<'_>` - Shared traversal state.
/// - `&[EuvChartHierarchyNode]` - Sibling nodes at this depth.
/// - `Rect` - Bounding rectangle for this sibling group.
/// - `&[Color]` - Categorical palette.
/// - `Option<Color>` - Optional inherited ancestor color.
fn render_treemap_level(
    display_list: &mut DisplayList,
    walk: &mut TreemapWalk<'_>,
    nodes: &[EuvChartHierarchyNode],
    bounds: Rect,
    palette: &[Color],
    inherited: Option<Color>,
) {
    if nodes.is_empty() || bounds.get_width() < 4.0 || bounds.get_height() < 4.0 {
        return;
    }
    let mut indexed: Vec<(usize, f32)> = nodes
        .iter()
        .enumerate()
        .map(
            |(item_index, item_count): (usize, &EuvChartHierarchyNode)| {
                (item_index, item_count.total_value().max(0.0))
            },
        )
        .filter(|&(_, width_val): &(usize, f32)| width_val > 0.0)
        .collect();
    if indexed.is_empty() {
        return;
    }
    indexed.sort_by(|alpha_val: &(usize, f32), blue_val: &(usize, f32)| {
        blue_val
            .1
            .partial_cmp(&alpha_val.1)
            .unwrap_or(Ordering::Equal)
    });
    let rects: Vec<(usize, Rect)> = squarify_rects(&indexed, bounds);
    let pal_len: usize = palette.len().max(1);
    let gap: f32 = walk.cell_gap;
    let hdr_text_h: f32 = measure_chart_text_height(9.5);
    let leaf_name_h: f32 = measure_chart_text_height(10.0);
    let leaf_val_h: f32 = measure_chart_text_height(9.0);
    for (orig_i, raw_rect) in rects.into_iter() {
        let node: &EuvChartHierarchyNode = &nodes[orig_i];
        let inset: f32 = (gap * 0.5)
            .min(raw_rect.get_width() * 0.2)
            .min(raw_rect.get_height() * 0.2);
        let rect: Rect = Rect::new(
            raw_rect.get_x() + inset,
            raw_rect.get_y() + inset,
            (raw_rect.get_width() - inset * 2.0).max(2.0),
            (raw_rect.get_height() - inset * 2.0).max(2.0),
        );
        let base_col: Color = node.color_opt().unwrap_or_else(|| {
            if let Some(anc) = inherited {
                let tint: f32 = (((orig_i % 4) as f32) * 0.08).clamp(0.0, 0.28);
                anc.lerp(Color::hex(0xFFFFFF), tint)
            } else {
                palette[orig_i % pal_len]
            }
        });
        let has_children: bool = !node.get_children().is_empty();
        display_list.push(DrawCommand::FillRoundedRect {
            rect,
            color: if has_children {
                base_col.multiply_alpha(0.28)
            } else {
                base_col
            },
            radius: CornerRadius::all(walk.corner_radius),
            border: Border::new(1.0, base_col.multiply_alpha(0.8)),
        });
        let val: f32 = node.total_value();
        if has_children {
            let header_h: f32 = if walk.show_headers
                && rect.get_height() >= LAYOUT_TREEMAP_HEADER_H + 14.0
                && rect.get_width() >= 24.0
            {
                LAYOUT_TREEMAP_HEADER_H
            } else {
                0.0
            };
            if header_h > 0.0 {
                display_list.push(DrawCommand::FillRoundedRect {
                    rect: Rect::new(rect.get_x(), rect.get_y(), rect.get_width(), header_h),
                    color: base_col,
                    radius: CornerRadius::new(walk.corner_radius, walk.corner_radius, 0.0, 0.0),
                    border: Border::default(),
                });
                let hdr_avail_w: f32 = rect.get_width() - 8.0;
                if let Some(fitted_hdr) =
                    fit_chart_text_to_width(node.get_name(), hdr_avail_w, 9.5, FontWeight::SemiBold)
                {
                    let hdr_sz: Size =
                        measure_chart_text_size(&fitted_hdr, 9.5, FontWeight::SemiBold);
                    let hdr_rect: Rect = Rect::new(
                        rect.get_x() + 4.0,
                        rect.get_y() + ((header_h - hdr_text_h) * 0.5).max(1.0),
                        hdr_sz.get_width().min(hdr_avail_w),
                        hdr_text_h.min(header_h - 1.0),
                    );
                    if hdr_rect.bottom() <= rect.get_y() + header_h + 0.1
                        && walk.frame.try_claim_label(hdr_rect, walk.plot, 1.0)
                    {
                        draw_label(
                            display_list,
                            hdr_rect,
                            fitted_hdr,
                            9.5,
                            FontWeight::SemiBold,
                            TextAlign::Left,
                            contrast_ink_for(base_col),
                        );
                    }
                }
            }
            let inner: Rect = Rect::new(
                rect.get_x() + 2.0,
                rect.get_y() + header_h + 2.0,
                (rect.get_width() - 4.0).max(1.0),
                (rect.get_height() - header_h - 4.0).max(1.0),
            );
            render_treemap_level(
                display_list,
                walk,
                node.get_children(),
                inner,
                palette,
                Some(base_col),
            );
        } else {
            let ink: Color = contrast_ink_for(base_col);
            let inner_w: f32 = rect.get_width() - 8.0;
            let inner_h: f32 = rect.get_height() - 6.0;
            if inner_w >= 16.0
                && inner_h >= leaf_name_h
                && let Some(fitted_name) =
                    fit_chart_text_to_width(node.get_name(), inner_w, 10.0, FontWeight::SemiBold)
            {
                let name_sz: Size =
                    measure_chart_text_size(&fitted_name, 10.0, FontWeight::SemiBold);
                let name_rect: Rect = Rect::new(
                    rect.get_x() + 4.0,
                    rect.get_y() + 3.0,
                    name_sz.get_width().min(inner_w),
                    leaf_name_h,
                );
                if name_rect.bottom() <= rect.bottom() - 2.0
                    && walk.frame.try_claim_label(name_rect, walk.plot, 1.0)
                {
                    draw_label(
                        display_list,
                        name_rect,
                        fitted_name,
                        10.0,
                        FontWeight::SemiBold,
                        TextAlign::Left,
                        ink,
                    );
                    if inner_h >= leaf_name_h + leaf_val_h + 2.0 {
                        let val_text: String = format_chart_number(val, "");
                        if let Some(fitted_val) =
                            fit_chart_text_to_width(&val_text, inner_w, 9.0, FontWeight::Normal)
                        {
                            let val_sz: Size =
                                measure_chart_text_size(&fitted_val, 9.0, FontWeight::Normal);
                            let val_rect: Rect = Rect::new(
                                rect.get_x() + 4.0,
                                name_rect.bottom() + 2.0,
                                val_sz.get_width().min(inner_w),
                                leaf_val_h,
                            );
                            if val_rect.bottom() <= rect.bottom() - 2.0
                                && walk.frame.try_claim_label(val_rect, walk.plot, 1.0)
                            {
                                draw_label(
                                    display_list,
                                    val_rect,
                                    fitted_val,
                                    9.0,
                                    FontWeight::Normal,
                                    TextAlign::Left,
                                    ink.multiply_alpha(0.85),
                                );
                            }
                        }
                    }
                }
            }
            let idx: usize = walk.hit_idx;
            walk.hit_idx += 1;
            walk.hits.push(EuvChartDatumHit::rect_hit(
                (walk.meta.get_index(), walk.meta.get_name().to_string(), idx),
                (node.get_name().clone(), val, format_chart_number(val, "")),
                base_col,
                Point::new(
                    rect.get_x() + rect.get_width() * 0.5,
                    rect.get_y() + rect.get_height() * 0.5,
                ),
                rect,
            ));
        }
    }
}

/// Evaluates the exact worst aspect ratio of a squarified treemap strip from incremental `(sum_area, min_area, max_area)` in `O(1)` time.
///
/// # Arguments
///
/// - `f32` - Total scaled strip area.
/// - `f32` - Minimum tile area in the strip.
/// - `f32` - Maximum tile area in the strip.
/// - `f32` - Squared length of the strip edge (`side * side`).
///
/// # Returns
///
/// - `f32` - Exact worst aspect ratio (`>= 1.0`).
#[must_use]
fn worst_aspect_from_extrema(sum: f32, min_a: f32, max_a: f32, side_sq: f32) -> f32 {
    if sum <= 1e-4 || !min_a.is_finite() {
        return f32::INFINITY;
    }
    let sum2: f32 = sum * sum;
    ((side_sq * max_a) / sum2).max(sum2 / (side_sq * min_a))
}

/// Computes squarified area-proportional rectangles for sorted `(index, weight)` items inside `bounds` in strictly `O(N)` time via incremental strip extrema tracking.
///
/// # Arguments
///
/// - `&[(usize, f32)]` - Descending weight-sorted `(index, positive_weight)` pairs.
/// - `Rect` - Enclosing target rectangle.
///
/// # Returns
///
/// - `Vec<(usize, Rect)>` - Assigned rectangle per item index.
#[must_use]
fn squarify_rects(items: &[(usize, f32)], bounds: Rect) -> Vec<(usize, Rect)> {
    let mut out: Vec<(usize, Rect)> = Vec::with_capacity(items.len());
    let mut rem: Rect = bounds;
    let mut rem_weight: f32 = items
        .iter()
        .map(|&(_, width_val): &(usize, f32)| width_val)
        .sum();
    let mut cursor: usize = 0;
    while cursor < items.len()
        && rem_weight > 1e-6
        && rem.get_width() > 0.5
        && rem.get_height() > 0.5
    {
        let short_side: f32 = rem.get_width().min(rem.get_height()).max(1.0);
        let side_sq: f32 = short_side * short_side;
        let rem_area: f32 = rem.get_width() * rem.get_height();
        let area_scale: f32 = rem_area / rem_weight;
        let mut row_end: usize = cursor + 1;
        let mut row_weight: f32 = items[cursor].1;
        let first_area: f32 = (row_weight * area_scale).max(1e-4);
        let mut row_sum_a: f32 = first_area;
        let mut row_min_a: f32 = first_area;
        let mut row_max_a: f32 = first_area;
        let mut best_worst: f32 =
            worst_aspect_from_extrema(row_sum_a, row_min_a, row_max_a, side_sq);
        while row_end < items.len() {
            let next_item_w: f32 = items[row_end].1;
            let next_area: f32 = (next_item_w * area_scale).max(1e-4);
            let cand_sum: f32 = row_sum_a + next_area;
            let cand_min: f32 = row_min_a.min(next_area);
            let cand_max: f32 = row_max_a.max(next_area);
            let cand_worst: f32 = worst_aspect_from_extrema(cand_sum, cand_min, cand_max, side_sq);
            if cand_worst <= best_worst {
                best_worst = cand_worst;
                row_weight += next_item_w;
                row_sum_a = cand_sum;
                row_min_a = cand_min;
                row_max_a = cand_max;
                row_end += 1;
            } else {
                break;
            }
        }
        let frac: f32 = (row_weight / rem_weight).clamp(0.0, 1.0);
        let vertical_strip: bool = rem.get_width() >= rem.get_height();
        if vertical_strip {
            let strip_w: f32 = rem.get_width() * frac;
            let mut y_cur: f32 = rem.get_y();
            for &(idx, width_val_primary) in items[cursor..row_end].iter() {
                let height_val: f32 = rem.get_height() * (width_val_primary / row_weight.max(1e-6));
                out.push((idx, Rect::new(rem.get_x(), y_cur, strip_w, height_val)));
                y_cur += height_val;
            }
            rem = Rect::new(
                rem.get_x() + strip_w,
                rem.get_y(),
                (rem.get_width() - strip_w).max(0.0),
                rem.get_height(),
            );
        } else {
            let strip_h: f32 = rem.get_height() * frac;
            let mut x_cur: f32 = rem.get_x();
            for &(idx, width_val_secondary) in items[cursor..row_end].iter() {
                let w_px: f32 = rem.get_width() * (width_val_secondary / row_weight.max(1e-6));
                out.push((idx, Rect::new(x_cur, rem.get_y(), w_px, strip_h)));
                x_cur += w_px;
            }
            rem = Rect::new(
                rem.get_x(),
                rem.get_y() + strip_h,
                rem.get_width(),
                (rem.get_height() - strip_h).max(0.0),
            );
        }
        rem_weight = (rem_weight - row_weight).max(0.0);
        cursor = row_end;
    }
    out
}

/// Renders a layered topological `Sankey` flow diagram with smooth cubic Bézier ribbons and collision-free labels.
///
/// # Arguments
///
/// - `&mut DisplayList` - Target draw command buffer.
/// - `Rect` - Active plot rectangle.
/// - `SeriesMeta<'_>` - Series index, name, and color.
/// - `&EuvChartSankeySeries` - Sankey descriptor.
/// - `&ChartDrawFrame<'_>` - Active chart frame context.
/// - `&mut Vec<EuvChartDatumHit>` - Hit-test output list.
pub(crate) fn render_sankey_series(
    display_list: &mut DisplayList,
    plot: Rect,
    meta: SeriesMeta<'_>,
    sankey: &EuvChartSankeySeries,
    frame: &ChartDrawFrame<'_>,
    hits: &mut Vec<EuvChartDatumHit>,
) {
    let nodes: &[EuvChartSankeyNode] = sankey.get_nodes().as_slice();
    if nodes.is_empty() {
        return;
    }
    let mut name_to_idx: HashMap<&str, usize> = HashMap::new();
    for (item_index, item_count) in nodes.iter().enumerate() {
        let _: Option<usize> = name_to_idx.insert(item_count.get_name().as_str(), item_index);
    }
    let n_count: usize = nodes.len();
    let mut raw_edges: Vec<(usize, usize)> = Vec::with_capacity(sankey.get_links().len());
    for link in sankey.get_links().iter() {
        if let (Some(&s_i), Some(&t_i)) = (
            name_to_idx.get(link.get_source().as_str()),
            name_to_idx.get(link.get_target().as_str()),
        ) && s_i != t_i
        {
            raw_edges.push((s_i, t_i));
        }
    }
    let dag_edges: Vec<(usize, usize)> = mermaid_break_cycles_fas(n_count, &raw_edges);
    let mut out_adj: Vec<Vec<usize>> = vec![Vec::new(); n_count];
    let mut in_deg: Vec<usize> = vec![0; n_count];
    for &(s_i, t_i) in dag_edges.iter() {
        out_adj[s_i].push(t_i);
        in_deg[t_i] += 1;
    }
    let mut depths: Vec<usize> = vec![0; n_count];
    for (outer_index, node_entry) in nodes.iter().enumerate() {
        if let Some(delta_val) = node_entry.depth_opt() {
            depths[outer_index] = delta_val;
        }
    }
    let mut topo_q: VecDeque<usize> = VecDeque::with_capacity(n_count);
    for (idx, &deg) in in_deg.iter().enumerate() {
        if deg == 0 {
            topo_q.push_back(idx);
        }
    }
    while let Some(s_i) = topo_q.pop_front() {
        let next_d: usize = (depths[s_i] + 1).min(n_count);
        for &t_i in out_adj[s_i].iter() {
            if nodes[t_i].depth_opt().is_none() && depths[t_i] < next_d {
                depths[t_i] = next_d;
            }
            in_deg[t_i] = in_deg[t_i].saturating_sub(1);
            if in_deg[t_i] == 0 {
                topo_q.push_back(t_i);
            }
        }
    }
    let mut in_flow: Vec<f32> = vec![0.0; n_count];
    let mut out_flow: Vec<f32> = vec![0.0; n_count];
    for link in sankey.get_links().iter() {
        let item_val: f32 = link.get_value().max(0.0);
        if let (Some(&s_i), Some(&t_i)) = (
            name_to_idx.get(link.get_source().as_str()),
            name_to_idx.get(link.get_target().as_str()),
        ) {
            out_flow[s_i] += item_val;
            in_flow[t_i] += item_val;
        }
    }
    let max_depth: usize = depths.iter().copied().max().unwrap_or(0);
    let col_count: usize = max_depth + 1;
    let node_w: f32 = sankey.get_node_width().clamp(6.0, 26.0);
    let node_gap: f32 = sankey.get_node_gap().clamp(4.0, 24.0);
    let mut max_left_lbl_w: f32 = 0.0;
    let mut max_right_lbl_w: f32 = 0.0;
    for (idx, node) in nodes.iter().enumerate() {
        let lbl_w: f32 =
            measure_chart_text_size(node.get_name(), 9.5, FontWeight::Medium).get_width();
        if depths[idx] == 0 {
            max_left_lbl_w = max_left_lbl_w.max(lbl_w);
        }
        if depths[idx] == max_depth {
            max_right_lbl_w = max_right_lbl_w.max(lbl_w);
        }
    }
    let (left_gutter, right_gutter): (f32, f32) = if col_count >= 2 {
        let max_side: f32 = (plot.get_width() * 0.22).max(24.0);
        (
            if max_left_lbl_w > 0.0 {
                (max_left_lbl_w + 8.0).min(max_side)
            } else {
                6.0
            },
            if max_right_lbl_w > 0.0 {
                (max_right_lbl_w + 8.0).min(max_side)
            } else {
                6.0
            },
        )
    } else {
        (
            6.0,
            (max_right_lbl_w + 8.0).min((plot.get_width() * 0.55).max(24.0)),
        )
    };
    let inner_x0: f32 = plot.get_x() + left_gutter;
    let usable_w: f32 = (plot.get_width() - left_gutter - right_gutter - node_w).max(20.0);
    let pal_len: usize = frame.get_palette().len().max(1);
    let mut boxes: Vec<SankeyNodeBox> = Vec::with_capacity(n_count);
    for step_index in 0..n_count {
        boxes.push(SankeyNodeBox {
            depth: depths[step_index],
            rect: Rect::default(),
            color: nodes[step_index]
                .color_opt()
                .unwrap_or(frame.get_palette()[step_index % pal_len]),
            flow: in_flow[step_index].max(out_flow[step_index]).max(1.0),
            out_cursor_y: 0.0,
            in_cursor_y: 0.0,
        });
    }
    let mut max_col_flow: f32 = 1.0;
    for col in 0..col_count {
        let sum: f32 = boxes
            .iter()
            .filter(|blue_val: &&SankeyNodeBox| blue_val.depth == col)
            .map(|byte_val: &SankeyNodeBox| byte_val.flow)
            .sum();
        max_col_flow = max_col_flow.max(sum);
    }
    let mut col_buckets: Vec<Vec<usize>> = vec![Vec::new(); col_count];
    for (idx, &depth_val) in depths.iter().enumerate() {
        if depth_val < col_count {
            col_buckets[depth_val].push(idx);
        }
    }
    mermaid_order_layer_buckets_bit(n_count, &raw_edges, &depths, None, &mut col_buckets);
    let mut col_xs: Vec<f32> = vec![inner_x0; col_count];
    for (col, col_x_slot) in col_xs.iter_mut().enumerate() {
        let col_indices: &[usize] = col_buckets[col].as_slice();
        if col_indices.is_empty() {
            continue;
        }
        let col_x: f32 = if col_count == 1 {
            inner_x0
        } else {
            inner_x0 + usable_w * ((col as f32) / ((col_count - 1) as f32))
        };
        *col_x_slot = col_x;
        let max_inner_h: f32 = (plot.get_height() - 8.0).max(16.0);
        let gap_count: f32 = (col_indices.len().saturating_sub(1)) as f32;
        let eff_gap: f32 = if gap_count > 0.0 {
            node_gap.min(((max_inner_h * 0.35) / gap_count).max(2.0))
        } else {
            0.0
        };
        let total_gaps: f32 = eff_gap * gap_count;
        let avail_h: f32 = (max_inner_h - total_gaps).max(8.0);
        let col_sum: f32 = col_indices
            .iter()
            .map(|&item_index_primary: &usize| boxes[item_index_primary].flow)
            .sum();
        let scale: f32 = avail_h / max_col_flow.max(col_sum);
        let min_node_h: f32 = 6.0_f32.min((avail_h / (col_indices.len() as f32)).max(2.0));
        let mut heights: Vec<f32> = col_indices
            .iter()
            .map(|&idx: &usize| (boxes[idx].flow * scale).max(min_node_h))
            .collect();
        let raw_h_sum: f32 = heights.iter().copied().sum();
        if raw_h_sum > avail_h && raw_h_sum > 1e-4 {
            let shrink: f32 = avail_h / raw_h_sum;
            for h_slot in heights.iter_mut() {
                *h_slot = (*h_slot * shrink).max(2.0);
            }
        }
        let used_h: f32 = heights.iter().copied().sum::<f32>() + total_gaps;
        let mut y_cur: f32 = plot.get_y() + ((plot.get_height() - used_h) * 0.5).max(4.0);
        for (&idx, &height_val) in col_indices.iter().zip(heights.iter()) {
            boxes[idx].rect = Rect::new(col_x, y_cur, node_w, height_val);
            boxes[idx].out_cursor_y = y_cur;
            boxes[idx].in_cursor_y = y_cur;
            y_cur += height_val + eff_gap;
        }
    }
    let ribbon_alpha: f32 = sankey.get_ribbon_opacity().clamp(0.1, 0.85);
    let mut valid_links: Vec<(usize, usize, f32)> = Vec::with_capacity(sankey.get_links().len());
    for link in sankey.get_links().iter() {
        let Some(&s_i) = name_to_idx.get(link.get_source().as_str()) else {
            continue;
        };
        let Some(&t_i) = name_to_idx.get(link.get_target().as_str()) else {
            continue;
        };
        let tex_v: f32 = link.get_value().max(0.0);
        if tex_v <= 1e-6 {
            continue;
        }
        valid_links.push((s_i, t_i, tex_v));
    }
    let link_count: usize = valid_links.len();
    let mut out_spans: Vec<(f32, f32)> = vec![(0.0, 0.0); link_count];
    let mut in_spans: Vec<(f32, f32)> = vec![(0.0, 0.0); link_count];
    let mut out_order: Vec<usize> = (0..link_count).collect();
    out_order.sort_by(|&a_idx: &usize, &b_idx: &usize| {
        let (sa, ta, _): (usize, usize, f32) = valid_links[a_idx];
        let (sb, tb, _): (usize, usize, f32) = valid_links[b_idx];
        let ya: f32 = boxes[ta].rect.get_y() + boxes[ta].rect.get_height() * 0.5;
        let yb: f32 = boxes[tb].rect.get_y() + boxes[tb].rect.get_height() * 0.5;
        sa.cmp(&sb)
            .then_with(|| ya.partial_cmp(&yb).unwrap_or(Ordering::Equal))
            .then_with(|| a_idx.cmp(&b_idx))
    });
    for &l_idx in out_order.iter() {
        let (s_i, _, tex_v): (usize, usize, f32) = valid_links[l_idx];
        let s_rect: Rect = boxes[s_i].rect;
        let sh: f32 = (s_rect.get_height() * (tex_v / boxes[s_i].flow.max(1e-5))).max(1.5);
        let sy0: f32 = boxes[s_i].out_cursor_y;
        let sy1: f32 = (sy0 + sh).min(s_rect.get_y() + s_rect.get_height());
        boxes[s_i].out_cursor_y = sy1;
        out_spans[l_idx] = (sy0, sy1);
    }
    let mut in_order: Vec<usize> = (0..link_count).collect();
    in_order.sort_by(|&a_idx: &usize, &b_idx: &usize| {
        let (sa, ta, _): (usize, usize, f32) = valid_links[a_idx];
        let (sb, tb, _): (usize, usize, f32) = valid_links[b_idx];
        let ya: f32 = boxes[sa].rect.get_y() + boxes[sa].rect.get_height() * 0.5;
        let yb: f32 = boxes[sb].rect.get_y() + boxes[sb].rect.get_height() * 0.5;
        ta.cmp(&tb)
            .then_with(|| ya.partial_cmp(&yb).unwrap_or(Ordering::Equal))
            .then_with(|| a_idx.cmp(&b_idx))
    });
    for &l_idx in in_order.iter() {
        let (_, t_i, tex_v): (usize, usize, f32) = valid_links[l_idx];
        let t_rect: Rect = boxes[t_i].rect;
        let th: f32 = (t_rect.get_height() * (tex_v / boxes[t_i].flow.max(1e-5))).max(1.5);
        let ty0: f32 = boxes[t_i].in_cursor_y;
        let ty1: f32 = (ty0 + th).min(t_rect.get_y() + t_rect.get_height());
        boxes[t_i].in_cursor_y = ty1;
        in_spans[l_idx] = (ty0, ty1);
    }
    for (l_idx, &(s_i, t_i, _)) in valid_links.iter().enumerate() {
        let s_rect: Rect = boxes[s_i].rect;
        let t_rect: Rect = boxes[t_i].rect;
        let (sy0, sy1): (f32, f32) = out_spans[l_idx];
        let (ty0, ty1): (f32, f32) = in_spans[l_idx];
        let sx: f32 = s_rect.get_x() + s_rect.get_width();
        let tx: f32 = t_rect.get_x();
        let mid_x: f32 = (sx + tx) * 0.5;
        let top_pts: Vec<Point> = sample_cubic_bezier(
            Point::new(sx, sy0),
            Point::new(mid_x, sy0),
            Point::new(mid_x, ty0),
            Point::new(tx, ty0),
            DRAW_BEZIER_SEGMENTS,
        );
        let bot_pts: Vec<Point> = sample_cubic_bezier(
            Point::new(sx, sy1),
            Point::new(mid_x, sy1),
            Point::new(mid_x, ty1),
            Point::new(tx, ty1),
            DRAW_BEZIER_SEGMENTS,
        );
        let col: Color = boxes[s_i].color.lerp(boxes[t_i].color, 0.35);
        draw_ribbon_fill(
            display_list,
            &top_pts,
            &bot_pts,
            col.multiply_alpha(ribbon_alpha),
        );
    }
    let theme_palette: ThemePalette = frame.get_tokens().get_palette();
    let label_col: Color = theme_palette.get_foreground();
    let badge_bg: Color = theme_palette.get_card().multiply_alpha(0.84);
    for (item_index_secondary, bounds_val) in boxes.iter().enumerate() {
        display_list.push(DrawCommand::FillRoundedRect {
            rect: bounds_val.rect,
            color: bounds_val.color,
            radius: CornerRadius::all(2.0),
            border: Border::default(),
        });
        hits.push(EuvChartDatumHit::rect_hit(
            (
                meta.get_index(),
                meta.get_name().to_string(),
                item_index_secondary,
            ),
            (
                nodes[item_index_secondary].get_name().clone(),
                bounds_val.flow,
                format_chart_number(bounds_val.flow, ""),
            ),
            bounds_val.color,
            Point::new(
                bounds_val.rect.get_x() + bounds_val.rect.get_width() * 0.5,
                bounds_val.rect.get_y() + bounds_val.rect.get_height() * 0.5,
            ),
            bounds_val.rect,
        ));
    }
    let lbl_h: f32 = measure_chart_text_height(9.5);
    for col in 0..col_count {
        let mut col_nodes: Vec<usize> = (0..n_count)
            .filter(|&idx: &usize| boxes[idx].depth == col && !nodes[idx].get_name().is_empty())
            .collect();
        if col_nodes.is_empty() {
            continue;
        }
        col_nodes.sort_by(|&a_i: &usize, &b_i: &usize| {
            let ay: f32 = boxes[a_i].rect.get_y() + boxes[a_i].rect.get_height() * 0.5;
            let by: f32 = boxes[b_i].rect.get_y() + boxes[b_i].rect.get_height() * 0.5;
            ay.partial_cmp(&by).unwrap_or(Ordering::Equal)
        });
        let mut slots: Vec<(f32, f32)> = col_nodes
            .iter()
            .map(|&idx: &usize| {
                let cy: f32 = boxes[idx].rect.get_y() + boxes[idx].rect.get_height() * 0.5;
                (cy - lbl_h * 0.5, lbl_h)
            })
            .collect();
        relax_vertical_column(&mut slots, plot.get_y() + 2.0, plot.bottom() - 2.0, 2.0);
        for (&idx, &(ly, _)) in col_nodes.iter().zip(slots.iter()) {
            let b_rect: Rect = boxes[idx].rect;
            let (slot_x, slot_w, align, needs_backdrop): (f32, f32, TextAlign, bool) =
                if col == 0 && col_count >= 2 {
                    let avail_x0: f32 = plot.get_x() + 2.0;
                    let avail_x1: f32 = b_rect.get_x() - 5.0;
                    (
                        avail_x0,
                        (avail_x1 - avail_x0).max(0.0),
                        TextAlign::Right,
                        false,
                    )
                } else if col == max_depth {
                    let avail_x0: f32 = b_rect.right() + 5.0;
                    let avail_x1: f32 = plot.right() - 2.0;
                    (
                        avail_x0,
                        (avail_x1 - avail_x0).max(0.0),
                        TextAlign::Left,
                        false,
                    )
                } else {
                    let next_x: f32 = col_xs.get(col + 1).copied().unwrap_or(plot.right() - 2.0);
                    let right_x0: f32 = b_rect.right() + 5.0;
                    let right_w: f32 = (next_x - 5.0 - right_x0).max(0.0);
                    let prev_x1: f32 = col_xs
                        .get(col.saturating_sub(1))
                        .copied()
                        .unwrap_or(plot.get_x() + 2.0)
                        + node_w;
                    let left_w: f32 = (b_rect.get_x() - 5.0 - (prev_x1 + 5.0)).max(0.0);
                    if right_w >= left_w {
                        (right_x0, right_w, TextAlign::Left, true)
                    } else {
                        (prev_x1 + 5.0, left_w, TextAlign::Right, true)
                    }
                };
            if slot_w < 14.0 {
                continue;
            }
            if let Some(fitted) =
                fit_chart_text_to_width(nodes[idx].get_name(), slot_w, 9.5, FontWeight::Medium)
            {
                let sz: Size = measure_chart_text_size(&fitted, 9.5, FontWeight::Medium);
                let draw_w: f32 = sz.get_width().min(slot_w);
                let draw_x: f32 = if align == TextAlign::Right {
                    slot_x + slot_w - draw_w
                } else {
                    slot_x
                };
                let lbl_rect: Rect = Rect::new(draw_x, ly, draw_w, lbl_h);
                if frame.try_claim_label(lbl_rect, plot, 1.5) {
                    if needs_backdrop {
                        let bg_rect: Rect = Rect::new(
                            (lbl_rect.get_x() - 2.0).max(plot.get_x() + 1.0),
                            (lbl_rect.get_y() - 1.0).max(plot.get_y() + 1.0),
                            (lbl_rect.get_width() + 4.0).min(
                                plot.right()
                                    - 1.0
                                    - (lbl_rect.get_x() - 2.0).max(plot.get_x() + 1.0),
                            ),
                            (lbl_rect.get_height() + 2.0).min(
                                plot.bottom()
                                    - 1.0
                                    - (lbl_rect.get_y() - 1.0).max(plot.get_y() + 1.0),
                            ),
                        );
                        display_list.push(DrawCommand::FillRoundedRect {
                            rect: bg_rect,
                            color: badge_bg,
                            radius: CornerRadius::all(3.0),
                            border: Border::default(),
                        });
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
        }
    }
}

/// Tests whether two 2D triangles overlap or approach closer than `gap` using the Separating Axis Theorem.
///
/// # Arguments
///
/// - `[Point; 3]` - First triangle vertices.
/// - `[Point; 3]` - Second triangle vertices.
/// - `f32` - Minimum required clearance in logical pixels.
///
/// # Returns
///
/// - `bool` - True when the two triangles overlap or violate `gap`.
#[must_use]
fn triangles_overlap(tri_a: [Point; 3], tri_b: [Point; 3], gap: f32) -> bool {
    let tris: [[Point; 3]; 2] = [tri_a, tri_b];
    for tri in tris.iter() {
        for edge_i in 0..3 {
            let p0: Point = tri[edge_i];
            let p1: Point = tri[(edge_i + 1) % 3];
            let ex: f32 = p1.get_x() - p0.get_x();
            let ey: f32 = p1.get_y() - p0.get_y();
            let len: f32 = (ex * ex + ey * ey).sqrt();
            if len < 1e-4 {
                continue;
            }
            let nx: f32 = -ey / len;
            let ny: f32 = ex / len;
            let mut min_a: f32 = f32::INFINITY;
            let mut max_a: f32 = f32::NEG_INFINITY;
            for pt in tri_a.iter() {
                let proj: f32 = pt.get_x() * nx + pt.get_y() * ny;
                min_a = min_a.min(proj);
                max_a = max_a.max(proj);
            }
            let mut min_b: f32 = f32::INFINITY;
            let mut max_b: f32 = f32::NEG_INFINITY;
            for pt in tri_b.iter() {
                let proj: f32 = pt.get_x() * nx + pt.get_y() * ny;
                min_b = min_b.min(proj);
                max_b = max_b.max(proj);
            }
            if max_a + gap <= min_b || max_b + gap <= min_a {
                return false;
            }
        }
    }
    true
}

/// Tests whether all three vertices of `tri` sit strictly inside `bounds` with `pad` inset.
///
/// # Arguments
///
/// - `[Point; 3]` - Triangle vertices.
/// - `Rect` - Enclosing boundary rectangle.
/// - `f32` - Required inner inset in logical pixels.
///
/// # Returns
///
/// - `bool` - True when every vertex fits inside the inset rectangle.
#[must_use]
fn triangle_inside_rect(tri: [Point; 3], bounds: Rect, pad: f32) -> bool {
    let min_x: f32 = bounds.get_x() + pad;
    let max_x: f32 = bounds.right() - pad;
    let min_y: f32 = bounds.get_y() + pad;
    let max_y: f32 = bounds.bottom() - pad;
    for pt in tri.iter() {
        if pt.get_x() < min_x || pt.get_x() > max_x || pt.get_y() < min_y || pt.get_y() > max_y {
            return false;
        }
    }
    true
}

/// Computes the Euclidean distance from `point` to the finite line segment `[seg_a, seg_b]`.
///
/// # Arguments
///
/// - `Point` - Query point.
/// - `Point` - Segment start endpoint.
/// - `Point` - Segment end endpoint.
///
/// # Returns
///
/// - `f32` - Minimum distance in logical pixels.
#[must_use]
fn point_to_segment_dist(point: Point, seg_a: Point, seg_b: Point) -> f32 {
    let dx: f32 = seg_b.get_x() - seg_a.get_x();
    let dy: f32 = seg_b.get_y() - seg_a.get_y();
    let len_sq: f32 = dx * dx + dy * dy;
    let t_val: f32 = if len_sq <= 1e-5 {
        0.0
    } else {
        (((point.get_x() - seg_a.get_x()) * dx + (point.get_y() - seg_a.get_y()) * dy) / len_sq)
            .clamp(0.0, 1.0)
    };
    let cx: f32 = seg_a.get_x() + dx * t_val;
    let cy: f32 = seg_a.get_y() + dy * t_val;
    ((point.get_x() - cx).powi(2) + (point.get_y() - cy).powi(2)).sqrt()
}

/// Tests whether `point` lies inside or on the boundary of triangle `tri`.
///
/// # Arguments
///
/// - `Point` - Query point.
/// - `[Point; 3]` - Triangle vertices.
///
/// # Returns
///
/// - `bool` - True when `point` is enclosed by `tri`.
#[must_use]
fn point_in_triangle(point: Point, tri: [Point; 3]) -> bool {
    let c0: f32 = (tri[1].get_x() - tri[0].get_x()) * (point.get_y() - tri[0].get_y())
        - (tri[1].get_y() - tri[0].get_y()) * (point.get_x() - tri[0].get_x());
    let c1: f32 = (tri[2].get_x() - tri[1].get_x()) * (point.get_y() - tri[1].get_y())
        - (tri[2].get_y() - tri[1].get_y()) * (point.get_x() - tri[1].get_x());
    let c2: f32 = (tri[0].get_x() - tri[2].get_x()) * (point.get_y() - tri[2].get_y())
        - (tri[0].get_y() - tri[2].get_y()) * (point.get_x() - tri[2].get_x());
    let has_neg: bool = c0.min(c1).min(c2) < 0.0;
    let has_pos: bool = c0.max(c1).max(c2) > 0.0;
    !(has_neg && has_pos)
}

/// Tests whether triangle `tri` intersects or enters the clearance halo of any circular graph node.
///
/// # Arguments
///
/// - `[Point; 3]` - Arrowhead triangle vertices.
/// - `&[(f32, f32)]` - Graph node center coordinates.
/// - `&[f32]` - Graph node radii.
/// - `f32` - Extra clearance beyond each node radius in logical pixels.
///
/// # Returns
///
/// - `bool` - True when any edge or interior of `tri` violates a node disc.
#[must_use]
fn triangle_hits_any_node(
    tri: [Point; 3],
    positions: &[(f32, f32)],
    radii: &[f32],
    clearance: f32,
) -> bool {
    for (&(cx, cy), &rad) in positions.iter().zip(radii.iter()) {
        let center: Point = Point::new(cx, cy);
        let min_d: f32 = rad + clearance;
        if point_in_triangle(center, tri) {
            return true;
        }
        if point_to_segment_dist(center, tri[0], tri[1]) < min_d
            || point_to_segment_dist(center, tri[1], tri[2]) < min_d
            || point_to_segment_dist(center, tri[2], tri[0]) < min_d
        {
            return true;
        }
    }
    false
}

/// Tests whether `cand` intersects any obstacle rectangle expanded by `pad` on each side.
///
/// # Arguments
///
/// - `Rect` - Candidate label rectangle.
/// - `&[Rect]` - Obstacle bounding rectangles.
/// - `f32` - Minimum clearance margin in logical pixels.
///
/// # Returns
///
/// - `bool` - True when any obstacle overlaps `cand`.
#[must_use]
fn rect_hits_any_obstacle(cand: Rect, obstacles: &[Rect], pad: f32) -> bool {
    for &obs in obstacles.iter() {
        let x_overlap: bool = cand.get_x() < obs.right() + pad && cand.right() + pad > obs.get_x();
        let y_overlap: bool =
            cand.get_y() < obs.bottom() + pad && cand.bottom() + pad > obs.get_y();
        if x_overlap && y_overlap {
            return true;
        }
    }
    false
}

/// Computes the tight axis-aligned bounding box enclosing triangle `tri`.
///
/// # Arguments
///
/// - `[Point; 3]` - Triangle vertices.
///
/// # Returns
///
/// - `Rect` - Axis-aligned bounding rectangle.
#[must_use]
fn triangle_bbox(tri: [Point; 3]) -> Rect {
    let min_x: f32 = tri[0].get_x().min(tri[1].get_x()).min(tri[2].get_x());
    let max_x: f32 = tri[0].get_x().max(tri[1].get_x()).max(tri[2].get_x());
    let min_y: f32 = tri[0].get_y().min(tri[1].get_y()).min(tri[2].get_y());
    let max_y: f32 = tri[0].get_y().max(tri[1].get_y()).max(tri[2].get_y());
    Rect::new(
        min_x,
        min_y,
        (max_x - min_x).max(1.0),
        (max_y - min_y).max(1.0),
    )
}

/// Renders a relational `Graph` network with node-radius-aware collision relaxation, separated bidirectional arcs, and non-overlapping arrowheads and labels.
///
/// # Arguments
///
/// - `&mut DisplayList` - Target draw command buffer.
/// - `Rect` - Active plot rectangle.
/// - `SeriesMeta<'_>` - Series index, name, and color.
/// - `&EuvChartGraphSeries` - Graph descriptor.
/// - `&ChartDrawFrame<'_>` - Active chart frame context.
/// - `&mut Vec<EuvChartDatumHit>` - Hit-test output list.
pub(crate) fn render_graph_series(
    display_list: &mut DisplayList,
    plot: Rect,
    meta: SeriesMeta<'_>,
    graph: &EuvChartGraphSeries,
    frame: &ChartDrawFrame<'_>,
    hits: &mut Vec<EuvChartDatumHit>,
) {
    let nodes: &[EuvChartGraphNode] = graph.get_nodes().as_slice();
    if nodes.is_empty() {
        return;
    }
    let item_count: usize = nodes.len();
    let mut id_map: HashMap<&str, usize> = HashMap::new();
    for (item_index, node) in nodes.iter().enumerate() {
        let _: Option<usize> = id_map.insert(node.get_id().as_str(), item_index);
    }
    let raw_radii: Vec<f32> = nodes
        .iter()
        .map(|node_item: &EuvChartGraphNode| node_item.get_size().clamp(5.0, 22.0))
        .collect();
    let sum_disc_area: f32 = raw_radii
        .iter()
        .map(|&rad: &f32| PI * (rad + 6.0) * (rad + 6.0))
        .sum();
    let budget_area: f32 = (plot.get_width() * plot.get_height() * 0.24).max(120.0);
    let r_scale: f32 = if sum_disc_area > budget_area {
        (budget_area / sum_disc_area).sqrt().clamp(0.42, 1.0)
    } else {
        1.0
    };
    let max_allowed_r: f32 = (plot.get_width().min(plot.get_height()) * 0.085).clamp(5.5, 22.0);
    let radii: Vec<f32> = raw_radii
        .iter()
        .map(|&rad: &f32| (rad * r_scale).clamp(4.5, max_allowed_r))
        .collect();
    let max_node_r: f32 = radii.iter().copied().fold(6.0_f32, f32::max);
    let pad_x: f32 = (max_node_r + 18.0)
        .min(plot.get_width() * 0.22)
        .max(max_node_r + 5.0);
    let pad_top: f32 = (max_node_r + 14.0)
        .min(plot.get_height() * 0.20)
        .max(max_node_r + 5.0);
    let pad_bot: f32 = (max_node_r + 22.0)
        .min(plot.get_height() * 0.24)
        .max(max_node_r + 5.0);
    let inner: Rect = Rect::new(
        plot.get_x() + pad_x,
        plot.get_y() + pad_top,
        (plot.get_width() - pad_x * 2.0).max(20.0),
        (plot.get_height() - pad_top - pad_bot).max(20.0),
    );
    let mut positions: Vec<(f32, f32)> = Vec::with_capacity(item_count);
    match graph.get_layout() {
        EuvChartGraphLayout::Circular => {
            let cx: f32 = inner.get_x() + inner.get_width() * 0.5;
            let cy: f32 = inner.get_y() + inner.get_height() * 0.5;
            let rad: f32 = (inner.get_width().min(inner.get_height()) * 0.44).max(10.0);
            for outer_index in 0..item_count {
                let ang: f32 = -FRAC_PI_2 + TAU * ((outer_index as f32) / (item_count as f32));
                positions.push((cx + rad * ang.cos(), cy + rad * ang.sin()));
            }
        }
        EuvChartGraphLayout::None => {
            for (step_index, node) in nodes.iter().enumerate() {
                let (ox, oy): (Option<f32>, Option<f32>) = node.pos_opt();
                let nx: f32 = ox.unwrap_or(((step_index + 1) as f32) / ((item_count + 1) as f32));
                let ny: f32 = oy.unwrap_or(0.5);
                positions.push((
                    inner.get_x() + nx.clamp(0.0, 1.0) * inner.get_width(),
                    inner.get_y() + ny.clamp(0.0, 1.0) * inner.get_height(),
                ));
            }
        }
        EuvChartGraphLayout::Force => {
            for (cursor_index, node) in nodes.iter().enumerate() {
                let (ox, oy): (Option<f32>, Option<f32>) = node.pos_opt();
                if let (Some(px), Some(py)) = (ox, oy) {
                    positions.push((px, py));
                } else {
                    let red_val: f32 =
                        (((cursor_index + 1) as f32) / ((item_count + 1) as f32)).sqrt() * 0.42;
                    let ang: f32 = (cursor_index as f32) * LAYOUT_GOLDEN_ANGLE;
                    positions.push((0.5 + red_val * ang.cos(), 0.5 + red_val * ang.sin()));
                }
            }
            let entry_index: f32 = (1.0 / (item_count as f32)).sqrt().max(0.08);
            let iters: usize = graph.get_iterations().clamp(8, 120);
            for iter in 0..iters {
                let mut disp: Vec<(f32, f32)> = vec![(0.0, 0.0); item_count];
                for item_index_primary in 0..item_count {
                    for inner_index in (item_index_primary + 1)..item_count {
                        let dx: f32 = positions[item_index_primary].0 - positions[inner_index].0;
                        let dy: f32 = positions[item_index_primary].1 - positions[inner_index].1;
                        let dist: f32 = (dx * dx + dy * dy).sqrt().max(0.01);
                        let force: f32 = (entry_index * entry_index) / dist;
                        let fx: f32 = (dx / dist) * force;
                        let fy: f32 = (dy / dist) * force;
                        disp[item_index_primary].0 += fx;
                        disp[item_index_primary].1 += fy;
                        disp[inner_index].0 -= fx;
                        disp[inner_index].1 -= fy;
                    }
                }
                for edge in graph.get_edges().iter() {
                    if let (Some(&s_i), Some(&t_i)) = (
                        id_map.get(edge.get_source().as_str()),
                        id_map.get(edge.get_target().as_str()),
                    ) && s_i != t_i
                    {
                        let dx: f32 = positions[s_i].0 - positions[t_i].0;
                        let dy: f32 = positions[s_i].1 - positions[t_i].1;
                        let dist: f32 = (dx * dx + dy * dy).sqrt().max(0.01);
                        let force: f32 = (dist * dist) / entry_index;
                        let fx: f32 = (dx / dist) * force;
                        let fy: f32 = (dy / dist) * force;
                        disp[s_i].0 -= fx;
                        disp[s_i].1 -= fy;
                        disp[t_i].0 += fx;
                        disp[t_i].1 += fy;
                    }
                }
                let temp: f32 = 0.14 * (1.0 - (iter as f32) / (iters as f32));
                for item_index_secondary in 0..item_count {
                    let dl_len: f32 = (disp[item_index_secondary].0 * disp[item_index_secondary].0
                        + disp[item_index_secondary].1 * disp[item_index_secondary].1)
                        .sqrt()
                        .max(1e-5);
                    let step: f32 = dl_len.min(temp);
                    positions[item_index_secondary].0 +=
                        (disp[item_index_secondary].0 / dl_len) * step;
                    positions[item_index_secondary].1 +=
                        (disp[item_index_secondary].1 / dl_len) * step;
                }
            }
            let mut min_x: f32 = f32::INFINITY;
            let mut max_x: f32 = f32::NEG_INFINITY;
            let mut min_y: f32 = f32::INFINITY;
            let mut max_y: f32 = f32::NEG_INFINITY;
            for &(px, py) in positions.iter() {
                min_x = min_x.min(px);
                max_x = max_x.max(px);
                min_y = min_y.min(py);
                max_y = max_y.max(py);
            }
            let span_x: f32 = (max_x - min_x).max(1e-4);
            let span_y: f32 = (max_y - min_y).max(1e-4);
            for pos in positions.iter_mut() {
                pos.0 = inner.get_x() + ((pos.0 - min_x) / span_x) * inner.get_width();
                pos.1 = inner.get_y() + ((pos.1 - min_y) / span_y) * inner.get_height();
            }
        }
    }
    let min_gap: f32 = if graph.get_directed() {
        (plot.get_width().min(plot.get_height()) * 0.08).clamp(12.0, 22.0)
    } else {
        (plot.get_width().min(plot.get_height()) * 0.05).clamp(8.0, 14.0)
    };
    for _ in 0..36 {
        let mut moved: bool = false;
        for i in 0..item_count {
            for j in (i + 1)..item_count {
                let dx: f32 = positions[i].0 - positions[j].0;
                let dy: f32 = positions[i].1 - positions[j].1;
                let dist: f32 = (dx * dx + dy * dy).sqrt();
                let target_dist: f32 = radii[i] + radii[j] + min_gap;
                if dist < target_dist {
                    let (ux, uy): (f32, f32) = if dist > 1e-3 {
                        (dx / dist, dy / dist)
                    } else {
                        let ang: f32 = ((i * 7 + j * 13 + 1) as f32) * LAYOUT_GOLDEN_ANGLE;
                        (ang.cos(), ang.sin())
                    };
                    let push: f32 = (target_dist - dist) * 0.52;
                    positions[i].0 += ux * push;
                    positions[i].1 += uy * push;
                    positions[j].0 -= ux * push;
                    positions[j].1 -= uy * push;
                    moved = true;
                }
            }
        }
        for i in 0..item_count {
            let margin: f32 = radii[i] + 4.5;
            let min_px: f32 = plot.get_x() + margin;
            let max_px: f32 = (plot.right() - margin).max(min_px);
            let min_py: f32 = plot.get_y() + margin;
            let max_py: f32 = (plot.bottom() - margin).max(min_py);
            positions[i].0 = positions[i].0.clamp(min_px, max_px);
            positions[i].1 = positions[i].1.clamp(min_py, max_py);
        }
        if !moved {
            break;
        }
    }
    let mut pair_edges: HashMap<(usize, usize), Vec<usize>> = HashMap::new();
    for (edge_idx, edge) in graph.get_edges().iter().enumerate() {
        let Some(&s_i) = id_map.get(edge.get_source().as_str()) else {
            continue;
        };
        let Some(&t_i) = id_map.get(edge.get_target().as_str()) else {
            continue;
        };
        if s_i == t_i {
            continue;
        }
        let pair_key: (usize, usize) = if s_i < t_i { (s_i, t_i) } else { (t_i, s_i) };
        pair_edges.entry(pair_key).or_default().push(edge_idx);
    }
    let edge_col: Color = frame
        .get_tokens()
        .get_palette()
        .get_muted_foreground()
        .multiply_alpha(0.62);
    let mut placed_arrows: Vec<[Point; 3]> = Vec::new();
    let mut edge_polylines: Vec<Vec<Point>> = Vec::with_capacity(graph.get_edges().len());
    let mut edge_captions: Vec<(Point, Point, String)> = Vec::new();
    let curve_nudges: [f32; 7] = [0.0, 0.14, -0.14, 0.26, -0.26, 0.38, -0.38];
    let end_extras: [f32; 3] = [0.0, 3.0, 6.0];
    for (edge_idx, edge) in graph.get_edges().iter().enumerate() {
        let Some(&s_i) = id_map.get(edge.get_source().as_str()) else {
            continue;
        };
        let Some(&t_i) = id_map.get(edge.get_target().as_str()) else {
            continue;
        };
        if s_i == t_i {
            continue;
        }
        let p0: Point = Point::new(positions[s_i].0, positions[s_i].1);
        let p2: Point = Point::new(positions[t_i].0, positions[t_i].1);
        let lo_i: usize = s_i.min(t_i);
        let hi_i: usize = s_i.max(t_i);
        let cdx: f32 = positions[hi_i].0 - positions[lo_i].0;
        let cdy: f32 = positions[hi_i].1 - positions[lo_i].1;
        let cdist: f32 = (cdx * cdx + cdy * cdy).sqrt().max(1e-3);
        let cnx: f32 = -cdy / cdist;
        let cny: f32 = cdx / cdist;
        let peers: &[usize] = pair_edges
            .get(&(lo_i, hi_i))
            .map(|list: &Vec<usize>| list.as_slice())
            .unwrap_or(&[]);
        let peer_count: usize = peers.len().max(1);
        let peer_slot: usize = peers
            .iter()
            .position(|&idx: &usize| idx == edge_idx)
            .unwrap_or(0);
        let base_curve: f32 = if peer_count == 1 {
            if s_i < t_i {
                edge.get_curveness()
            } else {
                -edge.get_curveness()
            }
        } else {
            let centered: f32 = (peer_slot as f32) - ((peer_count - 1) as f32) * 0.5;
            let mag_step: f32 = (28.0 / cdist).clamp(0.20, 0.42);
            if peer_count == 2 {
                centered * 2.0 * mag_step
            } else {
                centered * mag_step
            }
        };
        let width_val: f32 = edge.get_weight().clamp(1.0, 3.6);
        let start_r: f32 = radii[s_i] + 2.5;
        let base_end_r: f32 = radii[t_i] + 3.0;
        let free_span: f32 = (cdist - radii[s_i] - radii[t_i] - 5.0).max(0.0);
        let base_arrow: f32 = (free_span * 0.42).clamp(4.5, 7.2);
        let mid_x: f32 = (p0.get_x() + p2.get_x()) * 0.5;
        let mid_y: f32 = (p0.get_y() + p2.get_y()) * 0.5;
        let mut chosen_pts: Vec<Point> = Vec::new();
        let mut chosen_tri: Option<[Point; 3]> = None;
        let mut chosen_arrow_len: f32 = base_arrow;
        if graph.get_directed() {
            'search_arrow: for &extra_end in end_extras.iter() {
                let end_r: f32 = base_end_r + extra_end;
                for &delta in curve_nudges.iter() {
                    let cand_curve: f32 = base_curve + delta;
                    let ctrl: Point = Point::new(
                        (mid_x + cnx * cdist * cand_curve)
                            .clamp(plot.get_x() + 6.0, plot.right() - 6.0),
                        (mid_y + cny * cdist * cand_curve)
                            .clamp(plot.get_y() + 6.0, plot.bottom() - 6.0),
                    );
                    let pts: Vec<Point> = sample_trimmed_quad_bezier(
                        p0,
                        ctrl,
                        p2,
                        start_r,
                        end_r,
                        DRAW_BEZIER_SEGMENTS,
                    );
                    if pts.len() < 2 {
                        continue;
                    }
                    let from_pt: Point = pts[pts.len() - 2];
                    let tip_pt: Point = pts[pts.len() - 1];
                    let arrow_sizes: [f32; 2] = [base_arrow, (base_arrow * 0.78).max(4.0)];
                    for &arr_sz in arrow_sizes.iter() {
                        if let Some(tri) = compute_arrow_triangle(from_pt, tip_pt, arr_sz)
                            && triangle_inside_rect(tri, plot, 1.0)
                            && !triangle_hits_any_node(tri, &positions, &radii, 1.2)
                            && !placed_arrows
                                .iter()
                                .any(|&prev: &[Point; 3]| triangles_overlap(tri, prev, 0.5))
                        {
                            chosen_pts = pts;
                            chosen_tri = Some(tri);
                            chosen_arrow_len = arr_sz;
                            break 'search_arrow;
                        }
                    }
                }
            }
        }
        if chosen_pts.is_empty() {
            let ctrl: Point = Point::new(
                (mid_x + cnx * cdist * base_curve).clamp(plot.get_x() + 6.0, plot.right() - 6.0),
                (mid_y + cny * cdist * base_curve).clamp(plot.get_y() + 6.0, plot.bottom() - 6.0),
            );
            chosen_pts =
                sample_trimmed_quad_bezier(p0, ctrl, p2, start_r, base_end_r, DRAW_BEZIER_SEGMENTS);
        }
        if chosen_pts.len() >= 2 {
            let shaft_pts: Vec<Point> = if chosen_tri.is_some() {
                trim_polyline_tail(&chosen_pts, chosen_arrow_len * DRAW_ARROW_SHAFT_PULLBACK)
            } else {
                chosen_pts.clone()
            };
            if shaft_pts.len() >= 2 {
                draw_polyline(display_list, &shaft_pts, edge_col, width_val, false);
                edge_polylines.push(shaft_pts);
            }
            if let Some(tri) = chosen_tri {
                display_list.push(DrawCommand::Triangle {
                    p0: tri[0],
                    p1: tri[1],
                    p2: tri[2],
                    color: edge_col,
                });
                placed_arrows.push(tri);
            }
            if !edge.get_label().is_empty() {
                let mid_idx: usize = chosen_pts.len() / 2;
                let prev_pt: Point = chosen_pts[mid_idx.saturating_sub(1)];
                let next_pt: Point = chosen_pts[(mid_idx + 1).min(chosen_pts.len() - 1)];
                edge_captions.push((
                    chosen_pts[mid_idx],
                    Point::new(
                        next_pt.get_x() - prev_pt.get_x(),
                        next_pt.get_y() - prev_pt.get_y(),
                    ),
                    edge.get_label().clone(),
                ));
            }
        }
    }
    let halo: Color = frame.get_tokens().get_palette().get_card();
    let label_col: Color = frame.get_tokens().get_palette().get_foreground();
    let edge_lbl_col: Color = frame.get_tokens().get_palette().get_muted_foreground();
    let pal_len: usize = frame.get_palette().len().max(1);
    let mut node_obstacles: Vec<Rect> = Vec::with_capacity(item_count + placed_arrows.len());
    for (item_index_next, node) in nodes.iter().enumerate() {
        let pos: Point = Point::new(positions[item_index_next].0, positions[item_index_next].1);
        let radius_val: f32 = radii[item_index_next];
        let col: Color = node
            .color_opt()
            .unwrap_or(frame.get_palette()[node.get_category() % pal_len]);
        draw_symbol(
            display_list,
            EuvChartSymbol::Circle,
            pos,
            radius_val,
            col,
            halo,
        );
        let obs_r: f32 = radius_val + 2.0;
        node_obstacles.push(Rect::new(
            pos.get_x() - obs_r,
            pos.get_y() - obs_r,
            obs_r * 2.0,
            obs_r * 2.0,
        ));
        hits.push(EuvChartDatumHit::point_hit(
            (
                meta.get_index(),
                meta.get_name().to_string(),
                item_index_next,
            ),
            (
                node.get_name().clone(),
                node.get_value(),
                format_chart_number(node.get_value(), ""),
            ),
            col,
            pos,
            (radius_val + 6.0).max(10.0),
        ));
    }
    for &tri in placed_arrows.iter() {
        node_obstacles.push(triangle_bbox(tri));
    }
    if graph.get_show_labels() {
        let max_lbl_w: f32 = (plot.get_width() * 0.34).clamp(48.0, 120.0);
        for (item_index_next, node) in nodes.iter().enumerate() {
            if node.get_name().is_empty() {
                continue;
            }
            let pos: Point = Point::new(positions[item_index_next].0, positions[item_index_next].1);
            let radius_val: f32 = radii[item_index_next];
            let Some(fitted) =
                fit_chart_text_to_width(node.get_name(), max_lbl_w, 9.5, FontWeight::Medium)
            else {
                continue;
            };
            let sz: Size = measure_chart_text_size(&fitted, 9.5, FontWeight::Medium);
            let lw: f32 = sz.get_width();
            let lh: f32 = sz.get_height();
            let min_lx: f32 = plot.get_x() + 2.0;
            let max_lx: f32 = (plot.right() - 2.0 - lw).max(min_lx);
            let min_ly: f32 = plot.get_y() + 2.0;
            let max_ly: f32 = (plot.bottom() - 2.0 - lh).max(min_ly);
            let diag_off: f32 = radius_val * 0.78 + 3.5;
            let far_off: f32 = radius_val + 9.0;
            let candidates: [(f32, f32, TextAlign); 12] = [
                (
                    (pos.get_x() - lw * 0.5).clamp(min_lx, max_lx),
                    pos.get_y() + radius_val + 3.5,
                    TextAlign::Center,
                ),
                (
                    (pos.get_x() - lw * 0.5).clamp(min_lx, max_lx),
                    pos.get_y() - radius_val - 3.5 - lh,
                    TextAlign::Center,
                ),
                (
                    pos.get_x() + radius_val + 4.5,
                    (pos.get_y() - lh * 0.5).clamp(min_ly, max_ly),
                    TextAlign::Left,
                ),
                (
                    pos.get_x() - radius_val - 4.5 - lw,
                    (pos.get_y() - lh * 0.5).clamp(min_ly, max_ly),
                    TextAlign::Right,
                ),
                (
                    (pos.get_x() + diag_off).clamp(min_lx, max_lx),
                    (pos.get_y() - diag_off - lh).clamp(min_ly, max_ly),
                    TextAlign::Left,
                ),
                (
                    (pos.get_x() - diag_off - lw).clamp(min_lx, max_lx),
                    (pos.get_y() - diag_off - lh).clamp(min_ly, max_ly),
                    TextAlign::Right,
                ),
                (
                    (pos.get_x() + diag_off).clamp(min_lx, max_lx),
                    (pos.get_y() + diag_off).clamp(min_ly, max_ly),
                    TextAlign::Left,
                ),
                (
                    (pos.get_x() - diag_off - lw).clamp(min_lx, max_lx),
                    (pos.get_y() + diag_off).clamp(min_ly, max_ly),
                    TextAlign::Right,
                ),
                (
                    (pos.get_x() - lw * 0.5).clamp(min_lx, max_lx),
                    pos.get_y() - far_off - lh,
                    TextAlign::Center,
                ),
                (
                    (pos.get_x() - lw * 0.5).clamp(min_lx, max_lx),
                    pos.get_y() + far_off,
                    TextAlign::Center,
                ),
                (
                    pos.get_x() + far_off,
                    (pos.get_y() - lh * 0.5).clamp(min_ly, max_ly),
                    TextAlign::Left,
                ),
                (
                    pos.get_x() - far_off - lw,
                    (pos.get_y() - lh * 0.5).clamp(min_ly, max_ly),
                    TextAlign::Right,
                ),
            ];
            let mut best_choice: Option<(Rect, TextAlign, usize)> = None;
            for &(cand_x, cand_y, align) in candidates.iter() {
                let cand: Rect = Rect::new(cand_x, cand_y, lw, lh);
                if cand.get_x() < plot.get_x() + 1.5
                    || cand.right() > plot.right() - 1.5
                    || cand.get_y() < plot.get_y() + 1.5
                    || cand.bottom() > plot.bottom() - 1.5
                {
                    continue;
                }
                if rect_hits_any_obstacle(cand, &node_obstacles, 1.5) {
                    continue;
                }
                if !frame.can_claim_label(cand, plot, 2.0) {
                    continue;
                }
                let edge_hits: usize = rect_polylines_hit_count(cand, &edge_polylines, 2.0);
                if best_choice
                    .is_none_or(|(_, _, prev_hits): (Rect, TextAlign, usize)| edge_hits < prev_hits)
                {
                    best_choice = Some((cand, align, edge_hits));
                    if edge_hits == 0 {
                        break;
                    }
                }
            }
            if let Some((best_rect, best_align, _)) = best_choice
                && frame.try_claim_label(best_rect, plot, 2.0)
            {
                draw_label(
                    display_list,
                    best_rect,
                    fitted,
                    9.5,
                    FontWeight::Medium,
                    best_align,
                    label_col,
                );
            }
        }
    }
    let max_edge_lbl_w: f32 = (plot.get_width() * 0.25).clamp(36.0, 92.0);
    for (mid_pt, tang, text) in edge_captions.into_iter() {
        let Some(fitted) = fit_chart_text_to_width(&text, max_edge_lbl_w, 8.5, FontWeight::Normal)
        else {
            continue;
        };
        let sz: Size = measure_chart_text_size(&fitted, 8.5, FontWeight::Normal);
        let t_len: f32 = (tang.get_x() * tang.get_x() + tang.get_y() * tang.get_y())
            .sqrt()
            .max(1e-3);
        let nx: f32 = -tang.get_y() / t_len;
        let ny: f32 = tang.get_x() / t_len;
        let offsets: [f32; 5] = [10.0, -10.0, 16.0, -16.0, 0.0];
        let mut best_edge_lbl: Option<(Rect, usize)> = None;
        for &off in offsets.iter() {
            let cx: f32 = mid_pt.get_x() + nx * off - sz.get_width() * 0.5;
            let cy: f32 = mid_pt.get_y() + ny * off - sz.get_height() * 0.5;
            let cand: Rect = Rect::new(cx, cy, sz.get_width(), sz.get_height());
            if cand.get_x() < plot.get_x() + 1.5
                || cand.right() > plot.right() - 1.5
                || cand.get_y() < plot.get_y() + 1.5
                || cand.bottom() > plot.bottom() - 1.5
            {
                continue;
            }
            if rect_hits_any_obstacle(cand, &node_obstacles, 1.5) {
                continue;
            }
            if !frame.can_claim_label(cand, plot, 2.0) {
                continue;
            }
            let edge_hits: usize = rect_polylines_hit_count(cand, &edge_polylines, 1.5);
            if best_edge_lbl.is_none_or(|(_, prev_hits): (Rect, usize)| edge_hits < prev_hits) {
                best_edge_lbl = Some((cand, edge_hits));
                if edge_hits == 0 {
                    break;
                }
            }
        }
        if let Some((best_rect, _)) = best_edge_lbl
            && frame.try_claim_label(best_rect, plot, 2.0)
        {
            draw_label(
                display_list,
                best_rect,
                fitted,
                8.5,
                FontWeight::Normal,
                TextAlign::Center,
                edge_lbl_col,
            );
        }
    }
}

/// Computes the exact maximum safe radial tree radius so every outer node label fits strictly inside `plot`.
///
/// # Arguments
///
/// - `&[TreeLayoutNode]` - Flattened tree nodes with normalized `order` and `depth`.
/// - `usize` - Maximum tree depth (`>= 1`).
/// - `Rect` - Active plot rectangle.
/// - `f32` - Node circle radius in logical pixels.
/// - `bool` - Whether node labels are displayed.
///
/// # Returns
///
/// - `f32` - Maximum safe outer radius in logical pixels.
#[must_use]
fn solve_radial_tree_radius(
    flat: &[TreeLayoutNode],
    max_depth: usize,
    plot: Rect,
    node_r: f32,
    show_labels: bool,
) -> f32 {
    let half_w: f32 = plot.get_width() * 0.5 - 3.0;
    let half_h: f32 = plot.get_height() * 0.5 - 3.0;
    let mut best_r: f32 = (half_w.min(half_h) - node_r - 6.0).max(16.0);
    if !show_labels {
        return best_r;
    }
    let max_lbl_w: f32 = (plot.get_width() * 0.24).clamp(32.0, 92.0);
    let lbl_h: f32 = measure_chart_text_height(9.5);
    for item in flat.iter() {
        if item.depth == 0 || item.name.is_empty() {
            continue;
        }
        let d_frac: f32 = (item.depth as f32) / (max_depth as f32);
        if d_frac <= 1e-4 {
            continue;
        }
        let ang: f32 = -FRAC_PI_2 + item.order * TAU;
        let cos_a: f32 = ang.cos();
        let sin_a: f32 = ang.sin();
        let lw: f32 = measure_chart_text_size(&item.name, 9.5, FontWeight::Medium)
            .get_width()
            .min(max_lbl_w);
        let x_extra: f32 = if cos_a.abs() > 0.20 {
            node_r + 5.0 + lw
        } else {
            lw * 0.5 + 2.0
        };
        if cos_a.abs() > 1e-3 {
            let rx: f32 = ((half_w - x_extra) / (d_frac * cos_a.abs())).max(16.0);
            best_r = best_r.min(rx);
        }
        let y_extra: f32 = if sin_a.abs() > 0.25 {
            node_r + 4.0 + lbl_h
        } else {
            lbl_h * 0.5 + 2.0
        };
        if sin_a.abs() > 1e-3 {
            let ry: f32 = ((half_h - y_extra) / (d_frac * sin_a.abs())).max(16.0);
            best_r = best_r.min(ry);
        }
    }
    best_r.max(16.0)
}

/// Renders an orthogonal (`LeftRight`/`TopBottom`) or `Radial` hierarchical node-link `Tree` series with measured label clearances.
///
/// # Arguments
///
/// - `&mut DisplayList` - Target draw command buffer.
/// - `Rect` - Active plot rectangle.
/// - `SeriesMeta<'_>` - Series index, name, and color.
/// - `&EuvChartTreeSeries` - Tree descriptor.
/// - `&ChartDrawFrame<'_>` - Active chart frame context.
/// - `&mut Vec<EuvChartDatumHit>` - Hit-test output list.
pub(crate) fn render_tree_series(
    display_list: &mut DisplayList,
    plot: Rect,
    meta: SeriesMeta<'_>,
    tree: &EuvChartTreeSeries,
    frame: &ChartDrawFrame<'_>,
    hits: &mut Vec<EuvChartDatumHit>,
) {
    let mut flat: Vec<TreeLayoutNode> = Vec::new();
    let mut leaf_cursor: usize = 0;
    let _: f32 = collect_tree_nodes(tree.get_root(), 0, None, &mut leaf_cursor, &mut flat);
    if flat.is_empty() {
        return;
    }
    let max_depth: usize = flat
        .iter()
        .map(|item_count: &TreeLayoutNode| item_count.depth)
        .max()
        .unwrap_or(0)
        .max(1);
    let total_leaves: f32 = (leaf_cursor.max(1)) as f32;
    for item in flat.iter_mut() {
        item.order = (item.order + 0.5) / total_leaves;
    }
    let red_val: f32 = tree.get_symbol_size().clamp(3.0, 12.0);
    let lbl_h: f32 = measure_chart_text_height(9.5);
    let show_labels: bool = tree.get_show_labels();
    let max_leaf_w: f32 = flat
        .iter()
        .filter(|node_i: &&TreeLayoutNode| node_i.is_leaf)
        .map(|node_i: &TreeLayoutNode| {
            measure_chart_text_size(&node_i.name, 9.5, FontWeight::Medium).get_width()
        })
        .fold(0.0_f32, f32::max);
    let root_w: f32 = flat
        .first()
        .map(|node_i: &TreeLayoutNode| {
            measure_chart_text_size(&node_i.name, 9.5, FontWeight::Medium).get_width()
        })
        .unwrap_or(0.0);
    let (pad_left, pad_right, pad_top, pad_bot): (f32, f32, f32, f32) = match tree.get_layout() {
        EuvChartTreeLayout::OrthogonalLeftRight => {
            let p_left: f32 = if show_labels {
                (root_w * 0.5 + 6.0)
                    .min(plot.get_width() * 0.18)
                    .max(red_val + 8.0)
            } else {
                red_val + 8.0
            };
            let p_right: f32 = if show_labels {
                (max_leaf_w + red_val + 10.0)
                    .min(plot.get_width() * 0.34)
                    .max(24.0)
            } else {
                red_val + 8.0
            };
            let p_v: f32 = if show_labels {
                (red_val + lbl_h + 6.0).max(20.0)
            } else {
                red_val + 10.0
            };
            (p_left, p_right, p_v, p_v)
        }
        EuvChartTreeLayout::OrthogonalTopBottom => {
            let max_any_w: f32 = flat
                .iter()
                .map(|node_i: &TreeLayoutNode| {
                    measure_chart_text_size(&node_i.name, 9.5, FontWeight::Medium).get_width()
                })
                .fold(0.0_f32, f32::max);
            let p_side: f32 = if show_labels {
                (max_any_w * 0.5 + 6.0)
                    .min(plot.get_width() * 0.22)
                    .max(red_val + 8.0)
            } else {
                red_val + 8.0
            };
            let p_v: f32 = if show_labels {
                (red_val + lbl_h + 7.0).max(22.0)
            } else {
                red_val + 10.0
            };
            (p_side, p_side, p_v, p_v)
        }
        EuvChartTreeLayout::Radial => (12.0, 12.0, 12.0, 12.0),
    };
    let inner_w: f32 = (plot.get_width() - pad_left - pad_right).max(28.0);
    let inner_h: f32 = (plot.get_height() - pad_top - pad_bot).max(28.0);
    let cx: f32 = plot.get_x() + plot.get_width() * 0.5;
    let cy: f32 = plot.get_y() + plot.get_height() * 0.5;
    let max_r: f32 = solve_radial_tree_radius(&flat, max_depth, plot, red_val, show_labels);
    for item in flat.iter_mut() {
        let d_frac: f32 = (item.depth as f32) / (max_depth as f32);
        item.pos = match tree.get_layout() {
            EuvChartTreeLayout::OrthogonalLeftRight => Point::new(
                plot.get_x() + pad_left + d_frac * inner_w,
                plot.get_y() + pad_top + item.order * inner_h,
            ),
            EuvChartTreeLayout::OrthogonalTopBottom => Point::new(
                plot.get_x() + pad_left + item.order * inner_w,
                plot.get_y() + pad_top + d_frac * inner_h,
            ),
            EuvChartTreeLayout::Radial => {
                if item.depth == 0 {
                    Point::new(cx, cy)
                } else {
                    let ang: f32 = -FRAC_PI_2 + item.order * TAU;
                    let rr: f32 = d_frac * max_r;
                    Point::new(cx + rr * ang.cos(), cy + rr * ang.sin())
                }
            }
        };
    }
    let edge_col: Color = frame.get_tokens().get_palette().get_border();
    for item in flat.iter() {
        let Some(p_idx) = item.parent else {
            continue;
        };
        let p0: Point = flat[p_idx].pos;
        let p3: Point = item.pos;
        let curve: Vec<Point> = match tree.get_layout() {
            EuvChartTreeLayout::OrthogonalLeftRight => {
                let mx: f32 = (p0.get_x() + p3.get_x()) * 0.5;
                sample_cubic_bezier(
                    p0,
                    Point::new(mx, p0.get_y()),
                    Point::new(mx, p3.get_y()),
                    p3,
                    DRAW_BEZIER_SEGMENTS,
                )
            }
            EuvChartTreeLayout::OrthogonalTopBottom => {
                let my: f32 = (p0.get_y() + p3.get_y()) * 0.5;
                sample_cubic_bezier(
                    p0,
                    Point::new(p0.get_x(), my),
                    Point::new(p3.get_x(), my),
                    p3,
                    DRAW_BEZIER_SEGMENTS,
                )
            }
            EuvChartTreeLayout::Radial => vec![p0, p3],
        };
        draw_polyline(display_list, &curve, edge_col, 1.4, false);
    }
    let halo: Color = frame.get_tokens().get_palette().get_card();
    let label_col: Color = frame.get_tokens().get_palette().get_foreground();
    let pal_len: usize = frame.get_palette().len().max(1);
    let mut node_obstacles: Vec<Rect> = Vec::with_capacity(flat.len());
    for (item_index, item) in flat.iter().enumerate() {
        let col: Color = item
            .color
            .unwrap_or(frame.get_palette()[item.depth % pal_len]);
        draw_symbol(
            display_list,
            EuvChartSymbol::Circle,
            item.pos,
            red_val,
            col,
            halo,
        );
        let obs_r: f32 = red_val + 1.5;
        node_obstacles.push(Rect::new(
            item.pos.get_x() - obs_r,
            item.pos.get_y() - obs_r,
            obs_r * 2.0,
            obs_r * 2.0,
        ));
        hits.push(EuvChartDatumHit::point_hit(
            (meta.get_index(), meta.get_name().to_string(), item_index),
            (
                item.name.clone(),
                item.value,
                format_chart_number(item.value, ""),
            ),
            col,
            item.pos,
            (red_val + 6.0).max(10.0),
        ));
    }
    if show_labels {
        let max_lbl_w: f32 = match tree.get_layout() {
            EuvChartTreeLayout::OrthogonalLeftRight => (plot.get_width() * 0.30).clamp(40.0, 110.0),
            EuvChartTreeLayout::OrthogonalTopBottom => (plot.get_width() * 0.24).clamp(36.0, 96.0),
            EuvChartTreeLayout::Radial => (plot.get_width() * 0.24).clamp(32.0, 92.0),
        };
        for item in flat.iter() {
            if item.name.is_empty() {
                continue;
            }
            let avail_right_w: f32 =
                (plot.right() - 2.0 - (item.pos.get_x() + red_val + 4.0)).max(14.0);
            let fit_budget: f32 =
                if tree.get_layout() == EuvChartTreeLayout::OrthogonalLeftRight && item.is_leaf {
                    avail_right_w.min(max_lbl_w)
                } else {
                    max_lbl_w
                };
            let Some(fitted) =
                fit_chart_text_to_width(&item.name, fit_budget, 9.5, FontWeight::Medium)
            else {
                continue;
            };
            let sz: Size = measure_chart_text_size(&fitted, 9.5, FontWeight::Medium);
            let lw: f32 = sz.get_width();
            let lh: f32 = sz.get_height();
            let min_lx: f32 = plot.get_x() + 2.0;
            let max_lx: f32 = (plot.right() - 2.0 - lw).max(min_lx);
            let min_ly: f32 = plot.get_y() + 2.0;
            let max_ly: f32 = (plot.bottom() - 2.0 - lh).max(min_ly);
            let right_c: (f32, f32, TextAlign) = (
                item.pos.get_x() + red_val + 4.0,
                (item.pos.get_y() - lh * 0.5).clamp(min_ly, max_ly),
                TextAlign::Left,
            );
            let left_c: (f32, f32, TextAlign) = (
                item.pos.get_x() - red_val - 4.0 - lw,
                (item.pos.get_y() - lh * 0.5).clamp(min_ly, max_ly),
                TextAlign::Right,
            );
            let above_c: (f32, f32, TextAlign) = (
                (item.pos.get_x() - lw * 0.5).clamp(min_lx, max_lx),
                item.pos.get_y() - red_val - 3.0 - lh,
                TextAlign::Center,
            );
            let below_c: (f32, f32, TextAlign) = (
                (item.pos.get_x() - lw * 0.5).clamp(min_lx, max_lx),
                item.pos.get_y() + red_val + 3.0,
                TextAlign::Center,
            );
            let candidates: [(f32, f32, TextAlign); 4] = match tree.get_layout() {
                EuvChartTreeLayout::OrthogonalLeftRight => {
                    if item.is_leaf {
                        [right_c, above_c, below_c, left_c]
                    } else {
                        [above_c, below_c, left_c, right_c]
                    }
                }
                EuvChartTreeLayout::OrthogonalTopBottom => {
                    if item.depth == 0 {
                        [above_c, right_c, left_c, below_c]
                    } else if item.is_leaf {
                        [below_c, above_c, right_c, left_c]
                    } else {
                        [right_c, left_c, above_c, below_c]
                    }
                }
                EuvChartTreeLayout::Radial => {
                    if item.depth == 0 {
                        [above_c, below_c, right_c, left_c]
                    } else {
                        let ang: f32 = -FRAC_PI_2 + item.order * TAU;
                        let cos_a: f32 = ang.cos();
                        let sin_a: f32 = ang.sin();
                        if cos_a > 0.25 {
                            [right_c, above_c, below_c, left_c]
                        } else if cos_a < -0.25 {
                            [left_c, above_c, below_c, right_c]
                        } else if sin_a < 0.0 {
                            [above_c, right_c, left_c, below_c]
                        } else {
                            [below_c, right_c, left_c, above_c]
                        }
                    }
                }
            };
            for &(cand_x, cand_y, align) in candidates.iter() {
                let cand: Rect = Rect::new(cand_x, cand_y, lw, lh);
                if cand.get_x() < plot.get_x() + 1.5
                    || cand.right() > plot.right() - 1.5
                    || cand.get_y() < plot.get_y() + 1.5
                    || cand.bottom() > plot.bottom() - 1.5
                {
                    continue;
                }
                if rect_hits_any_obstacle(cand, &node_obstacles, 1.0) {
                    continue;
                }
                if frame.try_claim_label(cand, plot, 2.0) {
                    draw_label(
                        display_list,
                        cand,
                        fitted,
                        9.5,
                        FontWeight::Medium,
                        align,
                        label_col,
                    );
                    break;
                }
            }
        }
    }
}

/// Recursively flattens a hierarchy tree assigning vertical/angular leaf ordering.
///
/// # Arguments
///
/// - `&EuvChartHierarchyNode` - Current tree node.
/// - `usize` - Current depth.
/// - `Option<usize>` - Parent index in `out`.
/// - `&mut usize` - Running leaf counter.
/// - `&mut Vec<TreeLayoutNode>` - Output flattened tree nodes.
///
/// # Returns
///
/// - `f32` - Mean leaf slot order assigned to this subtree.
fn collect_tree_nodes(
    node: &EuvChartHierarchyNode,
    depth: usize,
    parent: Option<usize>,
    leaf_cursor: &mut usize,
    out: &mut Vec<TreeLayoutNode>,
) -> f32 {
    let my_idx: usize = out.len();
    let children: &[EuvChartHierarchyNode] = node.get_children().as_slice();
    out.push(TreeLayoutNode {
        name: node.get_name().clone(),
        value: node.total_value(),
        color: node.color_opt(),
        depth,
        order: 0.0,
        pos: Point::default(),
        parent,
        is_leaf: children.is_empty(),
    });
    let order_val: f32 = if children.is_empty() {
        let cur: f32 = *leaf_cursor as f32;
        *leaf_cursor += 1;
        cur
    } else {
        let mut first_o: f32 = 0.0;
        let mut last_o: f32 = 0.0;
        for (idx, ch) in children.iter().enumerate() {
            let co: f32 = collect_tree_nodes(ch, depth + 1, Some(my_idx), leaf_cursor, out);
            if idx == 0 {
                first_o = co;
            }
            last_o = co;
        }
        (first_o + last_o) * 0.5
    };
    out[my_idx].order = order_val;
    order_val
}

/// Renders a multi-axis `Parallel` coordinates polyline series colored by category or `VisualMap` with measured axis-label clearances.
///
/// # Arguments
///
/// - `&mut DisplayList` - Target draw command buffer.
/// - `Rect` - Active plot rectangle.
/// - `SeriesMeta<'_>` - Series index, name, and color.
/// - `&EuvChartParallelSeries` - Parallel descriptor.
/// - `&ChartDrawFrame<'_>` - Active chart frame context.
/// - `&mut Vec<EuvChartDatumHit>` - Hit-test output list.
pub(crate) fn render_parallel_series(
    display_list: &mut DisplayList,
    plot: Rect,
    meta: SeriesMeta<'_>,
    parallel: &EuvChartParallelSeries,
    frame: &ChartDrawFrame<'_>,
    hits: &mut Vec<EuvChartDatumHit>,
) {
    let axes: &[EuvChartParallelAxis] = parallel.get_axes().as_slice();
    if axes.len() < 2 {
        return;
    }
    let theme_palette: ThemePalette = frame.get_tokens().get_palette();
    let mut bounds: Vec<(f32, f32)> = Vec::with_capacity(axes.len());
    for (dim_i, ax) in axes.iter().enumerate() {
        let (o_min, o_max): (Option<f32>, Option<f32>) = ax.bounds_opt();
        let mut lo: f32 = f32::INFINITY;
        let mut hi: f32 = f32::NEG_INFINITY;
        for row in parallel.get_rows().iter() {
            if let Some(&item_val) = row.get_values().get(dim_i)
                && item_val.is_finite()
            {
                lo = lo.min(item_val);
                hi = hi.max(item_val);
            }
        }
        let r_lo: f32 = o_min.unwrap_or(if lo.is_finite() { lo } else { 0.0 });
        let r_hi: f32 = o_max.unwrap_or(if hi.is_finite() && hi > r_lo {
            hi
        } else {
            r_lo + 100.0
        });
        bounds.push((r_lo, r_hi));
    }
    let title_h: f32 = measure_chart_text_height(9.5);
    let val_h: f32 = measure_chart_text_height(8.5);
    let first_w: f32 = measure_chart_text_size(axes[0].get_name(), 9.5, FontWeight::SemiBold)
        .get_width()
        .max(
            measure_chart_text_size(
                &format_chart_number(bounds[0].1, ""),
                8.5,
                FontWeight::Normal,
            )
            .get_width(),
        )
        .max(
            measure_chart_text_size(
                &format_chart_number(bounds[0].0, ""),
                8.5,
                FontWeight::Normal,
            )
            .get_width(),
        );
    let last_idx: usize = axes.len() - 1;
    let last_w: f32 = measure_chart_text_size(axes[last_idx].get_name(), 9.5, FontWeight::SemiBold)
        .get_width()
        .max(
            measure_chart_text_size(
                &format_chart_number(bounds[last_idx].1, ""),
                8.5,
                FontWeight::Normal,
            )
            .get_width(),
        )
        .max(
            measure_chart_text_size(
                &format_chart_number(bounds[last_idx].0, ""),
                8.5,
                FontWeight::Normal,
            )
            .get_width(),
        );
    let pad_left: f32 = (first_w * 0.5 + 4.0).min(plot.get_width() * 0.18).max(18.0);
    let pad_right: f32 = (last_w * 0.5 + 4.0).min(plot.get_width() * 0.18).max(18.0);
    let pad_top: f32 = 4.0 + title_h + 3.0 + val_h + 5.0;
    let pad_bot: f32 = 5.0 + val_h + 4.0;
    let x0: f32 = plot.get_x() + pad_left;
    let width_val: f32 = (plot.get_width() - pad_left - pad_right).max(32.0);
    let y0: f32 = plot.get_y() + pad_top;
    let height_val: f32 = (plot.get_height() - pad_top - pad_bot).max(24.0);
    let y1: f32 = y0 + height_val;
    for dim_i in 0..axes.len() {
        let ax_x: f32 = x0 + width_val * ((dim_i as f32) / ((axes.len() - 1) as f32));
        display_list.push(DrawCommand::Line {
            from: Point::new(ax_x, y0),
            to: Point::new(ax_x, y1),
            color: theme_palette.get_border(),
            width: 1.4,
        });
    }
    let pal_len: usize = frame.get_palette().len().max(1);
    let alpha: f32 = parallel.get_line_opacity().clamp(0.15, 1.0);
    for (r_i, row) in parallel.get_rows().iter().enumerate() {
        let mut pts: Vec<Point> = Vec::with_capacity(axes.len());
        for (dim_i, &(lo, hi)) in bounds.iter().enumerate() {
            let tex_v: f32 = row.get_values().get(dim_i).copied().unwrap_or(lo);
            let frac: f32 = ((tex_v - lo) / (hi - lo).max(1e-5)).clamp(0.0, 1.0);
            let ax_x: f32 = x0 + width_val * ((dim_i as f32) / ((axes.len() - 1) as f32));
            let py: f32 = y1 - frac * height_val;
            pts.push(Point::new(ax_x, py));
        }
        let last_v: f32 = row.get_values().last().copied().unwrap_or(0.0);
        let col: Color = row.color_opt().unwrap_or_else(|| {
            if let Some(vm) = *frame.try_get_visual_eval() {
                vm.map_color(last_v)
            } else {
                frame.get_palette()[row.get_category() % pal_len]
            }
        });
        draw_polyline(
            display_list,
            &pts,
            col.multiply_alpha(alpha),
            parallel.get_line_width().max(1.0),
            false,
        );
        if let Some(&mid) = pts.get(pts.len() / 2) {
            hits.push(EuvChartDatumHit::point_hit(
                (meta.get_index(), meta.get_name().to_string(), r_i),
                (
                    row.get_name().clone(),
                    last_v,
                    format_chart_number(last_v, ""),
                ),
                col,
                mid,
                14.0,
            ));
        }
    }
    let axis_step: f32 = width_val / ((axes.len() - 1) as f32);
    let slot_w: f32 = (axis_step - 4.0).max(20.0);
    for (dim_i, ax) in axes.iter().enumerate() {
        let ax_x: f32 = x0 + width_val * ((dim_i as f32) / ((axes.len() - 1) as f32));
        if let Some(fitted_name) =
            fit_chart_text_to_width(ax.get_name(), slot_w, 9.5, FontWeight::SemiBold)
        {
            let name_sz: Size = measure_chart_text_size(&fitted_name, 9.5, FontWeight::SemiBold);
            let max_nx: f32 = (plot.right() - 2.0 - name_sz.get_width()).max(plot.get_x() + 2.0);
            let nx: f32 = (ax_x - name_sz.get_width() * 0.5).clamp(plot.get_x() + 2.0, max_nx);
            let name_rect: Rect = Rect::new(nx, plot.get_y() + 4.0, name_sz.get_width(), title_h);
            if frame.try_claim_label(name_rect, plot, 2.0) {
                draw_label(
                    display_list,
                    name_rect,
                    fitted_name,
                    9.5,
                    FontWeight::SemiBold,
                    TextAlign::Center,
                    theme_palette.get_foreground(),
                );
            }
        }
        let (lo, hi): (f32, f32) = bounds[dim_i];
        let hi_text: String = format_chart_number(hi, "");
        if let Some(fitted_hi) = fit_chart_text_to_width(&hi_text, slot_w, 8.5, FontWeight::Normal)
        {
            let hi_sz: Size = measure_chart_text_size(&fitted_hi, 8.5, FontWeight::Normal);
            let max_hx: f32 = (plot.right() - 2.0 - hi_sz.get_width()).max(plot.get_x() + 2.0);
            let hx: f32 = (ax_x - hi_sz.get_width() * 0.5).clamp(plot.get_x() + 2.0, max_hx);
            let hi_rect: Rect = Rect::new(
                hx,
                plot.get_y() + 4.0 + title_h + 3.0,
                hi_sz.get_width(),
                val_h,
            );
            if frame.try_claim_label(hi_rect, plot, 2.0) {
                draw_label(
                    display_list,
                    hi_rect,
                    fitted_hi,
                    8.5,
                    FontWeight::Normal,
                    TextAlign::Center,
                    theme_palette.get_muted_foreground(),
                );
            }
        }
        let lo_text: String = format_chart_number(lo, "");
        if let Some(fitted_lo) = fit_chart_text_to_width(&lo_text, slot_w, 8.5, FontWeight::Normal)
        {
            let lo_sz: Size = measure_chart_text_size(&fitted_lo, 8.5, FontWeight::Normal);
            let max_lx: f32 = (plot.right() - 2.0 - lo_sz.get_width()).max(plot.get_x() + 2.0);
            let lx: f32 = (ax_x - lo_sz.get_width() * 0.5).clamp(plot.get_x() + 2.0, max_lx);
            let lo_y: f32 = (y1 + 5.0).min(plot.bottom() - 2.0 - val_h);
            let lo_rect: Rect = Rect::new(lx, lo_y, lo_sz.get_width(), val_h);
            if frame.try_claim_label(lo_rect, plot, 2.0) {
                draw_label(
                    display_list,
                    lo_rect,
                    fitted_lo,
                    8.5,
                    FontWeight::Normal,
                    TextAlign::Center,
                    theme_palette.get_muted_foreground(),
                );
            }
        }
    }
}

/// Builds the active list of geographic polygon regions for `geo` (built-in World/Continents or Custom).
///
/// # Arguments
///
/// - `&EuvChartGeo` - Geographic coordinate system configuration.
///
/// # Returns
///
/// - `Vec<EuvChartGeoRegion>` - Resolved regions ready for projection.
#[must_use]
pub(crate) fn resolve_geo_regions(geo: &EuvChartGeo) -> Vec<EuvChartGeoRegion> {
    if geo.get_preset() == EuvChartGeoMapPreset::Custom {
        return geo.get_regions().clone();
    }
    let mut regions: Vec<EuvChartGeoRegion> = vec![
        EuvChartGeoRegion::new(
            GEO_NAME_NORTH_AMERICA,
            GEO_CODE_NA,
            vec![GEO_POLY_NORTH_AMERICA.to_vec()],
        ),
        EuvChartGeoRegion::new(
            GEO_NAME_SOUTH_AMERICA,
            GEO_CODE_SA,
            vec![GEO_POLY_SOUTH_AMERICA.to_vec()],
        ),
        EuvChartGeoRegion::new(GEO_NAME_EUROPE, GEO_CODE_EU, vec![GEO_POLY_EUROPE.to_vec()]),
        EuvChartGeoRegion::new(GEO_NAME_AFRICA, GEO_CODE_AF, vec![GEO_POLY_AFRICA.to_vec()]),
        EuvChartGeoRegion::new(GEO_NAME_ASIA, GEO_CODE_AS, vec![GEO_POLY_ASIA.to_vec()]),
        EuvChartGeoRegion::new(
            GEO_NAME_OCEANIA,
            GEO_CODE_OC,
            vec![GEO_POLY_OCEANIA.to_vec()],
        ),
    ];
    if geo.get_preset() == EuvChartGeoMapPreset::World {
        regions.push(EuvChartGeoRegion::new(
            GEO_NAME_UNITED_STATES,
            GEO_CODE_US,
            vec![GEO_POLY_UNITED_STATES.to_vec()],
        ));
        regions.push(EuvChartGeoRegion::new(
            GEO_NAME_BRAZIL,
            GEO_CODE_BR,
            vec![GEO_POLY_BRAZIL.to_vec()],
        ));
        regions.push(EuvChartGeoRegion::new(
            GEO_NAME_CHINA,
            GEO_CODE_CN,
            vec![GEO_POLY_CHINA.to_vec()],
        ));
    }
    regions.extend(geo.get_regions().iter().cloned());
    regions
}

/// Tests whether `sample_point` lies strictly inside a closed 2D polygon ring using the even-odd ray-casting rule.
///
/// # Arguments
///
/// - `Point` - Screen-space query coordinate.
/// - `&[Point]` - Ordered vertices of the closed polygon ring.
///
/// # Returns
///
/// - `bool` - `true` when `sample_point` falls inside `polygon`.
#[must_use]
fn point_in_geo_polygon(sample_point: Point, polygon: &[Point]) -> bool {
    let vertex_count: usize = polygon.len();
    if vertex_count < 3 {
        return false;
    }
    let query_x: f32 = sample_point.get_x();
    let query_y: f32 = sample_point.get_y();
    let mut inside: bool = false;
    let mut prev_idx: usize = vertex_count - 1;
    for curr_idx in 0..vertex_count {
        let curr_pt: Point = polygon[curr_idx];
        let prev_pt: Point = polygon[prev_idx];
        let curr_y: f32 = curr_pt.get_y();
        let prev_y: f32 = prev_pt.get_y();
        if (curr_y > query_y) != (prev_y > query_y) {
            let denom: f32 = prev_y - curr_y;
            if denom.abs() > 1e-6 {
                let intersect_x: f32 = curr_pt.get_x()
                    + (query_y - curr_y) * (prev_pt.get_x() - curr_pt.get_x()) / denom;
                if query_x < intersect_x {
                    inside = !inside;
                }
            }
        }
        prev_idx = curr_idx;
    }
    inside
}

/// Tests whether `sample_point` falls inside any ring of a region's projected screen-space polygons.
///
/// # Arguments
///
/// - `Point` - Screen-space query coordinate.
/// - `&[Vec<Point>]` - Projected polygon rings belonging to one geographic region.
///
/// # Returns
///
/// - `bool` - `true` when any ring contains `sample_point`.
#[must_use]
fn point_in_any_geo_polygon(sample_point: Point, polygons: &[Vec<Point>]) -> bool {
    polygons
        .iter()
        .any(|ring: &Vec<Point>| point_in_geo_polygon(sample_point, ring.as_slice()))
}

/// Samples the actual topmost rendered opaque background color behind `sample_point` on the GeoMap.
///
/// # Arguments
///
/// - `Point` - Screen-space query coordinate.
/// - `&[(Vec<Point>, Color)]` - All painted region polygons and their opaque composited fills in paint order.
/// - `Color` - Opaque composited ocean backdrop color.
///
/// # Returns
///
/// - `Color` - Effective opaque surface color directly behind `sample_point`.
#[must_use]
fn sample_geo_rendered_bg(
    sample_point: Point,
    drawn_polygons: &[(Vec<Point>, Color)],
    ocean_effective: Color,
) -> Color {
    for (ring, fill_color) in drawn_polygons.iter().rev() {
        if point_in_geo_polygon(sample_point, ring.as_slice()) {
            return *fill_color;
        }
    }
    ocean_effective
}

/// Returns five representative sample points (center plus inset corners) inside a GeoMap region label rectangle.
///
/// # Arguments
///
/// - `Rect` - Candidate or final region label rectangle.
///
/// # Returns
///
/// - `[Point; 5]` - `[center, top_left, top_right, bottom_left, bottom_right]` sample coordinates.
#[must_use]
fn geo_label_sample_points(label_rect: Rect) -> [Point; 5] {
    let center_x: f32 = label_rect.get_x() + label_rect.get_width() * 0.5;
    let center_y: f32 = label_rect.get_y() + label_rect.get_height() * 0.5;
    let inset_x: f32 = 1.0_f32.min(label_rect.get_width() * 0.25);
    let inset_y: f32 = 1.0_f32.min(label_rect.get_height() * 0.25);
    let left_x: f32 = label_rect.get_x() + inset_x;
    let right_x: f32 = label_rect.right() - inset_x;
    let top_y: f32 = label_rect.get_y() + inset_y;
    let bottom_y: f32 = label_rect.bottom() - inset_y;
    [
        Point::new(center_x, center_y),
        Point::new(left_x, top_y),
        Point::new(right_x, top_y),
        Point::new(left_x, bottom_y),
        Point::new(right_x, bottom_y),
    ]
}

/// Resolves the highest-contrast text ink (`#09090B` vs `#FFFFFF`) and worst-case WCAG 2.1 contrast ratio across the actual rendered pixels behind `label_rect`.
///
/// # Arguments
///
/// - `Rect` - Candidate or final placed region label rectangle.
/// - `&[(Vec<Point>, Color)]` - Painted region polygons and opaque fills in paint order.
/// - `Color` - Opaque composited ocean backdrop color.
///
/// # Returns
///
/// - `(Color, f32)` - Selected ink color and its minimum WCAG contrast ratio across all five label sample points.
#[must_use]
fn resolve_geo_label_contrast(
    label_rect: Rect,
    drawn_polygons: &[(Vec<Point>, Color)],
    ocean_effective: Color,
) -> (Color, f32) {
    let dark_ink: Color = Color::hex(0x09090B);
    let light_ink: Color = Color::hex(0xFFFFFF);
    let samples: [Point; 5] = geo_label_sample_points(label_rect);
    let mut worst_dark: f32 = f32::INFINITY;
    let mut worst_light: f32 = f32::INFINITY;
    for &sample_point in samples.iter() {
        let actual_bg: Color =
            sample_geo_rendered_bg(sample_point, drawn_polygons, ocean_effective);
        worst_dark = worst_dark.min(contrast_ratio(dark_ink, actual_bg));
        worst_light = worst_light.min(contrast_ratio(light_ink, actual_bg));
    }
    if worst_dark >= worst_light {
        (dark_ink, worst_dark)
    } else {
        (light_ink, worst_light)
    }
}

/// Projects a `(longitude, latitude)` degree pair through `proj` onto logical screen pixels.
///
/// # Arguments
///
/// - `GeoProjection` - Active map viewport projection.
/// - `f32` - Longitude in degrees.
/// - `f32` - Latitude in degrees.
///
/// # Returns
///
/// - `Point` - Projected screen coordinate.
#[must_use]
fn project_geo_point(proj: GeoProjection, lon: f32, lat: f32) -> Point {
    let tx: f32 = (lon - proj.min_lon) / (proj.max_lon - proj.min_lon).max(1e-4);
    let ty: f32 = 1.0 - (lat - proj.min_lat) / (proj.max_lat - proj.min_lat).max(1e-4);
    Point::new(
        proj.viewport.get_x() + tx * proj.viewport.get_width(),
        proj.viewport.get_y() + ty * proj.viewport.get_height(),
    )
}

/// Renders a `Geo` choropleth map plus any Geo-bound `Scatter`, `EffectScatter`, and `Lines` overlays with collision-free labels and trimmed arrowheads.
///
/// # Arguments
///
/// - `&mut DisplayList` - Target draw command buffer.
/// - `Rect` - Active plot rectangle.
/// - `&EuvChartGeo` - Geographic coordinate system configuration.
/// - `&[EuvChartSeries]` - All chart series.
/// - `&[bool]` - Visibility flags aligned with `series`.
/// - `&ChartDrawFrame<'_>` - Active chart frame context.
/// - `&mut Vec<EuvChartDatumHit>` - Hit-test output list.
pub(crate) fn render_geo_system(
    display_list: &mut DisplayList,
    plot: Rect,
    geo: &EuvChartGeo,
    series: &[EuvChartSeries],
    visible: &[bool],
    frame: &ChartDrawFrame<'_>,
    hits: &mut Vec<EuvChartDatumHit>,
) {
    let regions: Vec<EuvChartGeoRegion> = resolve_geo_regions(geo);
    let mut min_lon: f32 = f32::INFINITY;
    let mut max_lon: f32 = f32::NEG_INFINITY;
    let mut min_lat: f32 = f32::INFINITY;
    let mut max_lat: f32 = f32::NEG_INFINITY;
    for red_val in regions.iter() {
        for ring in red_val.get_polygons().iter() {
            for &(lon, lat) in ring.iter() {
                min_lon = min_lon.min(lon);
                max_lon = max_lon.max(lon);
                min_lat = min_lat.min(lat);
                max_lat = max_lat.max(lat);
            }
        }
    }
    if !min_lon.is_finite() {
        min_lon = -180.0;
        max_lon = 180.0;
        min_lat = -60.0;
        max_lat = 75.0;
    }
    let pad_x: f32 = 12.0;
    let pad_top: f32 = 14.0;
    let pad_bot: f32 = 12.0;
    let inner_w: f32 = (plot.get_width() - pad_x * 2.0).max(20.0);
    let inner_h: f32 = (plot.get_height() - pad_top - pad_bot).max(20.0);
    let geo_aspect: f32 = ((max_lon - min_lon).max(1.0)) / ((max_lat - min_lat).max(1.0));
    let (vp_w, vp_h): (f32, f32) = if inner_w / inner_h > geo_aspect {
        (inner_h * geo_aspect, inner_h)
    } else {
        (inner_w, inner_w / geo_aspect)
    };
    let proj: GeoProjection = GeoProjection {
        min_lon,
        max_lon,
        min_lat,
        max_lat,
        viewport: Rect::new(
            plot.get_x() + (plot.get_width() - vp_w) * 0.5,
            plot.get_y() + pad_top + (inner_h - vp_h) * 0.5,
            vp_w,
            vp_h,
        ),
    };
    let theme_palette: ThemePalette = frame.get_tokens().get_palette();
    let ocean_bg: Color = theme_palette.get_muted().multiply_alpha(0.32);
    display_list.push(DrawCommand::FillRoundedRect {
        rect: plot,
        color: ocean_bg,
        radius: CornerRadius::all(6.0),
        border: Border::new(1.0, theme_palette.get_border().multiply_alpha(0.5)),
    });
    let mut region_values: HashMap<String, (f32, Option<Color>, usize, String)> = HashMap::new();
    let mut show_map_labels: bool = geo.get_show_labels();
    let mut border_w: f32 = 1.0;
    for (s_i, source_val) in series.iter().enumerate() {
        if !visible.get(s_i).copied().unwrap_or(true) {
            continue;
        }
        if let EuvChartSeriesData::GeoMap(gm) = source_val.get_data() {
            show_map_labels = show_map_labels && gm.get_show_labels();
            border_w = gm.get_border_width().max(0.8);
            for delta_val in gm.get_data().iter() {
                let _: Option<(f32, Option<Color>, usize, String)> = region_values.insert(
                    delta_val.get_region_name().to_ascii_lowercase(),
                    (
                        delta_val.get_value(),
                        delta_val.color_opt(),
                        s_i,
                        source_val.get_name().clone(),
                    ),
                );
            }
        }
    }
    let fallback_land: Color = theme_palette.get_secondary();
    let border_col: Color = theme_palette.get_card();
    let ocean_effective: Color = blend_over(ocean_bg, border_col);
    let mut drawn_polygons: Vec<(Vec<Point>, Color)> = Vec::new();
    let mut region_labels: Vec<(Point, String, Vec<Vec<Point>>)> = Vec::new();
    for (r_i, reg) in regions.iter().enumerate() {
        let lookup: Option<&(f32, Option<Color>, usize, String)> = region_values
            .get(&reg.get_name().to_ascii_lowercase())
            .or_else(|| region_values.get(&reg.get_code().to_ascii_lowercase()));
        let fill: Color = match lookup {
            Some(&(item_val, exp_col, _, _)) => exp_col.unwrap_or_else(|| {
                (*frame.try_get_visual_eval())
                    .map(|vm: &EuvChartVisualEvaluator| vm.map_color(item_val))
                    .unwrap_or_else(|| theme_palette.get_primary().multiply_alpha(0.75))
            }),
            None => fallback_land,
        };
        let fill_effective: Color = blend_over(fill, ocean_effective);
        let mut sum_x: f32 = 0.0;
        let mut sum_y: f32 = 0.0;
        let mut total_pts: usize = 0;
        let mut own_rings: Vec<Vec<Point>> = Vec::with_capacity(reg.get_polygons().len());
        for ring in reg.get_polygons().iter() {
            let pts: Vec<Point> = ring
                .iter()
                .map(|&(lon, lat): &(f32, f32)| project_geo_point(proj, lon, lat))
                .collect();
            for &sample_point in pts.iter() {
                sum_x += sample_point.get_x();
                sum_y += sample_point.get_y();
                total_pts += 1;
            }
            draw_polygon_fill(display_list, &pts, fill);
            draw_polygon_stroke(display_list, &pts, border_col, border_w);
            drawn_polygons.push((pts.clone(), fill_effective));
            own_rings.push(pts);
        }
        let anchor: Point = if let Some((lon, lat)) = reg.label_center_opt() {
            project_geo_point(proj, lon, lat)
        } else if total_pts > 0 {
            Point::new(sum_x / (total_pts as f32), sum_y / (total_pts as f32))
        } else {
            Point::new(
                proj.viewport.get_x() + proj.viewport.get_width() * 0.5,
                proj.viewport.get_y() + proj.viewport.get_height() * 0.5,
            )
        };
        if show_map_labels && vp_w >= 200.0 && !reg.get_code().is_empty() {
            region_labels.push((anchor, reg.get_code().clone(), own_rings));
        }
        if let Some(&(tex_v, _, s_i, ref s_name)) = lookup {
            hits.push(EuvChartDatumHit::point_hit(
                (s_i, s_name.clone(), r_i),
                (
                    reg.get_name().clone(),
                    tex_v,
                    format_chart_number(tex_v, ""),
                ),
                fill,
                anchor,
                20.0,
            ));
        }
    }
    let halo: Color = theme_palette.get_card();
    let pal_len: usize = frame.get_palette().len().max(1);
    let mut geo_arrows: Vec<[Point; 3]> = Vec::new();
    let mut geo_arc_polylines: Vec<Vec<Point>> = Vec::new();
    let mut geo_obstacles: Vec<Rect> = Vec::new();
    for (s_i, scale_val) in series.iter().enumerate() {
        if !visible.get(s_i).copied().unwrap_or(true) {
            continue;
        }
        let base_col: Color = scale_val
            .color_opt()
            .unwrap_or(frame.get_palette()[s_i % pal_len]);
        match scale_val.get_data() {
            EuvChartSeriesData::Lines(lines)
                if lines.get_coordinate_system() == EuvChartCoordinateSystem::Geo =>
            {
                let mut pair_groups: HashMap<[i32; 4], Vec<usize>> = HashMap::new();
                for (a_i, arc) in lines.get_arcs().iter().enumerate() {
                    let k0: (i32, i32) = (
                        (arc.get_from_x() * 10.0).round() as i32,
                        (arc.get_from_y() * 10.0).round() as i32,
                    );
                    let k1: (i32, i32) = (
                        (arc.get_to_x() * 10.0).round() as i32,
                        (arc.get_to_y() * 10.0).round() as i32,
                    );
                    let key: [i32; 4] = if k0 <= k1 {
                        [k0.0, k0.1, k1.0, k1.1]
                    } else {
                        [k1.0, k1.1, k0.0, k0.1]
                    };
                    pair_groups.entry(key).or_default().push(a_i);
                }
                for (a_i, arc) in lines.get_arcs().iter().enumerate() {
                    let raw_p0: Point = project_geo_point(proj, arc.get_from_x(), arc.get_from_y());
                    let raw_p2: Point = project_geo_point(proj, arc.get_to_x(), arc.get_to_y());
                    let p0: Point = Point::new(
                        raw_p0.get_x().clamp(plot.get_x() + 4.0, plot.right() - 4.0),
                        raw_p0
                            .get_y()
                            .clamp(plot.get_y() + 4.0, plot.bottom() - 4.0),
                    );
                    let p2: Point = Point::new(
                        raw_p2.get_x().clamp(plot.get_x() + 4.0, plot.right() - 4.0),
                        raw_p2
                            .get_y()
                            .clamp(plot.get_y() + 4.0, plot.bottom() - 4.0),
                    );
                    let k0: (i32, i32) = (
                        (arc.get_from_x() * 10.0).round() as i32,
                        (arc.get_from_y() * 10.0).round() as i32,
                    );
                    let k1: (i32, i32) = (
                        (arc.get_to_x() * 10.0).round() as i32,
                        (arc.get_to_y() * 10.0).round() as i32,
                    );
                    let key: [i32; 4] = if k0 <= k1 {
                        [k0.0, k0.1, k1.0, k1.1]
                    } else {
                        [k1.0, k1.1, k0.0, k0.1]
                    };
                    let peers: &[usize] = pair_groups
                        .get(&key)
                        .map(|list: &Vec<usize>| list.as_slice())
                        .unwrap_or(&[]);
                    let peer_count: usize = peers.len().max(1);
                    let peer_slot: usize = peers
                        .iter()
                        .position(|&idx: &usize| idx == a_i)
                        .unwrap_or(0);
                    let (lo_pt, hi_pt): (Point, Point) = if k0 <= k1 { (p0, p2) } else { (p2, p0) };
                    let cdx: f32 = hi_pt.get_x() - lo_pt.get_x();
                    let cdy: f32 = hi_pt.get_y() - lo_pt.get_y();
                    let cdist: f32 = (cdx * cdx + cdy * cdy).sqrt().max(1e-3);
                    let cnx: f32 = -cdy / cdist;
                    let cny: f32 = cdx / cdist;
                    let signed_curve: f32 = if peer_count == 1 {
                        if k0 <= k1 {
                            lines.get_curveness()
                        } else {
                            -lines.get_curveness()
                        }
                    } else {
                        let centered: f32 = (peer_slot as f32) - ((peer_count - 1) as f32) * 0.5;
                        let step: f32 = lines.get_curveness().abs().clamp(0.18, 0.36);
                        if peer_count == 2 {
                            centered * 2.0 * step
                        } else {
                            centered * step
                        }
                    };
                    let ctrl: Point = Point::new(
                        ((p0.get_x() + p2.get_x()) * 0.5 + cnx * cdist * signed_curve)
                            .clamp(plot.get_x() + 6.0, plot.right() - 6.0),
                        ((p0.get_y() + p2.get_y()) * 0.5 + cny * cdist * signed_curve)
                            .clamp(plot.get_y() + 6.0, plot.bottom() - 6.0),
                    );
                    let stroke: Color = arc.color_opt().unwrap_or(base_col);
                    let trim_r: f32 = if cdist > 20.0 { 5.0 } else { 2.0 };
                    let pts: Vec<Point> = sample_trimmed_quad_bezier(
                        p0,
                        ctrl,
                        p2,
                        trim_r,
                        trim_r,
                        DRAW_BEZIER_SEGMENTS,
                    );
                    if pts.len() < 2 {
                        continue;
                    }
                    let arrow_len: f32 = 7.0_f32.min((cdist - trim_r * 2.0) * 0.4).clamp(4.0, 7.0);
                    let arrow_tri: Option<[Point; 3]> = if lines.get_show_arrows() {
                        compute_arrow_triangle(pts[pts.len() - 2], pts[pts.len() - 1], arrow_len)
                            .filter(|&tri: &[Point; 3]| {
                                triangle_inside_rect(tri, plot, 1.0)
                                    && !geo_arrows
                                        .iter()
                                        .any(|&prev: &[Point; 3]| triangles_overlap(tri, prev, 0.5))
                            })
                    } else {
                        None
                    };
                    let shaft_pts: Vec<Point> = if arrow_tri.is_some() {
                        trim_polyline_tail(&pts, arrow_len * DRAW_ARROW_SHAFT_PULLBACK)
                    } else {
                        pts.clone()
                    };
                    if shaft_pts.len() >= 2 {
                        draw_polyline(
                            display_list,
                            &shaft_pts,
                            stroke,
                            lines.get_line_width().max(1.4),
                            false,
                        );
                        geo_arc_polylines.push(shaft_pts);
                    }
                    if let Some(tri) = arrow_tri {
                        display_list.push(DrawCommand::Triangle {
                            p0: tri[0],
                            p1: tri[1],
                            p2: tri[2],
                            color: stroke,
                        });
                        geo_arrows.push(tri);
                        geo_obstacles.push(triangle_bbox(tri));
                    }
                    hits.push(EuvChartDatumHit::point_hit(
                        (s_i, scale_val.get_name().clone(), a_i),
                        (
                            format!("{} -> {}", arc.get_from_name(), arc.get_to_name()),
                            arc.get_value(),
                            format_chart_number(arc.get_value(), ""),
                        ),
                        stroke,
                        pts[pts.len() / 2],
                        10.0,
                    ));
                }
            }
            EuvChartSeriesData::Scatter(scale_factor)
            | EuvChartSeriesData::EffectScatter(scale_factor)
                if scale_factor.get_coordinate_system() == EuvChartCoordinateSystem::Geo =>
            {
                let is_effect: bool =
                    matches!(scale_val.get_data(), EuvChartSeriesData::EffectScatter(_));
                for (pt_i, target_point) in scale_factor.get_points().iter().enumerate() {
                    let raw_center: Point =
                        project_geo_point(proj, target_point.get_x(), target_point.get_y());
                    let radius_val: f32 = if target_point.get_size() > 0.5 {
                        target_point.get_size().clamp(3.0, 20.0)
                    } else {
                        scale_factor.get_default_size().clamp(3.0, 16.0)
                    };
                    let center: Point = Point::new(
                        raw_center.get_x().clamp(
                            plot.get_x() + radius_val + 2.0,
                            plot.right() - radius_val - 2.0,
                        ),
                        raw_center.get_y().clamp(
                            plot.get_y() + radius_val + 2.0,
                            plot.bottom() - radius_val - 2.0,
                        ),
                    );
                    let fill: Color = match (*frame.try_get_visual_eval(), target_point.value_opt())
                    {
                        (Some(vm), Some(mv)) => vm.map_color(mv),
                        _ => base_col,
                    };
                    if is_effect {
                        let max_rip_r: f32 = (center.get_x() - plot.get_x() - 1.5)
                            .min(plot.right() - 1.5 - center.get_x())
                            .min(center.get_y() - plot.get_y() - 1.5)
                            .min(plot.bottom() - 1.5 - center.get_y())
                            .max(radius_val);
                        let rings: usize = scale_factor.get_ripple_rings().clamp(1, 4);
                        for ring in (1..=rings).rev() {
                            let frac: f32 = (ring as f32) / (rings as f32);
                            let rr: f32 = (radius_val
                                * (1.0 + (scale_factor.get_ripple_scale() - 1.0) * frac))
                                .min(max_rip_r);
                            draw_arc_stroke(
                                display_list,
                                center,
                                rr,
                                0.0,
                                TAU,
                                fill.multiply_alpha(0.35 * (1.0 - frac * 0.65)),
                                1.5,
                            );
                        }
                    }
                    draw_symbol(
                        display_list,
                        scale_factor.get_symbol(),
                        center,
                        radius_val,
                        fill,
                        halo,
                    );
                    let hub_pad: f32 = radius_val + 2.5;
                    geo_obstacles.push(Rect::new(
                        center.get_x() - hub_pad,
                        center.get_y() - hub_pad,
                        hub_pad * 2.0,
                        hub_pad * 2.0,
                    ));
                    if scale_factor.get_show_labels() && !target_point.get_label().is_empty() {
                        let max_w: f32 = (plot.get_width() * 0.28).clamp(36.0, 96.0);
                        if let Some(fitted) = fit_chart_text_to_width(
                            target_point.get_label(),
                            max_w,
                            9.0,
                            FontWeight::SemiBold,
                        ) {
                            let sz: Size =
                                measure_chart_text_size(&fitted, 9.0, FontWeight::SemiBold);
                            let origins: [Point; 4] = [
                                Point::new(
                                    center.get_x() - sz.get_width() * 0.5,
                                    center.get_y() - radius_val - sz.get_height() - 3.0,
                                ),
                                Point::new(
                                    center.get_x() - sz.get_width() * 0.5,
                                    center.get_y() + radius_val + 3.0,
                                ),
                                Point::new(
                                    center.get_x() + radius_val + 4.0,
                                    center.get_y() - sz.get_height() * 0.5,
                                ),
                                Point::new(
                                    center.get_x() - radius_val - 4.0 - sz.get_width(),
                                    center.get_y() - sz.get_height() * 0.5,
                                ),
                            ];
                            let max_lx: f32 =
                                (plot.right() - 2.0 - sz.get_width()).max(plot.get_x() + 2.0);
                            let max_ly: f32 =
                                (plot.bottom() - 2.0 - sz.get_height()).max(plot.get_y() + 2.0);
                            let mut best_hub_choice: Option<(Rect, usize, Color, f32)> = None;
                            for &origin in origins.iter() {
                                let cand: Rect = Rect::new(
                                    origin.get_x().clamp(plot.get_x() + 2.0, max_lx),
                                    origin.get_y().clamp(plot.get_y() + 2.0, max_ly),
                                    sz.get_width(),
                                    sz.get_height(),
                                );
                                if !frame.can_claim_label(cand, plot, 2.0) {
                                    continue;
                                }
                                let (cand_ink, worst_cr): (Color, f32) = resolve_geo_label_contrast(
                                    cand,
                                    drawn_polygons.as_slice(),
                                    ocean_effective,
                                );
                                let arc_hits: usize =
                                    rect_polylines_hit_count(cand, &geo_arc_polylines, 2.5);
                                let contrast_miss: usize = usize::from(worst_cr < 4.5);
                                let score: usize = arc_hits
                                    .saturating_mul(100)
                                    .saturating_add(contrast_miss.saturating_mul(40));
                                if best_hub_choice.is_none_or(
                                    |(_, prev_score, _, _): (Rect, usize, Color, f32)| {
                                        score < prev_score
                                    },
                                ) {
                                    best_hub_choice = Some((cand, score, cand_ink, worst_cr));
                                    if score == 0 {
                                        break;
                                    }
                                }
                            }
                            let resolved_hub: Option<(Rect, Color, f32)> = best_hub_choice
                                .and_then(
                                    |(best_rect, _, best_ink, best_cr): (
                                        Rect,
                                        usize,
                                        Color,
                                        f32,
                                    )| {
                                        if frame.try_claim_label(best_rect, plot, 2.0) {
                                            Some((best_rect, best_ink, best_cr))
                                        } else {
                                            None
                                        }
                                    },
                                )
                                .or_else(|| {
                                    frame.try_place_label_clamped(&origins, sz, plot, 2.0).map(
                                        |placed: Rect| {
                                            let (ink, cr): (Color, f32) =
                                                resolve_geo_label_contrast(
                                                    placed,
                                                    drawn_polygons.as_slice(),
                                                    ocean_effective,
                                                );
                                            (placed, ink, cr)
                                        },
                                    )
                                });
                            if let Some((placed, hub_ink, hub_cr)) = resolved_hub {
                                let final_ink: Color = if hub_cr < 4.5 {
                                    let halo_x: f32 =
                                        (placed.get_x() - 2.0).max(plot.get_x() + 1.0);
                                    let halo_y: f32 =
                                        (placed.get_y() - 1.0).max(plot.get_y() + 1.0);
                                    let halo_rect: Rect = Rect::new(
                                        halo_x,
                                        halo_y,
                                        (placed.get_width() + 4.0).min(plot.right() - 1.0 - halo_x),
                                        (placed.get_height() + 2.0)
                                            .min(plot.bottom() - 1.0 - halo_y),
                                    );
                                    display_list.push(DrawCommand::FillRoundedRect {
                                        rect: halo_rect,
                                        color: border_col.multiply_alpha(0.94),
                                        radius: CornerRadius::all(3.0),
                                        border: Border::default(),
                                    });
                                    theme_palette.get_foreground()
                                } else {
                                    hub_ink
                                };
                                draw_label(
                                    display_list,
                                    placed,
                                    fitted,
                                    9.0,
                                    FontWeight::SemiBold,
                                    TextAlign::Center,
                                    final_ink,
                                );
                            }
                        }
                    }
                    hits.push(EuvChartDatumHit::point_hit(
                        (s_i, scale_val.get_name().clone(), pt_i),
                        (
                            target_point.get_label().clone(),
                            target_point.value_opt().unwrap_or(target_point.get_y()),
                            format_chart_number(
                                target_point.value_opt().unwrap_or(target_point.get_y()),
                                "",
                            ),
                        ),
                        fill,
                        center,
                        (radius_val + 6.0).max(10.0),
                    ));
                }
            }
            _ => {}
        }
    }
    let region_offsets: [(f32, f32); 33] = [
        (0.0, 0.0),
        (0.0, 4.0),
        (0.0, -4.0),
        (-5.0, 0.0),
        (5.0, 0.0),
        (-5.0, 4.0),
        (5.0, 4.0),
        (-5.0, -4.0),
        (5.0, -4.0),
        (0.0, 8.0),
        (0.0, -8.0),
        (-9.0, 0.0),
        (9.0, 0.0),
        (-8.0, 6.0),
        (8.0, 6.0),
        (-8.0, -6.0),
        (8.0, -6.0),
        (0.0, 12.0),
        (0.0, -12.0),
        (-14.0, 0.0),
        (14.0, 0.0),
        (-12.0, 10.0),
        (12.0, 10.0),
        (-12.0, -10.0),
        (12.0, -10.0),
        (0.0, 22.0),
        (0.0, -22.0),
        (-24.0, 0.0),
        (24.0, 0.0),
        (-20.0, 16.0),
        (20.0, 16.0),
        (-20.0, -16.0),
        (20.0, -16.0),
    ];
    for (anchor, code, own_rings) in region_labels.into_iter() {
        let sz: Size = measure_chart_text_size(&code, 8.5, FontWeight::SemiBold);
        let max_rx: f32 = (plot.right() - 2.0 - sz.get_width()).max(plot.get_x() + 2.0);
        let max_ry: f32 = (plot.bottom() - 2.0 - sz.get_height()).max(plot.get_y() + 2.0);
        let mut best_region_choice: Option<(Rect, usize, Color, f32)> = None;
        for &(off_x, off_y) in region_offsets.iter() {
            let cand: Rect = Rect::new(
                (anchor.get_x() + off_x - sz.get_width() * 0.5).clamp(plot.get_x() + 2.0, max_rx),
                (anchor.get_y() + off_y - sz.get_height() * 0.5).clamp(plot.get_y() + 2.0, max_ry),
                sz.get_width(),
                sz.get_height(),
            );
            if rect_hits_any_obstacle(cand, &geo_obstacles, 1.5) {
                continue;
            }
            if !frame.can_claim_label(cand, plot, 2.0) {
                continue;
            }
            let arc_hits: usize = rect_polylines_hit_count(cand, &geo_arc_polylines, 2.5);
            let (cand_ink, worst_cr): (Color, f32) =
                resolve_geo_label_contrast(cand, drawn_polygons.as_slice(), ocean_effective);
            let samples: [Point; 5] = geo_label_sample_points(cand);
            let center_in_own: bool = point_in_any_geo_polygon(samples[0], own_rings.as_slice());
            let all_in_own: bool = samples.iter().all(|&sample_point: &Point| {
                point_in_any_geo_polygon(sample_point, own_rings.as_slice())
            });
            let contrast_miss: usize = usize::from(worst_cr < 4.5);
            let center_miss: usize = usize::from(!center_in_own);
            let corners_miss: usize = usize::from(!all_in_own);
            let score: usize = arc_hits
                .saturating_mul(1000)
                .saturating_add(contrast_miss.saturating_mul(200))
                .saturating_add(center_miss.saturating_mul(40))
                .saturating_add(corners_miss.saturating_mul(16));
            if best_region_choice
                .is_none_or(|(_, prev_score, _, _): (Rect, usize, Color, f32)| score < prev_score)
            {
                best_region_choice = Some((cand, score, cand_ink, worst_cr));
                if score == 0 {
                    break;
                }
            }
        }
        if let Some((best_rect, _, best_ink, best_cr)) = best_region_choice
            && frame.try_claim_label(best_rect, plot, 2.0)
        {
            let final_ink: Color = if best_cr < 4.5 {
                let halo_rect: Rect = Rect::new(
                    (best_rect.get_x() - 2.0).max(plot.get_x() + 1.0),
                    (best_rect.get_y() - 1.0).max(plot.get_y() + 1.0),
                    (best_rect.get_width() + 4.0).min(
                        plot.right() - 1.0 - (best_rect.get_x() - 2.0).max(plot.get_x() + 1.0),
                    ),
                    (best_rect.get_height() + 2.0).min(
                        plot.bottom() - 1.0 - (best_rect.get_y() - 1.0).max(plot.get_y() + 1.0),
                    ),
                );
                display_list.push(DrawCommand::FillRoundedRect {
                    rect: halo_rect,
                    color: border_col.multiply_alpha(0.92),
                    radius: CornerRadius::all(3.0),
                    border: Border::default(),
                });
                theme_palette.get_foreground()
            } else {
                best_ink
            };
            draw_label(
                display_list,
                best_rect,
                code,
                8.5,
                FontWeight::SemiBold,
                TextAlign::Center,
                final_ink,
            );
        }
    }
}
