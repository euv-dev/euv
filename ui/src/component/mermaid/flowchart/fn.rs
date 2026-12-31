use super::*;

/// Computes cycle-safe topological layer indices for flowchart and state diagram nodes via Tarjan SCC + Greedy FAS and `O(V + E)` Kahn tight layering.
///
/// # Arguments
///
/// - `&MermaidFlowchart` - Parsed flowchart or state graph.
/// - `&HashMap<&str, usize>` - Node identifier to index map.
///
/// # Returns
///
/// - `Vec<usize>` - Zero-based topological layer index per node.
#[must_use]
fn compute_flowchart_dag_layers(
    fc: &MermaidFlowchart,
    id_map: &HashMap<&str, usize>,
) -> Vec<usize> {
    let item_count: usize = fc.get_nodes().len();
    let mut dir_in_deg: Vec<usize> = vec![0; item_count];
    for edge in fc.get_edges().iter() {
        let is_sym: bool = matches!(
            edge.get_style(),
            MermaidEdgeStyle::Bidir
                | MermaidEdgeStyle::DashedBidir
                | MermaidEdgeStyle::ThickBidir
                | MermaidEdgeStyle::CircleBoth
                | MermaidEdgeStyle::CrossBoth
                | MermaidEdgeStyle::Custom {
                    arrow_start: true,
                    arrow_end: true,
                    ..
                }
        );
        if !is_sym
            && let (Some(&u_idx), Some(&v_idx)) = (
                id_map.get(edge.get_from().as_str()),
                id_map.get(edge.get_to().as_str()),
            )
            && u_idx != v_idx
        {
            dir_in_deg[v_idx] += 1;
        }
    }
    let mut raw_edges: Vec<(usize, usize)> = Vec::with_capacity(fc.get_edges().len());
    for edge in fc.get_edges().iter() {
        if let (Some(&u_idx), Some(&v_idx)) = (
            id_map.get(edge.get_from().as_str()),
            id_map.get(edge.get_to().as_str()),
        ) && u_idx != v_idx
        {
            let is_sym: bool = matches!(
                edge.get_style(),
                MermaidEdgeStyle::Bidir
                    | MermaidEdgeStyle::DashedBidir
                    | MermaidEdgeStyle::ThickBidir
                    | MermaidEdgeStyle::CircleBoth
                    | MermaidEdgeStyle::CrossBoth
                    | MermaidEdgeStyle::Custom {
                        arrow_start: true,
                        arrow_end: true,
                        ..
                    }
            );
            if is_sym && dir_in_deg[u_idx] > 0 && dir_in_deg[v_idx] > 0 {
                continue;
            }
            raw_edges.push((u_idx, v_idx));
        }
    }
    let pin_zero: Vec<bool> = fc
        .get_nodes()
        .iter()
        .map(|node: &MermaidFlowNode| node.get_shape() == MermaidNodeShape::StateStart)
        .collect();
    let dag_edges: Vec<(usize, usize)> = mermaid_break_cycles_fas(item_count, &raw_edges);
    let mut layers: Vec<usize> =
        mermaid_assign_tight_layers(item_count, &dag_edges, Some(&pin_zero));
    for edge in fc.get_edges().iter() {
        if let (Some(&u_idx), Some(&v_idx)) = (
            id_map.get(edge.get_from().as_str()),
            id_map.get(edge.get_to().as_str()),
        ) && u_idx != v_idx
            && fc.get_nodes()[v_idx].get_shape() == MermaidNodeShape::StateEnd
            && layers[v_idx] <= layers[u_idx]
        {
            layers[v_idx] = layers[u_idx] + 1;
        }
    }
    layers
}

/// Checks whether `node_sg` is `target_sg` or a nested descendant of `target_sg`.
///
/// # Arguments
///
/// - `&[MermaidSubgraph]` - All declared subgraphs.
/// - `Option<usize>` - Direct owning subgraph index of a node.
/// - `usize` - Candidate ancestor subgraph index.
///
/// # Returns
///
/// - `bool` - `true` when the node lies inside `target_sg`.
#[must_use]
fn flowchart_subgraph_contains(
    subgraphs: &[MermaidSubgraph],
    node_sg: Option<usize>,
    target_sg: usize,
) -> bool {
    let mut cur: Option<usize> = node_sg;
    let mut guard: usize = 0;
    while let Some(idx) = cur {
        if idx == target_sg {
            return true;
        }
        guard += 1;
        if guard > subgraphs.len() {
            break;
        }
        cur = subgraphs
            .get(idx)
            .and_then(|sg: &MermaidSubgraph| sg.get_parent());
    }
    false
}

/// Returns the outermost ancestor subgraph index owning `node_sg`, or `None` if top-level.
///
/// # Arguments
///
/// - `&[MermaidSubgraph]` - All declared subgraphs.
/// - `Option<usize>` - Direct owning subgraph index.
///
/// # Returns
///
/// - `Option<usize>` - Outermost root subgraph index.
#[must_use]
fn flowchart_root_subgraph(subgraphs: &[MermaidSubgraph], node_sg: Option<usize>) -> Option<usize> {
    let mut cur: usize = node_sg?;
    let mut guard: usize = 0;
    while let Some(parent_idx) = subgraphs
        .get(cur)
        .and_then(|sg: &MermaidSubgraph| sg.get_parent())
    {
        cur = parent_idx;
        guard += 1;
        if guard > subgraphs.len() {
            break;
        }
    }
    Some(cur)
}

/// Computes the nesting depth of subgraph `idx` (`0` = outermost).
///
/// # Arguments
///
/// - `&[MermaidSubgraph]` - All declared subgraphs.
/// - `usize` - Target subgraph index.
///
/// # Returns
///
/// - `usize` - Zero-based nesting depth.
#[must_use]
fn flowchart_subgraph_depth(subgraphs: &[MermaidSubgraph], idx: usize) -> usize {
    let mut depth: usize = 0;
    let mut cur: Option<usize> = subgraphs
        .get(idx)
        .and_then(|sg: &MermaidSubgraph| sg.get_parent());
    while let Some(parent_idx) = cur {
        depth += 1;
        if depth > subgraphs.len() {
            break;
        }
        cur = subgraphs
            .get(parent_idx)
            .and_then(|sg: &MermaidSubgraph| sg.get_parent());
    }
    depth
}

/// Aligns flowchart nodes across adjacent layers along the cross axis to maximize straight 0-bend edges while preserving sibling spacing and subgraph isolation.
///
/// # Arguments
///
/// - `&MermaidFlowchart` - Parsed flowchart graph.
/// - `&[Vec<usize>]` - Ordered node buckets per visual layer.
/// - `&[usize]` - Visual layer index per node.
/// - `&[FlowEdgePlan]` - Planned flowchart edges.
/// - `&[Vec<f32>]` - Minimum sibling cross-axis gaps per layer.
/// - `bool` - `true` for horizontal (`LR`/`RL`) flow, `false` for vertical (`TD`/`BT`) flow.
/// - `&mut [Rect]` - Node rectangles adjusted in place along the cross axis.
fn align_flowchart_cross_axis(
    fc: &MermaidFlowchart,
    buckets: &[Vec<usize>],
    vis_layer: &[usize],
    edge_plans: &[FlowEdgePlan],
    layer_sibling_gaps: &[Vec<f32>],
    horiz: bool,
    rects: &mut [Rect],
) {
    let item_count: usize = rects.len();
    let layer_count: usize = buckets.len();
    if item_count <= 1 || layer_count <= 1 {
        return;
    }
    let mut up_nb: Vec<Vec<usize>> = vec![Vec::new(); item_count];
    let mut down_nb: Vec<Vec<usize>> = vec![Vec::new(); item_count];
    for plan in edge_plans.iter() {
        let u_idx: usize = plan.get_src_idx();
        let v_idx: usize = plan.get_dst_idx();
        if u_idx == v_idx {
            continue;
        }
        let lu: usize = vis_layer[u_idx];
        let lv: usize = vis_layer[v_idx];
        if lv == lu + 1 {
            down_nb[u_idx].push(v_idx);
            up_nb[v_idx].push(u_idx);
        } else if lu == lv + 1 {
            up_nb[u_idx].push(v_idx);
            down_nb[v_idx].push(u_idx);
        }
    }
    let saved_rects: Vec<Rect> = rects.to_vec();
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
            let mut dims: Vec<f32> = Vec::with_capacity(items.len());
            let mut desired: Vec<f32> = Vec::with_capacity(items.len());
            let mut weights: Vec<f32> = Vec::with_capacity(items.len());
            for &ni in items.iter() {
                let nr: Rect = rects[ni];
                let dim: f32 = if horiz {
                    nr.get_height()
                } else {
                    nr.get_width()
                };
                let cur_c: f32 = if horiz {
                    nr.get_y() + nr.get_height() * 0.5
                } else {
                    nr.get_x() + nr.get_width() * 0.5
                };
                let nb_list: &[usize] = if top_down { &up_nb[ni] } else { &down_nb[ni] };
                let (des_c, w_val): (f32, f32) = if !nb_list.is_empty() {
                    let mut coords: Vec<f32> = nb_list
                        .iter()
                        .map(|&nb: &usize| {
                            let r_nb: Rect = rects[nb];
                            if horiz {
                                r_nb.get_y() + r_nb.get_height() * 0.5
                            } else {
                                r_nb.get_x() + r_nb.get_width() * 0.5
                            }
                        })
                        .collect();
                    coords.sort_by(|a: &f32, b: &f32| a.total_cmp(b));
                    let mid: usize = coords.len() / 2;
                    let target: f32 = if coords.len() % 2 == 1 {
                        coords[mid]
                    } else {
                        (coords[mid - 1] + coords[mid]) * 0.5
                    };
                    (target, 2.0 + (nb_list.len().min(3) as f32) * 0.25)
                } else {
                    (cur_c, 0.2)
                };
                dims.push(dim);
                desired.push(des_c);
                weights.push(w_val);
            }
            let new_centers: Vec<f32> = mermaid_solve_isotonic_centers(
                &dims,
                &layer_sibling_gaps[l_idx],
                &desired,
                &weights,
            );
            for (pos, &ni) in items.iter().enumerate() {
                let nr: Rect = rects[ni];
                let nc: f32 = new_centers[pos];
                rects[ni] = if horiz {
                    Rect::new(
                        nr.get_x(),
                        nc - nr.get_height() * 0.5,
                        nr.get_width(),
                        nr.get_height(),
                    )
                } else {
                    Rect::new(
                        nc - nr.get_width() * 0.5,
                        nr.get_y(),
                        nr.get_width(),
                        nr.get_height(),
                    )
                };
            }
        }
    }
    let min_cross: f32 = rects
        .iter()
        .map(|nr: &Rect| if horiz { nr.get_y() } else { nr.get_x() })
        .fold(f32::INFINITY, f32::min);
    if min_cross.is_finite() && min_cross.abs() > 1e-3 {
        for nr in rects.iter_mut() {
            *nr = if horiz {
                Rect::new(
                    nr.get_x(),
                    nr.get_y() - min_cross,
                    nr.get_width(),
                    nr.get_height(),
                )
            } else {
                Rect::new(
                    nr.get_x() - min_cross,
                    nr.get_y(),
                    nr.get_width(),
                    nr.get_height(),
                )
            };
        }
    }
    if !fc.get_subgraphs().is_empty() {
        let mut sg_conflict: bool = false;
        for (sg_idx, _) in fc.get_subgraphs().iter().enumerate() {
            let mut min_x: f32 = f32::INFINITY;
            let mut min_y: f32 = f32::INFINITY;
            let mut max_x: f32 = f32::NEG_INFINITY;
            let mut max_y: f32 = f32::NEG_INFINITY;
            for (ni, node) in fc.get_nodes().iter().enumerate() {
                if flowchart_subgraph_contains(fc.get_subgraphs(), node.get_subgraph(), sg_idx) {
                    let nr: Rect = rects[ni];
                    min_x = min_x.min(nr.get_x());
                    min_y = min_y.min(nr.get_y());
                    max_x = max_x.max(nr.right());
                    max_y = max_y.max(nr.bottom());
                }
            }
            if !min_x.is_finite() {
                continue;
            }
            let sg_box: Rect = Rect::new(
                min_x - FLOW_SUBGRAPH_PAD_X,
                min_y - FLOW_SUBGRAPH_HEADER_H - 10.0,
                (max_x - min_x) + FLOW_SUBGRAPH_PAD_X * 2.0,
                (max_y - min_y) + FLOW_SUBGRAPH_HEADER_H + FLOW_SUBGRAPH_PAD_BOT + 10.0,
            );
            for (ni, node) in fc.get_nodes().iter().enumerate() {
                if !flowchart_subgraph_contains(fc.get_subgraphs(), node.get_subgraph(), sg_idx)
                    && mermaid_rects_overlap(sg_box, rects[ni], 4.0)
                {
                    sg_conflict = true;
                    break;
                }
            }
            if sg_conflict {
                break;
            }
        }
        if sg_conflict {
            rects.copy_from_slice(&saved_rects);
        }
    }
}

/// Computes the track coordinate inside inter-rank gutter `gut` for track slot `track`, clearing subgraph frames.
///
/// # Arguments
///
/// - `&[f32]` - Gutter start coordinates.
/// - `&[f32]` - Gutter end coordinates.
/// - `&[f32]` - Subgraph footer padding extending into the start of each gutter.
/// - `&[f32]` - Subgraph header padding extending into the end of each gutter.
/// - `&[usize]` - Allocated track count per gutter.
/// - `usize` - Gutter index.
/// - `usize` - Zero-based track index.
///
/// # Returns
///
/// - `f32` - Orthogonal channel coordinate strictly inside the open gutter band.
#[must_use]
fn flow_gutter_track_coord(
    gutter_start: &[f32],
    gutter_end: &[f32],
    gutter_sg_end_pad: &[f32],
    gutter_sg_start_pad: &[f32],
    gutter_tracks: &[usize],
    gut: usize,
    track: usize,
) -> f32 {
    let total_t: usize = gutter_tracks[gut].max(1);
    let g0: f32 = gutter_start[gut] + gutter_sg_end_pad[gut] + 18.0;
    let g1: f32 = (gutter_end[gut] - gutter_sg_start_pad[gut] - 18.0).max(g0);
    if total_t == 1 {
        (g0 + g1) * 0.5
    } else {
        g0 + (g1 - g0) * ((track as f32) + 0.5) / (total_t as f32)
    }
}

/// Computes the complete collision-free flowchart/state layout plan including node boxes, subgraphs, ports, and orthogonal routes.
///
/// # Arguments
///
/// - `&MermaidFlowchart` - Parsed flowchart or state graph.
///
/// # Returns
///
/// - `FlowchartLayoutPlan` - Resolved layout coordinates and routed edges.
#[must_use]
fn compute_flowchart_layout_plan(fc: &MermaidFlowchart) -> FlowchartLayoutPlan {
    let item_count: usize = fc.get_nodes().len();
    if item_count == 0 {
        return FlowchartLayoutPlan::default();
    }
    let mut id_map: HashMap<&str, usize> = HashMap::with_capacity(item_count);
    for (idx, node) in fc.get_nodes().iter().enumerate() {
        let _: Option<usize> = id_map.insert(node.get_id().as_str(), idx);
    }
    let raw_layers: Vec<usize> = compute_flowchart_dag_layers(fc, &id_map);
    let max_layer: usize = raw_layers.iter().copied().max().unwrap_or(0);
    let layer_count: usize = max_layer + 1;
    let horiz: bool = matches!(
        fc.get_direction(),
        MermaidFlowDirection::LeftRight | MermaidFlowDirection::RightLeft
    );
    let reversed: bool = matches!(
        fc.get_direction(),
        MermaidFlowDirection::RightLeft | MermaidFlowDirection::BottomTop
    );
    let mut vis_layer: Vec<usize> = vec![0; item_count];
    let mut buckets: Vec<Vec<usize>> = vec![Vec::new(); layer_count];
    for (idx, &raw_l) in raw_layers.iter().enumerate() {
        let vl: usize = if reversed { max_layer - raw_l } else { raw_l };
        vis_layer[idx] = vl;
        buckets[vl].push(idx);
    }
    let edge_pairs: Vec<(usize, usize)> = fc
        .get_edges()
        .iter()
        .filter_map(|edge: &MermaidFlowEdge| {
            let u_idx: usize = *id_map.get(edge.get_from().as_str())?;
            let v_idx: usize = *id_map.get(edge.get_to().as_str())?;
            Some((u_idx, v_idx))
        })
        .collect();
    let root_sgs: Vec<Option<usize>> = fc
        .get_nodes()
        .iter()
        .map(|node: &MermaidFlowNode| {
            flowchart_root_subgraph(fc.get_subgraphs(), node.get_subgraph())
        })
        .collect();
    mermaid_order_layer_buckets_bit(
        item_count,
        &edge_pairs,
        &vis_layer,
        Some(&root_sgs),
        &mut buckets,
    );
    let mut pos_in_bucket: Vec<usize> = vec![0; item_count];
    for bucket in buckets.iter() {
        for (pos, &ni) in bucket.iter().enumerate() {
            pos_in_bucket[ni] = pos;
        }
    }
    let mut sibling_edge_gap: Vec<Vec<f32>> = buckets
        .iter()
        .map(|b: &Vec<usize>| vec![0.0; b.len().saturating_sub(1)])
        .collect();
    let mut node_sizes: Vec<(f32, f32)> = Vec::with_capacity(item_count);
    let mut node_labels: Vec<MermaidWrappedText> = Vec::with_capacity(item_count);
    for node in fc.get_nodes().iter() {
        let (sz, wrapped): (Size, MermaidWrappedText) =
            mermaid_measure_node_box(node.get_shape(), node.get_label());
        node_sizes.push((sz.get_width(), sz.get_height()));
        node_labels.push(wrapped);
    }
    let mut edge_plans: Vec<FlowEdgePlan> = Vec::with_capacity(fc.get_edges().len());
    let mut edge_labels: Vec<MermaidWrappedText> = Vec::with_capacity(fc.get_edges().len());
    let mut face_port_counts: Vec<[usize; 4]> = vec![[0; 4]; item_count];
    let mut gutter_tracks: Vec<usize> = vec![0; layer_count + 1];
    let mut gutter_label_main: Vec<f32> = vec![0.0; layer_count + 1];
    let mut bypass_count: usize = 0;
    let mut self_loop_count: Vec<usize> = vec![0; item_count];
    for (edge_idx, edge) in fc.get_edges().iter().enumerate() {
        let (Some(&u_idx), Some(&v_idx)) = (
            id_map.get(edge.get_from().as_str()),
            id_map.get(edge.get_to().as_str()),
        ) else {
            continue;
        };
        let wrapped_lbl: MermaidWrappedText = if edge.get_label().is_empty() {
            MermaidWrappedText::default()
        } else {
            mermaid_wrap_text(
                edge.get_label(),
                FLOW_EDGE_LABEL_FONT,
                FontWeight::SemiBold,
                FLOW_EDGE_LABEL_MAX_W,
            )
        };
        let lbl_w: f32 = if wrapped_lbl.get_lines().is_empty() {
            0.0
        } else {
            wrapped_lbl.get_max_line_w() + MERMAID_LABEL_PILL_PAD_X * 2.0
        };
        let lbl_h: f32 = if wrapped_lbl.get_lines().is_empty() {
            0.0
        } else {
            wrapped_lbl.get_total_h() + MERMAID_LABEL_PILL_PAD_Y * 2.0
        };
        let lu: usize = vis_layer[u_idx];
        let lv: usize = vis_layer[v_idx];
        let mut plan: FlowEdgePlan = FlowEdgePlan::default();
        plan.set_edge_idx(edge_idx)
            .set_src_idx(u_idx)
            .set_dst_idx(v_idx)
            .set_label_w(lbl_w)
            .set_label_h(lbl_h);
        if u_idx == v_idx {
            let loop_idx: usize = self_loop_count[u_idx];
            self_loop_count[u_idx] += 1;
            let loop_face: MermaidNodeFace = if horiz {
                MermaidNodeFace::Bottom
            } else {
                MermaidNodeFace::Right
            };
            plan.set_src_face(loop_face)
                .set_dst_face(loop_face)
                .set_bypass_lane(Some(loop_idx));
        } else if lu == lv && pos_in_bucket[u_idx].abs_diff(pos_in_bucket[v_idx]) == 1 {
            let pos_u: usize = pos_in_bucket[u_idx];
            let pos_v: usize = pos_in_bucket[v_idx];
            let (sf, df): (MermaidNodeFace, MermaidNodeFace) = if horiz {
                if pos_u < pos_v {
                    (MermaidNodeFace::Bottom, MermaidNodeFace::Top)
                } else {
                    (MermaidNodeFace::Top, MermaidNodeFace::Bottom)
                }
            } else if pos_u < pos_v {
                (MermaidNodeFace::Right, MermaidNodeFace::Left)
            } else {
                (MermaidNodeFace::Left, MermaidNodeFace::Right)
            };
            let gap_slot: usize = pos_u.min(pos_v);
            let lbl_extent: f32 = if horiz { lbl_h } else { lbl_w };
            let req_gap: f32 = if lbl_extent > 0.0 {
                (lbl_extent + 44.0).max(FLOW_MIN_CROSS_GAP)
            } else {
                FLOW_MIN_CROSS_GAP.max(46.0)
            };
            sibling_edge_gap[lu][gap_slot] = sibling_edge_gap[lu][gap_slot].max(req_gap);
            plan.set_src_face(sf)
                .set_dst_face(df)
                .set_exit_gutter(lu + 1)
                .set_entry_gutter(lu + 1)
                .set_exit_track(0)
                .set_entry_track(0);
        } else if lu == lv {
            let side_face: MermaidNodeFace = if horiz {
                MermaidNodeFace::Right
            } else {
                MermaidNodeFace::Bottom
            };
            let gut: usize = lu + 1;
            let track: usize = gutter_tracks[gut];
            gutter_tracks[gut] += 1;
            let label_extent: f32 = if horiz { lbl_w } else { lbl_h };
            gutter_label_main[gut] = gutter_label_main[gut].max(label_extent);
            plan.set_src_face(side_face)
                .set_dst_face(side_face)
                .set_exit_gutter(gut)
                .set_entry_gutter(gut)
                .set_exit_track(track)
                .set_entry_track(track);
        } else if lv == lu + 1 {
            let (sf, df): (MermaidNodeFace, MermaidNodeFace) = if horiz {
                (MermaidNodeFace::Right, MermaidNodeFace::Left)
            } else {
                (MermaidNodeFace::Bottom, MermaidNodeFace::Top)
            };
            let gut: usize = lu + 1;
            let track: usize = gutter_tracks[gut];
            gutter_tracks[gut] += 1;
            let label_extent: f32 = if horiz { lbl_w } else { lbl_h };
            gutter_label_main[gut] = gutter_label_main[gut].max(label_extent);
            plan.set_src_face(sf)
                .set_dst_face(df)
                .set_exit_gutter(gut)
                .set_entry_gutter(gut)
                .set_exit_track(track)
                .set_entry_track(track);
        } else if lu == lv + 1 {
            let (sf, df): (MermaidNodeFace, MermaidNodeFace) = if horiz {
                (MermaidNodeFace::Left, MermaidNodeFace::Right)
            } else {
                (MermaidNodeFace::Top, MermaidNodeFace::Bottom)
            };
            let gut: usize = lv + 1;
            let track: usize = gutter_tracks[gut];
            gutter_tracks[gut] += 1;
            let label_extent: f32 = if horiz { lbl_w } else { lbl_h };
            gutter_label_main[gut] = gutter_label_main[gut].max(label_extent);
            plan.set_src_face(sf)
                .set_dst_face(df)
                .set_exit_gutter(gut)
                .set_entry_gutter(gut)
                .set_exit_track(track)
                .set_entry_track(track);
        } else {
            let (sf, df): (MermaidNodeFace, MermaidNodeFace) = if horiz {
                (MermaidNodeFace::Right, MermaidNodeFace::Left)
            } else {
                (MermaidNodeFace::Bottom, MermaidNodeFace::Top)
            };
            let ex_gut: usize = lu + 1;
            let en_gut: usize = lv;
            let ex_track: usize = gutter_tracks[ex_gut];
            gutter_tracks[ex_gut] += 1;
            let en_track: usize = gutter_tracks[en_gut];
            gutter_tracks[en_gut] += 1;
            let lane: usize = bypass_count;
            bypass_count += 1;
            plan.set_src_face(sf)
                .set_dst_face(df)
                .set_exit_gutter(ex_gut)
                .set_entry_gutter(en_gut)
                .set_exit_track(ex_track)
                .set_entry_track(en_track)
                .set_bypass_lane(Some(lane));
        }
        face_port_counts[u_idx][plan.get_src_face().ordinal()] += 1;
        face_port_counts[v_idx][plan.get_dst_face().ordinal()] += 1;
        edge_plans.push(plan);
        edge_labels.push(wrapped_lbl);
    }
    for (idx, node) in fc.get_nodes().iter().enumerate() {
        let shape: MermaidNodeShape = node.get_shape();
        if matches!(
            shape,
            MermaidNodeShape::StateStart | MermaidNodeShape::StateEnd
        ) {
            continue;
        }
        let max_h_ports: usize = face_port_counts[idx][0].max(face_port_counts[idx][1]);
        let max_v_ports: usize = face_port_counts[idx][2].max(face_port_counts[idx][3]);
        let span_div: f32 = if shape == MermaidNodeShape::Diamond {
            0.48
        } else {
            0.64
        };
        if max_h_ports >= 2 {
            let req_w: f32 =
                ((max_h_ports - 1) as f32) * MERMAID_PORT_MIN_SPACING / span_div + 24.0;
            node_sizes[idx].0 = node_sizes[idx].0.max(req_w.ceil());
        }
        if max_v_ports >= 2 {
            let req_h: f32 =
                ((max_v_ports - 1) as f32) * MERMAID_PORT_MIN_SPACING / span_div + 24.0;
            node_sizes[idx].1 = node_sizes[idx].1.max(req_h.ceil());
        }
        if self_loop_count[idx] > 0 {
            if horiz {
                node_sizes[idx].0 = node_sizes[idx].0.max(66.0);
            } else {
                node_sizes[idx].1 = node_sizes[idx].1.max(52.0);
            }
        }
        if matches!(
            shape,
            MermaidNodeShape::Circle | MermaidNodeShape::DoubleCircle
        ) {
            let diam: f32 = node_sizes[idx].0.max(node_sizes[idx].1);
            node_sizes[idx] = (diam, diam);
        }
    }
    let mut sg_min_layer: Vec<usize> = vec![usize::MAX; fc.get_subgraphs().len()];
    let mut sg_max_layer: Vec<usize> = vec![0; fc.get_subgraphs().len()];
    let mut sg_has_member: Vec<bool> = vec![false; fc.get_subgraphs().len()];
    for (sg_idx, _) in fc.get_subgraphs().iter().enumerate() {
        for (ni, node) in fc.get_nodes().iter().enumerate() {
            if flowchart_subgraph_contains(fc.get_subgraphs(), node.get_subgraph(), sg_idx) {
                sg_has_member[sg_idx] = true;
                sg_min_layer[sg_idx] = sg_min_layer[sg_idx].min(vis_layer[ni]);
                sg_max_layer[sg_idx] = sg_max_layer[sg_idx].max(vis_layer[ni]);
            }
        }
    }
    let mut gutter_sg_start_pad: Vec<f32> = vec![0.0; layer_count + 1];
    let mut gutter_sg_end_pad: Vec<f32> = vec![0.0; layer_count + 1];
    for (sg_idx, _) in fc.get_subgraphs().iter().enumerate() {
        if !sg_has_member[sg_idx] {
            continue;
        }
        let mut chain_levels: usize = 1;
        for (other_idx, _) in fc.get_subgraphs().iter().enumerate() {
            if other_idx != sg_idx
                && sg_has_member[other_idx]
                && flowchart_subgraph_contains(fc.get_subgraphs(), Some(other_idx), sg_idx)
            {
                let rel_depth: usize = flowchart_subgraph_depth(fc.get_subgraphs(), other_idx)
                    .saturating_sub(flowchart_subgraph_depth(fc.get_subgraphs(), sg_idx))
                    + 1;
                chain_levels = chain_levels.max(rel_depth);
            }
        }
        let levels_f: f32 = chain_levels as f32;
        let (start_pad, end_pad): (f32, f32) = if horiz {
            let side_p: f32 = levels_f * (FLOW_SUBGRAPH_PAD_X + 10.0) + 6.0;
            (side_p, side_p)
        } else {
            (
                levels_f * (FLOW_SUBGRAPH_HEADER_H + 14.0) + 8.0,
                levels_f * (FLOW_SUBGRAPH_PAD_BOT + 8.0) + 8.0,
            )
        };
        let start_g: usize = sg_min_layer[sg_idx];
        let end_g: usize = sg_max_layer[sg_idx] + 1;
        gutter_sg_start_pad[start_g] = gutter_sg_start_pad[start_g].max(start_pad);
        gutter_sg_end_pad[end_g] = gutter_sg_end_pad[end_g].max(end_pad);
    }
    let mut gutter_sizes: Vec<f32> = vec![0.0; layer_count + 1];
    for g_idx in 0..=layer_count {
        let tracks: usize = gutter_tracks[g_idx];
        let is_outer: bool = g_idx == 0 || g_idx == layer_count;
        let min_base: f32 = if is_outer {
            if tracks > 0 { 42.0 } else { 0.0 }
        } else {
            FLOW_BASE_MAIN_GAP
                + if gutter_label_main[g_idx] > 0.0 {
                    FLOW_LABELED_MAIN_EXTRA
                } else {
                    0.0
                }
        };
        let track_need: f32 = if tracks > 0 {
            36.0 + (tracks as f32) * MERMAID_LANE_GAP
        } else {
            0.0
        };
        let label_need: f32 = if gutter_label_main[g_idx] > 0.0 {
            gutter_label_main[g_idx] + 38.0
        } else {
            0.0
        };
        gutter_sizes[g_idx] = min_base.max(track_need).max(label_need)
            + gutter_sg_start_pad[g_idx]
            + gutter_sg_end_pad[g_idx];
    }
    let mut layer_main_dim: Vec<f32> = vec![0.0; layer_count];
    let mut layer_cross_span: Vec<f32> = vec![0.0; layer_count];
    let mut layer_sibling_gaps: Vec<Vec<f32>> = vec![Vec::new(); layer_count];
    for (l_idx, items) in buckets.iter().enumerate() {
        let mut max_main: f32 = 0.0;
        let mut sum_cross: f32 = 0.0;
        let mut gaps: Vec<f32> = Vec::with_capacity(items.len().saturating_sub(1));
        for (pos, &ni) in items.iter().enumerate() {
            let (nw, nh): (f32, f32) = node_sizes[ni];
            let loop_extra: f32 = if self_loop_count[ni] > 0 {
                34.0 + (self_loop_count[ni] as f32) * MERMAID_LANE_GAP
            } else {
                0.0
            };
            if horiz {
                max_main = max_main.max(nw);
                sum_cross += nh;
            } else {
                max_main = max_main.max(nh);
                sum_cross += nw;
            }
            if pos + 1 < items.len() {
                let next_ni: usize = items[pos + 1];
                let sg_a: Option<usize> = fc.get_nodes()[ni].get_subgraph();
                let sg_b: Option<usize> = fc.get_nodes()[next_ni].get_subgraph();
                let sg_extra: f32 = if sg_a != sg_b {
                    if horiz {
                        FLOW_SUBGRAPH_HEADER_H + FLOW_SUBGRAPH_PAD_BOT + 22.0
                    } else {
                        FLOW_SUBGRAPH_CROSS_EXTRA
                    }
                } else {
                    0.0
                };
                let direct_gap: f32 = sibling_edge_gap[l_idx][pos];
                let gap: f32 = (FLOW_MIN_CROSS_GAP + sg_extra)
                    .max(loop_extra + 26.0)
                    .max(direct_gap);
                gaps.push(gap);
                sum_cross += gap;
            } else if loop_extra > 0.0 {
                sum_cross += loop_extra;
            }
        }
        layer_main_dim[l_idx] = max_main;
        layer_cross_span[l_idx] = sum_cross;
        layer_sibling_gaps[l_idx] = gaps;
    }
    let max_cross_span: f32 = layer_cross_span.iter().copied().fold(0.0_f32, f32::max);
    let mut rects: Vec<Rect> = vec![Rect::default(); item_count];
    let mut layer_main_start: Vec<f32> = vec![0.0; layer_count];
    let mut layer_main_end: Vec<f32> = vec![0.0; layer_count];
    let mut gutter_start: Vec<f32> = vec![0.0; layer_count + 1];
    let mut gutter_end: Vec<f32> = vec![0.0; layer_count + 1];
    let mut main_cursor: f32 = 0.0;
    gutter_start[0] = main_cursor;
    main_cursor += gutter_sizes[0];
    gutter_end[0] = main_cursor;
    for l_idx in 0..layer_count {
        layer_main_start[l_idx] = main_cursor;
        let band_main: f32 = layer_main_dim[l_idx];
        let band_cross: f32 = layer_cross_span[l_idx];
        let mut cross_cursor: f32 = (max_cross_span - band_cross) * 0.5;
        let items: &[usize] = &buckets[l_idx];
        let gaps: &[f32] = &layer_sibling_gaps[l_idx];
        for (pos, &ni) in items.iter().enumerate() {
            let (nw, nh): (f32, f32) = node_sizes[ni];
            let rect_bounds: Rect = if horiz {
                let rx: f32 = main_cursor + (band_main - nw) * 0.5;
                let ry: f32 = cross_cursor;
                cross_cursor += nh;
                if pos < gaps.len() {
                    cross_cursor += gaps[pos];
                }
                Rect::new(rx, ry, nw, nh)
            } else {
                let rx: f32 = cross_cursor;
                let ry: f32 = main_cursor + (band_main - nh) * 0.5;
                cross_cursor += nw;
                if pos < gaps.len() {
                    cross_cursor += gaps[pos];
                }
                Rect::new(rx, ry, nw, nh)
            };
            rects[ni] = rect_bounds;
        }
        main_cursor += band_main;
        layer_main_end[l_idx] = main_cursor;
        gutter_start[l_idx + 1] = main_cursor;
        main_cursor += gutter_sizes[l_idx + 1];
        gutter_end[l_idx + 1] = main_cursor;
    }
    align_flowchart_cross_axis(
        fc,
        &buckets,
        &vis_layer,
        &edge_plans,
        &layer_sibling_gaps,
        horiz,
        &mut rects,
    );
    let sg_count: usize = fc.get_subgraphs().len();
    let mut sg_rects: Vec<Option<Rect>> = vec![None; sg_count];
    let mut sg_bottom_up: Vec<(usize, usize)> = (0..sg_count)
        .map(|sg_idx: usize| (flowchart_subgraph_depth(fc.get_subgraphs(), sg_idx), sg_idx))
        .collect();
    sg_bottom_up.sort_by(|lhs: &(usize, usize), rhs: &(usize, usize)| {
        rhs.0.cmp(&lhs.0).then_with(|| lhs.1.cmp(&rhs.1))
    });
    for &(_, sg_idx) in sg_bottom_up.iter() {
        let mut min_x: f32 = f32::INFINITY;
        let mut min_y: f32 = f32::INFINITY;
        let mut max_x: f32 = f32::NEG_INFINITY;
        let mut max_y: f32 = f32::NEG_INFINITY;
        for (ni, node) in fc.get_nodes().iter().enumerate() {
            if flowchart_subgraph_contains(fc.get_subgraphs(), node.get_subgraph(), sg_idx) {
                let nr: Rect = rects[ni];
                min_x = min_x.min(nr.get_x());
                min_y = min_y.min(nr.get_y());
                max_x = max_x.max(nr.right());
                max_y = max_y.max(nr.bottom());
            }
        }
        for (child_idx, child_sg) in fc.get_subgraphs().iter().enumerate() {
            if child_sg.get_parent() == Some(sg_idx)
                && let Some(cr) = sg_rects[child_idx]
            {
                min_x = min_x.min(cr.get_x());
                min_y = min_y.min(cr.get_y());
                max_x = max_x.max(cr.right());
                max_y = max_y.max(cr.bottom());
            }
        }
        if min_x.is_finite() {
            let pad_x: f32 = FLOW_SUBGRAPH_PAD_X;
            let pad_bot: f32 = FLOW_SUBGRAPH_PAD_BOT;
            let base_w: f32 = (max_x - min_x) + pad_x * 2.0;
            let title_wrap: MermaidWrappedText = mermaid_wrap_text(
                fc.get_subgraphs()[sg_idx].get_title(),
                FLOW_SUBGRAPH_TITLE_FONT,
                FontWeight::Bold,
                (base_w - 20.0).max(96.0),
            );
            let hdr_h: f32 = (title_wrap.get_total_h() + 10.0).max(FLOW_SUBGRAPH_HEADER_H);
            let pad_top: f32 = hdr_h + 10.0;
            let raw_w: f32 = base_w.max(title_wrap.get_max_line_w() + 24.0);
            let raw_h: f32 = (max_y - min_y) + pad_top + pad_bot;
            let cx: f32 = (min_x + max_x) * 0.5;
            sg_rects[sg_idx] = Some(Rect::new(cx - raw_w * 0.5, min_y - pad_top, raw_w, raw_h));
        }
    }
    let mut graph_max_cross: f32 = 0.0;
    for nr in rects.iter() {
        graph_max_cross = graph_max_cross.max(if horiz { nr.bottom() } else { nr.right() });
    }
    for sr in sg_rects.iter().flatten() {
        graph_max_cross = graph_max_cross.max(if horiz { sr.bottom() } else { sr.right() });
    }
    let mut port_slots: Vec<MermaidPortSlot> = Vec::with_capacity(edge_plans.len() * 2);
    let mut port_owners: Vec<(usize, MermaidNodeFace)> = Vec::with_capacity(edge_plans.len() * 2);
    for (p_idx, plan) in edge_plans.iter().enumerate() {
        let ra: Rect = rects[plan.get_src_idx()];
        let rb: Rect = rects[plan.get_dst_idx()];
        let ra_cx: f32 = ra.get_x() + ra.get_width() * 0.5;
        let ra_cy: f32 = ra.get_y() + ra.get_height() * 0.5;
        let rb_cx: f32 = rb.get_x() + rb.get_width() * 0.5;
        let rb_cy: f32 = rb.get_y() + rb.get_height() * 0.5;
        let (src_key, dst_key): (f32, f32) = if plan.get_src_idx() == plan.get_dst_idx() {
            (-1.0, 1.0)
        } else {
            let sk: f32 = if plan.get_src_face().is_horizontal() {
                rb_cx
            } else {
                rb_cy
            };
            let dk: f32 = if plan.get_dst_face().is_horizontal() {
                ra_cx
            } else {
                ra_cy
            };
            (sk, dk)
        };
        let mut src_slot: MermaidPortSlot = MermaidPortSlot::default();
        src_slot
            .set_edge_idx(p_idx)
            .set_is_source(true)
            .set_face(plan.get_src_face())
            .set_sort_key(src_key);
        port_slots.push(src_slot);
        port_owners.push((plan.get_src_idx(), plan.get_src_face()));
        let mut dst_slot: MermaidPortSlot = MermaidPortSlot::default();
        dst_slot
            .set_edge_idx(p_idx)
            .set_is_source(false)
            .set_face(plan.get_dst_face())
            .set_sort_key(dst_key);
        port_slots.push(dst_slot);
        port_owners.push((plan.get_dst_idx(), plan.get_dst_face()));
    }
    mermaid_assign_face_port_fractions(item_count, &mut port_slots, &port_owners);
    let mut edge_routes: Vec<MermaidRoutedEdge> = Vec::with_capacity(edge_plans.len());
    let mut fallback_bypass: f32 =
        graph_max_cross + 26.0 + (bypass_count as f32) * MERMAID_LANE_GAP;
    for (p_idx, plan) in edge_plans.iter().enumerate() {
        let src_frac: f32 = port_slots[p_idx * 2].get_fraction();
        let dst_frac: f32 = port_slots[p_idx * 2 + 1].get_fraction();
        let is_self: bool = plan.get_src_idx() == plan.get_dst_idx();
        let use_bypass: bool = !is_self && plan.get_bypass_lane().is_some();
        let bypass_coord: f32 = if is_self {
            let loop_idx: usize = plan.get_bypass_lane().unwrap_or(0);
            let nr: Rect = rects[plan.get_src_idx()];
            let base: f32 = if horiz { nr.bottom() } else { nr.right() };
            base + 28.0 + (loop_idx as f32) * MERMAID_LANE_GAP
        } else if let Some(lane_idx) = plan.get_bypass_lane() {
            graph_max_cross + 24.0 + (lane_idx as f32) * MERMAID_LANE_GAP
        } else {
            fallback_bypass
        };
        let exit_ch: f32 = flow_gutter_track_coord(
            &gutter_start,
            &gutter_end,
            &gutter_sg_end_pad,
            &gutter_sg_start_pad,
            &gutter_tracks,
            plan.get_exit_gutter(),
            plan.get_exit_track(),
        );
        let entry_ch: f32 = flow_gutter_track_coord(
            &gutter_start,
            &gutter_end,
            &gutter_sg_end_pad,
            &gutter_sg_start_pad,
            &gutter_tracks,
            plan.get_entry_gutter(),
            plan.get_entry_track(),
        );
        let is_direct_sibling: bool = !is_self
            && vis_layer[plan.get_src_idx()] == vis_layer[plan.get_dst_idx()]
            && pos_in_bucket[plan.get_src_idx()].abs_diff(pos_in_bucket[plan.get_dst_idx()]) == 1;
        let channel_coord: f32 = if is_direct_sibling {
            let ra: Rect = rects[plan.get_src_idx()];
            let rb: Rect = rects[plan.get_dst_idx()];
            if horiz {
                if pos_in_bucket[plan.get_src_idx()] < pos_in_bucket[plan.get_dst_idx()] {
                    (ra.bottom() + rb.get_y()) * 0.5
                } else {
                    (rb.bottom() + ra.get_y()) * 0.5
                }
            } else if pos_in_bucket[plan.get_src_idx()] < pos_in_bucket[plan.get_dst_idx()] {
                (ra.right() + rb.get_x()) * 0.5
            } else {
                (rb.right() + ra.get_x()) * 0.5
            }
        } else {
            exit_ch
        };
        let mut req: MermaidRouteRequest = MermaidRouteRequest::default();
        req.set_src_idx(plan.get_src_idx())
            .set_dst_idx(plan.get_dst_idx())
            .set_src_shape(fc.get_nodes()[plan.get_src_idx()].get_shape())
            .set_dst_shape(fc.get_nodes()[plan.get_dst_idx()].get_shape())
            .set_src_face(plan.get_src_face())
            .set_dst_face(plan.get_dst_face())
            .set_src_frac(src_frac)
            .set_dst_frac(dst_frac)
            .set_channel_coord(channel_coord)
            .set_exit_channel(exit_ch)
            .set_entry_channel(entry_ch)
            .set_bypass_coord(bypass_coord)
            .set_horiz(horiz)
            .set_use_bypass(use_bypass);
        let (route, used_fallback): (MermaidRoutedEdge, bool) =
            mermaid_route_orthogonal_edge(req, &rects, fallback_bypass);
        if used_fallback {
            fallback_bypass += MERMAID_LANE_GAP;
        }
        edge_routes.push(route);
    }
    let mut result: FlowchartLayoutPlan = FlowchartLayoutPlan::default();
    result
        .set_node_rects(rects)
        .set_node_labels(node_labels)
        .set_subgraph_rects(sg_rects)
        .set_edge_plans(edge_plans)
        .set_edge_labels(edge_labels)
        .set_edge_routes(edge_routes);
    result
}

/// Draws a single flowchart or state node shape with shape-inscribed wrapped typography and custom style overrides.
///
/// # Arguments
///
/// - `&mut DisplayList` - Active local draw command buffer.
/// - `&MermaidFlowNode` - Parsed node definition.
/// - `Rect` - Resolved outer bounding rectangle.
/// - `&MermaidWrappedText` - Pre-wrapped label lines.
/// - `ThemePalette` - Active theme palette.
/// - `CodeThemePalette` - Active Eva code palette.
fn draw_flowchart_node_shaped(
    display_list: &mut DisplayList,
    node: &MermaidFlowNode,
    rect_bounds: Rect,
    wrapped: &MermaidWrappedText,
    palette: ThemePalette,
    eva: CodeThemePalette,
) {
    let custom_fill: Option<Color> = node.try_get_fill().as_deref().and_then(parse_mermaid_color);
    let custom_stroke: Option<Color> = node
        .try_get_stroke()
        .as_deref()
        .and_then(parse_mermaid_color);
    let custom_fg: Option<Color> = node
        .try_get_text_color()
        .as_deref()
        .and_then(parse_mermaid_color);
    let fill: Color = custom_fill.unwrap_or_else(|| palette.get_card());
    let fg: Color = custom_fg.unwrap_or_else(|| palette.get_foreground());
    let default_stroke: Color = eva.get_keyword();
    let cx: f32 = rect_bounds.get_x() + rect_bounds.get_width() * 0.5;
    let cy: f32 = rect_bounds.get_y() + rect_bounds.get_height() * 0.5;
    let font_size: f32 = mermaid_node_font_size(node.get_shape());
    let weight: FontWeight = if node.get_shape() == MermaidNodeShape::Note {
        FontWeight::Medium
    } else {
        FontWeight::SemiBold
    };
    match node.get_shape() {
        MermaidNodeShape::StateStart => {
            display_list.push(DrawCommand::Circle {
                center: Point::new(cx, cy),
                radius: 9.5,
                color: custom_stroke.unwrap_or(default_stroke),
            });
        }
        MermaidNodeShape::StateEnd => {
            let color_value: Color = custom_stroke.unwrap_or(default_stroke);
            display_list.push(DrawCommand::Circle {
                center: Point::new(cx, cy),
                radius: 11.5,
                color: color_value,
            });
            display_list.push(DrawCommand::Circle {
                center: Point::new(cx, cy),
                radius: 7.8,
                color: eva.get_background(),
            });
            display_list.push(DrawCommand::Circle {
                center: Point::new(cx, cy),
                radius: 4.8,
                color: color_value,
            });
        }
        MermaidNodeShape::ForkJoin => {
            display_list.push(DrawCommand::FillRoundedRect {
                rect: rect_bounds,
                color: custom_fill.unwrap_or_else(|| palette.get_foreground()),
                radius: CornerRadius::all(3.0),
                border: Border::default(),
            });
        }
        MermaidNodeShape::Note => {
            let note_stroke: Color = custom_stroke.unwrap_or_else(|| palette.get_warning());
            let note_fill: Color =
                custom_fill.unwrap_or_else(|| palette.get_warning().with_alpha(34));
            display_list.push(DrawCommand::FillRoundedRect {
                rect: rect_bounds,
                color: note_fill,
                radius: CornerRadius::all(6.0),
                border: Border::new(1.3, note_stroke),
            });
            draw_mermaid_wrapped_text(
                display_list,
                rect_bounds,
                wrapped,
                font_size,
                weight,
                fg,
                TextAlign::Center,
            );
        }
        MermaidNodeShape::Circle => {
            let rad: f32 = rect_bounds.get_width().min(rect_bounds.get_height()) * 0.5;
            let stroke_col: Color = custom_stroke.unwrap_or_else(|| eva.get_operator());
            display_list.push(DrawCommand::Circle {
                center: Point::new(cx, cy),
                radius: rad,
                color: stroke_col,
            });
            display_list.push(DrawCommand::Circle {
                center: Point::new(cx, cy),
                radius: (rad - 1.8).max(2.0),
                color: fill,
            });
            draw_mermaid_wrapped_text(
                display_list,
                rect_bounds,
                wrapped,
                font_size,
                weight,
                fg,
                TextAlign::Center,
            );
        }
        MermaidNodeShape::DoubleCircle => {
            let rad: f32 = rect_bounds.get_width().min(rect_bounds.get_height()) * 0.5;
            let stroke_col: Color = custom_stroke.unwrap_or_else(|| eva.get_operator());
            display_list.push(DrawCommand::Circle {
                center: Point::new(cx, cy),
                radius: rad,
                color: stroke_col,
            });
            display_list.push(DrawCommand::Circle {
                center: Point::new(cx, cy),
                radius: (rad - 1.8).max(2.0),
                color: eva.get_background(),
            });
            display_list.push(DrawCommand::Circle {
                center: Point::new(cx, cy),
                radius: (rad - 4.6).max(2.0),
                color: stroke_col,
            });
            display_list.push(DrawCommand::Circle {
                center: Point::new(cx, cy),
                radius: (rad - 6.4).max(2.0),
                color: fill,
            });
            draw_mermaid_wrapped_text(
                display_list,
                rect_bounds,
                wrapped,
                font_size,
                weight,
                fg,
                TextAlign::Center,
            );
        }
        MermaidNodeShape::Diamond
        | MermaidNodeShape::Hexagon
        | MermaidNodeShape::Parallelogram
        | MermaidNodeShape::ParallelogramAlt
        | MermaidNodeShape::Trapezoid
        | MermaidNodeShape::TrapezoidAlt
        | MermaidNodeShape::Asymmetric => {
            let poly: Vec<Point> = mermaid_shape_polygon(rect_bounds, node.get_shape());
            let stroke_col: Color = custom_stroke.unwrap_or_else(|| match node.get_shape() {
                MermaidNodeShape::Diamond | MermaidNodeShape::Hexagon => eva.get_control(),
                MermaidNodeShape::Parallelogram | MermaidNodeShape::ParallelogramAlt => {
                    eva.get_function()
                }
                MermaidNodeShape::Asymmetric => eva.get_property(),
                _ => eva.get_operator(),
            });
            mermaid_draw_polygon(display_list, &poly, fill, stroke_col, 1.7);
            let text_box: Rect = if node.get_shape() == MermaidNodeShape::Asymmetric {
                let notch: f32 = (rect_bounds.get_height() * 0.32).clamp(13.0, 20.0);
                Rect::new(
                    rect_bounds.get_x(),
                    rect_bounds.get_y(),
                    (rect_bounds.get_width() - notch).max(16.0),
                    rect_bounds.get_height(),
                )
            } else {
                rect_bounds
            };
            draw_mermaid_wrapped_text(
                display_list,
                text_box,
                wrapped,
                font_size,
                weight,
                fg,
                TextAlign::Center,
            );
        }
        MermaidNodeShape::Subroutine => {
            let stroke_col: Color = custom_stroke.unwrap_or_else(|| eva.get_link());
            display_list.push(DrawCommand::FillRoundedRect {
                rect: rect_bounds,
                color: fill,
                radius: CornerRadius::all(4.0),
                border: Border::new(1.6, stroke_col),
            });
            let border_inset: f32 = 1.6;
            let stripe: f32 = MERMAID_SUBROUTINE_STRIPE_X;
            display_list.push(DrawCommand::Line {
                from: Point::new(
                    rect_bounds.get_x() + stripe,
                    rect_bounds.get_y() + border_inset,
                ),
                to: Point::new(
                    rect_bounds.get_x() + stripe,
                    rect_bounds.bottom() - border_inset,
                ),
                color: stroke_col,
                width: 1.4,
            });
            display_list.push(DrawCommand::Line {
                from: Point::new(
                    rect_bounds.right() - stripe,
                    rect_bounds.get_y() + border_inset,
                ),
                to: Point::new(
                    rect_bounds.right() - stripe,
                    rect_bounds.bottom() - border_inset,
                ),
                color: stroke_col,
                width: 1.4,
            });
            let inner: Rect = Rect::new(
                rect_bounds.get_x() + stripe + 2.0,
                rect_bounds.get_y(),
                (rect_bounds.get_width() - (stripe + 2.0) * 2.0).max(16.0),
                rect_bounds.get_height(),
            );
            draw_mermaid_wrapped_text(
                display_list,
                inner,
                wrapped,
                font_size,
                weight,
                fg,
                TextAlign::Center,
            );
        }
        MermaidNodeShape::Cylinder => {
            let stroke_col: Color = custom_stroke.unwrap_or_else(|| eva.get_diff_add());
            let cap_h: f32 = MERMAID_CYLINDER_CAP_H;
            display_list.push(DrawCommand::FillRoundedRect {
                rect: rect_bounds,
                color: fill,
                radius: CornerRadius::all(cap_h),
                border: Border::new(1.6, stroke_col),
            });
            display_list.push(DrawCommand::FillRoundedRect {
                rect: Rect::new(
                    rect_bounds.get_x(),
                    rect_bounds.get_y(),
                    rect_bounds.get_width(),
                    cap_h * 1.4,
                ),
                color: eva.get_header_bg(),
                radius: CornerRadius::all(cap_h),
                border: Border::new(1.4, stroke_col),
            });
            let text_band: Rect = Rect::new(
                rect_bounds.get_x() + 6.0,
                rect_bounds.get_y() + cap_h * 1.55,
                (rect_bounds.get_width() - 12.0).max(16.0),
                (rect_bounds.get_height() - cap_h * 2.15).max(16.0),
            );
            draw_mermaid_wrapped_text(
                display_list,
                text_band,
                wrapped,
                font_size,
                weight,
                fg,
                TextAlign::Center,
            );
        }
        MermaidNodeShape::Stadium => {
            display_list.push(DrawCommand::FillRoundedRect {
                rect: rect_bounds,
                color: fill,
                radius: CornerRadius::all(RADIUS_PILL),
                border: Border::new(1.6, custom_stroke.unwrap_or_else(|| eva.get_diff_add())),
            });
            draw_mermaid_wrapped_text(
                display_list,
                rect_bounds,
                wrapped,
                font_size,
                weight,
                fg,
                TextAlign::Center,
            );
        }
        MermaidNodeShape::Rounded => {
            display_list.push(DrawCommand::FillRoundedRect {
                rect: rect_bounds,
                color: fill,
                radius: CornerRadius::all(12.0),
                border: Border::new(1.6, custom_stroke.unwrap_or(default_stroke)),
            });
            draw_mermaid_wrapped_text(
                display_list,
                rect_bounds,
                wrapped,
                font_size,
                weight,
                fg,
                TextAlign::Center,
            );
        }
        MermaidNodeShape::Box => {
            display_list.push(DrawCommand::FillRoundedRect {
                rect: rect_bounds,
                color: fill,
                radius: CornerRadius::all(6.0),
                border: Border::new(1.6, custom_stroke.unwrap_or_else(|| eva.get_link())),
            });
            draw_mermaid_wrapped_text(
                display_list,
                rect_bounds,
                wrapped,
                font_size,
                weight,
                fg,
                TextAlign::Center,
            );
        }
        MermaidNodeShape::Custom {
            corner_radius_px,
            double_border,
        } => {
            let stroke_col: Color = custom_stroke.unwrap_or(default_stroke);
            let rad: f32 = corner_radius_px as f32;
            display_list.push(DrawCommand::FillRoundedRect {
                rect: rect_bounds,
                color: fill,
                radius: CornerRadius::all(rad),
                border: Border::new(1.6, stroke_col),
            });
            if double_border && rect_bounds.get_width() > 12.0 && rect_bounds.get_height() > 12.0 {
                display_list.push(DrawCommand::FillRoundedRect {
                    rect: Rect::new(
                        rect_bounds.get_x() + 4.0,
                        rect_bounds.get_y() + 4.0,
                        rect_bounds.get_width() - 8.0,
                        rect_bounds.get_height() - 8.0,
                    ),
                    color: COLOR_TRANSPARENT,
                    radius: CornerRadius::all((rad - 2.0).max(0.0)),
                    border: Border::new(1.2, stroke_col),
                });
            }
            draw_mermaid_wrapped_text(
                display_list,
                rect_bounds,
                wrapped,
                font_size,
                weight,
                fg,
                TextAlign::Center,
            );
        }
    }
}

/// Builds local-space zero-overlap vector draw commands for a Mermaid flowchart or state diagram.
///
/// # Arguments
///
/// - `&MermaidFlowchart` - Parsed flowchart or state graph.
/// - `ThemeTokens` - Active theme tokens.
/// - `CodeThemePalette` - Resolved Eva palette.
///
/// # Returns
///
/// - `Vec<DrawCommand>` - Emitted local-space draw commands ready for exact union-bounds normalization.
#[must_use]
pub(crate) fn build_flowchart_commands(
    fc: &MermaidFlowchart,
    tokens: ThemeTokens,
    eva: CodeThemePalette,
) -> Vec<DrawCommand> {
    let palette: ThemePalette = tokens.get_palette();
    let plan: FlowchartLayoutPlan = compute_flowchart_layout_plan(fc);
    let mut local_dl: DisplayList = DisplayList::default();
    if plan.get_node_rects().is_empty() {
        return Vec::new();
    }
    let mut occupied: MermaidOccupiedRects = MermaidOccupiedRects::default();
    for &nr in plan.get_node_rects().iter() {
        occupied.register_node(nr);
    }
    let mut sg_top_down: Vec<(usize, usize)> = (0..fc.get_subgraphs().len())
        .map(|sg_idx: usize| (flowchart_subgraph_depth(fc.get_subgraphs(), sg_idx), sg_idx))
        .collect();
    sg_top_down.sort_by_key(|&(depth, sg_idx): &(usize, usize)| (depth, sg_idx));
    let mut sg_title_draws: Vec<(Rect, Rect, MermaidWrappedText, Color)> = Vec::new();
    for (depth, sg_idx) in sg_top_down.into_iter() {
        if let Some(box_r) = plan
            .get_subgraph_rects()
            .get(sg_idx)
            .and_then(|opt: &Option<Rect>| *opt)
        {
            let sg: &MermaidSubgraph = &fc.get_subgraphs()[sg_idx];
            let tint_col: Color =
                Color::hex(MERMAID_PIE_PALETTE[sg_idx % MERMAID_PIE_PALETTE.len()]);
            local_dl.push(DrawCommand::FillRoundedRect {
                rect: box_r,
                color: eva
                    .get_header_bg()
                    .with_alpha(if depth == 0 { 150 } else { 195 }),
                radius: CornerRadius::all(10.0),
                border: Border::new(1.3, tint_col.with_alpha(150)),
            });
            let title_wrap: MermaidWrappedText = mermaid_wrap_text(
                sg.get_title(),
                FLOW_SUBGRAPH_TITLE_FONT,
                FontWeight::Bold,
                (box_r.get_width() - 20.0).max(96.0),
            );
            let hdr_h: f32 = title_wrap.get_total_h().max(18.0);
            let hdr_rect: Rect = Rect::new(
                box_r.get_x() + 10.0,
                box_r.get_y() + 5.0,
                title_wrap.get_max_line_w().min(box_r.get_width() - 20.0),
                hdr_h,
            );
            let text_box: Rect = Rect::new(
                box_r.get_x() + 10.0,
                box_r.get_y() + 5.0,
                (box_r.get_width() - 20.0).max(20.0),
                hdr_h,
            );
            if hdr_rect.get_width() > 0.0 {
                occupied.register_node(hdr_rect);
                sg_title_draws.push((hdr_rect, text_box, title_wrap, tint_col));
            }
        }
    }
    let edge_col: Color = eva.get_function();
    for (p_idx, edge_plan) in plan.get_edge_plans().iter().enumerate() {
        let edge: &MermaidFlowEdge = &fc.get_edges()[edge_plan.get_edge_idx()];
        let route: &MermaidRoutedEdge = &plan.get_edge_routes()[p_idx];
        mermaid_draw_styled_polyline(
            &mut local_dl,
            p_idx,
            route,
            edge.get_style(),
            edge_col,
            &mut occupied,
        );
    }
    for (idx, node) in fc.get_nodes().iter().enumerate() {
        draw_flowchart_node_shaped(
            &mut local_dl,
            node,
            plan.get_node_rects()[idx],
            &plan.get_node_labels()[idx],
            palette,
            eva,
        );
    }
    for (hdr_rect, text_box, title_wrap, tint_col) in sg_title_draws.into_iter() {
        local_dl.push(DrawCommand::FillRoundedRect {
            rect: Rect::new(
                hdr_rect.get_x() - 4.0,
                hdr_rect.get_y() - 1.0,
                hdr_rect.get_width() + 8.0,
                hdr_rect.get_height() + 2.0,
            ),
            color: eva.get_header_bg(),
            radius: CornerRadius::all(4.0),
            border: Border::default(),
        });
        draw_mermaid_wrapped_text(
            &mut local_dl,
            text_box,
            &title_wrap,
            FLOW_SUBGRAPH_TITLE_FONT,
            FontWeight::Bold,
            tint_col,
            TextAlign::Left,
        );
    }
    for (p_idx, edge_plan) in plan.get_edge_plans().iter().enumerate() {
        let wrapped: &MermaidWrappedText = &plan.get_edge_labels()[p_idx];
        if wrapped.get_lines().is_empty() {
            continue;
        }
        let route: &MermaidRoutedEdge = &plan.get_edge_routes()[p_idx];
        let pill_w: f32 = edge_plan.get_label_w().max(30.0);
        let pill_h: f32 = edge_plan.get_label_h().max(20.0);
        let pill_rect: Rect =
            occupied.place_label_along_path(p_idx, pill_w, pill_h, route.get_points(), None);
        local_dl.push(DrawCommand::FillRoundedRect {
            rect: pill_rect,
            color: eva.get_header_bg(),
            radius: CornerRadius::all(5.0),
            border: Border::new(1.0, eva.get_border()),
        });
        draw_mermaid_wrapped_text(
            &mut local_dl,
            pill_rect,
            wrapped,
            FLOW_EDGE_LABEL_FONT,
            FontWeight::SemiBold,
            eva.get_foreground(),
            TextAlign::Center,
        );
    }
    take(local_dl.get_mut_commands())
}
