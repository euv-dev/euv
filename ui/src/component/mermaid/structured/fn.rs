use super::*;

/// Computes topological row assignments for class or ER nodes via Tarjan SCC + Greedy FAS and O(V + E) Kahn tight layering.
///
/// # Arguments
///
/// - `usize` - Total node count.
/// - `&[(usize, usize)]` - Directed relationship index pairs.
///
/// # Returns
///
/// - `Vec<usize>` - Zero-based visual row index per node.
#[must_use]
fn compute_structured_layers(node_count: usize, pairs: &[(usize, usize)]) -> Vec<usize> {
    let dag_edges: Vec<(usize, usize)> = mermaid_break_cycles_fas(node_count, pairs);
    let mut layers: Vec<usize> = mermaid_assign_tight_layers(node_count, &dag_edges, None);
    if pairs.is_empty() && node_count > 3 {
        for (idx, lay) in layers.iter_mut().enumerate() {
            *lay = idx / 3;
        }
    }
    layers
}

/// Computes the orthogonal horizontal track Y coordinate inside a structured inter-row gutter.
///
/// # Arguments
///
/// - `&[f32]` - Gutter top Y coordinates.
/// - `&[f32]` - Gutter bottom Y coordinates.
/// - `&[usize]` - Allocated track count per gutter.
/// - `usize` - Gutter index.
/// - `usize` - Track index within `gut`.
///
/// # Returns
///
/// - `f32` - Orthogonal track Y coordinate.
#[must_use]
fn structured_gutter_track_y(
    gutter_start: &[f32],
    gutter_end: &[f32],
    gutter_tracks: &[usize],
    gut: usize,
    track: usize,
) -> f32 {
    let total_t: usize = gutter_tracks[gut].max(1);
    let g0: f32 = gutter_start[gut] + 24.0;
    let g1: f32 = (gutter_end[gut] - 24.0).max(g0);
    if total_t == 1 {
        (g0 + g1) * 0.5
    } else {
        g0 + (g1 - g0) * ((track as f32) + 0.5) / (total_t as f32)
    }
}

/// Horizontally aligns connected class/ER boxes across adjacent layers so single-child relationships form straight vertical columns.
///
/// # Arguments
///
/// - `usize` - Total box count.
/// - `&[Vec<usize>]` - Ordered row buckets per layer.
/// - `&[usize]` - Assigned visual layer per box.
/// - `&[StructuredEdgePlan]` - Planned relationship edges.
/// - `&[Vec<f32>]` - Minimum horizontal gaps between adjacent boxes per row.
/// - `&mut [Rect]` - Box rectangles adjusted in place along the X axis.
fn align_structured_cross_axis(
    count: usize,
    buckets: &[Vec<usize>],
    layers: &[usize],
    edge_plans: &[StructuredEdgePlan],
    row_gaps: &[Vec<f32>],
    rects: &mut [Rect],
) {
    let layer_count: usize = buckets.len();
    if count <= 1 || layer_count <= 1 {
        return;
    }
    let mut up_nb: Vec<Vec<usize>> = vec![Vec::new(); count];
    let mut down_nb: Vec<Vec<usize>> = vec![Vec::new(); count];
    for plan in edge_plans.iter() {
        let u_idx: usize = plan.get_src_idx();
        let v_idx: usize = plan.get_dst_idx();
        if u_idx == v_idx {
            continue;
        }
        let lu: usize = layers[u_idx];
        let lv: usize = layers[v_idx];
        if lv == lu + 1 {
            down_nb[u_idx].push(v_idx);
            up_nb[v_idx].push(u_idx);
        } else if lu == lv + 1 {
            up_nb[u_idx].push(v_idx);
            down_nb[v_idx].push(u_idx);
        }
    }
    for pass in 0..3 {
        let top_down: bool = pass % 2 == 0;
        let layer_seq: Vec<usize> = if top_down {
            (1..layer_count).collect()
        } else {
            (0..layer_count.saturating_sub(1)).rev().collect()
        };
        for l_idx in layer_seq.into_iter() {
            let items: &[usize] = &buckets[l_idx];
            if items.is_empty() {
                continue;
            }
            let mut widths: Vec<f32> = Vec::with_capacity(items.len());
            let mut desired: Vec<f32> = Vec::with_capacity(items.len());
            let mut weights: Vec<f32> = Vec::with_capacity(items.len());
            for &ni in items.iter() {
                let nr: Rect = rects[ni];
                let cur_cx: f32 = nr.get_x() + nr.get_width() * 0.5;
                let nb_list: &[usize] = if top_down { &up_nb[ni] } else { &down_nb[ni] };
                let (des_x, w_val): (f32, f32) = if !nb_list.is_empty() {
                    let mut xs: Vec<f32> = nb_list
                        .iter()
                        .map(|&nb: &usize| rects[nb].get_x() + rects[nb].get_width() * 0.5)
                        .collect();
                    xs.sort_by(|a: &f32, b: &f32| a.partial_cmp(b).unwrap_or(Ordering::Equal));
                    let mid: usize = xs.len() / 2;
                    let target: f32 = if xs.len() % 2 == 1 {
                        xs[mid]
                    } else {
                        (xs[mid - 1] + xs[mid]) * 0.5
                    };
                    (target, 2.0 + (nb_list.len().min(3) as f32) * 0.25)
                } else {
                    (cur_cx, 0.2)
                };
                widths.push(nr.get_width());
                desired.push(des_x);
                weights.push(w_val);
            }
            let new_xs: Vec<f32> =
                mermaid_solve_isotonic_centers(&widths, &row_gaps[l_idx], &desired, &weights);
            for (pos, &ni) in items.iter().enumerate() {
                let nr: Rect = rects[ni];
                rects[ni] = Rect::new(
                    new_xs[pos] - nr.get_width() * 0.5,
                    nr.get_y(),
                    nr.get_width(),
                    nr.get_height(),
                );
            }
        }
    }
    let min_x: f32 = rects
        .iter()
        .map(|nr: &Rect| nr.get_x())
        .fold(f32::INFINITY, f32::min);
    if min_x.is_finite() && min_x.abs() > 1e-3 {
        for nr in rects.iter_mut() {
            *nr = Rect::new(
                nr.get_x() - min_x,
                nr.get_y(),
                nr.get_width(),
                nr.get_height(),
            );
        }
    }
}

/// Computes a collision-free layered layout and obstacle-aware orthogonal routing plan for class or ER diagrams.
///
/// # Arguments
///
/// - `&[(f32, f32)]` - Measured intrinsic `(width, height)` per box.
/// - `&[(usize, usize, String, bool)]` - Ordered `(src_idx, dst_idx, label, is_peer_link)` relationships.
///
/// # Returns
///
/// - `StructuredGraphLayout` - Placed box rectangles and routed orthogonal connectors.
#[must_use]
fn layout_structured_graph(
    base_sizes: &[(f32, f32)],
    rels: &[(usize, usize, String, bool)],
) -> StructuredGraphLayout {
    let count: usize = base_sizes.len();
    if count == 0 {
        return StructuredGraphLayout::default();
    }
    let mut dir_in_deg: Vec<usize> = vec![0; count];
    for &(u_idx, v_idx, _, is_peer) in rels.iter() {
        if !is_peer && u_idx < count && v_idx < count && u_idx != v_idx {
            dir_in_deg[v_idx] += 1;
        }
    }
    let layer_pairs: Vec<(usize, usize)> = rels
        .iter()
        .filter_map(
            |&(u_idx, v_idx, _, is_peer): &(usize, usize, String, bool)| {
                if u_idx >= count || v_idx >= count || u_idx == v_idx {
                    return None;
                }
                if is_peer && dir_in_deg[u_idx] > 0 && dir_in_deg[v_idx] > 0 {
                    None
                } else {
                    Some((u_idx, v_idx))
                }
            },
        )
        .collect();
    let pairs: Vec<(usize, usize)> = rels
        .iter()
        .map(|&(u_idx, v_idx, _, _): &(usize, usize, String, bool)| (u_idx, v_idx))
        .collect();
    let layers: Vec<usize> = compute_structured_layers(count, &layer_pairs);
    let max_layer: usize = layers.iter().copied().max().unwrap_or(0);
    let layer_count: usize = max_layer + 1;
    let mut buckets: Vec<Vec<usize>> = vec![Vec::new(); layer_count];
    for (idx, &lay) in layers.iter().enumerate() {
        buckets[lay].push(idx);
    }
    mermaid_order_layer_buckets_bit(count, &pairs, &layers, None, &mut buckets);
    let mut pos_in_bucket: Vec<usize> = vec![0; count];
    for bucket in buckets.iter() {
        for (pos, &ni) in bucket.iter().enumerate() {
            pos_in_bucket[ni] = pos;
        }
    }
    let mut sibling_edge_gap: Vec<Vec<f32>> = buckets
        .iter()
        .map(|b: &Vec<usize>| vec![0.0; b.len().saturating_sub(1)])
        .collect();
    let mut box_sizes: Vec<(f32, f32)> = base_sizes.to_vec();
    let mut edge_plans: Vec<StructuredEdgePlan> = Vec::with_capacity(rels.len());
    let mut edge_labels: Vec<MermaidWrappedText> = Vec::with_capacity(rels.len());
    let mut face_counts: Vec<[usize; 4]> = vec![[0; 4]; count];
    let mut gutter_tracks: Vec<usize> = vec![0; layer_count + 1];
    let mut gutter_label_h: Vec<f32> = vec![0.0; layer_count + 1];
    let mut bypass_count: usize = 0;
    let mut self_loops: Vec<usize> = vec![0; count];
    for (rel_idx, (u_idx, v_idx, lbl, _)) in rels.iter().enumerate() {
        if *u_idx >= count || *v_idx >= count {
            continue;
        }
        let wrapped: MermaidWrappedText = if lbl.is_empty() {
            MermaidWrappedText::default()
        } else {
            mermaid_wrap_text(
                lbl,
                STRUCT_REL_FONT,
                FontWeight::SemiBold,
                STRUCT_REL_LABEL_WRAP_W,
            )
        };
        let lw: f32 = if wrapped.get_lines().is_empty() {
            0.0
        } else {
            wrapped.get_max_line_w() + MERMAID_LABEL_PILL_PAD_X * 2.0
        };
        let lh: f32 = if wrapped.get_lines().is_empty() {
            0.0
        } else {
            wrapped.get_total_h() + MERMAID_LABEL_PILL_PAD_Y * 2.0
        };
        let lu: usize = layers[*u_idx];
        let lv: usize = layers[*v_idx];
        let mut plan: StructuredEdgePlan = StructuredEdgePlan::default();
        plan.set_rel_idx(rel_idx)
            .set_src_idx(*u_idx)
            .set_dst_idx(*v_idx)
            .set_label_w(lw)
            .set_label_h(lh);
        if u_idx == v_idx {
            let loop_i: usize = self_loops[*u_idx];
            self_loops[*u_idx] += 1;
            plan.set_src_face(MermaidNodeFace::Right)
                .set_dst_face(MermaidNodeFace::Right)
                .set_bypass_lane(Some(loop_i));
        } else if lu == lv && pos_in_bucket[*u_idx].abs_diff(pos_in_bucket[*v_idx]) == 1 {
            let pos_u: usize = pos_in_bucket[*u_idx];
            let pos_v: usize = pos_in_bucket[*v_idx];
            let (sf, df): (MermaidNodeFace, MermaidNodeFace) = if pos_u < pos_v {
                (MermaidNodeFace::Right, MermaidNodeFace::Left)
            } else {
                (MermaidNodeFace::Left, MermaidNodeFace::Right)
            };
            let gap_slot: usize = pos_u.min(pos_v);
            let req_gap: f32 = if lw > 0.0 {
                (lw + 52.0).max(STRUCT_CROSS_GAP)
            } else {
                STRUCT_CROSS_GAP.max(58.0)
            };
            sibling_edge_gap[lu][gap_slot] = sibling_edge_gap[lu][gap_slot].max(req_gap);
            plan.set_src_face(sf)
                .set_dst_face(df)
                .set_exit_gutter(lu + 1)
                .set_entry_gutter(lu + 1)
                .set_exit_track(0)
                .set_entry_track(0);
        } else if lu == lv {
            let gut: usize = lu + 1;
            let track: usize = gutter_tracks[gut];
            gutter_tracks[gut] += 1;
            gutter_label_h[gut] = gutter_label_h[gut].max(lh);
            plan.set_src_face(MermaidNodeFace::Bottom)
                .set_dst_face(MermaidNodeFace::Bottom)
                .set_exit_gutter(gut)
                .set_entry_gutter(gut)
                .set_exit_track(track)
                .set_entry_track(track);
        } else if lv == lu + 1 {
            let gut: usize = lu + 1;
            let track: usize = gutter_tracks[gut];
            gutter_tracks[gut] += 1;
            gutter_label_h[gut] = gutter_label_h[gut].max(lh);
            plan.set_src_face(MermaidNodeFace::Bottom)
                .set_dst_face(MermaidNodeFace::Top)
                .set_exit_gutter(gut)
                .set_entry_gutter(gut)
                .set_exit_track(track)
                .set_entry_track(track);
        } else if lu == lv + 1 {
            let gut: usize = lv + 1;
            let track: usize = gutter_tracks[gut];
            gutter_tracks[gut] += 1;
            gutter_label_h[gut] = gutter_label_h[gut].max(lh);
            plan.set_src_face(MermaidNodeFace::Top)
                .set_dst_face(MermaidNodeFace::Bottom)
                .set_exit_gutter(gut)
                .set_entry_gutter(gut)
                .set_exit_track(track)
                .set_entry_track(track);
        } else {
            let ex_gut: usize = lu + 1;
            let en_gut: usize = lv;
            let ex_track: usize = gutter_tracks[ex_gut];
            gutter_tracks[ex_gut] += 1;
            let en_track: usize = gutter_tracks[en_gut];
            gutter_tracks[en_gut] += 1;
            let lane: usize = bypass_count;
            bypass_count += 1;
            plan.set_src_face(MermaidNodeFace::Bottom)
                .set_dst_face(MermaidNodeFace::Top)
                .set_exit_gutter(ex_gut)
                .set_entry_gutter(en_gut)
                .set_exit_track(ex_track)
                .set_entry_track(en_track)
                .set_bypass_lane(Some(lane));
        }
        face_counts[*u_idx][plan.get_src_face().ordinal()] += 1;
        face_counts[*v_idx][plan.get_dst_face().ordinal()] += 1;
        edge_plans.push(plan);
        edge_labels.push(wrapped);
    }
    for idx in 0..count {
        let max_h_ports: usize = face_counts[idx][0].max(face_counts[idx][1]);
        let max_v_ports: usize = face_counts[idx][2].max(face_counts[idx][3]);
        if max_h_ports >= 2 {
            let req_w: f32 = ((max_h_ports - 1) as f32) * STRUCT_PORT_MIN_SPACING / 0.64 + 28.0;
            box_sizes[idx].0 = box_sizes[idx].0.max(req_w.ceil());
        }
        if max_v_ports >= 2 {
            let req_h: f32 = ((max_v_ports - 1) as f32) * STRUCT_PORT_MIN_SPACING / 0.64 + 28.0;
            box_sizes[idx].1 = box_sizes[idx].1.max(req_h.ceil());
        }
    }
    let mut gutter_sizes: Vec<f32> = vec![0.0; layer_count + 1];
    for g_idx in 0..=layer_count {
        let tracks: usize = gutter_tracks[g_idx];
        let is_outer: bool = g_idx == 0 || g_idx == layer_count;
        let base_g: f32 = if is_outer {
            if tracks > 0 { 48.0 } else { 0.0 }
        } else {
            STRUCT_MAIN_GAP
        };
        let track_need: f32 = if tracks > 0 {
            48.0 + (tracks as f32) * MERMAID_LANE_GAP
        } else {
            0.0
        };
        let lbl_need: f32 = if gutter_label_h[g_idx] > 0.0 {
            gutter_label_h[g_idx] + 56.0
        } else {
            0.0
        };
        gutter_sizes[g_idx] = base_g.max(track_need).max(lbl_need);
    }
    let mut row_heights: Vec<f32> = vec![0.0; layer_count];
    let mut row_widths: Vec<f32> = vec![0.0; layer_count];
    let mut row_gaps: Vec<Vec<f32>> = vec![Vec::new(); layer_count];
    for (l_idx, items) in buckets.iter().enumerate() {
        let mut max_h: f32 = 0.0;
        let mut sum_w: f32 = 0.0;
        let mut gaps: Vec<f32> = Vec::with_capacity(items.len().saturating_sub(1));
        for (pos, &ni) in items.iter().enumerate() {
            max_h = max_h.max(box_sizes[ni].1);
            sum_w += box_sizes[ni].0;
            let loop_ex: f32 = if self_loops[ni] > 0 {
                38.0 + (self_loops[ni] as f32) * MERMAID_LANE_GAP
            } else {
                0.0
            };
            if pos + 1 < items.len() {
                let gap: f32 = STRUCT_CROSS_GAP
                    .max(loop_ex + 28.0)
                    .max(sibling_edge_gap[l_idx][pos]);
                gaps.push(gap);
                sum_w += gap;
            } else if loop_ex > 0.0 {
                sum_w += loop_ex;
            }
        }
        row_heights[l_idx] = max_h;
        row_widths[l_idx] = sum_w;
        row_gaps[l_idx] = gaps;
    }
    let max_row_w: f32 = row_widths.iter().copied().fold(0.0_f32, f32::max);
    let mut rects: Vec<Rect> = vec![Rect::default(); count];
    let mut gutter_start: Vec<f32> = vec![0.0; layer_count + 1];
    let mut gutter_end: Vec<f32> = vec![0.0; layer_count + 1];
    let mut cursor_y: f32 = 0.0;
    gutter_start[0] = cursor_y;
    cursor_y += gutter_sizes[0];
    gutter_end[0] = cursor_y;
    for l_idx in 0..layer_count {
        let band_h: f32 = row_heights[l_idx];
        let mut cursor_x: f32 = (max_row_w - row_widths[l_idx]) * 0.5;
        let items: &[usize] = &buckets[l_idx];
        let gaps: &[f32] = &row_gaps[l_idx];
        for (pos, &ni) in items.iter().enumerate() {
            let (bw, bh): (f32, f32) = box_sizes[ni];
            rects[ni] = Rect::new(cursor_x, cursor_y + (band_h - bh) * 0.5, bw, bh);
            cursor_x += bw;
            if pos < gaps.len() {
                cursor_x += gaps[pos];
            }
        }
        cursor_y += band_h;
        gutter_start[l_idx + 1] = cursor_y;
        cursor_y += gutter_sizes[l_idx + 1];
        gutter_end[l_idx + 1] = cursor_y;
    }
    align_structured_cross_axis(count, &buckets, &layers, &edge_plans, &row_gaps, &mut rects);
    let max_right: f32 = rects
        .iter()
        .map(|nr: &Rect| nr.right())
        .fold(0.0_f32, f32::max);
    let mut slots: Vec<MermaidPortSlot> = Vec::with_capacity(edge_plans.len() * 2);
    let mut owners: Vec<(usize, MermaidNodeFace)> = Vec::with_capacity(edge_plans.len() * 2);
    for (p_idx, plan) in edge_plans.iter().enumerate() {
        let ra: Rect = rects[plan.get_src_idx()];
        let rb: Rect = rects[plan.get_dst_idx()];
        let (sk, dk): (f32, f32) = if plan.get_src_idx() == plan.get_dst_idx() {
            (-1.0, 1.0)
        } else {
            let s_key: f32 = if plan.get_src_face().is_horizontal() {
                rb.get_x() + rb.get_width() * 0.5
            } else {
                rb.get_y() + rb.get_height() * 0.5
            };
            let d_key: f32 = if plan.get_dst_face().is_horizontal() {
                ra.get_x() + ra.get_width() * 0.5
            } else {
                ra.get_y() + ra.get_height() * 0.5
            };
            (s_key, d_key)
        };
        let mut s_slot: MermaidPortSlot = MermaidPortSlot::default();
        s_slot
            .set_edge_idx(p_idx)
            .set_is_source(true)
            .set_face(plan.get_src_face())
            .set_sort_key(sk);
        slots.push(s_slot);
        owners.push((plan.get_src_idx(), plan.get_src_face()));
        let mut d_slot: MermaidPortSlot = MermaidPortSlot::default();
        d_slot
            .set_edge_idx(p_idx)
            .set_is_source(false)
            .set_face(plan.get_dst_face())
            .set_sort_key(dk);
        slots.push(d_slot);
        owners.push((plan.get_dst_idx(), plan.get_dst_face()));
    }
    mermaid_assign_face_port_fractions(count, &mut slots, &owners);
    let mut routes: Vec<MermaidRoutedEdge> = Vec::with_capacity(edge_plans.len());
    let mut fallback_bypass: f32 = max_right + 28.0 + (bypass_count as f32) * MERMAID_LANE_GAP;
    for (p_idx, plan) in edge_plans.iter().enumerate() {
        let is_self: bool = plan.get_src_idx() == plan.get_dst_idx();
        let use_bypass: bool = !is_self && plan.get_bypass_lane().is_some();
        let bypass_x: f32 = if is_self {
            let loop_i: usize = plan.get_bypass_lane().unwrap_or(0);
            rects[plan.get_src_idx()].right() + 30.0 + (loop_i as f32) * MERMAID_LANE_GAP
        } else if let Some(lane) = plan.get_bypass_lane() {
            max_right + 26.0 + (lane as f32) * MERMAID_LANE_GAP
        } else {
            fallback_bypass
        };
        let ex_y: f32 = structured_gutter_track_y(
            &gutter_start,
            &gutter_end,
            &gutter_tracks,
            plan.get_exit_gutter(),
            plan.get_exit_track(),
        );
        let en_y: f32 = structured_gutter_track_y(
            &gutter_start,
            &gutter_end,
            &gutter_tracks,
            plan.get_entry_gutter(),
            plan.get_entry_track(),
        );
        let is_direct_sibling: bool = !is_self
            && layers[plan.get_src_idx()] == layers[plan.get_dst_idx()]
            && pos_in_bucket[plan.get_src_idx()].abs_diff(pos_in_bucket[plan.get_dst_idx()]) == 1;
        let channel_coord: f32 = if is_direct_sibling {
            let ra: Rect = rects[plan.get_src_idx()];
            let rb: Rect = rects[plan.get_dst_idx()];
            if pos_in_bucket[plan.get_src_idx()] < pos_in_bucket[plan.get_dst_idx()] {
                (ra.right() + rb.get_x()) * 0.5
            } else {
                (rb.right() + ra.get_x()) * 0.5
            }
        } else {
            ex_y
        };
        let mut req: MermaidRouteRequest = MermaidRouteRequest::default();
        req.set_src_idx(plan.get_src_idx())
            .set_dst_idx(plan.get_dst_idx())
            .set_src_shape(MermaidNodeShape::Box)
            .set_dst_shape(MermaidNodeShape::Box)
            .set_src_face(plan.get_src_face())
            .set_dst_face(plan.get_dst_face())
            .set_src_frac(slots[p_idx * 2].get_fraction())
            .set_dst_frac(slots[p_idx * 2 + 1].get_fraction())
            .set_channel_coord(channel_coord)
            .set_exit_channel(ex_y)
            .set_entry_channel(en_y)
            .set_bypass_coord(bypass_x)
            .set_horiz(false)
            .set_use_bypass(use_bypass);
        let (route, used_fallback): (MermaidRoutedEdge, bool) =
            mermaid_route_orthogonal_edge(req, &rects, fallback_bypass);
        if used_fallback {
            fallback_bypass += MERMAID_LANE_GAP;
        }
        routes.push(route);
    }
    let mut out: StructuredGraphLayout = StructuredGraphLayout::default();
    out.set_box_rects(rects)
        .set_edge_plans(edge_plans)
        .set_edge_labels(edge_labels)
        .set_edge_routes(routes);
    out
}

/// Draws a polyline shaft trimmed symmetrically at start and end so UML/ER markers never overlap stroke caps.
///
/// # Arguments
///
/// - `&mut DisplayList` - Active local draw command buffer.
/// - `usize` - Edge index tagging registered shaft segments for own-edge label anchoring.
/// - `&[Point]` - Ordered polyline vertices.
/// - `(f32, f32)` - Start and end pullback distances in logical pixels.
/// - `Color` - Stroke color.
/// - `bool` - When `true`, draws dashed stroke segments.
/// - `&mut MermaidOccupiedRects` - Obstacle registry recording drawn shaft segments.
fn draw_trimmed_structured_shaft(
    display_list: &mut DisplayList,
    edge_idx: usize,
    pts: &[Point],
    trims: (f32, f32),
    color: Color,
    dashed: bool,
    occupied: &mut MermaidOccupiedRects,
) {
    if pts.len() < 2 {
        return;
    }
    let (start_trim, end_trim): (f32, f32) = trims;
    let mut trimmed: Vec<Point> = pts.to_vec();
    mermaid_trim_polyline_end(&mut trimmed, start_trim, true);
    mermaid_trim_polyline_end(&mut trimmed, end_trim, false);
    for seg_idx in 0..trimmed.len().saturating_sub(1) {
        let a_pt: Point = trimmed[seg_idx];
        let b_pt: Point = trimmed[seg_idx + 1];
        if (b_pt.get_x() - a_pt.get_x()).hypot(b_pt.get_y() - a_pt.get_y()) < 0.4 {
            continue;
        }
        if dashed {
            mermaid_draw_dashed_line(display_list, a_pt, b_pt, color, 1.6);
        } else {
            display_list.push(DrawCommand::Line {
                from: a_pt,
                to: b_pt,
                color,
                width: 1.6,
            });
        }
        occupied.register_segment(edge_idx, a_pt, b_pt);
    }
}

/// Draws crow's-foot ER cardinality notation strictly outside `anchor` along `anchor -> away` and returns its AABB.
///
/// # Arguments
///
/// - `&mut DisplayList` - Active local draw command buffer.
/// - `Point` - Entity box perimeter anchor point.
/// - `Point` - Next waypoint along the outgoing orthogonal stub.
/// - `&str` - Cardinality token (`"||"`, `"o{"`, `"}|"`, etc.).
/// - `Color` - Stroke color.
/// - `Color` - Background color filling optional zero-circles.
///
/// # Returns
///
/// - `Rect` - Bounding rectangle enclosing the emitted crow's-foot marker.
#[must_use]
fn draw_er_crows_foot_marker(
    display_list: &mut DisplayList,
    anchor: Point,
    away: Point,
    card: &str,
    stroke: Color,
    bg: Color,
) -> Rect {
    let dx: f32 = away.get_x() - anchor.get_x();
    let dy: f32 = away.get_y() - anchor.get_y();
    let len: f32 = dx.hypot(dy);
    if len < 0.5 {
        return Rect::new(anchor.get_x(), anchor.get_y(), 0.0, 0.0);
    }
    let ux: f32 = dx / len;
    let uy: f32 = dy / len;
    let px: f32 = -uy;
    let py: f32 = ux;
    let base_off: f32 = MERMAID_ARROW_NODE_CLEARANCE;
    let start: Point = Point::new(
        anchor.get_x() + ux * base_off,
        anchor.get_y() + uy * base_off,
    );
    let end_spine: Point = Point::new(
        anchor.get_x() + ux * STRUCT_ER_MARKER_DEPTH,
        anchor.get_y() + uy * STRUCT_ER_MARKER_DEPTH,
    );
    let has_many: bool = card.contains('{') || card.contains('}');
    let has_zero: bool = card.contains('o');
    let bar_count: usize = card
        .bytes()
        .filter(|byte_val: &u8| *byte_val == STRUCT_ER_BYTE_BAR)
        .count();
    let spine_end: Point = if has_zero {
        Point::new(
            anchor.get_x() + ux * (STRUCT_ER_MARKER_DEPTH - 6.5),
            anchor.get_y() + uy * (STRUCT_ER_MARKER_DEPTH - 6.5),
        )
    } else {
        end_spine
    };
    display_list.push(DrawCommand::Line {
        from: start,
        to: spine_end,
        color: stroke,
        width: 1.5,
    });
    if has_many {
        let fork: Point = Point::new(
            anchor.get_x() + ux * (base_off + 8.0),
            anchor.get_y() + uy * (base_off + 8.0),
        );
        display_list.push(DrawCommand::Line {
            from: fork,
            to: Point::new(start.get_x() + px * 5.8, start.get_y() + py * 5.8),
            color: stroke,
            width: 1.5,
        });
        display_list.push(DrawCommand::Line {
            from: fork,
            to: Point::new(start.get_x() - px * 5.8, start.get_y() - py * 5.8),
            color: stroke,
            width: 1.5,
        });
    }
    if bar_count >= 1 {
        let d1: f32 = if has_many {
            base_off + 9.0
        } else {
            base_off + 4.5
        };
        let c1: Point = Point::new(anchor.get_x() + ux * d1, anchor.get_y() + uy * d1);
        display_list.push(DrawCommand::Line {
            from: Point::new(c1.get_x() + px * 5.5, c1.get_y() + py * 5.5),
            to: Point::new(c1.get_x() - px * 5.5, c1.get_y() - py * 5.5),
            color: stroke,
            width: 1.5,
        });
    }
    if bar_count >= 2 {
        let d2: f32 = base_off + 9.0;
        let c2: Point = Point::new(anchor.get_x() + ux * d2, anchor.get_y() + uy * d2);
        display_list.push(DrawCommand::Line {
            from: Point::new(c2.get_x() + px * 5.5, c2.get_y() + py * 5.5),
            to: Point::new(c2.get_x() - px * 5.5, c2.get_y() - py * 5.5),
            color: stroke,
            width: 1.5,
        });
    }
    if has_zero {
        let oc: Point = Point::new(
            anchor.get_x() + ux * (STRUCT_ER_MARKER_DEPTH - 3.5),
            anchor.get_y() + uy * (STRUCT_ER_MARKER_DEPTH - 3.5),
        );
        display_list.push(DrawCommand::Circle {
            center: oc,
            radius: 3.8,
            color: stroke,
        });
        display_list.push(DrawCommand::Circle {
            center: oc,
            radius: 2.2,
            color: bg,
        });
    }
    let min_x: f32 = start.get_x().min(end_spine.get_x()) - 6.0 * px.abs() - 4.0;
    let max_x: f32 = start.get_x().max(end_spine.get_x()) + 6.0 * px.abs() + 4.0;
    let min_y: f32 = start.get_y().min(end_spine.get_y()) - 6.0 * py.abs() - 4.0;
    let max_y: f32 = start.get_y().max(end_spine.get_y()) + 6.0 * py.abs() + 4.0;
    Rect::new(min_x, min_y, max_x - min_x, max_y - min_y)
}

/// Builds local-space zero-overlap vector draw commands for a Mermaid `classDiagram`.
///
/// # Arguments
///
/// - `&MermaidClassDiagram` - Parsed class diagram.
/// - `ThemeTokens` - Active theme tokens.
/// - `CodeThemePalette` - Resolved Eva palette.
///
/// # Returns
///
/// - `Vec<DrawCommand>` - Local-space draw commands ready for exact union-bounds normalization.
#[must_use]
pub(crate) fn build_class_commands(
    cls: &MermaidClassDiagram,
    tokens: ThemeTokens,
    eva: CodeThemePalette,
) -> Vec<DrawCommand> {
    let palette: ThemePalette = tokens.get_palette();
    let count: usize = cls.get_classes().len();
    if count == 0 {
        return Vec::new();
    }
    let mut name_map: HashMap<&str, usize> = HashMap::with_capacity(count);
    let mut base_sizes: Vec<(f32, f32)> = Vec::with_capacity(count);
    let mut member_wrapped: Vec<(Vec<MermaidWrappedText>, Vec<MermaidWrappedText>)> =
        Vec::with_capacity(count);
    for (idx, item) in cls.get_classes().iter().enumerate() {
        let _: Option<usize> = name_map.insert(item.get_name().as_str(), idx);
        let name_w: f32 =
            mermaid_measure_line_width(item.get_name(), STRUCT_HEADER_FONT, FontWeight::Bold);
        let stereo_w: f32 = if item.get_stereotype().is_empty() {
            0.0
        } else {
            mermaid_measure_line_width(
                item.get_stereotype(),
                STRUCT_STEREO_FONT,
                FontWeight::Medium,
            )
        };
        let mut fields: Vec<MermaidWrappedText> = Vec::new();
        let mut methods: Vec<MermaidWrappedText> = Vec::new();
        let mut max_w: f32 = name_w.max(stereo_w);
        for mem in item.get_members().iter() {
            let wm: MermaidWrappedText = mermaid_wrap_text(
                mem,
                STRUCT_MEMBER_FONT,
                FontWeight::Normal,
                STRUCT_MEMBER_WRAP_W,
            );
            max_w = max_w.max(wm.get_max_line_w());
            if mem.contains('(') {
                methods.push(wm);
            } else {
                fields.push(wm);
            }
        }
        let has_stereo: bool = !item.get_stereotype().is_empty();
        let hdr_h: f32 = if has_stereo { 46.0 } else { 32.0 };
        let field_h: f32 = fields
            .iter()
            .map(|wm: &MermaidWrappedText| wm.get_total_h() + 4.0)
            .sum::<f32>();
        let method_h: f32 = methods
            .iter()
            .map(|wm: &MermaidWrappedText| wm.get_total_h() + 4.0)
            .sum::<f32>();
        let split_extra: f32 = if !fields.is_empty() && !methods.is_empty() {
            10.0
        } else {
            0.0
        };
        let body_h: f32 = if fields.is_empty() && methods.is_empty() {
            14.0
        } else {
            field_h + method_h + split_extra + 14.0
        };
        let box_w: f32 = (max_w + 30.0).max(152.0).ceil();
        let box_h: f32 = (hdr_h + body_h).ceil();
        base_sizes.push((box_w, box_h));
        member_wrapped.push((fields, methods));
    }
    let mut rel_tuples: Vec<(usize, usize, String, bool)> =
        Vec::with_capacity(cls.get_relations().len());
    let mut valid_rel_indices: Vec<usize> = Vec::with_capacity(cls.get_relations().len());
    for (r_idx, rel) in cls.get_relations().iter().enumerate() {
        if let (Some(&u_idx), Some(&v_idx)) = (
            name_map.get(rel.get_from().as_str()),
            name_map.get(rel.get_to().as_str()),
        ) {
            let is_peer: bool = rel.get_rel_kind() == MermaidClassRelKind::Link;
            rel_tuples.push((u_idx, v_idx, rel.get_label().clone(), is_peer));
            valid_rel_indices.push(r_idx);
        }
    }
    let layout: StructuredGraphLayout = layout_structured_graph(&base_sizes, &rel_tuples);
    let mut local_dl: DisplayList = DisplayList::default();
    let mut occupied: MermaidOccupiedRects = MermaidOccupiedRects::default();
    for &nr in layout.get_box_rects().iter() {
        occupied.register_node(nr);
    }
    for (p_idx, plan) in layout.get_edge_plans().iter().enumerate() {
        let rel: &MermaidClassRelation =
            &cls.get_relations()[valid_rel_indices[plan.get_rel_idx()]];
        let route: &MermaidRoutedEdge = &layout.get_edge_routes()[p_idx];
        let pts: &[Point] = route.get_points();
        if pts.len() < 2 {
            continue;
        }
        let dashed: bool = matches!(
            rel.get_style(),
            MermaidEdgeStyle::Dashed | MermaidEdgeStyle::DashedPlain
        );
        let first_p0: Point = pts[0];
        let first_p1: Point = pts[1];
        let last_p0: Point = pts[pts.len() - 2];
        let last_p1: Point = pts[pts.len() - 1];
        let s_dx: f32 = first_p1.get_x() - first_p0.get_x();
        let s_dy: f32 = first_p1.get_y() - first_p0.get_y();
        let s_len: f32 = s_dx.hypot(s_dy).max(1e-4);
        let e_dx: f32 = last_p1.get_x() - last_p0.get_x();
        let e_dy: f32 = last_p1.get_y() - last_p0.get_y();
        let e_len: f32 = e_dx.hypot(e_dy).max(1e-4);
        let (start_trim, end_trim): (f32, f32) = match rel.get_rel_kind() {
            MermaidClassRelKind::Inheritance | MermaidClassRelKind::Realization => {
                (MERMAID_ARROW_NODE_CLEARANCE + STRUCT_UML_TRI_LEN, 1.0)
            }
            MermaidClassRelKind::Composition | MermaidClassRelKind::Aggregation => {
                (MERMAID_ARROW_NODE_CLEARANCE + STRUCT_UML_DIAMOND_LEN, 1.0)
            }
            MermaidClassRelKind::Association | MermaidClassRelKind::Dependency => {
                (1.0, MERMAID_ARROW_NODE_CLEARANCE + MERMAID_ARROW_LEN - 0.5)
            }
            MermaidClassRelKind::Link => (1.0, 1.0),
        };
        draw_trimmed_structured_shaft(
            &mut local_dl,
            p_idx,
            pts,
            (start_trim, end_trim),
            eva.get_function(),
            dashed,
            &mut occupied,
        );
        match rel.get_rel_kind() {
            MermaidClassRelKind::Inheritance | MermaidClassRelKind::Realization => {
                let tip: Point = Point::new(
                    first_p0.get_x() + (s_dx / s_len) * MERMAID_ARROW_NODE_CLEARANCE,
                    first_p0.get_y() + (s_dy / s_len) * MERMAID_ARROW_NODE_CLEARANCE,
                );
                let marker_r: Rect = mermaid_draw_hollow_triangle(
                    &mut local_dl,
                    first_p1,
                    tip,
                    eva.get_background(),
                    eva.get_function(),
                );
                occupied.register_arrowhead(marker_r);
            }
            MermaidClassRelKind::Composition => {
                let tip: Point = Point::new(
                    first_p0.get_x() + (s_dx / s_len) * MERMAID_ARROW_NODE_CLEARANCE,
                    first_p0.get_y() + (s_dy / s_len) * MERMAID_ARROW_NODE_CLEARANCE,
                );
                let marker_r: Rect = mermaid_draw_uml_diamond(
                    &mut local_dl,
                    first_p1,
                    tip,
                    eva.get_function(),
                    eva.get_function(),
                );
                occupied.register_arrowhead(marker_r);
            }
            MermaidClassRelKind::Aggregation => {
                let tip: Point = Point::new(
                    first_p0.get_x() + (s_dx / s_len) * MERMAID_ARROW_NODE_CLEARANCE,
                    first_p0.get_y() + (s_dy / s_len) * MERMAID_ARROW_NODE_CLEARANCE,
                );
                let marker_r: Rect = mermaid_draw_uml_diamond(
                    &mut local_dl,
                    first_p1,
                    tip,
                    eva.get_background(),
                    eva.get_function(),
                );
                occupied.register_arrowhead(marker_r);
            }
            MermaidClassRelKind::Association | MermaidClassRelKind::Dependency => {
                let tip: Point = Point::new(
                    last_p1.get_x() - (e_dx / e_len) * MERMAID_ARROW_NODE_CLEARANCE,
                    last_p1.get_y() - (e_dy / e_len) * MERMAID_ARROW_NODE_CLEARANCE,
                );
                let marker_r: Rect =
                    mermaid_draw_arrowhead(&mut local_dl, last_p0, tip, eva.get_function());
                occupied.register_arrowhead(marker_r);
            }
            MermaidClassRelKind::Link => {}
        }
    }
    for (idx, item) in cls.get_classes().iter().enumerate() {
        let box_r: Rect = layout.get_box_rects()[idx];
        let has_stereo: bool = !item.get_stereotype().is_empty();
        let hdr_h: f32 = if has_stereo { 46.0 } else { 32.0 };
        let border_inset: f32 = 1.5;
        local_dl.push(DrawCommand::FillRoundedRect {
            rect: box_r,
            color: palette.get_card(),
            radius: CornerRadius::all(8.0),
            border: Border::new(border_inset, eva.get_keyword()),
        });
        local_dl.push(DrawCommand::FillRoundedRect {
            rect: Rect::new(
                box_r.get_x() + border_inset,
                box_r.get_y() + border_inset,
                (box_r.get_width() - border_inset * 2.0).max(0.0),
                (hdr_h - border_inset).max(0.0),
            ),
            color: eva.get_keyword().with_alpha(32),
            radius: CornerRadius::new(8.0 - border_inset, 8.0 - border_inset, 0.0, 0.0),
            border: Border::default(),
        });
        local_dl.push(DrawCommand::Line {
            from: Point::new(box_r.get_x() + border_inset, box_r.get_y() + hdr_h),
            to: Point::new(box_r.right() - border_inset, box_r.get_y() + hdr_h),
            color: eva.get_border(),
            width: 1.0,
        });
        if has_stereo {
            let _: Rect = draw_mermaid_single_line(
                &mut local_dl,
                Rect::new(
                    box_r.get_x() + 8.0,
                    box_r.get_y() + 4.0,
                    box_r.get_width() - 16.0,
                    16.0,
                ),
                item.get_stereotype(),
                STRUCT_STEREO_FONT,
                FontWeight::Medium,
                eva.get_keyword(),
                TextAlign::Center,
            );
            let _: Rect = draw_mermaid_single_line(
                &mut local_dl,
                Rect::new(
                    box_r.get_x() + 8.0,
                    box_r.get_y() + 22.0,
                    box_r.get_width() - 16.0,
                    20.0,
                ),
                item.get_name(),
                STRUCT_HEADER_FONT,
                FontWeight::Bold,
                palette.get_foreground(),
                TextAlign::Center,
            );
        } else {
            let _: Rect = draw_mermaid_single_line(
                &mut local_dl,
                Rect::new(
                    box_r.get_x() + 8.0,
                    box_r.get_y(),
                    box_r.get_width() - 16.0,
                    hdr_h,
                ),
                item.get_name(),
                STRUCT_HEADER_FONT,
                FontWeight::Bold,
                palette.get_foreground(),
                TextAlign::Center,
            );
        }
        let (fields, methods): &(Vec<MermaidWrappedText>, Vec<MermaidWrappedText>) =
            &member_wrapped[idx];
        let mut cursor_y: f32 = box_r.get_y() + hdr_h + 7.0;
        for wm in fields.iter() {
            let row_h: f32 = wm.get_total_h();
            draw_mermaid_wrapped_text(
                &mut local_dl,
                Rect::new(
                    box_r.get_x() + 12.0,
                    cursor_y,
                    box_r.get_width() - 24.0,
                    row_h,
                ),
                wm,
                STRUCT_MEMBER_FONT,
                FontWeight::Normal,
                eva.get_foreground(),
                TextAlign::Left,
            );
            cursor_y += row_h + 4.0;
        }
        if !fields.is_empty() && !methods.is_empty() {
            let div_y: f32 = cursor_y + 2.0;
            local_dl.push(DrawCommand::Line {
                from: Point::new(box_r.get_x() + 4.0, div_y),
                to: Point::new(box_r.right() - 4.0, div_y),
                color: eva.get_border().with_alpha(150),
                width: 1.0,
            });
            cursor_y += 10.0;
        }
        for wm in methods.iter() {
            let row_h: f32 = wm.get_total_h();
            draw_mermaid_wrapped_text(
                &mut local_dl,
                Rect::new(
                    box_r.get_x() + 12.0,
                    cursor_y,
                    box_r.get_width() - 24.0,
                    row_h,
                ),
                wm,
                STRUCT_MEMBER_FONT,
                FontWeight::Normal,
                eva.get_foreground(),
                TextAlign::Left,
            );
            cursor_y += row_h + 4.0;
        }
    }
    for (p_idx, plan) in layout.get_edge_plans().iter().enumerate() {
        let wrapped: &MermaidWrappedText = &layout.get_edge_labels()[p_idx];
        if wrapped.get_lines().is_empty() {
            continue;
        }
        let route: &MermaidRoutedEdge = &layout.get_edge_routes()[p_idx];
        let pill: Rect = occupied.place_label_along_path(
            p_idx,
            plan.get_label_w().max(32.0),
            plan.get_label_h().max(20.0),
            route.get_points(),
            None,
        );
        local_dl.push(DrawCommand::FillRoundedRect {
            rect: pill,
            color: eva.get_header_bg(),
            radius: CornerRadius::all(5.0),
            border: Border::new(1.0, eva.get_border()),
        });
        draw_mermaid_wrapped_text(
            &mut local_dl,
            pill,
            wrapped,
            STRUCT_REL_FONT,
            FontWeight::SemiBold,
            eva.get_foreground(),
            TextAlign::Center,
        );
    }
    take(local_dl.get_mut_commands())
}

/// Builds local-space zero-overlap vector draw commands for a Mermaid `erDiagram`.
///
/// # Arguments
///
/// - `&MermaidErDiagram` - Parsed entity-relationship diagram.
/// - `ThemeTokens` - Active theme tokens.
/// - `CodeThemePalette` - Resolved Eva palette.
///
/// # Returns
///
/// - `Vec<DrawCommand>` - Local-space draw commands ready for exact union-bounds normalization.
#[must_use]
pub(crate) fn build_er_commands(
    er: &MermaidErDiagram,
    tokens: ThemeTokens,
    eva: CodeThemePalette,
) -> Vec<DrawCommand> {
    let palette: ThemePalette = tokens.get_palette();
    let count: usize = er.get_entities().len();
    if count == 0 {
        return Vec::new();
    }
    let mut name_map: HashMap<&str, usize> = HashMap::with_capacity(count);
    let mut base_sizes: Vec<(f32, f32)> = Vec::with_capacity(count);
    let mut attr_wrapped: Vec<Vec<(MermaidWrappedText, Color)>> = Vec::with_capacity(count);
    for (idx, ent) in er.get_entities().iter().enumerate() {
        let _: Option<usize> = name_map.insert(ent.get_name().as_str(), idx);
        let name_w: f32 =
            mermaid_measure_line_width(ent.get_name(), STRUCT_HEADER_FONT, FontWeight::Bold);
        let mut max_w: f32 = name_w;
        let mut rows: Vec<(MermaidWrappedText, Color)> =
            Vec::with_capacity(ent.get_attributes().len());
        let mut attrs_h: f32 = 0.0;
        for attr in ent.get_attributes().iter() {
            let wm: MermaidWrappedText = mermaid_wrap_text(
                attr,
                STRUCT_MEMBER_FONT,
                FontWeight::Normal,
                STRUCT_MEMBER_WRAP_W,
            );
            max_w = max_w.max(wm.get_max_line_w());
            attrs_h += wm.get_total_h() + 4.0;
            let col: Color = if attr.contains(STRUCT_ER_PK_TOKEN) {
                eva.get_keyword()
            } else if attr.contains(STRUCT_ER_FK_TOKEN) {
                eva.get_function()
            } else {
                eva.get_foreground()
            };
            rows.push((wm, col));
        }
        let body_h: f32 = if rows.is_empty() {
            14.0
        } else {
            attrs_h + 14.0
        };
        base_sizes.push(((max_w + 30.0).max(146.0).ceil(), (32.0 + body_h).ceil()));
        attr_wrapped.push(rows);
    }
    let mut rel_tuples: Vec<(usize, usize, String, bool)> =
        Vec::with_capacity(er.get_relations().len());
    let mut valid_rel_indices: Vec<usize> = Vec::with_capacity(er.get_relations().len());
    for (r_idx, rel) in er.get_relations().iter().enumerate() {
        if let (Some(&u_idx), Some(&v_idx)) = (
            name_map.get(rel.get_left().as_str()),
            name_map.get(rel.get_right().as_str()),
        ) {
            let caption: String = if rel.get_label().is_empty() {
                format!("{}..{}", rel.get_left_card(), rel.get_right_card())
            } else {
                rel.get_label().clone()
            };
            let is_peer: bool = rel.get_left_card() == rel.get_right_card();
            rel_tuples.push((u_idx, v_idx, caption, is_peer));
            valid_rel_indices.push(r_idx);
        }
    }
    let layout: StructuredGraphLayout = layout_structured_graph(&base_sizes, &rel_tuples);
    let mut local_dl: DisplayList = DisplayList::default();
    let mut occupied: MermaidOccupiedRects = MermaidOccupiedRects::default();
    for &nr in layout.get_box_rects().iter() {
        occupied.register_node(nr);
    }
    for (p_idx, plan) in layout.get_edge_plans().iter().enumerate() {
        let rel: &MermaidErRelation = &er.get_relations()[valid_rel_indices[plan.get_rel_idx()]];
        let route: &MermaidRoutedEdge = &layout.get_edge_routes()[p_idx];
        let pts: &[Point] = route.get_points();
        if pts.len() < 2 {
            continue;
        }
        draw_trimmed_structured_shaft(
            &mut local_dl,
            p_idx,
            pts,
            (STRUCT_ER_MARKER_DEPTH, STRUCT_ER_MARKER_DEPTH),
            eva.get_operator(),
            rel.get_dashed(),
            &mut occupied,
        );
        let left_box: Rect = draw_er_crows_foot_marker(
            &mut local_dl,
            pts[0],
            pts[1],
            rel.get_left_card(),
            eva.get_operator(),
            eva.get_background(),
        );
        occupied.register_arrowhead(left_box);
        let last_idx: usize = pts.len() - 1;
        let right_box: Rect = draw_er_crows_foot_marker(
            &mut local_dl,
            pts[last_idx],
            pts[last_idx - 1],
            rel.get_right_card(),
            eva.get_operator(),
            eva.get_background(),
        );
        occupied.register_arrowhead(right_box);
    }
    for (idx, ent) in er.get_entities().iter().enumerate() {
        let box_r: Rect = layout.get_box_rects()[idx];
        let border_inset: f32 = 1.5;
        local_dl.push(DrawCommand::FillRoundedRect {
            rect: box_r,
            color: palette.get_card(),
            radius: CornerRadius::all(8.0),
            border: Border::new(border_inset, eva.get_operator()),
        });
        let header_rect: Rect = Rect::new(
            box_r.get_x() + border_inset,
            box_r.get_y() + border_inset,
            (box_r.get_width() - border_inset * 2.0).max(0.0),
            32.0 - border_inset,
        );
        local_dl.push(DrawCommand::FillRoundedRect {
            rect: header_rect,
            color: eva.get_operator().with_alpha(32),
            radius: CornerRadius::new(8.0 - border_inset, 8.0 - border_inset, 0.0, 0.0),
            border: Border::default(),
        });
        local_dl.push(DrawCommand::Line {
            from: Point::new(box_r.get_x() + border_inset, box_r.get_y() + 32.0),
            to: Point::new(box_r.right() - border_inset, box_r.get_y() + 32.0),
            color: eva.get_border(),
            width: 1.0,
        });
        let _: Rect = draw_mermaid_single_line(
            &mut local_dl,
            Rect::new(
                box_r.get_x() + 8.0,
                box_r.get_y(),
                box_r.get_width() - 16.0,
                32.0,
            ),
            ent.get_name(),
            STRUCT_HEADER_FONT,
            FontWeight::Bold,
            palette.get_foreground(),
            TextAlign::Center,
        );
        let mut cursor_y: f32 = box_r.get_y() + 39.0;
        for (wm, col) in attr_wrapped[idx].iter() {
            let row_h: f32 = wm.get_total_h();
            draw_mermaid_wrapped_text(
                &mut local_dl,
                Rect::new(
                    box_r.get_x() + 12.0,
                    cursor_y,
                    box_r.get_width() - 24.0,
                    row_h,
                ),
                wm,
                STRUCT_MEMBER_FONT,
                FontWeight::Normal,
                *col,
                TextAlign::Left,
            );
            cursor_y += row_h + 4.0;
        }
    }
    for (p_idx, plan) in layout.get_edge_plans().iter().enumerate() {
        let wrapped: &MermaidWrappedText = &layout.get_edge_labels()[p_idx];
        if wrapped.get_lines().is_empty() {
            continue;
        }
        let route: &MermaidRoutedEdge = &layout.get_edge_routes()[p_idx];
        let pill: Rect = occupied.place_label_along_path(
            p_idx,
            plan.get_label_w().max(32.0),
            plan.get_label_h().max(20.0),
            route.get_points(),
            None,
        );
        local_dl.push(DrawCommand::FillRoundedRect {
            rect: pill,
            color: eva.get_header_bg(),
            radius: CornerRadius::all(5.0),
            border: Border::new(1.0, eva.get_border()),
        });
        draw_mermaid_wrapped_text(
            &mut local_dl,
            pill,
            wrapped,
            STRUCT_REL_FONT,
            FontWeight::SemiBold,
            eva.get_foreground(),
            TextAlign::Center,
        );
    }
    take(local_dl.get_mut_commands())
}
