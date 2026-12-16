use super::*;

/// Returns the most recent measured GPU compute pass execution duration in nanoseconds.
///
/// # Returns
///
/// - `u64` - Last GPU compute pass duration in nanoseconds (`0` before first hardware compute completion).
#[must_use]
pub(crate) fn last_gpu_compute_ns() -> u64 {
    LAST_GPU_COMPUTE_NS.load(Ordering::Acquire)
}

/// Returns the most recent measured GPU render pass execution duration in nanoseconds.
///
/// # Returns
///
/// - `u64` - Last GPU render pass duration in nanoseconds (`0` before first hardware render completion).
#[must_use]
pub(crate) fn last_gpu_render_ns() -> u64 {
    LAST_GPU_RENDER_NS.load(Ordering::Acquire)
}

/// Returns the highest monotonically completed GPU submission fence observed by hardware completion callbacks.
///
/// # Returns
///
/// - `u64` - Completed GPU fence identifier.
#[must_use]
pub(crate) fn completed_gpu_fence() -> u64 {
    COMPLETED_GPU_FENCE.load(Ordering::Acquire)
}

/// Returns the highest monotonically submitted GPU fence identifier.
///
/// # Returns
///
/// - `u64` - Submitted GPU fence identifier.
#[must_use]
pub(crate) fn submitted_gpu_fence() -> u64 {
    SUBMITTED_GPU_FENCE.load(Ordering::Acquire)
}

/// Packs layout mode, justification, alignment, and boolean flags into `GpuLayoutNodeInput::flags_kind`.
///
/// # Arguments
///
/// - `GpuLayoutMode` - Container or leaf layout solver mode.
/// - `GpuJustifyMode` - Main-axis justification mode.
/// - `GpuAlignMode` - Cross-axis alignment mode.
/// - `bool` - Whether the node is visible.
/// - `bool` - Whether the node emits a visual `GpuPrimitiveInstance`.
/// - `bool` - Whether the node is dirty for layout computation.
///
/// # Returns
///
/// - `u32` - Packed 32-bit `flags_kind` bitfield.
#[must_use]
pub(crate) const fn pack_gpu_layout_flags(
    mode: GpuLayoutMode,
    justify: GpuJustifyMode,
    align: GpuAlignMode,
    visible: bool,
    emit_visual: bool,
    dirty: bool,
) -> u32 {
    let mut packed: u32 = (mode as u32) & GPU_LAYOUT_MODE_MASK;
    packed |= ((justify as u32) & 0x7) << GPU_LAYOUT_JUSTIFY_SHIFT;
    packed |= ((align as u32) & 0x7) << GPU_LAYOUT_ALIGN_SHIFT;
    if dirty {
        packed |= GPU_LAYOUT_FLAG_DIRTY;
    }
    if visible {
        packed |= GPU_LAYOUT_FLAG_VISIBLE;
    }
    if emit_visual {
        packed |= GPU_LAYOUT_FLAG_EMIT_VISUAL;
    }
    packed
}

/// Executes the bit-exact CPU reference implementation of all 4 GPU compute layout kernels for headless CI and GPU-vs-CPU parity verification.
///
/// # Arguments
///
/// - `&GpuComputeSceneInput` - Flat BFS compute scene inputs, visual styles, and level offsets.
///
/// # Returns
///
/// - `GpuComputeDispatchResult` - Resolved rects, compacted visible primitives, indirect args, and hit-test result.
#[must_use]
pub(crate) fn execute_cpu_reference_compute(
    scene: &GpuComputeSceneInput,
) -> GpuComputeDispatchResult {
    #[cfg(not(target_arch = "wasm32"))]
    let started: Instant = Instant::now();
    let nodes: &[GpuLayoutNodeInput] = scene.get_nodes().as_slice();
    let visuals: &[GpuVisualStyleInput] = scene.get_visuals().as_slice();
    let level_offsets: &[u32] = scene.get_level_offsets().as_slice();
    let node_count: usize = nodes.len();
    let mut outputs: Vec<GpuLayoutNodeOutput> = vec![GpuLayoutNodeOutput::default(); node_count];
    let depth_count: usize = level_offsets.len().saturating_sub(1);
    for rev_level in 0..depth_count {
        let level_idx: usize = depth_count - 1 - rev_level;
        let start_idx: usize = (level_offsets[level_idx] as usize).min(node_count);
        let end_idx: usize = (level_offsets[level_idx + 1] as usize).min(node_count);
        for node_idx in start_idx..end_idx {
            cpu_ref_measure_node(nodes, &mut outputs, node_idx);
        }
    }
    let root_boundary: [f32; 4] = scene.get_root_boundary_rect();
    let viewport: [f32; 2] = scene.get_viewport_size();
    let dt_secs: f32 = scene.get_dt_secs();
    for level_idx in 0..depth_count {
        let start_idx: usize = (level_offsets[level_idx] as usize).min(node_count);
        let end_idx: usize = (level_offsets[level_idx + 1] as usize).min(node_count);
        for parent_idx in start_idx..end_idx {
            cpu_ref_solve_parent(
                nodes,
                &mut outputs,
                parent_idx,
                viewport,
                root_boundary,
                dt_secs,
            );
        }
    }
    let mut primitives: Vec<GpuPrimitiveInstance> = Vec::new();
    for node_idx in 0..node_count {
        if let Some(prim) = cpu_ref_cull_and_emit_node(nodes, &outputs, visuals, node_idx, viewport)
        {
            primitives.push(prim);
        }
    }
    let indirect_args: GpuDrawIndirectArgs = GpuDrawIndirectArgs {
        vertex_count: GPU_INDIRECT_QUAD_VERTEX_COUNT,
        instance_count: primitives.len() as u32,
        vertex_start: 0,
        base_instance: 0,
    };
    let hit_node_bfs: u32 = if let Some(pick_pt) = scene.pick_point_value() {
        cpu_ref_hit_test(nodes, &outputs, visuals, viewport, pick_pt)
    } else {
        GPU_HIT_TEST_MISS
    };
    #[cfg(not(target_arch = "wasm32"))]
    let elapsed_ns: u64 = started.elapsed().as_nanos() as u64;
    #[cfg(target_arch = "wasm32")]
    let elapsed_ns: u64 = 0;
    GpuComputeDispatchResult {
        backend_kind: GpuComputeBackendKind::CpuReferenceParity,
        outputs,
        primitives,
        indirect_args,
        hit_node_bfs,
        gpu_compute_ns: elapsed_ns,
        gpu_render_ns: 0,
        draw_calls: usize::from(indirect_args.get_instance_count() > 0),
        offscreen_non_zero_pixels: 0,
        upload_bytes: 0,
    }
}

/// Evaluates bottom-up intrinsic measurement for a single BFS node matching `euv_layout_measure_bottom_up`.
///
/// # Arguments
///
/// - `&[GpuLayoutNodeInput]` - Flat node input slice.
/// - `&mut [GpuLayoutNodeOutput]` - Flat node output slice.
/// - `usize` - Target BFS node index.
fn cpu_ref_measure_node(
    nodes: &[GpuLayoutNodeInput],
    outputs: &mut [GpuLayoutNodeOutput],
    node_idx: usize,
) {
    let node: GpuLayoutNodeInput = nodes[node_idx];
    let mode: u32 = node.get_flags_kind() & GPU_LAYOUT_MODE_MASK;
    let pref_min: [f32; 4] = node.get_pref_min_size();
    let pad_gap: [f32; 4] = node.get_pad_gap_flex();
    let extra: [f32; 4] = node.get_extra_or_intrinsic();
    let pref_w: f32 = pref_min[0];
    let pref_h: f32 = pref_min[1];
    let min_w: f32 = pref_min[2];
    let min_h: f32 = pref_min[3];
    let pad_h: f32 = pad_gap[0];
    let pad_v: f32 = pad_gap[1];
    let gap_main: f32 = pad_gap[2];
    let col_gap: f32 = pad_gap[3];
    let count: usize = node.get_child_count() as usize;
    let first: usize = node.get_first_child() as usize;
    let mut sum_w: f32 = 0.0;
    let mut sum_h: f32 = 0.0;
    let mut max_w: f32 = 0.0;
    let mut max_h: f32 = 0.0;
    for child_offset in 0..count {
        let child_idx: usize = first + child_offset;
        if child_idx < nodes.len() {
            let child_meas: [f32; 4] = outputs[child_idx].get_content_rect();
            sum_w += child_meas[2];
            sum_h += child_meas[3];
            max_w = max_w.max(child_meas[2]);
            max_h = max_h.max(child_meas[3]);
        }
    }
    let (mut measured_w, mut measured_h): (f32, f32) = if count == 0 {
        (
            if pref_w > 0.0 { pref_w } else { extra[2] },
            if pref_h > 0.0 { pref_h } else { extra[3] },
        )
    } else if mode == GpuLayoutMode::Grid as u32 {
        let cols: usize = (extra[0].max(1.0).round() as usize).max(1);
        let rows: usize = count.div_ceil(cols);
        let grid_w: f32 =
            (cols as f32) * max_w + (cols.saturating_sub(1) as f32) * col_gap + pad_h * 2.0;
        let grid_h: f32 =
            (rows as f32) * max_h + (rows.saturating_sub(1) as f32) * gap_main + pad_v * 2.0;
        (
            if pref_w > 0.0 { pref_w } else { grid_w },
            if pref_h > 0.0 { pref_h } else { grid_h },
        )
    } else if mode == GpuLayoutMode::FlexRow as u32 {
        let gaps: f32 = (count.saturating_sub(1) as f32) * gap_main;
        (
            if pref_w > 0.0 {
                pref_w
            } else {
                sum_w + gaps + pad_h * 2.0
            },
            if pref_h > 0.0 {
                pref_h
            } else {
                max_h + pad_v * 2.0
            },
        )
    } else if mode == GpuLayoutMode::FlexColumn as u32 || mode == GpuLayoutMode::Block as u32 {
        let gaps: f32 = (count.saturating_sub(1) as f32) * gap_main;
        (
            if pref_w > 0.0 {
                pref_w
            } else {
                max_w + pad_h * 2.0
            },
            if pref_h > 0.0 {
                pref_h
            } else {
                sum_h + gaps + pad_v * 2.0
            },
        )
    } else {
        (
            if pref_w > 0.0 { pref_w } else { max_w },
            if pref_h > 0.0 { pref_h } else { max_h },
        )
    };
    measured_w = measured_w.max(min_w);
    measured_h = measured_h.max(min_h);
    outputs[node_idx].set_content_rect([0.0, 0.0, measured_w, measured_h]);
}

/// Evaluates top-down child placement for a single parent container matching `euv_layout_solve_top_down`.
///
/// # Arguments
///
/// - `&[GpuLayoutNodeInput]` - Flat node input slice.
/// - `&mut [GpuLayoutNodeOutput]` - Flat node output slice.
/// - `usize` - Parent BFS node index.
/// - `[f32; 2]` - Physical viewport dimensions.
/// - `[f32; 4]` - Root boundary rectangle `[x, y, width, height]`.
/// - `f32` - Simulation delta time in seconds.
fn cpu_ref_solve_parent(
    nodes: &[GpuLayoutNodeInput],
    outputs: &mut [GpuLayoutNodeOutput],
    parent_idx: usize,
    viewport: [f32; 2],
    root_boundary: [f32; 4],
    dt_secs: f32,
) {
    let parent: GpuLayoutNodeInput = nodes[parent_idx];
    let pad_gap: [f32; 4] = parent.get_pad_gap_flex();
    let pad_h: f32 = pad_gap[0];
    let pad_v: f32 = pad_gap[1];
    let gap_main: f32 = pad_gap[2];
    let col_gap: f32 = pad_gap[3];
    let flags: u32 = parent.get_flags_kind();
    let mode: u32 = flags & GPU_LAYOUT_MODE_MASK;
    let justify: u32 = (flags >> GPU_LAYOUT_JUSTIFY_SHIFT) & 0x7;
    let align: u32 = (flags >> GPU_LAYOUT_ALIGN_SHIFT) & 0x7;
    if parent.get_parent_bfs() == GPU_LAYOUT_NO_PARENT {
        let root_rect: [f32; 4] = if root_boundary[2] > 0.0 && root_boundary[3] > 0.0 {
            root_boundary
        } else {
            [0.0, 0.0, viewport[0], viewport[1]]
        };
        outputs[parent_idx].set_rect(root_rect);
        outputs[parent_idx].set_content_rect([
            root_rect[0] + pad_h,
            root_rect[1] + pad_v,
            (root_rect[2] - pad_h * 2.0).max(0.0),
            (root_rect[3] - pad_v * 2.0).max(0.0),
        ]);
    }
    let count: usize = parent.get_child_count() as usize;
    if count == 0 {
        return;
    }
    let first: usize = parent.get_first_child() as usize;
    let parent_rect: [f32; 4] = outputs[parent_idx].get_rect();
    let content_x: f32 = parent_rect[0] + pad_h;
    let content_y: f32 = parent_rect[1] + pad_v;
    let content_w: f32 = (parent_rect[2] - pad_h * 2.0).max(0.0);
    let content_h: f32 = (parent_rect[3] - pad_v * 2.0).max(0.0);
    if mode == GpuLayoutMode::Grid as u32 {
        let cols: usize = (parent.get_extra_or_intrinsic()[0].max(1.0).round() as usize).max(1);
        let rows: usize = count.div_ceil(cols);
        let cell_w: f32 =
            ((content_w - (cols.saturating_sub(1) as f32) * col_gap) / (cols as f32)).max(0.0);
        let mut row_cursor_y: f32 = content_y;
        for row_idx in 0..rows {
            let child_start: usize = row_idx * cols;
            let child_end: usize = (child_start + cols).min(count);
            let mut row_h: f32 = 0.0;
            for child_offset in child_start..child_end {
                let child_idx: usize = first + child_offset;
                if child_idx < nodes.len() {
                    let child: GpuLayoutNodeInput = nodes[child_idx];
                    let pref_min: [f32; 4] = child.get_pref_min_size();
                    let measured_h: f32 = outputs[child_idx].get_content_rect()[3];
                    let resolved_h: f32 = if pref_min[1] > 0.0 {
                        pref_min[1]
                    } else {
                        measured_h
                    };
                    row_h = row_h.max(resolved_h.max(pref_min[3]));
                }
            }
            for child_offset in child_start..child_end {
                let child_idx: usize = first + child_offset;
                if child_idx < nodes.len() {
                    let child: GpuLayoutNodeInput = nodes[child_idx];
                    let pref_min: [f32; 4] = child.get_pref_min_size();
                    let child_pad: [f32; 4] = child.get_pad_gap_flex();
                    let col_idx: usize = child_offset - child_start;
                    let pos_x: f32 = content_x + (col_idx as f32) * (cell_w + col_gap);
                    let child_w: f32 = if pref_min[0] > 0.0 {
                        pref_min[0].min(cell_w)
                    } else {
                        cell_w
                    };
                    let child_h: f32 = if pref_min[1] > 0.0 {
                        pref_min[1]
                    } else {
                        row_h
                    };
                    outputs[child_idx].set_rect([pos_x, row_cursor_y, child_w, child_h]);
                    outputs[child_idx].set_content_rect([
                        pos_x + child_pad[0],
                        row_cursor_y + child_pad[1],
                        (child_w - child_pad[0] * 2.0).max(0.0),
                        (child_h - child_pad[1] * 2.0).max(0.0),
                    ]);
                }
            }
            row_cursor_y += row_h + gap_main;
        }
    } else if mode == GpuLayoutMode::FlexRow as u32
        || mode == GpuLayoutMode::FlexColumn as u32
        || mode == GpuLayoutMode::Block as u32
    {
        let is_row: bool = mode == GpuLayoutMode::FlexRow as u32;
        let avail_main: f32 = if is_row { content_w } else { content_h };
        let avail_cross: f32 = if is_row { content_h } else { content_w };
        let mut total_base: f32 = 0.0;
        let mut total_grow: f32 = 0.0;
        for child_offset in 0..count {
            let child_idx: usize = first + child_offset;
            if child_idx < nodes.len() {
                let child: GpuLayoutNodeInput = nodes[child_idx];
                let pref_min: [f32; 4] = child.get_pref_min_size();
                let measured: [f32; 4] = outputs[child_idx].get_content_rect();
                let pref_main: f32 = if is_row { pref_min[0] } else { pref_min[1] };
                let min_main: f32 = if is_row { pref_min[2] } else { pref_min[3] };
                let meas_main: f32 = if is_row { measured[2] } else { measured[3] };
                let base_sz: f32 = (if pref_main > 0.0 {
                    pref_main
                } else {
                    meas_main
                })
                .max(min_main);
                let grow_weight: f32 = if mode == GpuLayoutMode::Block as u32 {
                    0.0
                } else {
                    child.get_pad_gap_flex()[3].max(0.0)
                };
                total_base += base_sz;
                total_grow += grow_weight;
            }
        }
        let gap_sum: f32 = (count.saturating_sub(1) as f32) * gap_main;
        let free_main: f32 = (avail_main - total_base - gap_sum).max(0.0);
        let grow_unit: f32 = if total_grow > 0.0001 {
            free_main / total_grow
        } else {
            0.0
        };
        let used_main: f32 =
            total_base + gap_sum + if total_grow > 0.0001 { free_main } else { 0.0 };
        let rem_main: f32 = (avail_main - used_main).max(0.0);
        let mut start_offset: f32 = 0.0;
        let mut eff_gap: f32 = gap_main;
        if justify == GpuJustifyMode::Center as u32 {
            start_offset = rem_main * 0.5;
        } else if justify == GpuJustifyMode::End as u32 {
            start_offset = rem_main;
        } else if justify == GpuJustifyMode::SpaceBetween as u32 && count > 1 {
            eff_gap = gap_main + rem_main / ((count - 1) as f32);
        }
        let mut cursor_main: f32 = start_offset;
        for child_offset in 0..count {
            let child_idx: usize = first + child_offset;
            if child_idx < nodes.len() {
                let child: GpuLayoutNodeInput = nodes[child_idx];
                let pref_min: [f32; 4] = child.get_pref_min_size();
                let child_pad: [f32; 4] = child.get_pad_gap_flex();
                let measured: [f32; 4] = outputs[child_idx].get_content_rect();
                let pref_main: f32 = if is_row { pref_min[0] } else { pref_min[1] };
                let min_main: f32 = if is_row { pref_min[2] } else { pref_min[3] };
                let meas_main: f32 = if is_row { measured[2] } else { measured[3] };
                let grow_weight: f32 = if mode == GpuLayoutMode::Block as u32 {
                    0.0
                } else {
                    child_pad[3].max(0.0)
                };
                let resolved_main: f32 = (if pref_main > 0.0 {
                    pref_main
                } else {
                    meas_main
                })
                .max(min_main)
                    + grow_weight * grow_unit;
                let pref_cross: f32 = if is_row { pref_min[1] } else { pref_min[0] };
                let min_cross: f32 = if is_row { pref_min[3] } else { pref_min[2] };
                let meas_cross: f32 = if is_row { measured[3] } else { measured[2] };
                let resolved_cross: f32 = if mode == GpuLayoutMode::Block as u32
                    || align == GpuAlignMode::Stretch as u32
                {
                    if pref_cross > 0.0 {
                        pref_cross
                    } else {
                        avail_cross.max(min_cross)
                    }
                } else {
                    (if pref_cross > 0.0 {
                        pref_cross
                    } else {
                        meas_cross
                    })
                    .max(min_cross)
                };
                let cross_offset: f32 = if align == GpuAlignMode::Center as u32 {
                    (avail_cross - resolved_cross).max(0.0) * 0.5
                } else if align == GpuAlignMode::End as u32 {
                    (avail_cross - resolved_cross).max(0.0)
                } else {
                    0.0
                };
                let (pos_x, pos_y, width_val, height_val): (f32, f32, f32, f32) = if is_row {
                    (
                        content_x + cursor_main,
                        content_y + cross_offset,
                        resolved_main,
                        resolved_cross,
                    )
                } else {
                    (
                        content_x + cross_offset,
                        content_y + cursor_main,
                        resolved_cross,
                        resolved_main,
                    )
                };
                outputs[child_idx].set_rect([pos_x, pos_y, width_val, height_val]);
                outputs[child_idx].set_content_rect([
                    pos_x + child_pad[0],
                    pos_y + child_pad[1],
                    (width_val - child_pad[0] * 2.0).max(0.0),
                    (height_val - child_pad[1] * 2.0).max(0.0),
                ]);
                cursor_main += resolved_main + eff_gap;
            }
        }
    } else if mode == GpuLayoutMode::Absolute as u32 {
        for child_offset in 0..count {
            let child_idx: usize = first + child_offset;
            if child_idx < nodes.len() {
                let child: GpuLayoutNodeInput = nodes[child_idx];
                let pref_min: [f32; 4] = child.get_pref_min_size();
                let child_pad: [f32; 4] = child.get_pad_gap_flex();
                let measured: [f32; 4] = outputs[child_idx].get_content_rect();
                let pos_x: f32 = content_x + child_pad[0];
                let pos_y: f32 = content_y + child_pad[1];
                let width_val: f32 = if pref_min[0] > 0.0 {
                    pref_min[0]
                } else {
                    measured[2].max(pref_min[2])
                };
                let height_val: f32 = if pref_min[1] > 0.0 {
                    pref_min[1]
                } else {
                    measured[3].max(pref_min[3])
                };
                let placed: [f32; 4] = [pos_x, pos_y, width_val, height_val];
                outputs[child_idx].set_rect(placed);
                outputs[child_idx].set_content_rect(placed);
            }
        }
    } else if mode == GpuLayoutMode::DataViz as u32 {
        let slot_w: f32 = content_w / (count as f32);
        for child_offset in 0..count {
            let child_idx: usize = first + child_offset;
            if child_idx < nodes.len() {
                let child: GpuLayoutNodeInput = nodes[child_idx];
                let extra: [f32; 4] = child.get_extra_or_intrinsic();
                let pref_min: [f32; 4] = child.get_pref_min_size();
                let norm_v: f32 = extra[0].clamp(0.0, 1.0);
                let norm_x: f32 = extra[1].clamp(0.0, 1.0);
                let viz_kind: f32 = extra[3];
                let (pos_x, pos_y, width_val, height_val): (f32, f32, f32, f32) = if viz_kind < 0.5
                {
                    let bar_w: f32 = (slot_w - gap_main).max(1.0);
                    let bar_h: f32 = (norm_v * content_h).max(1.0);
                    (
                        content_x + (child_offset as f32) * slot_w + gap_main * 0.5,
                        content_y + (content_h - bar_h),
                        bar_w,
                        bar_h,
                    )
                } else {
                    let dot_w: f32 = pref_min[0].max(4.0);
                    let dot_h: f32 = pref_min[1].max(4.0);
                    (
                        content_x + norm_x * (content_w - dot_w).max(0.0),
                        content_y + (1.0 - norm_v) * (content_h - dot_h).max(0.0),
                        dot_w,
                        dot_h,
                    )
                };
                let placed: [f32; 4] = [pos_x, pos_y, width_val, height_val];
                outputs[child_idx].set_rect(placed);
                outputs[child_idx].set_content_rect(placed);
            }
        }
    } else if mode == GpuLayoutMode::Spring as u32 {
        let clamped_dt: f32 = dt_secs.clamp(0.0001, 0.05);
        for child_offset in 0..count {
            let child_idx: usize = first + child_offset;
            if child_idx < nodes.len() {
                let child: GpuLayoutNodeInput = nodes[child_idx];
                let pref_min: [f32; 4] = child.get_pref_min_size();
                let pad_flex: [f32; 4] = child.get_pad_gap_flex();
                let extra: [f32; 4] = child.get_extra_or_intrinsic();
                let target_x: f32 = pref_min[0];
                let target_y: f32 = pref_min[1];
                let width_val: f32 = pref_min[2].max(1.0);
                let height_val: f32 = pref_min[3].max(1.0);
                let stiffness: f32 = pad_flex[0].max(0.0);
                let damping: f32 = pad_flex[1].max(0.0);
                let vel_x: f32 = pad_flex[2];
                let vel_y: f32 = pad_flex[3];
                let pos_x: f32 = extra[0];
                let pos_y: f32 = extra[1];
                let inv_mass: f32 = 1.0 / extra[2].max(0.1);
                let acc_x: f32 = ((target_x - pos_x) * stiffness - vel_x * damping) * inv_mass;
                let acc_y: f32 = ((target_y - pos_y) * stiffness - vel_y * damping) * inv_mass;
                let next_vx: f32 = vel_x + acc_x * clamped_dt;
                let next_vy: f32 = vel_y + acc_y * clamped_dt;
                let next_px: f32 = pos_x + next_vx * clamped_dt;
                let next_py: f32 = pos_y + next_vy * clamped_dt;
                outputs[child_idx].set_rect([
                    content_x + next_px,
                    content_y + next_py,
                    width_val,
                    height_val,
                ]);
                outputs[child_idx].set_content_rect([next_px, next_py, next_vx, next_vy]);
            }
        }
    }
}

/// Evaluates frustum/clip culling and primitive emission for one BFS node matching `euv_layout_cull_and_emit`.
///
/// # Arguments
///
/// - `&[GpuLayoutNodeInput]` - Flat node input slice.
/// - `&[GpuLayoutNodeOutput]` - Resolved node layout outputs.
/// - `&[GpuVisualStyleInput]` - Visual style inputs paired 1:1 with nodes.
/// - `usize` - Target BFS node index.
/// - `[f32; 2]` - Physical viewport dimensions.
///
/// # Returns
///
/// - `Option<GpuPrimitiveInstance>` - Compacted 64-byte primitive when visible and unculled.
fn cpu_ref_cull_and_emit_node(
    nodes: &[GpuLayoutNodeInput],
    outputs: &[GpuLayoutNodeOutput],
    visuals: &[GpuVisualStyleInput],
    node_idx: usize,
    viewport: [f32; 2],
) -> Option<GpuPrimitiveInstance> {
    if node_idx >= visuals.len() {
        return None;
    }
    let flags: u32 = nodes[node_idx].get_flags_kind();
    if (flags & GPU_LAYOUT_FLAG_VISIBLE) == 0 || (flags & GPU_LAYOUT_FLAG_EMIT_VISUAL) == 0 {
        return None;
    }
    let rect: [f32; 4] = outputs[node_idx].get_rect();
    let visual: GpuVisualStyleInput = visuals[node_idx];
    let mut clip: [f32; 4] = [0.0, 0.0, viewport[0], viewport[1]];
    let clip_ancestor: usize = visual.get_clip_ancestor_bfs() as usize;
    if clip_ancestor < outputs.len() {
        let anc: [f32; 4] = outputs[clip_ancestor].get_rect();
        clip[0] = clip[0].max(anc[0]);
        clip[1] = clip[1].max(anc[1]);
        clip[2] = clip[2].min(anc[0] + anc[2]);
        clip[3] = clip[3].min(anc[1] + anc[3]);
    }
    let non_empty: bool = rect[2] > 0.0 && rect[3] > 0.0 && clip[2] > clip[0] && clip[3] > clip[1];
    let intersects: bool = (rect[0] + rect[2]) > clip[0]
        && rect[0] < clip[2]
        && (rect[1] + rect[3]) > clip[1]
        && rect[1] < clip[3];
    if !non_empty || !intersects {
        return None;
    }
    Some(GpuPrimitiveInstance {
        rect,
        clip_rect: clip,
        color_rgba: visual.get_color_rgba(),
        aux_color_rgba: visual.get_aux_color_rgba(),
        uv_rect: visual.get_uv_rect(),
        radii_border: visual.get_radii_border(),
        kind_flags: visual.get_kind_flags(),
        extra_param: visual.get_extra_param(),
    })
}

/// Evaluates hit-testing across all resolved BFS nodes matching `euv_layout_hit_test`.
///
/// # Arguments
///
/// - `&[GpuLayoutNodeInput]` - Flat node input slice.
/// - `&[GpuLayoutNodeOutput]` - Resolved node layout outputs.
/// - `&[GpuVisualStyleInput]` - Visual style inputs paired 1:1 with nodes.
/// - `[f32; 2]` - Physical viewport dimensions.
/// - `[f32; 2]` - Query pointer coordinate `[x, y]`.
///
/// # Returns
///
/// - `u32` - Highest-order hit BFS node index, or `GPU_HIT_TEST_MISS`.
fn cpu_ref_hit_test(
    nodes: &[GpuLayoutNodeInput],
    outputs: &[GpuLayoutNodeOutput],
    visuals: &[GpuVisualStyleInput],
    viewport: [f32; 2],
    pick_point: [f32; 2],
) -> u32 {
    let mut best_cand: u32 = 0;
    for node_idx in 0..nodes.len() {
        let flags: u32 = nodes[node_idx].get_flags_kind();
        if (flags & GPU_LAYOUT_FLAG_VISIBLE) == 0 {
            continue;
        }
        let rect: [f32; 4] = outputs[node_idx].get_rect();
        let mut clip: [f32; 4] = [0.0, 0.0, viewport[0], viewport[1]];
        if node_idx < visuals.len() {
            let anc_idx: usize = visuals[node_idx].get_clip_ancestor_bfs() as usize;
            if anc_idx < outputs.len() {
                let anc: [f32; 4] = outputs[anc_idx].get_rect();
                clip[0] = clip[0].max(anc[0]);
                clip[1] = clip[1].max(anc[1]);
                clip[2] = clip[2].min(anc[0] + anc[2]);
                clip[3] = clip[3].min(anc[1] + anc[3]);
            }
        }
        let in_rect: bool = pick_point[0] >= rect[0]
            && pick_point[0] < (rect[0] + rect[2])
            && pick_point[1] >= rect[1]
            && pick_point[1] < (rect[1] + rect[3]);
        let in_clip: bool = pick_point[0] >= clip[0]
            && pick_point[0] < clip[2]
            && pick_point[1] >= clip[1]
            && pick_point[1] < clip[3];
        if in_rect && in_clip {
            let cand: u32 = (node_idx as u32).saturating_add(1);
            if cand > best_cand {
                best_cand = cand;
            }
        }
    }
    if best_cand == 0 {
        GPU_HIT_TEST_MISS
    } else {
        best_cand - 1
    }
}

/// Computes maximum absolute coordinate error in pixels between two `GpuLayoutNodeOutput` arrays.
///
/// # Arguments
///
/// - `&[GpuLayoutNodeOutput]` - First layout output slice (for example hardware Metal GPU output).
/// - `&[GpuLayoutNodeOutput]` - Second layout output slice (for example CPU reference compute parity output).
///
/// # Returns
///
/// - `f32` - Maximum absolute difference across all `[x, y, width, height]` rect lanes (`f32::INFINITY` on length mismatch).
#[must_use]
pub(crate) fn max_layout_output_error_px(
    lhs: &[GpuLayoutNodeOutput],
    rhs: &[GpuLayoutNodeOutput],
) -> f32 {
    if lhs.len() != rhs.len() {
        return f32::INFINITY;
    }
    let mut max_err: f32 = 0.0;
    for (left_out, right_out) in lhs.iter().zip(rhs.iter()) {
        let left_rect: [f32; 4] = left_out.get_rect();
        let right_rect: [f32; 4] = right_out.get_rect();
        for lane_idx in 0..4usize {
            let diff: f32 = (left_rect[lane_idx] - right_rect[lane_idx]).abs();
            if diff > max_err {
                max_err = diff;
            }
        }
    }
    max_err
}

/// Objective-C completion callback invoked by `-[MTLCommandBuffer addCompletedHandler:]` on Metal compute/render command buffers.
///
/// # Arguments
///
/// - `*mut c_void` - Global Objective-C block pointer (unused).
/// - `*mut c_void` - Completed `id<MTLCommandBuffer>` pointer.
#[cfg(any(target_os = "macos", target_os = "ios"))]
unsafe extern "C" fn metal_compute_completed_handler_invoke(
    _block: *mut c_void,
    cmd_buf: *mut c_void,
) {
    let _: u64 = COMPLETED_GPU_FENCE.fetch_add(1, Ordering::Release);
    if cmd_buf.is_null() {
        return;
    }
    let sel: &MetalSelectors = cached_metal_selectors();
    let start_secs: f64 = mtl_send_f64_0(cmd_buf, sel.gpu_start_time as *mut c_void);
    let end_secs: f64 = mtl_send_f64_0(cmd_buf, sel.gpu_end_time as *mut c_void);
    if start_secs.is_finite() && end_secs.is_finite() && end_secs >= start_secs {
        let exec_ns: u64 = ((end_secs - start_secs) * 1_000_000_000.0).round() as u64;
        LAST_GPU_COMPUTE_NS.store(exec_ns, Ordering::Release);
        LAST_GPU_RENDER_NS.store(exec_ns, Ordering::Release);
        METAL_LAST_GPU_EXEC_NS.store(exec_ns, Ordering::Release);
    }
}

/// Returns the process-lifetime pinned global Objective-C block pointer for compute command buffer completion.
///
/// # Returns
///
/// - `*mut c_void` - Pointer to static `ObjcGlobalBlock`.
#[cfg(any(target_os = "macos", target_os = "ios"))]
pub(crate) fn metal_compute_completed_block_ptr() -> *mut c_void {
    let addr: usize = *METAL_COMPUTE_COMPLETED_BLOCK_ADDR.get_or_init(|| {
        let block: Box<ObjcGlobalBlock> = Box::new(ObjcGlobalBlock {
            isa: unsafe { &_NSConcreteGlobalBlock as *const c_void },
            flags: OBJC_BLOCK_IS_GLOBAL,
            reserved: 0,
            invoke: metal_compute_completed_handler_invoke,
            descriptor: &METAL_BLOCK_DESCRIPTOR,
        });
        Box::into_raw(block) as usize
    });
    addr as *mut c_void
}

/// Returns the process-wide cached Apple Metal compute selector table.
///
/// # Returns
///
/// - `&'static MetalComputeSelectors` - Cached Objective-C selector pointers for compute and indirect draw.
#[cfg(any(target_os = "macos", target_os = "ios"))]
pub(crate) fn cached_metal_compute_selectors() -> &'static MetalComputeSelectors {
    METAL_COMPUTE_SELECTORS.get_or_init(|| MetalComputeSelectors {
        new_compute_pso: mtl_sel_cstr(MTL_SEL_NEW_COMPUTE_PSO) as usize,
        compute_encoder: mtl_sel_cstr(MTL_SEL_COMPUTE_ENCODER) as usize,
        set_compute_pso: mtl_sel_cstr(MTL_SEL_SET_COMPUTE_PSO) as usize,
        set_compute_buffer: mtl_sel_cstr(MTL_SEL_SET_COMPUTE_BUFFER) as usize,
        set_compute_bytes: mtl_sel_cstr(MTL_SEL_SET_COMPUTE_BYTES) as usize,
        dispatch_threadgroups: mtl_sel_cstr(MTL_SEL_DISPATCH_THREADGROUPS) as usize,
        draw_primitives_indirect: mtl_sel_cstr(MTL_SEL_DRAW_PRIMITIVES_INDIRECT) as usize,
        get_bytes_region: mtl_sel_cstr(MTL_SEL_GET_BYTES_REGION) as usize,
        set_storage_mode: mtl_sel_cstr(MTL_SEL_SET_STORAGE_MODE) as usize,
        has_unified_memory: mtl_sel_cstr(MTL_SEL_HAS_UNIFIED_MEMORY) as usize,
        blit_encoder: mtl_sel_cstr(MTL_SEL_BLIT_ENCODER) as usize,
        sync_resource: mtl_sel_cstr(MTL_SEL_SYNC_RESOURCE) as usize,
        copy_from_buffer: mtl_sel_cstr(MTL_SEL_COPY_FROM_BUFFER) as usize,
    })
}

/// Compiles one Apple Metal `MTLComputePipelineState` from `library` and `fn_name`.
///
/// # Arguments
///
/// - `*mut c_void` - Retained `id<MTLDevice>` handle.
/// - `*mut c_void` - Compiled `id<MTLLibrary>` handle.
/// - `&str` - Compute kernel function name inside `library`.
///
/// # Returns
///
/// - `usize` - Retained `id<MTLComputePipelineState>` handle (`0` on compile failure).
#[cfg(any(target_os = "macos", target_os = "ios"))]
fn metal_build_compute_pipeline(device: *mut c_void, library: *mut c_void, fn_name: &str) -> usize {
    if device.is_null() || library.is_null() {
        return 0;
    }
    let compute_sel: &MetalComputeSelectors = cached_metal_compute_selectors();
    let sel_rel: *mut c_void = mtl_sel_cstr(MTL_SEL_RELEASE);
    let kernel_fn: *mut c_void = mtl_send_ptr1(
        library,
        mtl_sel_cstr(MTL_SEL_NEW_FUNCTION),
        mtl_ns_string(fn_name),
    );
    if kernel_fn.is_null() {
        return 0;
    }
    let mut err_ptr: *mut c_void = null_mut();
    let pso: *mut c_void = unsafe {
        let send_pso: unsafe extern "C" fn(
            *mut c_void,
            *mut c_void,
            *mut c_void,
            *mut *mut c_void,
        ) -> *mut c_void = transmute(objc_msgSend as *const c_void);
        send_pso(
            device,
            compute_sel.new_compute_pso as *mut c_void,
            kernel_fn,
            &mut err_ptr,
        )
    };
    mtl_send_void0(kernel_fn, sel_rel);
    pso as usize
}

/// Initializes and caches all 4 Apple Metal compute layout pipelines once per process.
///
/// # Returns
///
/// - `&'static MetalComputePipelineCache` - Cached compute PSO and device handles.
#[cfg(any(target_os = "macos", target_os = "ios"))]
pub(crate) fn init_metal_compute_cache() -> &'static MetalComputePipelineCache {
    METAL_COMPUTE_CACHE.get_or_init(|| {
        let shared: &MetalSharedPipelineCache =
            init_apple_metal_shared_cache(GraphicsBackend::Metal);
        if shared.device == 0 || shared.queue == 0 {
            return MetalComputePipelineCache::default();
        }
        let pool: *mut c_void = unsafe { objc_autoreleasePoolPush() };
        let device: *mut c_void = shared.device as *mut c_void;
        let compute_sel: &MetalComputeSelectors = cached_metal_compute_selectors();
        let has_unified_memory: bool =
            if mtl_responds_to_sel(device, compute_sel.has_unified_memory as *mut c_void) {
                unsafe {
                    let send_bool: unsafe extern "C" fn(*mut c_void, *mut c_void) -> i8 =
                        transmute(objc_msgSend as *const c_void);
                    send_bool(device, compute_sel.has_unified_memory as *mut c_void) != 0
                }
            } else {
                true
            };
        let mut err_ptr: *mut c_void = null_mut();
        let compute_lib: *mut c_void = unsafe {
            let send_lib: unsafe extern "C" fn(
                *mut c_void,
                *mut c_void,
                *mut c_void,
                *mut c_void,
                *mut *mut c_void,
            ) -> *mut c_void = transmute(objc_msgSend as *const c_void);
            send_lib(
                device,
                mtl_sel_cstr(MTL_SEL_NEW_LIBRARY),
                mtl_ns_string(MSL_COMPUTE_LAYOUT_SHADER),
                null_mut(),
                &mut err_ptr,
            )
        };
        let measure_pso: usize =
            metal_build_compute_pipeline(device, compute_lib, MTL_COMPUTE_FN_MEASURE);
        let measure_leaves_pso: usize =
            metal_build_compute_pipeline(device, compute_lib, MTL_COMPUTE_FN_MEASURE_LEAVES);
        let solve_pso: usize =
            metal_build_compute_pipeline(device, compute_lib, MTL_COMPUTE_FN_SOLVE);
        let solve_flat_pso: usize =
            metal_build_compute_pipeline(device, compute_lib, MTL_COMPUTE_FN_SOLVE_FLAT);
        let cull_emit_pso: usize =
            metal_build_compute_pipeline(device, compute_lib, MTL_COMPUTE_FN_CULL_EMIT);
        let hit_test_pso: usize =
            metal_build_compute_pipeline(device, compute_lib, MTL_COMPUTE_FN_HIT_TEST);
        if !compute_lib.is_null() {
            mtl_send_void0(compute_lib, mtl_sel_cstr(MTL_SEL_RELEASE));
        }
        unsafe { objc_autoreleasePoolPop(pool) };
        MetalComputePipelineCache {
            device: shared.device,
            queue: shared.queue,
            measure_pso,
            measure_leaves_pso,
            solve_pso,
            solve_flat_pso,
            cull_emit_pso,
            hit_test_pso,
            ui_render_pso: shared.pipeline,
            dummy_r8_tex: shared.dummy_r8_tex,
            dummy_rgba8_tex: shared.dummy_rgba8_tex,
            has_unified_memory,
        }
    })
}

/// Allocates a shared-memory `MTLBuffer` of `byte_len` bytes returning `(buffer_handle, contents_ptr)`.
///
/// # Arguments
///
/// - `usize` - Retained `id<MTLDevice>` handle.
/// - `usize` - Buffer byte capacity (`>= 16`).
///
/// # Returns
///
/// - `(usize, usize)` - Tuple `(buffer_handle, mapped_contents_ptr)` or `(0, 0)` on failure.
#[cfg(any(target_os = "macos", target_os = "ios"))]
pub(crate) fn metal_alloc_shared_buffer(device_handle: usize, byte_len: usize) -> (usize, usize) {
    if device_handle == 0 {
        return (0, 0);
    }
    let sel: &MetalSelectors = cached_metal_selectors();
    let alloc_bytes: usize = byte_len.max(16);
    unsafe {
        let send_new_len: unsafe extern "C" fn(
            *mut c_void,
            *mut c_void,
            usize,
            usize,
        ) -> *mut c_void = transmute(objc_msgSend as *const c_void);
        let buf: *mut c_void = send_new_len(
            device_handle as *mut c_void,
            sel.new_buffer_with_length as *mut c_void,
            alloc_bytes,
            0,
        );
        if buf.is_null() {
            return (0, 0);
        }
        let ptr: *mut c_void = mtl_send_ptr0(buf, sel.contents as *mut c_void);
        if ptr.is_null() {
            mtl_send_void0(buf, sel.release as *mut c_void);
            return (0, 0);
        }
        (buf as usize, ptr as usize)
    }
}

/// Allocates an offscreen `BGRA8Unorm` `MTLTexture` configured for render-target + shader-read usage.
///
/// # Arguments
///
/// - `usize` - Retained `id<MTLDevice>` handle.
/// - `u32` - Texture width in pixels.
/// - `u32` - Texture height in pixels.
/// - `bool` - Whether the active Metal device has unified CPU/GPU shared memory.
///
/// # Returns
///
/// - `usize` - Retained `id<MTLTexture>` handle (`0` on failure).
#[cfg(any(target_os = "macos", target_os = "ios"))]
pub(crate) fn metal_create_offscreen_render_texture(
    device_handle: usize,
    width: u32,
    height: u32,
    has_unified_memory: bool,
) -> usize {
    if device_handle == 0 {
        return 0;
    }
    let compute_sel: &MetalComputeSelectors = cached_metal_compute_selectors();
    let cls_desc: *mut c_void = mtl_cls_cstr(MTL_CLS_TEX_DESC);
    if cls_desc.is_null() {
        return 0;
    }
    unsafe {
        let send_desc: unsafe extern "C" fn(
            *mut c_void,
            *mut c_void,
            usize,
            usize,
            usize,
            i8,
        ) -> *mut c_void = transmute(objc_msgSend as *const c_void);
        let desc: *mut c_void = send_desc(
            cls_desc,
            mtl_sel_cstr(MTL_SEL_TEX_2D_DESC),
            MTL_PIXEL_FORMAT_BGRA8_UNORM,
            width.max(1) as usize,
            height.max(1) as usize,
            0,
        );
        if desc.is_null() {
            return 0;
        }
        mtl_send_void_usize(
            desc,
            mtl_sel_cstr(MTL_SEL_SET_USAGE),
            MTL_TEX_USAGE_SHADER_READ_RENDER_TARGET,
        );
        let _: bool = has_unified_memory;
        mtl_send_void_usize(
            desc,
            compute_sel.set_storage_mode as *mut c_void,
            MTL_STORAGE_MODE_PRIVATE_GPU,
        );
        let tex: *mut c_void = mtl_send_ptr1(
            device_handle as *mut c_void,
            mtl_sel_cstr(MTL_SEL_NEW_TEXTURE),
            desc,
        );
        tex as usize
    }
}

/// Reads BGRA8 pixels back from a Metal offscreen texture and counts non-zero alpha/color pixels.
///
/// # Arguments
///
/// - `usize` - Retained `id<MTLTexture>` handle.
/// - `u32` - Texture width in pixels.
/// - `u32` - Texture height in pixels.
///
/// # Returns
///
/// - `usize` - Number of non-zero pixels rendered into the offscreen texture.
#[cfg(any(target_os = "macos", target_os = "ios"))]
pub(crate) fn metal_count_non_zero_texture_pixels(
    texture_handle: usize,
    width: u32,
    height: u32,
) -> usize {
    if texture_handle == 0 || width == 0 || height == 0 {
        return 0;
    }
    let compute_sel: &MetalComputeSelectors = cached_metal_compute_selectors();
    let row_bytes: usize = (width as usize).saturating_mul(4);
    let total_bytes: usize = row_bytes.saturating_mul(height as usize);
    let mut pixels: Vec<u8> = vec![0u8; total_bytes];
    let region: MtlRegion = MtlRegion {
        origin: MtlOrigin { x: 0, y: 0, z: 0 },
        size: MtlSize {
            width: width as usize,
            height: height as usize,
            depth: 1,
        },
    };
    unsafe {
        let send_get: unsafe extern "C" fn(
            *mut c_void,
            *mut c_void,
            *mut c_void,
            usize,
            MtlRegion,
            usize,
        ) = transmute(objc_msgSend as *const c_void);
        send_get(
            texture_handle as *mut c_void,
            compute_sel.get_bytes_region as *mut c_void,
            pixels.as_mut_ptr().cast::<c_void>(),
            row_bytes,
            region,
            0,
        );
    }
    let mut non_zero: usize = 0;
    for chunk in pixels.as_chunks::<4>().0 {
        if chunk[0] != 0 || chunk[1] != 0 || chunk[2] != 0 || chunk[3] != 0 {
            non_zero += 1;
        }
    }
    non_zero
}

/// Computes uniform child row height (`> 0.0`) when every direct child of `parent` has an identical explicit positive row height.
///
/// # Arguments
///
/// - `&[GpuLayoutNodeInput]` - Flat BFS node array.
/// - `usize` - Parent node index.
///
/// # Returns
///
/// - `f32` - Uniform positive child row height, or `0.0` when children have heterogeneous heights.
#[cfg(any(target_os = "macos", target_os = "ios"))]
#[must_use]
fn detect_uniform_grid_row_height(nodes: &[GpuLayoutNodeInput], parent_idx: usize) -> f32 {
    let Some(parent) = nodes.get(parent_idx) else {
        return 0.0;
    };
    let count: usize = parent.get_child_count() as usize;
    let first: usize = parent.get_first_child() as usize;
    if count == 0 || first.saturating_add(count) > nodes.len() {
        return 0.0;
    }
    let first_sz: [f32; 4] = nodes[first].get_pref_min_size();
    if first_sz[1] <= 0.0 {
        return 0.0;
    }
    let ref_h: f32 = first_sz[1].max(first_sz[3]);
    for child in nodes[first..(first + count)].iter() {
        let csz: [f32; 4] = child.get_pref_min_size();
        if csz[1] <= 0.0 || (csz[1].max(csz[3]) - ref_h).abs() > 1.0e-4 {
            return 0.0;
        }
    }
    ref_h
}

/// Executes all GPU compute layout kernels and optional zero-readback indirect draw on physical Apple Metal hardware with configurable readback and upload modes.
///
/// # Arguments
///
/// - `&mut GpuComputeLayoutEngine` - Persistent compute engine owning resident Metal buffers and offscreen target.
/// - `&GpuComputeSceneInput` - Flat BFS compute scene inputs.
/// - `bool` - When `true`, also executes `drawPrimitives:indirectBuffer:` into the offscreen `BGRA8Unorm` `MTLTexture`.
/// - `bool` - When `true`, reads back layout outputs, primitives, hit result, and offscreen pixel count, and measures compute vs render GPU time separately.
/// - `bool` - When `true`, uploads full node and visual buffers; when `false`, updates only root node and uniforms against resident GPU memory.
///
/// # Returns
///
/// - `Option<GpuComputeDispatchResult>` - Hardware GPU compute + indirect draw result, or `None` if Metal compute pipelines are unavailable.
#[cfg(any(target_os = "macos", target_os = "ios"))]
pub(crate) fn metal_execute_compute_layout_with_opts(
    engine: &mut GpuComputeLayoutEngine,
    scene: &GpuComputeSceneInput,
    render_offscreen: bool,
    readback: bool,
    upload_buffers: bool,
) -> Option<GpuComputeDispatchResult> {
    let cache: &MetalComputePipelineCache = init_metal_compute_cache();
    if cache.device == 0
        || cache.queue == 0
        || cache.measure_pso == 0
        || cache.solve_pso == 0
        || cache.cull_emit_pso == 0
        || cache.hit_test_pso == 0
    {
        return None;
    }
    let node_count: usize = scene.get_nodes().len();
    if node_count == 0 {
        return Some(GpuComputeDispatchResult {
            backend_kind: GpuComputeBackendKind::MetalHardware,
            hit_node_bfs: GPU_HIT_TEST_MISS,
            ..GpuComputeDispatchResult::default()
        });
    }
    let pool: *mut c_void = unsafe { objc_autoreleasePoolPush() };
    let need_initial_upload: bool = upload_buffers
        || engine.get_allocated_node_capacity() < node_count
        || engine.get_input_buffer_handle() == 0;
    engine.ensure_metal_buffers(node_count);
    let viewport: [f32; 2] = scene.get_viewport_size();
    let tex_w: u32 = (viewport[0].round() as u32).max(1);
    let tex_h: u32 = (viewport[1].round() as u32).max(1);
    if render_offscreen {
        engine.ensure_offscreen_texture(tex_w, tex_h, cache.has_unified_memory);
    }
    if engine.get_input_buffer_handle() == 0
        || engine.get_output_buffer_handle() == 0
        || engine.get_visual_buffer_handle() == 0
        || engine.get_primitive_buffer_handle() == 0
        || engine.get_indirect_buffer_handle() == 0
        || engine.get_hit_buffer_handle() == 0
    {
        unsafe { objc_autoreleasePoolPop(pool) };
        return None;
    }
    let input_bytes: usize = node_count.saturating_mul(size_of::<GpuLayoutNodeInput>());
    let visual_count: usize = scene.get_visuals().len().min(node_count);
    let visual_bytes: usize = visual_count.saturating_mul(size_of::<GpuVisualStyleInput>());
    let output_bytes: usize = node_count.saturating_mul(size_of::<GpuLayoutNodeOutput>());
    let init_indirect: GpuDrawIndirectArgs = GpuDrawIndirectArgs {
        vertex_count: GPU_INDIRECT_QUAD_VERTEX_COUNT,
        instance_count: 0,
        vertex_start: 0,
        base_instance: 0,
    };
    let zero_hit: u32 = 0;
    let uploaded_bytes: usize = if need_initial_upload {
        let root_mode: u32 = scene.get_nodes()[0].get_flags_kind() & GPU_LAYOUT_MODE_MASK;
        engine.cached_uniform_row_h =
            if root_mode == 0 && scene.get_nodes()[0].get_child_count() > 64 {
                detect_uniform_grid_row_height(scene.get_nodes().as_slice(), 0)
            } else {
                0.0
            };
        unsafe {
            (engine.input_contents_ptr as *mut GpuLayoutNodeInput)
                .copy_from_nonoverlapping(scene.get_nodes().as_ptr(), node_count);
            if visual_count > 0 {
                (engine.visual_contents_ptr as *mut GpuVisualStyleInput)
                    .copy_from_nonoverlapping(scene.get_visuals().as_ptr(), visual_count);
            }
            (engine.output_contents_ptr as *mut u8).write_bytes(0, output_bytes);
            (engine.indirect_contents_ptr as *mut GpuDrawIndirectArgs).write(init_indirect);
            (engine.hit_contents_ptr as *mut u32).write(zero_hit);
        }
        input_bytes.saturating_add(visual_bytes)
    } else {
        unsafe {
            (engine.input_contents_ptr as *mut GpuLayoutNodeInput).write(scene.get_nodes()[0]);
            (engine.indirect_contents_ptr as *mut GpuDrawIndirectArgs).write(init_indirect);
            (engine.hit_contents_ptr as *mut u32).write(zero_hit);
        }
        size_of::<GpuLayoutNodeInput>()
    };
    let sel: &MetalSelectors = cached_metal_selectors();
    let compute_sel: &MetalComputeSelectors = cached_metal_compute_selectors();
    let cmd_buf: *mut c_void = mtl_send_ptr0(
        cache.queue as *mut c_void,
        sel.command_buffer as *mut c_void,
    );
    if cmd_buf.is_null() {
        unsafe { objc_autoreleasePoolPop(pool) };
        return None;
    }
    let sel_completed: *mut c_void = sel.add_completed_handler as *mut c_void;
    if mtl_responds_to_sel(cmd_buf, sel_completed) {
        mtl_send_void_ptr1(cmd_buf, sel_completed, metal_compute_completed_block_ptr());
    }
    let comp_enc: *mut c_void = mtl_send_ptr0(cmd_buf, compute_sel.compute_encoder as *mut c_void);
    if comp_enc.is_null() {
        unsafe { objc_autoreleasePoolPop(pool) };
        return None;
    }
    let level_offsets: &[u32] = scene.get_level_offsets().as_slice();
    let depth_count: usize = level_offsets.len().saturating_sub(1);
    let pick_pt: [f32; 2] = scene.pick_point_value().unwrap_or([-1.0, -1.0]);
    let tg_size: MtlSize = MtlSize {
        width: GPU_COMPUTE_WORKGROUP_SIZE as usize,
        height: 1,
        depth: 1,
    };
    let nodes_slice: &[GpuLayoutNodeInput] = scene.get_nodes().as_slice();
    let flat_root_mode: u32 = nodes_slice[0].get_flags_kind() & GPU_LAYOUT_MODE_MASK;
    let flat_root_children: u32 = nodes_slice[0].get_child_count();
    let can_use_flat_root_solve: bool = depth_count == 2
        && level_offsets[1] == 1
        && cache.solve_flat_pso != 0
        && flat_root_children > 64
        && (flat_root_mode == 4
            || flat_root_mode == 5
            || flat_root_mode == 6
            || (flat_root_mode == 0 && engine.cached_uniform_row_h > 0.0));
    unsafe {
        let send_buf: unsafe extern "C" fn(*mut c_void, *mut c_void, *mut c_void, usize, usize) =
            transmute(objc_msgSend as *const c_void);
        let send_bytes: unsafe extern "C" fn(
            *mut c_void,
            *mut c_void,
            *const c_void,
            usize,
            usize,
        ) = transmute(objc_msgSend as *const c_void);
        let send_dispatch: unsafe extern "C" fn(*mut c_void, *mut c_void, MtlSize, MtlSize) =
            transmute(objc_msgSend as *const c_void);
        send_buf(
            comp_enc,
            compute_sel.set_compute_buffer as *mut c_void,
            engine.get_input_buffer_handle() as *mut c_void,
            0,
            0,
        );
        send_buf(
            comp_enc,
            compute_sel.set_compute_buffer as *mut c_void,
            engine.get_output_buffer_handle() as *mut c_void,
            0,
            1,
        );
        send_buf(
            comp_enc,
            compute_sel.set_compute_buffer as *mut c_void,
            engine.get_visual_buffer_handle() as *mut c_void,
            0,
            2,
        );
        send_buf(
            comp_enc,
            compute_sel.set_compute_buffer as *mut c_void,
            engine.get_primitive_buffer_handle() as *mut c_void,
            0,
            3,
        );
        send_buf(
            comp_enc,
            compute_sel.set_compute_buffer as *mut c_void,
            engine.get_indirect_buffer_handle() as *mut c_void,
            0,
            4,
        );
        if can_use_flat_root_solve {
            if flat_root_mode == 4 && cache.measure_leaves_pso != 0 {
                let leaf_start: u32 = level_offsets[1];
                let leaf_cnt: u32 = level_offsets[2].saturating_sub(leaf_start);
                if leaf_cnt > 0 {
                    let leaf_uniform: GpuLevelUniform = GpuLevelUniform {
                        level_start: leaf_start,
                        level_count: leaf_cnt,
                        node_count: node_count as u32,
                        pass_flags: 0,
                        viewport_size: viewport,
                        dt_secs: scene.get_dt_secs(),
                        reserved: 0,
                        root_boundary_rect: scene.get_root_boundary_rect(),
                        pick_point: pick_pt,
                        pad_tail: [0.0, 0.0],
                    };
                    mtl_send_void_ptr1(
                        comp_enc,
                        compute_sel.set_compute_pso as *mut c_void,
                        cache.measure_leaves_pso as *mut c_void,
                    );
                    send_bytes(
                        comp_enc,
                        compute_sel.set_compute_bytes as *mut c_void,
                        (&leaf_uniform as *const GpuLevelUniform).cast::<c_void>(),
                        size_of::<GpuLevelUniform>(),
                        5,
                    );
                    send_dispatch(
                        comp_enc,
                        compute_sel.dispatch_threadgroups as *mut c_void,
                        MtlSize {
                            width: (leaf_cnt as usize)
                                .div_ceil(GPU_COMPUTE_WORKGROUP_SIZE as usize),
                            height: 1,
                            depth: 1,
                        },
                        tg_size,
                    );
                }
            }
            let flat_solve_uniform: GpuLevelUniform = GpuLevelUniform {
                level_start: 0,
                level_count: flat_root_children,
                node_count: node_count as u32,
                pass_flags: 1,
                viewport_size: viewport,
                dt_secs: scene.get_dt_secs(),
                reserved: 0,
                root_boundary_rect: scene.get_root_boundary_rect(),
                pick_point: pick_pt,
                pad_tail: [engine.cached_uniform_row_h, 0.0],
            };
            mtl_send_void_ptr1(
                comp_enc,
                compute_sel.set_compute_pso as *mut c_void,
                cache.solve_flat_pso as *mut c_void,
            );
            send_bytes(
                comp_enc,
                compute_sel.set_compute_bytes as *mut c_void,
                (&flat_solve_uniform as *const GpuLevelUniform).cast::<c_void>(),
                size_of::<GpuLevelUniform>(),
                5,
            );
            send_dispatch(
                comp_enc,
                compute_sel.dispatch_threadgroups as *mut c_void,
                MtlSize {
                    width: (flat_root_children as usize)
                        .div_ceil(GPU_COMPUTE_WORKGROUP_SIZE as usize),
                    height: 1,
                    depth: 1,
                },
                tg_size,
            );
        } else {
            for rev_level in 0..depth_count {
                let level_idx: usize = depth_count - 1 - rev_level;
                let start_u32: u32 = level_offsets[level_idx];
                let end_u32: u32 = level_offsets[level_idx + 1];
                let level_cnt: u32 = end_u32.saturating_sub(start_u32);
                if level_cnt == 0 {
                    continue;
                }
                let uniform: GpuLevelUniform = GpuLevelUniform {
                    level_start: start_u32,
                    level_count: level_cnt,
                    node_count: node_count as u32,
                    pass_flags: 0,
                    viewport_size: viewport,
                    dt_secs: scene.get_dt_secs(),
                    reserved: 0,
                    root_boundary_rect: scene.get_root_boundary_rect(),
                    pick_point: pick_pt,
                    pad_tail: [0.0, 0.0],
                };
                if rev_level == 0 && cache.measure_leaves_pso != 0 {
                    mtl_send_void_ptr1(
                        comp_enc,
                        compute_sel.set_compute_pso as *mut c_void,
                        cache.measure_leaves_pso as *mut c_void,
                    );
                    send_bytes(
                        comp_enc,
                        compute_sel.set_compute_bytes as *mut c_void,
                        (&uniform as *const GpuLevelUniform).cast::<c_void>(),
                        size_of::<GpuLevelUniform>(),
                        5,
                    );
                    send_dispatch(
                        comp_enc,
                        compute_sel.dispatch_threadgroups as *mut c_void,
                        MtlSize {
                            width: (level_cnt as usize)
                                .div_ceil(GPU_COMPUTE_WORKGROUP_SIZE as usize),
                            height: 1,
                            depth: 1,
                        },
                        tg_size,
                    );
                } else {
                    mtl_send_void_ptr1(
                        comp_enc,
                        compute_sel.set_compute_pso as *mut c_void,
                        cache.measure_pso as *mut c_void,
                    );
                    send_bytes(
                        comp_enc,
                        compute_sel.set_compute_bytes as *mut c_void,
                        (&uniform as *const GpuLevelUniform).cast::<c_void>(),
                        size_of::<GpuLevelUniform>(),
                        5,
                    );
                    send_dispatch(
                        comp_enc,
                        compute_sel.dispatch_threadgroups as *mut c_void,
                        MtlSize {
                            width: level_cnt as usize,
                            height: 1,
                            depth: 1,
                        },
                        tg_size,
                    );
                }
            }
            mtl_send_void_ptr1(
                comp_enc,
                compute_sel.set_compute_pso as *mut c_void,
                cache.solve_pso as *mut c_void,
            );
            let solve_depth_limit: usize = if depth_count > 1 {
                depth_count - 1
            } else {
                depth_count
            };
            for level_idx in 0..solve_depth_limit {
                let start_u32: u32 = level_offsets[level_idx];
                let end_u32: u32 = level_offsets[level_idx + 1];
                let level_cnt: u32 = end_u32.saturating_sub(start_u32);
                if level_cnt == 0 {
                    continue;
                }
                let uniform: GpuLevelUniform = GpuLevelUniform {
                    level_start: start_u32,
                    level_count: level_cnt,
                    node_count: node_count as u32,
                    pass_flags: 1,
                    viewport_size: viewport,
                    dt_secs: scene.get_dt_secs(),
                    reserved: 0,
                    root_boundary_rect: scene.get_root_boundary_rect(),
                    pick_point: pick_pt,
                    pad_tail: [0.0, 0.0],
                };
                send_bytes(
                    comp_enc,
                    compute_sel.set_compute_bytes as *mut c_void,
                    (&uniform as *const GpuLevelUniform).cast::<c_void>(),
                    size_of::<GpuLevelUniform>(),
                    5,
                );
                send_dispatch(
                    comp_enc,
                    compute_sel.dispatch_threadgroups as *mut c_void,
                    MtlSize {
                        width: level_cnt as usize,
                        height: 1,
                        depth: 1,
                    },
                    tg_size,
                );
            }
        }
        let flat_groups: usize = node_count.div_ceil(GPU_COMPUTE_WORKGROUP_SIZE as usize);
        let flat_uniform: GpuLevelUniform = GpuLevelUniform {
            level_start: 0,
            level_count: node_count as u32,
            node_count: node_count as u32,
            pass_flags: 2,
            viewport_size: viewport,
            dt_secs: scene.get_dt_secs(),
            reserved: 0,
            root_boundary_rect: scene.get_root_boundary_rect(),
            pick_point: pick_pt,
            pad_tail: [0.0, 0.0],
        };
        mtl_send_void_ptr1(
            comp_enc,
            compute_sel.set_compute_pso as *mut c_void,
            cache.cull_emit_pso as *mut c_void,
        );
        send_bytes(
            comp_enc,
            compute_sel.set_compute_bytes as *mut c_void,
            (&flat_uniform as *const GpuLevelUniform).cast::<c_void>(),
            size_of::<GpuLevelUniform>(),
            5,
        );
        send_dispatch(
            comp_enc,
            compute_sel.dispatch_threadgroups as *mut c_void,
            MtlSize {
                width: flat_groups,
                height: 1,
                depth: 1,
            },
            tg_size,
        );
        if scene.pick_point_value().is_some() {
            mtl_send_void_ptr1(
                comp_enc,
                compute_sel.set_compute_pso as *mut c_void,
                cache.hit_test_pso as *mut c_void,
            );
            send_buf(
                comp_enc,
                compute_sel.set_compute_buffer as *mut c_void,
                engine.get_hit_buffer_handle() as *mut c_void,
                0,
                4,
            );
            send_dispatch(
                comp_enc,
                compute_sel.dispatch_threadgroups as *mut c_void,
                MtlSize {
                    width: flat_groups,
                    height: 1,
                    depth: 1,
                },
                tg_size,
            );
        }
        mtl_send_void0(comp_enc, sel.end_encoding as *mut c_void);
    }
    let mut draw_calls: usize = 0;
    let mut gpu_compute_ns: u64 = 0;
    let mut gpu_render_ns: u64 = 0;
    let offscreen_tex: usize = engine.get_offscreen_texture_handle();
    let split_timing_cb: bool =
        readback && render_offscreen && offscreen_tex != 0 && cache.ui_render_pso != 0;
    let render_cmd_buf: *mut c_void = if split_timing_cb {
        let _: u64 = SUBMITTED_GPU_FENCE.fetch_add(1, Ordering::Release);
        let comp_wall_start: Instant = Instant::now();
        mtl_send_void0(cmd_buf, sel.commit as *mut c_void);
        mtl_send_void0(cmd_buf, sel.wait_until_completed as *mut c_void);
        let comp_wall_ns: u64 = comp_wall_start.elapsed().as_nanos() as u64;
        let c_start: f64 = mtl_send_f64_0(cmd_buf, sel.gpu_start_time as *mut c_void);
        let c_end: f64 = mtl_send_f64_0(cmd_buf, sel.gpu_end_time as *mut c_void);
        gpu_compute_ns = if c_start.is_finite() && c_end.is_finite() && c_end > c_start {
            ((c_end - c_start) * 1_000_000_000.0).round() as u64
        } else {
            comp_wall_ns.max(1)
        };
        mtl_send_ptr0(
            cache.queue as *mut c_void,
            sel.command_buffer as *mut c_void,
        )
    } else {
        cmd_buf
    };
    let mut readback_buf: *mut c_void = null_mut();
    let mut readback_total_bytes: usize = 0;
    let mut offscreen_storage_mode: usize = MTL_STORAGE_MODE_PRIVATE_GPU;
    if render_offscreen
        && offscreen_tex != 0
        && cache.ui_render_pso != 0
        && !render_cmd_buf.is_null()
    {
        let pass_cls: *mut c_void = mtl_cls_cstr(MTL_CLS_PASS_DESC);
        let pass_desc: *mut c_void = mtl_send_ptr0(pass_cls, sel.render_pass_desc as *mut c_void);
        if !pass_desc.is_null() {
            let color_atts: *mut c_void =
                mtl_send_ptr0(pass_desc, sel.color_attachments as *mut c_void);
            let att0: *mut c_void = unsafe {
                let send_idx: unsafe extern "C" fn(*mut c_void, *mut c_void, usize) -> *mut c_void =
                    transmute(objc_msgSend as *const c_void);
                send_idx(color_atts, sel.object_at_index as *mut c_void, 0)
            };
            if !att0.is_null() {
                mtl_send_void_ptr1(
                    att0,
                    sel.set_texture as *mut c_void,
                    offscreen_tex as *mut c_void,
                );
                mtl_send_void_usize(
                    att0,
                    sel.set_load_action as *mut c_void,
                    MTL_LOAD_ACTION_CLEAR,
                );
                mtl_send_void_usize(
                    att0,
                    sel.set_store_action as *mut c_void,
                    MTL_STORE_ACTION_STORE,
                );
                let clear_rgba: [f32; 4] = scene.get_clear_color().to_f32_array();
                let mtl_clear: MtlClearColor = MtlClearColor {
                    red: clear_rgba[0] as f64,
                    green: clear_rgba[1] as f64,
                    blue: clear_rgba[2] as f64,
                    alpha: clear_rgba[3] as f64,
                };
                unsafe {
                    let send_clear: unsafe extern "C" fn(*mut c_void, *mut c_void, MtlClearColor) =
                        transmute(objc_msgSend as *const c_void);
                    send_clear(att0, sel.set_clear_color as *mut c_void, mtl_clear);
                }
            }
            let render_enc: *mut c_void =
                mtl_send_ptr1(render_cmd_buf, sel.render_encoder as *mut c_void, pass_desc);
            if !render_enc.is_null() {
                mtl_send_void_ptr1(
                    render_enc,
                    sel.set_pipeline_state as *mut c_void,
                    cache.ui_render_pso as *mut c_void,
                );
                let uniform: GpuLayerUniform =
                    GpuLayerUniform::new(tex_w as f32, tex_h as f32, [0.0, 0.0]);
                unsafe {
                    let send_vbuf: unsafe extern "C" fn(
                        *mut c_void,
                        *mut c_void,
                        *mut c_void,
                        usize,
                        usize,
                    ) = transmute(objc_msgSend as *const c_void);
                    let send_vbytes: unsafe extern "C" fn(
                        *mut c_void,
                        *mut c_void,
                        *const c_void,
                        usize,
                        usize,
                    ) = transmute(objc_msgSend as *const c_void);
                    let send_ftex: unsafe extern "C" fn(
                        *mut c_void,
                        *mut c_void,
                        *mut c_void,
                        usize,
                    ) = transmute(objc_msgSend as *const c_void);
                    let send_scissor: unsafe extern "C" fn(
                        *mut c_void,
                        *mut c_void,
                        MtlScissorRect,
                    ) = transmute(objc_msgSend as *const c_void);
                    let send_indirect: unsafe extern "C" fn(
                        *mut c_void,
                        *mut c_void,
                        usize,
                        *mut c_void,
                        usize,
                    ) = transmute(objc_msgSend as *const c_void);
                    send_vbuf(
                        render_enc,
                        sel.set_vertex_buffer as *mut c_void,
                        engine.get_primitive_buffer_handle() as *mut c_void,
                        0,
                        0,
                    );
                    send_vbytes(
                        render_enc,
                        sel.set_vertex_bytes as *mut c_void,
                        (&uniform as *const GpuLayerUniform).cast::<c_void>(),
                        size_of::<GpuLayerUniform>(),
                        1,
                    );
                    if cache.dummy_r8_tex != 0 {
                        send_ftex(
                            render_enc,
                            sel.set_fragment_texture as *mut c_void,
                            cache.dummy_r8_tex as *mut c_void,
                            0,
                        );
                    }
                    if cache.dummy_rgba8_tex != 0 {
                        send_ftex(
                            render_enc,
                            sel.set_fragment_texture as *mut c_void,
                            cache.dummy_rgba8_tex as *mut c_void,
                            1,
                        );
                        send_ftex(
                            render_enc,
                            sel.set_fragment_texture as *mut c_void,
                            cache.dummy_rgba8_tex as *mut c_void,
                            2,
                        );
                        send_ftex(
                            render_enc,
                            sel.set_fragment_texture as *mut c_void,
                            cache.dummy_rgba8_tex as *mut c_void,
                            3,
                        );
                    }
                    let send_vp: unsafe extern "C" fn(*mut c_void, *mut c_void, MtlViewport) =
                        transmute(objc_msgSend as *const c_void);
                    send_vp(
                        render_enc,
                        sel.set_viewport as *mut c_void,
                        MtlViewport {
                            origin_x: 0.0,
                            origin_y: 0.0,
                            width: tex_w as f64,
                            height: tex_h as f64,
                            znear: 0.0,
                            zfar: 1.0,
                        },
                    );
                    send_scissor(
                        render_enc,
                        sel.set_scissor_rect as *mut c_void,
                        MtlScissorRect {
                            x: 0,
                            y: 0,
                            width: tex_w as usize,
                            height: tex_h as usize,
                        },
                    );
                    send_indirect(
                        render_enc,
                        compute_sel.draw_primitives_indirect as *mut c_void,
                        MTL_PRIMITIVE_TYPE_TRIANGLE,
                        engine.get_indirect_buffer_handle() as *mut c_void,
                        0,
                    );
                    draw_calls = 1;
                }
                mtl_send_void0(render_enc, sel.end_encoding as *mut c_void);
            }
            if readback && draw_calls > 0 {
                offscreen_storage_mode = mtl_send_usize0(
                    offscreen_tex as *mut c_void,
                    mtl_sel_cstr(MTL_SEL_STORAGE_MODE),
                );
                if offscreen_storage_mode == MTL_STORAGE_MODE_PRIVATE_GPU {
                    let row_bytes: usize = (tex_w as usize).saturating_mul(4);
                    let total_bytes: usize = row_bytes.saturating_mul(tex_h as usize);
                    if total_bytes > 0 {
                        let tmp_buf: *mut c_void = unsafe {
                            let send_new_len: unsafe extern "C" fn(
                                *mut c_void,
                                *mut c_void,
                                usize,
                                usize,
                            )
                                -> *mut c_void = transmute(objc_msgSend as *const c_void);
                            send_new_len(
                                cache.device as *mut c_void,
                                sel.new_buffer_with_length as *mut c_void,
                                total_bytes,
                                MTL_STORAGE_MODE_SHARED,
                            )
                        };
                        if !tmp_buf.is_null() {
                            let blit_enc: *mut c_void = mtl_send_ptr0(
                                render_cmd_buf,
                                compute_sel.blit_encoder as *mut c_void,
                            );
                            if !blit_enc.is_null() {
                                unsafe {
                                    let send_copy: unsafe extern "C" fn(
                                        *mut c_void,
                                        *mut c_void,
                                        *mut c_void,
                                        usize,
                                        usize,
                                        MtlOrigin,
                                        MtlSize,
                                        *mut c_void,
                                        usize,
                                        usize,
                                        usize,
                                    ) = transmute(objc_msgSend as *const c_void);
                                    send_copy(
                                        blit_enc,
                                        mtl_sel_cstr(MTL_SEL_COPY_FROM_TEX_TO_BUF),
                                        offscreen_tex as *mut c_void,
                                        0,
                                        0,
                                        MtlOrigin { x: 0, y: 0, z: 0 },
                                        MtlSize {
                                            width: tex_w as usize,
                                            height: tex_h as usize,
                                            depth: 1,
                                        },
                                        tmp_buf,
                                        0,
                                        row_bytes,
                                        total_bytes,
                                    );
                                }
                                mtl_send_void0(blit_enc, sel.end_encoding as *mut c_void);
                                readback_buf = tmp_buf;
                                readback_total_bytes = total_bytes;
                            } else {
                                mtl_send_void0(tmp_buf, sel.release as *mut c_void);
                            }
                        }
                    }
                } else if offscreen_storage_mode == MTL_STORAGE_MODE_MANAGED
                    && !cache.has_unified_memory
                {
                    let blit_enc: *mut c_void =
                        mtl_send_ptr0(render_cmd_buf, compute_sel.blit_encoder as *mut c_void);
                    if !blit_enc.is_null() {
                        mtl_send_void_ptr1(
                            blit_enc,
                            compute_sel.sync_resource as *mut c_void,
                            offscreen_tex as *mut c_void,
                        );
                        mtl_send_void0(blit_enc, sel.end_encoding as *mut c_void);
                    }
                }
            }
        }
    }
    if !render_cmd_buf.is_null() {
        let _: u64 = SUBMITTED_GPU_FENCE.fetch_add(1, Ordering::Release);
        let wall_start: Instant = Instant::now();
        mtl_send_void0(render_cmd_buf, sel.commit as *mut c_void);
        mtl_send_void0(render_cmd_buf, sel.wait_until_completed as *mut c_void);
        let wall_ns: u64 = wall_start.elapsed().as_nanos() as u64;
        let start_secs: f64 = mtl_send_f64_0(render_cmd_buf, sel.gpu_start_time as *mut c_void);
        let end_secs: f64 = mtl_send_f64_0(render_cmd_buf, sel.gpu_end_time as *mut c_void);
        let hw_gpu_ns: u64 =
            if start_secs.is_finite() && end_secs.is_finite() && end_secs > start_secs {
                ((end_secs - start_secs) * 1_000_000_000.0).round() as u64
            } else {
                wall_ns.max(1)
            };
        if split_timing_cb {
            gpu_render_ns = hw_gpu_ns;
        } else {
            gpu_compute_ns = hw_gpu_ns;
            gpu_render_ns = 0;
        }
    }
    LAST_GPU_COMPUTE_NS.store(gpu_compute_ns, Ordering::Release);
    if gpu_render_ns > 0 {
        LAST_GPU_RENDER_NS.store(gpu_render_ns, Ordering::Release);
    }
    let indirect_args: GpuDrawIndirectArgs =
        unsafe { (engine.indirect_contents_ptr as *const GpuDrawIndirectArgs).read() };
    let emitted_count: usize = (indirect_args.get_instance_count() as usize).min(node_count);
    let outputs: Vec<GpuLayoutNodeOutput> = if readback {
        unsafe {
            from_raw_parts(
                engine.output_contents_ptr as *const GpuLayoutNodeOutput,
                node_count,
            )
            .to_vec()
        }
    } else {
        Vec::new()
    };
    let primitives: Vec<GpuPrimitiveInstance> = if readback {
        unsafe {
            from_raw_parts(
                engine.primitive_contents_ptr as *const GpuPrimitiveInstance,
                emitted_count,
            )
            .to_vec()
        }
    } else {
        Vec::new()
    };
    let raw_hit: u32 = unsafe { (engine.hit_contents_ptr as *const u32).read() };
    let hit_node_bfs: u32 = if raw_hit == 0 {
        GPU_HIT_TEST_MISS
    } else {
        raw_hit - 1
    };
    let offscreen_non_zero_pixels: usize = if !readback_buf.is_null() && readback_total_bytes > 0 {
        let ptr: *const u8 = mtl_send_ptr0(readback_buf, sel.contents as *mut c_void).cast::<u8>();
        let mut non_zero: usize = 0;
        if !ptr.is_null() {
            let slice: &[u8] = unsafe { from_raw_parts(ptr, readback_total_bytes) };
            for chunk in slice.as_chunks::<4>().0 {
                if chunk[0] != 0 || chunk[1] != 0 || chunk[2] != 0 || chunk[3] != 0 {
                    non_zero += 1;
                }
            }
        }
        mtl_send_void0(readback_buf, sel.release as *mut c_void);
        non_zero
    } else if readback
        && render_offscreen
        && draw_calls > 0
        && offscreen_storage_mode != MTL_STORAGE_MODE_PRIVATE_GPU
    {
        metal_count_non_zero_texture_pixels(offscreen_tex, tex_w, tex_h)
    } else {
        0
    };
    unsafe { objc_autoreleasePoolPop(pool) };
    engine.total_dispatches = engine.total_dispatches.wrapping_add(1);
    Some(GpuComputeDispatchResult {
        backend_kind: GpuComputeBackendKind::MetalHardware,
        outputs,
        primitives,
        indirect_args,
        hit_node_bfs,
        gpu_compute_ns,
        gpu_render_ns,
        draw_calls,
        offscreen_non_zero_pixels,
        upload_bytes: uploaded_bytes,
    })
}

/// Encodes and commits a zero-readback Metal compute layout + indirect draw command buffer without blocking, returning `(retained_cmd_buf, draw_calls, uploaded_bytes)` for real CPU+GPU overlap (`MixedCoExec`).
///
/// # Arguments
///
/// - `&mut GpuComputeLayoutEngine` - Persistent compute engine owning resident Metal buffers.
/// - `&GpuComputeSceneInput` - Flat BFS scene descriptors.
/// - `bool` - When `true`, also encodes `drawPrimitives:indirectBuffer:` into the offscreen texture.
/// - `bool` - When `true`, uploads full node and visual buffers; when `false`, updates only root + uniforms.
///
/// # Returns
///
/// - `Option<(usize, usize, usize)>` - Retained command buffer handle, draw calls, and uploaded bytes.
#[cfg(any(target_os = "macos", target_os = "ios"))]
pub(crate) fn metal_begin_steady_compute_async(
    engine: &mut GpuComputeLayoutEngine,
    scene: &GpuComputeSceneInput,
    render_offscreen: bool,
    upload_buffers: bool,
) -> Option<(usize, usize, usize)> {
    let cache: &MetalComputePipelineCache = init_metal_compute_cache();
    if cache.device == 0
        || cache.queue == 0
        || cache.measure_pso == 0
        || cache.solve_pso == 0
        || cache.cull_emit_pso == 0
        || cache.hit_test_pso == 0
    {
        return None;
    }
    let node_count: usize = scene.get_nodes().len();
    if node_count == 0 {
        return None;
    }
    let pool: *mut c_void = unsafe { objc_autoreleasePoolPush() };
    let need_initial_upload: bool = upload_buffers
        || engine.get_allocated_node_capacity() < node_count
        || engine.get_input_buffer_handle() == 0;
    engine.ensure_metal_buffers(node_count);
    let viewport: [f32; 2] = scene.get_viewport_size();
    let tex_w: u32 = (viewport[0].round() as u32).max(1);
    let tex_h: u32 = (viewport[1].round() as u32).max(1);
    if render_offscreen {
        engine.ensure_offscreen_texture(tex_w, tex_h, cache.has_unified_memory);
    }
    if engine.get_input_buffer_handle() == 0 || engine.get_indirect_buffer_handle() == 0 {
        unsafe { objc_autoreleasePoolPop(pool) };
        return None;
    }
    let input_bytes: usize = node_count.saturating_mul(size_of::<GpuLayoutNodeInput>());
    let visual_count: usize = scene.get_visuals().len().min(node_count);
    let visual_bytes: usize = visual_count.saturating_mul(size_of::<GpuVisualStyleInput>());
    let output_bytes: usize = node_count.saturating_mul(size_of::<GpuLayoutNodeOutput>());
    let init_indirect: GpuDrawIndirectArgs = GpuDrawIndirectArgs {
        vertex_count: GPU_INDIRECT_QUAD_VERTEX_COUNT,
        instance_count: 0,
        vertex_start: 0,
        base_instance: 0,
    };
    let uploaded_bytes: usize = if need_initial_upload {
        let root_mode: u32 = scene.get_nodes()[0].get_flags_kind() & GPU_LAYOUT_MODE_MASK;
        engine.cached_uniform_row_h =
            if root_mode == 0 && scene.get_nodes()[0].get_child_count() > 64 {
                detect_uniform_grid_row_height(scene.get_nodes().as_slice(), 0)
            } else {
                0.0
            };
        unsafe {
            (engine.input_contents_ptr as *mut GpuLayoutNodeInput)
                .copy_from_nonoverlapping(scene.get_nodes().as_ptr(), node_count);
            if visual_count > 0 {
                (engine.visual_contents_ptr as *mut GpuVisualStyleInput)
                    .copy_from_nonoverlapping(scene.get_visuals().as_ptr(), visual_count);
            }
            (engine.output_contents_ptr as *mut u8).write_bytes(0, output_bytes);
            (engine.indirect_contents_ptr as *mut GpuDrawIndirectArgs).write(init_indirect);
            (engine.hit_contents_ptr as *mut u32).write(0);
        }
        input_bytes.saturating_add(visual_bytes)
    } else {
        unsafe {
            (engine.input_contents_ptr as *mut GpuLayoutNodeInput).write(scene.get_nodes()[0]);
            (engine.indirect_contents_ptr as *mut GpuDrawIndirectArgs).write(init_indirect);
            (engine.hit_contents_ptr as *mut u32).write(0);
        }
        size_of::<GpuLayoutNodeInput>()
    };
    let sel: &MetalSelectors = cached_metal_selectors();
    let compute_sel: &MetalComputeSelectors = cached_metal_compute_selectors();
    let cmd_buf: *mut c_void = mtl_send_ptr0(
        cache.queue as *mut c_void,
        sel.command_buffer as *mut c_void,
    );
    if cmd_buf.is_null() {
        unsafe { objc_autoreleasePoolPop(pool) };
        return None;
    }
    let comp_enc: *mut c_void = mtl_send_ptr0(cmd_buf, compute_sel.compute_encoder as *mut c_void);
    if comp_enc.is_null() {
        unsafe { objc_autoreleasePoolPop(pool) };
        return None;
    }
    let level_offsets: &[u32] = scene.get_level_offsets().as_slice();
    let depth_count: usize = level_offsets.len().saturating_sub(1);
    let pick_pt: [f32; 2] = scene.pick_point_value().unwrap_or([-1.0, -1.0]);
    let tg_size: MtlSize = MtlSize {
        width: GPU_COMPUTE_WORKGROUP_SIZE as usize,
        height: 1,
        depth: 1,
    };
    let nodes_slice: &[GpuLayoutNodeInput] = scene.get_nodes().as_slice();
    let flat_root_mode: u32 = nodes_slice[0].get_flags_kind() & GPU_LAYOUT_MODE_MASK;
    let flat_root_children: u32 = nodes_slice[0].get_child_count();
    let can_use_flat_root_solve: bool = depth_count == 2
        && level_offsets[1] == 1
        && cache.solve_flat_pso != 0
        && flat_root_children > 64
        && (flat_root_mode == 4
            || flat_root_mode == 5
            || flat_root_mode == 6
            || (flat_root_mode == 0 && engine.cached_uniform_row_h > 0.0));
    unsafe {
        let send_buf: unsafe extern "C" fn(*mut c_void, *mut c_void, *mut c_void, usize, usize) =
            transmute(objc_msgSend as *const c_void);
        let send_bytes: unsafe extern "C" fn(
            *mut c_void,
            *mut c_void,
            *const c_void,
            usize,
            usize,
        ) = transmute(objc_msgSend as *const c_void);
        let send_dispatch: unsafe extern "C" fn(*mut c_void, *mut c_void, MtlSize, MtlSize) =
            transmute(objc_msgSend as *const c_void);
        send_buf(
            comp_enc,
            compute_sel.set_compute_buffer as *mut c_void,
            engine.get_input_buffer_handle() as *mut c_void,
            0,
            0,
        );
        send_buf(
            comp_enc,
            compute_sel.set_compute_buffer as *mut c_void,
            engine.get_output_buffer_handle() as *mut c_void,
            0,
            1,
        );
        send_buf(
            comp_enc,
            compute_sel.set_compute_buffer as *mut c_void,
            engine.get_visual_buffer_handle() as *mut c_void,
            0,
            2,
        );
        send_buf(
            comp_enc,
            compute_sel.set_compute_buffer as *mut c_void,
            engine.get_primitive_buffer_handle() as *mut c_void,
            0,
            3,
        );
        send_buf(
            comp_enc,
            compute_sel.set_compute_buffer as *mut c_void,
            engine.get_indirect_buffer_handle() as *mut c_void,
            0,
            4,
        );
        if can_use_flat_root_solve {
            let flat_solve_uniform: GpuLevelUniform = GpuLevelUniform {
                level_start: 0,
                level_count: flat_root_children,
                node_count: node_count as u32,
                pass_flags: 1,
                viewport_size: viewport,
                dt_secs: scene.get_dt_secs(),
                reserved: 0,
                root_boundary_rect: scene.get_root_boundary_rect(),
                pick_point: pick_pt,
                pad_tail: [engine.cached_uniform_row_h, 0.0],
            };
            mtl_send_void_ptr1(
                comp_enc,
                compute_sel.set_compute_pso as *mut c_void,
                cache.solve_flat_pso as *mut c_void,
            );
            send_bytes(
                comp_enc,
                compute_sel.set_compute_bytes as *mut c_void,
                (&flat_solve_uniform as *const GpuLevelUniform).cast::<c_void>(),
                size_of::<GpuLevelUniform>(),
                5,
            );
            send_dispatch(
                comp_enc,
                compute_sel.dispatch_threadgroups as *mut c_void,
                MtlSize {
                    width: (flat_root_children as usize)
                        .div_ceil(GPU_COMPUTE_WORKGROUP_SIZE as usize),
                    height: 1,
                    depth: 1,
                },
                tg_size,
            );
        } else {
            mtl_send_void_ptr1(
                comp_enc,
                compute_sel.set_compute_pso as *mut c_void,
                cache.solve_pso as *mut c_void,
            );
            let solve_depth_limit: usize = if depth_count > 1 {
                depth_count - 1
            } else {
                depth_count
            };
            for level_idx in 0..solve_depth_limit {
                let start_u32: u32 = level_offsets[level_idx];
                let end_u32: u32 = level_offsets[level_idx + 1];
                let level_cnt: u32 = end_u32.saturating_sub(start_u32);
                if level_cnt == 0 {
                    continue;
                }
                let uniform: GpuLevelUniform = GpuLevelUniform {
                    level_start: start_u32,
                    level_count: level_cnt,
                    node_count: node_count as u32,
                    pass_flags: 1,
                    viewport_size: viewport,
                    dt_secs: scene.get_dt_secs(),
                    reserved: 0,
                    root_boundary_rect: scene.get_root_boundary_rect(),
                    pick_point: pick_pt,
                    pad_tail: [0.0, 0.0],
                };
                send_bytes(
                    comp_enc,
                    compute_sel.set_compute_bytes as *mut c_void,
                    (&uniform as *const GpuLevelUniform).cast::<c_void>(),
                    size_of::<GpuLevelUniform>(),
                    5,
                );
                send_dispatch(
                    comp_enc,
                    compute_sel.dispatch_threadgroups as *mut c_void,
                    MtlSize {
                        width: level_cnt as usize,
                        height: 1,
                        depth: 1,
                    },
                    tg_size,
                );
            }
        }
        let flat_groups: usize = node_count.div_ceil(GPU_COMPUTE_WORKGROUP_SIZE as usize);
        let flat_uniform: GpuLevelUniform = GpuLevelUniform {
            level_start: 0,
            level_count: node_count as u32,
            node_count: node_count as u32,
            pass_flags: 2,
            viewport_size: viewport,
            dt_secs: scene.get_dt_secs(),
            reserved: 0,
            root_boundary_rect: scene.get_root_boundary_rect(),
            pick_point: pick_pt,
            pad_tail: [0.0, 0.0],
        };
        mtl_send_void_ptr1(
            comp_enc,
            compute_sel.set_compute_pso as *mut c_void,
            cache.cull_emit_pso as *mut c_void,
        );
        send_bytes(
            comp_enc,
            compute_sel.set_compute_bytes as *mut c_void,
            (&flat_uniform as *const GpuLevelUniform).cast::<c_void>(),
            size_of::<GpuLevelUniform>(),
            5,
        );
        send_dispatch(
            comp_enc,
            compute_sel.dispatch_threadgroups as *mut c_void,
            MtlSize {
                width: flat_groups,
                height: 1,
                depth: 1,
            },
            tg_size,
        );
        mtl_send_void0(comp_enc, sel.end_encoding as *mut c_void);
    }
    let mut draw_calls: usize = 0;
    let offscreen_tex: usize = engine.get_offscreen_texture_handle();
    if render_offscreen && offscreen_tex != 0 && cache.ui_render_pso != 0 {
        let pass_cls: *mut c_void = mtl_cls_cstr(MTL_CLS_PASS_DESC);
        let pass_desc: *mut c_void = mtl_send_ptr0(pass_cls, sel.render_pass_desc as *mut c_void);
        if !pass_desc.is_null() {
            let color_atts: *mut c_void =
                mtl_send_ptr0(pass_desc, sel.color_attachments as *mut c_void);
            let att0: *mut c_void = unsafe {
                let send_idx: unsafe extern "C" fn(*mut c_void, *mut c_void, usize) -> *mut c_void =
                    transmute(objc_msgSend as *const c_void);
                send_idx(color_atts, sel.object_at_index as *mut c_void, 0)
            };
            if !att0.is_null() {
                mtl_send_void_ptr1(
                    att0,
                    sel.set_texture as *mut c_void,
                    offscreen_tex as *mut c_void,
                );
                mtl_send_void_usize(
                    att0,
                    sel.set_load_action as *mut c_void,
                    MTL_LOAD_ACTION_CLEAR,
                );
                mtl_send_void_usize(
                    att0,
                    sel.set_store_action as *mut c_void,
                    MTL_STORE_ACTION_STORE,
                );
            }
            let render_enc: *mut c_void =
                mtl_send_ptr1(cmd_buf, sel.render_encoder as *mut c_void, pass_desc);
            if !render_enc.is_null() {
                mtl_send_void_ptr1(
                    render_enc,
                    sel.set_pipeline_state as *mut c_void,
                    cache.ui_render_pso as *mut c_void,
                );
                let uniform: GpuLayerUniform =
                    GpuLayerUniform::new(tex_w as f32, tex_h as f32, [0.0, 0.0]);
                unsafe {
                    let send_vbuf: unsafe extern "C" fn(
                        *mut c_void,
                        *mut c_void,
                        *mut c_void,
                        usize,
                        usize,
                    ) = transmute(objc_msgSend as *const c_void);
                    let send_vbytes: unsafe extern "C" fn(
                        *mut c_void,
                        *mut c_void,
                        *const c_void,
                        usize,
                        usize,
                    ) = transmute(objc_msgSend as *const c_void);
                    let send_ftex: unsafe extern "C" fn(
                        *mut c_void,
                        *mut c_void,
                        *mut c_void,
                        usize,
                    ) = transmute(objc_msgSend as *const c_void);
                    let send_scissor: unsafe extern "C" fn(
                        *mut c_void,
                        *mut c_void,
                        MtlScissorRect,
                    ) = transmute(objc_msgSend as *const c_void);
                    let send_indirect: unsafe extern "C" fn(
                        *mut c_void,
                        *mut c_void,
                        usize,
                        *mut c_void,
                        usize,
                    ) = transmute(objc_msgSend as *const c_void);
                    send_vbuf(
                        render_enc,
                        sel.set_vertex_buffer as *mut c_void,
                        engine.get_primitive_buffer_handle() as *mut c_void,
                        0,
                        0,
                    );
                    send_vbytes(
                        render_enc,
                        sel.set_vertex_bytes as *mut c_void,
                        (&uniform as *const GpuLayerUniform).cast::<c_void>(),
                        size_of::<GpuLayerUniform>(),
                        1,
                    );
                    if cache.dummy_r8_tex != 0 {
                        send_ftex(
                            render_enc,
                            sel.set_fragment_texture as *mut c_void,
                            cache.dummy_r8_tex as *mut c_void,
                            0,
                        );
                    }
                    if cache.dummy_rgba8_tex != 0 {
                        send_ftex(
                            render_enc,
                            sel.set_fragment_texture as *mut c_void,
                            cache.dummy_rgba8_tex as *mut c_void,
                            1,
                        );
                        send_ftex(
                            render_enc,
                            sel.set_fragment_texture as *mut c_void,
                            cache.dummy_rgba8_tex as *mut c_void,
                            2,
                        );
                        send_ftex(
                            render_enc,
                            sel.set_fragment_texture as *mut c_void,
                            cache.dummy_rgba8_tex as *mut c_void,
                            3,
                        );
                    }
                    let send_vp: unsafe extern "C" fn(*mut c_void, *mut c_void, MtlViewport) =
                        transmute(objc_msgSend as *const c_void);
                    send_vp(
                        render_enc,
                        sel.set_viewport as *mut c_void,
                        MtlViewport {
                            origin_x: 0.0,
                            origin_y: 0.0,
                            width: tex_w as f64,
                            height: tex_h as f64,
                            znear: 0.0,
                            zfar: 1.0,
                        },
                    );
                    send_scissor(
                        render_enc,
                        sel.set_scissor_rect as *mut c_void,
                        MtlScissorRect {
                            x: 0,
                            y: 0,
                            width: tex_w as usize,
                            height: tex_h as usize,
                        },
                    );
                    send_indirect(
                        render_enc,
                        compute_sel.draw_primitives_indirect as *mut c_void,
                        MTL_PRIMITIVE_TYPE_TRIANGLE,
                        engine.get_indirect_buffer_handle() as *mut c_void,
                        0,
                    );
                    draw_calls = 1;
                }
                mtl_send_void0(render_enc, sel.end_encoding as *mut c_void);
            }
        }
    }
    let retained: usize = mtl_retain_handle(cmd_buf as usize);
    let _: u64 = SUBMITTED_GPU_FENCE.fetch_add(1, Ordering::Release);
    mtl_send_void0(cmd_buf, sel.commit as *mut c_void);
    unsafe { objc_autoreleasePoolPop(pool) };
    Some((retained, draw_calls, uploaded_bytes))
}

/// Awaits completion of a Metal command buffer submitted by `metal_begin_steady_compute_async`, releases it, and returns exact hardware GPU timing.
///
/// # Arguments
///
/// - `&mut GpuComputeLayoutEngine` - Compute engine owning the indirect args buffer.
/// - `(usize, usize, usize)` - Tuple `(retained_cmd_buf, draw_calls, uploaded_bytes)`.
///
/// # Returns
///
/// - `GpuComputeDispatchResult` - Hardware GPU execution telemetry without CPU readback.
#[cfg(any(target_os = "macos", target_os = "ios"))]
pub(crate) fn metal_finish_steady_compute_async(
    engine: &mut GpuComputeLayoutEngine,
    in_flight: (usize, usize, usize),
) -> GpuComputeDispatchResult {
    let (cmd_handle, draw_calls, uploaded_bytes): (usize, usize, usize) = in_flight;
    if cmd_handle == 0 {
        return GpuComputeDispatchResult::default();
    }
    let sel: &MetalSelectors = cached_metal_selectors();
    let cmd_buf: *mut c_void = cmd_handle as *mut c_void;
    let wall_start: Instant = Instant::now();
    mtl_send_void0(cmd_buf, sel.wait_until_completed as *mut c_void);
    let wall_ns: u64 = wall_start.elapsed().as_nanos() as u64;
    let start_secs: f64 = mtl_send_f64_0(cmd_buf, sel.gpu_start_time as *mut c_void);
    let end_secs: f64 = mtl_send_f64_0(cmd_buf, sel.gpu_end_time as *mut c_void);
    let hw_gpu_ns: u64 = if start_secs.is_finite() && end_secs.is_finite() && end_secs > start_secs
    {
        ((end_secs - start_secs) * 1_000_000_000.0).round() as u64
    } else {
        wall_ns.max(1)
    };
    mtl_send_void0(cmd_buf, sel.release as *mut c_void);
    LAST_GPU_COMPUTE_NS.store(hw_gpu_ns, Ordering::Release);
    let indirect_args: GpuDrawIndirectArgs =
        unsafe { (engine.indirect_contents_ptr as *const GpuDrawIndirectArgs).read() };
    engine.total_dispatches = engine.total_dispatches.wrapping_add(1);
    GpuComputeDispatchResult {
        backend_kind: GpuComputeBackendKind::MetalHardware,
        outputs: Vec::new(),
        primitives: Vec::new(),
        indirect_args,
        hit_node_bfs: GPU_HIT_TEST_MISS,
        gpu_compute_ns: hw_gpu_ns,
        gpu_render_ns: 0,
        draw_calls,
        offscreen_non_zero_pixels: 0,
        upload_bytes: uploaded_bytes,
    }
}

/// Allocates a GPU-private `MTLBuffer` (`MTLResourceStorageModePrivate`) of `byte_len` bytes.
///
/// # Arguments
///
/// - `usize` - Retained `id<MTLDevice>` handle.
/// - `usize` - Required capacity in bytes (`>= 16`).
///
/// # Returns
///
/// - `usize` - Retained GPU-private `id<MTLBuffer>` handle (`0` on failure).
#[cfg(any(target_os = "macos", target_os = "ios"))]
fn metal_alloc_private_buffer(device_handle: usize, byte_len: usize) -> usize {
    if device_handle == 0 {
        return 0;
    }
    let sel: &MetalSelectors = cached_metal_selectors();
    let alloc_bytes: usize = byte_len.max(16);
    unsafe {
        let send_new_len: unsafe extern "C" fn(
            *mut c_void,
            *mut c_void,
            usize,
            usize,
        ) -> *mut c_void = transmute(objc_msgSend as *const c_void);
        let buf: *mut c_void = send_new_len(
            device_handle as *mut c_void,
            sel.new_buffer_with_length as *mut c_void,
            alloc_bytes,
            MTL_RESOURCE_STORAGE_MODE_PRIVATE,
        );
        buf as usize
    }
}

/// Uploads coalesced `DirtyBufferSpan` byte ranges from `primitives` into a GPU-private `MTLBuffer` via `MTLBlitCommandEncoder`.
///
/// # Arguments
///
/// - `&mut GpuComputeLayoutEngine` - Compute engine owning persistent ping-pong staging and private GPU buffers.
/// - `&[GpuPrimitiveInstance]` - Source frame primitive array (`64` bytes per entry).
/// - `&[DirtyBufferSpan]` - Coalesced dirty byte ranges produced by `DirtySpanCoalescer`.
/// - `usize` - Ping-pong staging slot index (`0` or `1`).
/// - `bool` - When `true`, blocks on `waitUntilCompleted` (`in_flight = 1`); when `false`, returns retained command buffer handle for `in_flight = 2`.
///
/// # Returns
///
/// - `Option<(usize, u64)>` - Tuple `(retained_cmd_buf_or_zero, gpu_exec_ns)` on hardware Metal, or `None` on setup failure.
#[cfg(any(target_os = "macos", target_os = "ios"))]
pub(crate) fn metal_upload_primitive_spans(
    engine: &mut GpuComputeLayoutEngine,
    primitives: &[GpuPrimitiveInstance],
    spans: &[DirtyBufferSpan],
    slot: usize,
    wait_sync: bool,
) -> Option<(usize, u64)> {
    let cache: &MetalComputePipelineCache = init_metal_compute_cache();
    if cache.device == 0 || cache.queue == 0 || primitives.is_empty() {
        return None;
    }
    let total_bytes: usize = primitives
        .len()
        .saturating_mul(size_of::<GpuPrimitiveInstance>());
    let GpuComputeLayoutEngine {
        upload_staging_handles,
        upload_staging_ptrs,
        upload_private_handle,
        upload_capacity_bytes,
        ..
    } = engine;
    if *upload_capacity_bytes < total_bytes
        || upload_staging_handles[0] == 0
        || upload_staging_handles[1] == 0
        || *upload_private_handle == 0
    {
        release_native_gpu_object(*upload_private_handle);
        release_native_gpu_object(upload_staging_handles[1]);
        release_native_gpu_object(upload_staging_handles[0]);
        let next_cap: usize = total_bytes.next_power_of_two().max(4096);
        let (h0, p0): (usize, usize) = metal_alloc_shared_buffer(cache.device, next_cap);
        let (h1, p1): (usize, usize) = metal_alloc_shared_buffer(cache.device, next_cap);
        let priv_h: usize = metal_alloc_private_buffer(cache.device, next_cap);
        upload_staging_handles[0] = h0;
        upload_staging_handles[1] = h1;
        upload_staging_ptrs[0] = p0;
        upload_staging_ptrs[1] = p1;
        *upload_private_handle = priv_h;
        *upload_capacity_bytes = next_cap;
    }
    let ring_slot: usize = slot & 1;
    let stage_handle: usize = upload_staging_handles[ring_slot];
    let stage_ptr: usize = upload_staging_ptrs[ring_slot];
    let priv_handle: usize = *upload_private_handle;
    if stage_handle == 0 || stage_ptr == 0 || priv_handle == 0 {
        return None;
    }
    let sel: &MetalSelectors = cached_metal_selectors();
    let compute_sel: &MetalComputeSelectors = cached_metal_compute_selectors();
    let pool: *mut c_void = unsafe { objc_autoreleasePoolPush() };
    let cmd_buf: *mut c_void = mtl_send_ptr0(
        cache.queue as *mut c_void,
        sel.command_buffer as *mut c_void,
    );
    if cmd_buf.is_null() {
        unsafe { objc_autoreleasePoolPop(pool) };
        return None;
    }
    let blit_enc: *mut c_void = mtl_send_ptr0(cmd_buf, compute_sel.blit_encoder as *mut c_void);
    if blit_enc.is_null() {
        unsafe { objc_autoreleasePoolPop(pool) };
        return None;
    }
    let src_base: *const u8 = primitives.as_ptr().cast::<u8>();
    let dst_base: *mut u8 = stage_ptr as *mut u8;
    unsafe {
        let send_copy: unsafe extern "C" fn(
            *mut c_void,
            *mut c_void,
            *mut c_void,
            usize,
            *mut c_void,
            usize,
            usize,
        ) = transmute(objc_msgSend as *const c_void);
        for span in spans.iter() {
            let offset: usize = span.get_byte_offset();
            let byte_len: usize = span.get_byte_len().min(total_bytes.saturating_sub(offset));
            if byte_len == 0 {
                continue;
            }
            dst_base
                .add(offset)
                .copy_from_nonoverlapping(src_base.add(offset), byte_len);
            send_copy(
                blit_enc,
                compute_sel.copy_from_buffer as *mut c_void,
                stage_handle as *mut c_void,
                offset,
                priv_handle as *mut c_void,
                offset,
                byte_len,
            );
        }
    }
    mtl_send_void0(blit_enc, sel.end_encoding as *mut c_void);
    let _: u64 = SUBMITTED_GPU_FENCE.fetch_add(1, Ordering::Release);
    if wait_sync {
        let wall_start: Instant = Instant::now();
        mtl_send_void0(cmd_buf, sel.commit as *mut c_void);
        mtl_send_void0(cmd_buf, sel.wait_until_completed as *mut c_void);
        let wall_ns: u64 = wall_start.elapsed().as_nanos() as u64;
        let start_secs: f64 = mtl_send_f64_0(cmd_buf, sel.gpu_start_time as *mut c_void);
        let end_secs: f64 = mtl_send_f64_0(cmd_buf, sel.gpu_end_time as *mut c_void);
        let hw_gpu_ns: u64 =
            if start_secs.is_finite() && end_secs.is_finite() && end_secs > start_secs {
                ((end_secs - start_secs) * 1_000_000_000.0).round() as u64
            } else {
                wall_ns.max(1)
            };
        unsafe { objc_autoreleasePoolPop(pool) };
        Some((0, hw_gpu_ns))
    } else {
        let retained: usize = mtl_retain_handle(cmd_buf as usize);
        mtl_send_void0(cmd_buf, sel.commit as *mut c_void);
        unsafe { objc_autoreleasePoolPop(pool) };
        Some((retained, 0))
    }
}

/// Awaits completion of an async Metal blit command buffer returned by `metal_upload_primitive_spans` and releases it.
///
/// # Arguments
///
/// - `usize` - Retained `id<MTLCommandBuffer>` handle.
///
/// # Returns
///
/// - `u64` - Hardware GPU execution duration in nanoseconds.
#[cfg(any(target_os = "macos", target_os = "ios"))]
pub(crate) fn metal_finish_upload_async(cmd_handle: usize) -> u64 {
    if cmd_handle == 0 {
        return 0;
    }
    let sel: &MetalSelectors = cached_metal_selectors();
    let cmd_buf: *mut c_void = cmd_handle as *mut c_void;
    let wall_start: Instant = Instant::now();
    mtl_send_void0(cmd_buf, sel.wait_until_completed as *mut c_void);
    let wall_ns: u64 = wall_start.elapsed().as_nanos() as u64;
    let start_secs: f64 = mtl_send_f64_0(cmd_buf, sel.gpu_start_time as *mut c_void);
    let end_secs: f64 = mtl_send_f64_0(cmd_buf, sel.gpu_end_time as *mut c_void);
    let hw_gpu_ns: u64 = if start_secs.is_finite() && end_secs.is_finite() && end_secs > start_secs
    {
        ((end_secs - start_secs) * 1_000_000_000.0).round() as u64
    } else {
        wall_ns.max(1)
    };
    mtl_send_void0(cmd_buf, sel.release as *mut c_void);
    hw_gpu_ns
}
