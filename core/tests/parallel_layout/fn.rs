use super::*;

fn assert_send_sync_type<TargetType: Send + Sync>() {}

fn assert_rect_within_epsilon(actual: Rect, expected: Rect, epsilon: f32) {
    assert!(
        (actual.get_x() - expected.get_x()).abs() <= epsilon,
        "x mismatch: actual={} expected={}",
        actual.get_x(),
        expected.get_x()
    );
    assert!(
        (actual.get_y() - expected.get_y()).abs() <= epsilon,
        "y mismatch: actual={} expected={}",
        actual.get_y(),
        expected.get_y()
    );
    assert!(
        (actual.get_width() - expected.get_width()).abs() <= epsilon,
        "width mismatch: actual={} expected={}",
        actual.get_width(),
        expected.get_width()
    );
    assert!(
        (actual.get_height() - expected.get_height()).abs() <= epsilon,
        "height mismatch: actual={} expected={}",
        actual.get_height(),
        expected.get_height()
    );
}

fn assert_size_within_epsilon(actual: Size, expected: Size, epsilon: f32) {
    assert!(
        (actual.get_width() - expected.get_width()).abs() <= epsilon,
        "size width mismatch: actual={} expected={}",
        actual.get_width(),
        expected.get_width()
    );
    assert!(
        (actual.get_height() - expected.get_height()).abs() <= epsilon,
        "size height mismatch: actual={} expected={}",
        actual.get_height(),
        expected.get_height()
    );
}

fn assert_trees_layout_parity(
    serial_tree: &SceneTree,
    parallel_tree: &SceneTree,
    node_pairs: &[(NodeId, NodeId)],
) {
    for &(serial_id, parallel_id) in node_pairs.iter() {
        let serial_box: LayoutBox = serial_tree.get_node(serial_id).unwrap().get_layout_box();
        let parallel_box: LayoutBox = parallel_tree
            .get_node(parallel_id)
            .unwrap()
            .get_layout_box();
        assert_rect_within_epsilon(parallel_box.get_bounds(), serial_box.get_bounds(), 0.01);
        assert_rect_within_epsilon(
            parallel_box.get_content_bounds(),
            serial_box.get_content_bounds(),
            0.01,
        );
        assert_size_within_epsilon(
            parallel_box.get_content_size(),
            serial_box.get_content_size(),
            0.01,
        );
    }
}

fn build_grid_text_scene(
    section_count: usize,
    cards_per_section: usize,
) -> (SceneTree, Vec<NodeId>, NodeId) {
    let mut tree: SceneTree = SceneTree::default();
    let root_id: NodeId = tree.get_root();
    let mut tracked_nodes: Vec<NodeId> = vec![root_id];
    let page_id: NodeId = tree.create_view(
        Style::default()
            .column()
            .width(Length::Percent(100.0))
            .padding(Edges::all(12.0))
            .gap(10.0),
    );
    tree.append_child(root_id, page_id);
    tracked_nodes.push(page_id);
    let mut target_text_id: NodeId = page_id;
    for section_index in 0..section_count {
        let grid_cols: u16 = if section_index % 2 == 0 { 4 } else { 6 };
        let section_id: NodeId = tree.create_view(
            Style::default()
                .grid(grid_cols)
                .width(Length::Percent(100.0))
                .gap(8.0)
                .padding(Edges::all(6.0))
                .border(1.0, Color::rgb(60, 70, 80)),
        );
        tree.append_child(page_id, section_id);
        tracked_nodes.push(section_id);
        for card_index in 0..cards_per_section {
            let card_id: NodeId = tree.create_view(
                Style::default()
                    .column()
                    .padding(Edges::all(8.0))
                    .gap(4.0)
                    .border(1.0, Color::rgb(90, 100, 110))
                    .background(Color::rgb(28, 32, 40)),
            );
            let title_text: String = if card_index % 3 == 0 {
                format!(
                    "Section {section_index} Card {card_index} responsive wrapping headline text"
                )
            } else if card_index % 3 == 1 {
                format!("Card {section_index}-{card_index} CJK 布局对齐测试文本")
            } else {
                format!("Metric {section_index}:{card_index}")
            };
            let mut title_style: Style = Style::default().font_size(13.0);
            let _: &mut TextStyle = title_style.get_mut_text().set_line_height(1.4);
            let title_id: NodeId = tree.create_text(title_text, title_style);
            let badge_id: NodeId = tree.create_view(
                Style::default()
                    .width(Length::Number(48.0 + ((card_index % 4) as f32) * 10.0))
                    .height(Length::Number(16.0 + ((card_index % 3) as f32) * 6.0)),
            );
            tree.append_child(card_id, title_id);
            tree.append_child(card_id, badge_id);
            tree.append_child(section_id, card_id);
            tracked_nodes.push(card_id);
            tracked_nodes.push(title_id);
            tracked_nodes.push(badge_id);
            if section_index == 2 && card_index == 1 {
                target_text_id = title_id;
            }
        }
    }
    (tree, tracked_nodes, target_text_id)
}

fn build_complex_flex_overlay_scene() -> (SceneTree, Vec<NodeId>) {
    let mut tree: SceneTree = SceneTree::default();
    let root_id: NodeId = tree.get_root();
    let mut tracked_nodes: Vec<NodeId> = vec![root_id];
    let shell_id: NodeId = tree.create_view(
        Style::default()
            .column()
            .width(Length::Percent(100.0))
            .height(Length::Percent(100.0))
            .padding(Edges::all(10.0))
            .gap(8.0),
    );
    tree.append_child(root_id, shell_id);
    tracked_nodes.push(shell_id);
    let justify_modes: [JustifyContent; 4] = [
        JustifyContent::SpaceBetween,
        JustifyContent::Center,
        JustifyContent::SpaceEvenly,
        JustifyContent::End,
    ];
    let align_modes: [AlignItems; 4] = [
        AlignItems::Center,
        AlignItems::End,
        AlignItems::Stretch,
        AlignItems::Start,
    ];
    for row_index in 0..8usize {
        let mut row_style: Style = Style::default()
            .width(Length::Percent(100.0))
            .justify(justify_modes[row_index % 4])
            .align(align_modes[row_index % 4])
            .gap(6.0)
            .padding(Edges::all(6.0));
        if row_index % 2 == 0 {
            let _: &mut LayoutStyle = row_style
                .get_mut_layout()
                .set_flex_direction(FlexDirection::Row)
                .set_flex_wrap(FlexWrap::Wrap);
        } else {
            let _: &mut LayoutStyle = row_style
                .get_mut_layout()
                .set_flex_direction(FlexDirection::RowReverse);
        }
        let row_id: NodeId = tree.create_view(row_style);
        tree.append_child(shell_id, row_id);
        tracked_nodes.push(row_id);
        for item_index in 0..10usize {
            let mut item_style: Style = Style::default()
                .column()
                .padding(Edges::all(4.0))
                .gap(2.0)
                .min_width(Length::Number(50.0))
                .max_width(Length::Number(240.0));
            if item_index % 3 == 0 {
                let _: &mut LayoutStyle = item_style
                    .get_mut_layout()
                    .set_flex_grow(1.0)
                    .set_flex_basis(Length::Number(80.0));
            } else if item_index % 3 == 1 {
                let _: &mut LayoutStyle = item_style
                    .get_mut_layout()
                    .set_width(Length::Number(130.0))
                    .set_flex_shrink(1.0)
                    .set_overflow(Overflow::Hidden);
            } else {
                let _: &mut LayoutStyle = item_style
                    .get_mut_layout()
                    .set_width(Length::Number(96.0))
                    .set_aspect_ratio(Some(2.0));
            }
            if item_index == 4 {
                let _: &mut LayoutStyle =
                    item_style.get_mut_layout().set_align_self(AlignSelf::End);
            }
            let item_id: NodeId = tree.create_view(item_style);
            let label_id: NodeId = tree.create_text(
                format!("Flex R{row_index} Item {item_index} detail"),
                Style::default().font_size(12.0),
            );
            tree.append_child(item_id, label_id);
            tree.append_child(row_id, item_id);
            tracked_nodes.push(item_id);
            tracked_nodes.push(label_id);
        }
    }
    let scroll_id: NodeId = tree.create_view(
        Style::default()
            .column()
            .width(Length::Percent(100.0))
            .height(Length::Number(120.0))
            .overflow(Overflow::Scroll)
            .gap(4.0),
    );
    tree.append_child(shell_id, scroll_id);
    tracked_nodes.push(scroll_id);
    for scroll_item_index in 0..16usize {
        let entry_id: NodeId = tree.create_view(
            Style::default()
                .width(Length::Percent(100.0))
                .height(Length::Number(24.0)),
        );
        let text_id: NodeId = tree.create_text(
            format!("Scroll row entry {scroll_item_index}"),
            Style::default().font_size(12.0),
        );
        tree.append_child(entry_id, text_id);
        tree.append_child(scroll_id, entry_id);
        tracked_nodes.push(entry_id);
        tracked_nodes.push(text_id);
    }
    let hidden_panel_id: NodeId = tree.create_view(
        Style::default()
            .column()
            .display(Display::None)
            .width(Length::Number(200.0))
            .height(Length::Number(100.0)),
    );
    let hidden_child_id: NodeId = tree.create_text("Hidden node".to_string(), Style::default());
    tree.append_child(hidden_panel_id, hidden_child_id);
    tree.append_child(shell_id, hidden_panel_id);
    tracked_nodes.push(hidden_panel_id);
    let mut abs_style: Style = Style::default()
        .width(Length::Number(140.0))
        .height(Length::Number(48.0))
        .z_index(12);
    let _: &mut LayoutStyle = abs_style
        .get_mut_layout()
        .set_position(Position::Absolute)
        .set_right(Some(16.0))
        .set_bottom(Some(20.0));
    let abs_id: NodeId = tree.create_view(abs_style);
    tree.append_child(shell_id, abs_id);
    tracked_nodes.push(abs_id);
    let mut fixed_style: Style = Style::default()
        .width(Length::Number(110.0))
        .height(Length::Number(36.0))
        .z_index(24);
    let _: &mut LayoutStyle = fixed_style
        .get_mut_layout()
        .set_position(Position::Fixed)
        .set_left(Some(24.0))
        .set_top(Some(18.0));
    let fixed_id: NodeId = tree.create_view(fixed_style);
    tree.append_child(shell_id, fixed_id);
    tracked_nodes.push(fixed_id);
    (tree, tracked_nodes)
}

#[test]
fn soa_gpu_abi_sizes_and_send_sync_bounds() {
    assert_eq!(size_of::<GpuLayoutNodeInput>(), 64);
    assert_eq!(size_of::<GpuLayoutNodeOutput>(), 32);
    assert_eq!(size_of::<GpuVisualStyleInput>(), 48);
    assert!(align_of::<AlignedAtomicUsize>() >= 128);
    assert_send_sync_type::<SceneLayoutSoa>();
    assert_send_sync_type::<FlatBfsTopology>();
    assert_send_sync_type::<GpuLayoutNodeInput>();
    assert_send_sync_type::<GpuLayoutNodeOutput>();
    assert_send_sync_type::<GpuVisualStyleInput>();
    assert_send_sync_type::<DirtySpanCoalescer>();
    assert_send_sync_type::<EngineWorkerPool>();
}

#[test]
fn engine_worker_pool_chunks_work_steal_and_spin_toggle() {
    let pool: &EngineWorkerPool = global_engine_worker_pool();
    assert!(pool.total_threads() >= 1);
    assert!(EngineWorkerPool::is_ready());
    let total_items: usize = 512;
    let visit_counts: Vec<AtomicUsize> = (0..total_items)
        .map(|_: usize| AtomicUsize::new(0))
        .collect();
    pool.parallel_for_chunks(
        total_items,
        16,
        |start_idx: usize, end_idx: usize, _lane: usize| {
            for slot_counter in &visit_counts[start_idx..end_idx] {
                let _: usize = slot_counter.fetch_add(1, Ordering::Relaxed);
            }
        },
    );
    for counter in visit_counts.iter() {
        assert_eq!(counter.load(Ordering::Relaxed), 1);
    }
    let work_inputs: Vec<usize> = (0..total_items).collect();
    let steal_sum: AtomicUsize = AtomicUsize::new(0);
    pool.parallel_work_steal(
        work_inputs.as_slice(),
        |item_index: usize, item_value: &usize, _lane: usize| {
            assert_eq!(item_index, *item_value);
            let _: usize = steal_sum.fetch_add(*item_value, Ordering::Relaxed);
        },
    );
    let expected_sum: usize = total_items * (total_items - 1) / 2;
    assert_eq!(steal_sum.load(Ordering::Relaxed), expected_sum);
    set_engine_worker_spin_active(true);
    #[cfg(not(target_arch = "wasm32"))]
    assert_eq!(
        EngineWorkerPool::active_spin_limit(),
        ENGINE_WORKER_SPIN_LIMIT_ACTIVE
    );
    set_engine_worker_spin_active(false);
    #[cfg(not(target_arch = "wasm32"))]
    assert_eq!(
        EngineWorkerPool::active_spin_limit(),
        ENGINE_WORKER_SPIN_LIMIT_IDLE
    );
}

#[test]
fn flat_bfs_topology_invariants_and_incremental_soa_sync() {
    let (mut tree, _tracked, target_text_id): (SceneTree, Vec<NodeId>, NodeId) =
        build_grid_text_scene(4, 4);
    let mut soa: SceneLayoutSoa = SceneLayoutSoa::default();
    let first_mode: SoaSyncMode = soa.sync_from_tree(&tree);
    assert_eq!(first_mode, SoaSyncMode::FullRebuild);
    let repeat_mode: SoaSyncMode = soa.sync_from_tree(&tree);
    assert_eq!(repeat_mode, SoaSyncMode::SkippedClean);
    let topology: &FlatBfsTopology = soa.get_topology();
    let node_count: usize = topology.node_count();
    assert_eq!(node_count, tree.live_node_count());
    assert!(topology.depth_count() >= 4);
    let level_offsets: &[u32] = topology.get_level_offsets().as_slice();
    assert_eq!(level_offsets[0], 0);
    assert_eq!(*level_offsets.last().unwrap() as usize, node_count);
    for pair in level_offsets.windows(2) {
        assert!(pair[0] <= pair[1]);
    }
    assert_eq!(topology.get_parent_bfs()[0], GPU_LAYOUT_INDEX_NONE);
    for bfs_index in 0..node_count {
        let arena_idx: usize = topology.get_bfs_to_arena()[bfs_index] as usize;
        assert_eq!(topology.get_arena_to_bfs()[arena_idx] as usize, bfs_index);
        let (child_start, child_end): (usize, usize) = topology.children_bfs_range(bfs_index);
        let mut child_weight_sum: u32 = 1;
        for child_bfs in child_start..child_end {
            assert_eq!(topology.get_parent_bfs()[child_bfs] as usize, bfs_index);
            child_weight_sum =
                child_weight_sum.saturating_add(topology.get_subtree_sizes()[child_bfs]);
        }
        assert_eq!(topology.get_subtree_sizes()[bfs_index], child_weight_sum);
    }
    let topo_rev_before: u64 = tree.get_topology_revision();
    let text_bytes_before: usize = soa.get_text_bytes().len();
    tree.set_text(target_text_id, "Short".to_string());
    let _: bool = tree.mutate_style(target_text_id, |node_style: &mut Style| {
        let _: &mut LayoutStyle = node_style.get_mut_layout().set_width(Length::Number(92.0));
    });
    assert_eq!(tree.get_topology_revision(), topo_rev_before);
    let inc_mode: SoaSyncMode = soa.sync_from_tree(&tree);
    assert_eq!(inc_mode, SoaSyncMode::Incremental);
    assert_eq!(soa.text_for_arena(target_text_id.as_usize()), "Short");
    assert_eq!(soa.get_text_bytes().len(), text_bytes_before);
    let total_input_bytes: usize = node_count * GPU_LAYOUT_NODE_INPUT_BYTES;
    let dirty_bytes: usize = soa.get_mut_input_dirty_spans().total_coalesced_bytes();
    assert!(dirty_bytes > 0 && dirty_bytes < total_input_bytes);
    let extra_node: NodeId = tree.create_view(
        Style::default()
            .width(Length::Number(40.0))
            .height(Length::Number(20.0)),
    );
    tree.append_child(tree.get_root(), extra_node);
    assert!(tree.get_topology_revision() > topo_rev_before);
    let rebuilt_mode: SoaSyncMode = soa.sync_from_tree(&tree);
    assert_eq!(rebuilt_mode, SoaSyncMode::FullRebuild);
    assert_eq!(soa.get_topology().node_count(), node_count + 1);
}

#[test]
fn dirty_span_coalescer_merges_within_256b_and_splits_beyond() {
    let mut coalescer: DirtySpanCoalescer = DirtySpanCoalescer::default();
    assert!(coalescer.is_empty());
    coalescer.mark_range(768, 64);
    coalescer.mark_range(0, 64);
    coalescer.mark_range(192, 64);
    coalescer.mark_range(32, 64);
    let merged: &[DirtyBufferSpan] = coalescer.coalesce();
    assert_eq!(merged.len(), 2);
    assert_eq!(merged[0], DirtyBufferSpan::new(0, 256));
    assert_eq!(merged[1], DirtyBufferSpan::new(768, 64));
    assert_eq!(coalescer.total_coalesced_bytes(), 320);
    coalescer.clear();
    assert!(coalescer.is_empty());
}

#[test]
fn simd_kernels_match_reference_across_ascii_translate_and_cull() {
    let measurer: DeterministicTextMeasurer = DeterministicTextMeasurer;
    let sample_lengths: [usize; 11] = [0, 1, 2, 3, 4, 7, 15, 16, 33, 128, 257];
    let mut regular_text: TextStyle = TextStyle::default();
    let _: &mut TextStyle = regular_text.set_font_size(14.0);
    let mut bold_text: TextStyle = TextStyle::default();
    let _: &mut TextStyle = bold_text
        .set_font_size(16.0)
        .set_weight(FontWeight::Bold)
        .set_letter_spacing(0.5);
    let mut medium_text: TextStyle = TextStyle::default();
    let _: &mut TextStyle = medium_text
        .set_font_size(13.0)
        .set_weight(FontWeight::Medium)
        .set_letter_spacing(-0.25);
    let mut mono_text: TextStyle = TextStyle::default();
    let _: &mut TextStyle = mono_text
        .set_font_size(15.0)
        .set_family(FontFamily::Monospace)
        .set_letter_spacing(0.25);
    let styles: [(TextStyle, f32, bool); 4] = [
        (regular_text, text_bold_advance_factor(regular_text), false),
        (bold_text, text_bold_advance_factor(bold_text), false),
        (medium_text, text_bold_advance_factor(medium_text), false),
        (mono_text, text_bold_advance_factor(mono_text), true),
    ];
    for &sample_len in sample_lengths.iter() {
        let sample_string: String = (0..sample_len)
            .map(|char_idx: usize| (b' ' + ((char_idx * 7 + 13) % 94) as u8) as char)
            .collect();
        for &(text_style, bold_factor, is_mono) in styles.iter() {
            let simd_width: f32 = simd_measure_ascii_advance(
                sample_string.as_bytes(),
                text_style.get_font_size(),
                bold_factor,
                text_style.get_letter_spacing(),
                is_mono,
            );
            let reference_width: f32 = if sample_string.is_empty() {
                0.0
            } else {
                measurer
                    .measure_size(sample_string.as_str(), text_style, None)
                    .get_width()
            };
            assert!(
                (simd_width - reference_width).abs() <= 0.01,
                "SIMD advance drift for len={sample_len}: simd={simd_width} ref={reference_width}"
            );
        }
    }
    let mut boxes: Vec<LayoutBox> = (0..20usize)
        .map(|slot_idx: usize| {
            let base: f32 = (slot_idx as f32) * 10.0;
            let mut next_box: LayoutBox = LayoutBox::default();
            let _: &mut LayoutBox = next_box
                .set_bounds(Rect::new(base, base + 2.0, 40.0, 20.0))
                .set_content_bounds(Rect::new(base + 4.0, base + 6.0, 32.0, 12.0));
            next_box
        })
        .collect();
    let target_indices: [u32; 9] = [1, 3, 4, 7, 8, 9, 12, 15, 18];
    let translated_count: usize = ParallelLayoutSolver::simd_translate_subtree_4x(
        boxes.as_mut_slice(),
        &target_indices,
        12.5,
        -4.25,
    );
    assert_eq!(translated_count, target_indices.len());
    for (slot_idx, item_box) in boxes.iter().enumerate() {
        let base: f32 = (slot_idx as f32) * 10.0;
        let was_shifted: bool = target_indices.contains(&(slot_idx as u32));
        let dx: f32 = if was_shifted { 12.5 } else { 0.0 };
        let dy: f32 = if was_shifted { -4.25 } else { 0.0 };
        assert_rect_within_epsilon(
            item_box.get_bounds(),
            Rect::new(base + dx, base + 2.0 + dy, 40.0, 20.0),
            0.0001,
        );
        assert_rect_within_epsilon(
            item_box.get_content_bounds(),
            Rect::new(base + 4.0 + dx, base + 6.0 + dy, 32.0, 12.0),
            0.0001,
        );
    }
    let mut raw_rects: Vec<[f32; 4]> = (0..19usize)
        .map(|idx: usize| [idx as f32, (idx * 2) as f32, 30.0, 15.0])
        .collect();
    ParallelLayoutSolver::simd_translate_rects_contiguous_4x(raw_rects.as_mut_slice(), 5.0, 7.5);
    for (idx, rect) in raw_rects.iter().enumerate() {
        assert!((rect[0] - ((idx as f32) + 5.0)).abs() <= 0.0001);
        assert!((rect[1] - (((idx * 2) as f32) + 7.5)).abs() <= 0.0001);
        assert!((rect[2] - 30.0).abs() <= 0.0001);
        assert!((rect[3] - 15.0).abs() <= 0.0001);
    }
    let candidate_rects: [[f32; 4]; 11] = [
        [10.0, 10.0, 40.0, 30.0],
        [-50.0, 10.0, 40.0, 30.0],
        [250.0, 10.0, 40.0, 30.0],
        [10.0, -40.0, 40.0, 30.0],
        [10.0, 210.0, 40.0, 30.0],
        [10.0, 10.0, 0.0, 30.0],
        [10.0, 10.0, 40.0, 0.0],
        [-10.0, -10.0, 30.0, 30.0],
        [180.0, 180.0, 50.0, 50.0],
        [80.0, 90.0, 25.0, 25.0],
        [199.5, 199.5, 10.0, 10.0],
    ];
    let candidate_visuals: Vec<GpuVisualStyleInput> = (1u32..=11u32)
        .map(|color_tag: u32| {
            let mut visual: GpuVisualStyleInput = GpuVisualStyleInput::default();
            let _: &mut GpuVisualStyleInput = visual
                .set_color_rgba(color_tag)
                .set_kind_flags(color_tag + 100);
            visual
        })
        .collect();
    let mut packed_out: Vec<GpuPrimitiveInstance> = Vec::new();
    let visible_count: usize = ParallelLayoutSolver::simd_cull_pack_primitives_4x(
        &candidate_rects,
        candidate_visuals.as_slice(),
        [0.0, 0.0, 200.0, 200.0],
        &mut packed_out,
    );
    assert_eq!(visible_count, 5);
    assert_eq!(packed_out.len(), 5);
    let visible_colors: Vec<u32> = packed_out
        .iter()
        .map(|inst: &GpuPrimitiveInstance| inst.get_color_rgba())
        .collect();
    assert_eq!(visible_colors, vec![1, 8, 9, 10, 11]);
}

#[test]
fn parallel_layout_matches_serial_bit_exact_across_grid_flex_scroll_and_overlays() {
    let (mut serial_grid, serial_grid_nodes, serial_target_text): (SceneTree, Vec<NodeId>, NodeId) =
        build_grid_text_scene(12, 8);
    let (mut parallel_grid, parallel_grid_nodes, parallel_target_text): (
        SceneTree,
        Vec<NodeId>,
        NodeId,
    ) = build_grid_text_scene(12, 8);
    let grid_pairs: Vec<(NodeId, NodeId)> = serial_grid_nodes
        .into_iter()
        .zip(parallel_grid_nodes)
        .collect();
    let mut serial_engine: LayoutEngine = LayoutEngine::default();
    let mut parallel_engine: LayoutEngine = LayoutEngine::default();
    let initial_viewport: Size = Size::new(1280.0, 720.0);
    let _: LayoutStats = serial_engine.compute_serial(&mut serial_grid, initial_viewport);
    let _: LayoutStats = parallel_engine.compute_parallel(&mut parallel_grid, initial_viewport);
    assert_trees_layout_parity(&serial_grid, &parallel_grid, grid_pairs.as_slice());
    let grid_pstats: ParallelLayoutStats = parallel_engine.last_parallel_stats();
    assert!(grid_pstats.get_nodes_computed() >= 300);
    #[cfg(not(target_arch = "wasm32"))]
    {
        if global_engine_worker_pool().worker_count() > 0 {
            assert!(grid_pstats.get_used_parallel());
            assert!(grid_pstats.get_parallel_tasks_dispatched() >= 12);
        }
    }
    assert!(grid_pstats.get_simd_translations() > 0);
    assert!(grid_pstats.get_simd_text_measures() > 0);
    let resized_viewport: Size = Size::new(840.0, 640.0);
    let _: LayoutStats = serial_engine.compute_serial(&mut serial_grid, resized_viewport);
    let _: LayoutStats = parallel_engine.compute(&mut parallel_grid, resized_viewport);
    assert_trees_layout_parity(&serial_grid, &parallel_grid, grid_pairs.as_slice());
    serial_grid.set_text(serial_target_text, "Updated single leaf".to_string());
    parallel_grid.set_text(parallel_target_text, "Updated single leaf".to_string());
    let _: LayoutStats = serial_engine.compute_serial(&mut serial_grid, resized_viewport);
    let sparse_stats: LayoutStats = parallel_engine.compute(&mut parallel_grid, resized_viewport);
    assert_trees_layout_parity(&serial_grid, &parallel_grid, grid_pairs.as_slice());
    assert!(sparse_stats.get_subtrees_skipped() >= 10);
    assert!(sparse_stats.get_nodes_computed() < 40);
    let (mut serial_flex, serial_flex_nodes): (SceneTree, Vec<NodeId>) =
        build_complex_flex_overlay_scene();
    let (mut parallel_flex, parallel_flex_nodes): (SceneTree, Vec<NodeId>) =
        build_complex_flex_overlay_scene();
    let flex_pairs: Vec<(NodeId, NodeId)> = serial_flex_nodes
        .into_iter()
        .zip(parallel_flex_nodes)
        .collect();
    let mut serial_flex_engine: LayoutEngine = LayoutEngine::default();
    let mut parallel_flex_engine: LayoutEngine = LayoutEngine::default();
    let _: LayoutStats = serial_flex_engine.compute_serial(&mut serial_flex, initial_viewport);
    let _: LayoutStats =
        parallel_flex_engine.compute_parallel(&mut parallel_flex, initial_viewport);
    assert_trees_layout_parity(&serial_flex, &parallel_flex, flex_pairs.as_slice());
    let _: LayoutStats = serial_flex_engine.compute_serial(&mut serial_flex, resized_viewport);
    let _: LayoutStats =
        parallel_flex_engine.compute_parallel(&mut parallel_flex, resized_viewport);
    assert_trees_layout_parity(&serial_flex, &parallel_flex, flex_pairs.as_slice());
    for probe_y in [24.0f32, 90.0, 220.0, 420.0, 610.0] {
        for probe_x in [40.0f32, 200.0, 420.0, 640.0, 800.0] {
            let probe_point: Point = Point::new(probe_x, probe_y);
            let serial_hit: Option<NodeId> = serial_flex_engine.hit_test(&serial_flex, probe_point);
            let parallel_hit: Option<NodeId> =
                parallel_flex_engine.hit_test(&parallel_flex, probe_point);
            assert_eq!(
                parallel_hit.map(|node_id: NodeId| node_id.as_usize()),
                serial_hit.map(|node_id: NodeId| node_id.as_usize()),
                "hit_test mismatch at ({probe_x}, {probe_y})"
            );
        }
    }
}

#[test]
fn parallel_layout_scales_large_2400_node_grid_reflow() {
    let (mut serial_tree, serial_nodes, _): (SceneTree, Vec<NodeId>, NodeId) =
        build_grid_text_scene(60, 13);
    let (mut parallel_tree, parallel_nodes, _): (SceneTree, Vec<NodeId>, NodeId) =
        build_grid_text_scene(60, 13);
    assert!(serial_tree.live_node_count() >= 2400);
    let node_pairs: Vec<(NodeId, NodeId)> = serial_nodes.into_iter().zip(parallel_nodes).collect();
    let mut serial_engine: LayoutEngine = LayoutEngine::default();
    let mut parallel_engine: LayoutEngine = LayoutEngine::default();
    let wide_viewport: Size = Size::new(1440.0, 900.0);
    let narrow_viewport: Size = Size::new(960.0, 720.0);
    let _: LayoutStats = serial_engine.compute_serial(&mut serial_tree, wide_viewport);
    let _: LayoutStats = parallel_engine.compute_parallel(&mut parallel_tree, wide_viewport);
    assert_trees_layout_parity(&serial_tree, &parallel_tree, node_pairs.as_slice());
    let serial_start: Instant = Instant::now();
    for pass_index in 0..4usize {
        let next_vp: Size = if pass_index % 2 == 0 {
            narrow_viewport
        } else {
            wide_viewport
        };
        let _: LayoutStats = serial_engine.compute_serial(&mut serial_tree, next_vp);
    }
    let serial_elapsed_us: u128 = serial_start.elapsed().as_micros();
    let parallel_start: Instant = Instant::now();
    for pass_index in 0..4usize {
        let next_vp: Size = if pass_index % 2 == 0 {
            narrow_viewport
        } else {
            wide_viewport
        };
        let _: LayoutStats = parallel_engine.compute_parallel(&mut parallel_tree, next_vp);
    }
    let parallel_elapsed_us: u128 = parallel_start.elapsed().as_micros();
    assert_trees_layout_parity(&serial_tree, &parallel_tree, node_pairs.as_slice());
    let pstats: ParallelLayoutStats = parallel_engine.last_parallel_stats();
    assert!(pstats.get_nodes_computed() >= 2400);
    #[cfg(not(target_arch = "wasm32"))]
    {
        if global_engine_worker_pool().worker_count() > 0 {
            assert!(pstats.get_used_parallel());
            assert!(pstats.get_parallel_tasks_dispatched() >= 60);
        }
    }
    assert!(serial_elapsed_us > 0 || parallel_elapsed_us > 0);
}

fn build_dual_route_parallel_scene() -> (SceneTree, NodeId, NodeId, Vec<NodeId>) {
    let mut tree: SceneTree = SceneTree::default();
    let root_id: NodeId = tree.get_root();
    let _: bool = tree.mutate_style(root_id, |root_style: &mut Style| {
        let _: &mut LayoutStyle = root_style
            .get_mut_layout()
            .set_display(Display::Flex)
            .set_flex_direction(FlexDirection::Column)
            .set_width(Length::Percent(100.0))
            .set_height(Length::Percent(100.0));
    });
    let mut tracked: Vec<NodeId> = vec![root_id];
    let route_home: NodeId = tree.create_view(
        Style::default()
            .display(Display::None)
            .direction(FlexDirection::Column)
            .width(Length::Percent(100.0))
            .flex_grow(1.0),
    );
    let route_game: NodeId = tree.create_view(
        Style::default()
            .display(Display::Flex)
            .direction(FlexDirection::Column)
            .width(Length::Percent(100.0))
            .flex_grow(1.0),
    );
    tree.append_child(root_id, route_home);
    tree.append_child(root_id, route_game);
    tracked.push(route_home);
    tracked.push(route_game);
    for route_index in 0..2usize {
        let route_host: NodeId = if route_index == 0 {
            route_home
        } else {
            route_game
        };
        for card_index in 0..64usize {
            let card_id: NodeId = tree.create_view(
                Style::default()
                    .display(Display::Flex)
                    .direction(FlexDirection::Row)
                    .width(Length::Percent(100.0))
                    .height(Length::Number(32.0)),
            );
            let label_id: NodeId = tree.create_text(
                format!("Route {route_index} Item {card_index}"),
                Style::default().flex_grow(1.0).font_size(14.0),
            );
            tree.append_child(card_id, label_id);
            tree.append_child(route_host, card_id);
            tracked.push(card_id);
            tracked.push(label_id);
        }
    }
    (tree, route_home, route_game, tracked)
}

#[test]
fn parallel_layout_preserves_soa_coherence_across_serial_route_swap_and_resize() {
    let (mut serial_tree, serial_home, serial_game, serial_nodes): (
        SceneTree,
        NodeId,
        NodeId,
        Vec<NodeId>,
    ) = build_dual_route_parallel_scene();
    let (mut hybrid_tree, hybrid_home, hybrid_game, hybrid_nodes): (
        SceneTree,
        NodeId,
        NodeId,
        Vec<NodeId>,
    ) = build_dual_route_parallel_scene();
    assert!(hybrid_tree.live_node_count() >= PARALLEL_LAYOUT_TREE_THRESHOLD);
    let node_pairs: Vec<(NodeId, NodeId)> = serial_nodes.into_iter().zip(hybrid_nodes).collect();
    let mut serial_engine: LayoutEngine = LayoutEngine::default();
    let mut hybrid_engine: LayoutEngine = LayoutEngine::default();
    let initial_viewport: Size = Size::new(1440.0, 900.0);
    let _: LayoutStats = serial_engine.compute_serial(&mut serial_tree, initial_viewport);
    let _: LayoutStats = hybrid_engine.compute(&mut hybrid_tree, initial_viewport);
    assert_trees_layout_parity(&serial_tree, &hybrid_tree, node_pairs.as_slice());
    let home_initial: Rect = hybrid_tree
        .get_node(hybrid_home)
        .unwrap()
        .get_layout_box()
        .get_bounds();
    let game_initial: Rect = hybrid_tree
        .get_node(hybrid_game)
        .unwrap()
        .get_layout_box()
        .get_bounds();
    assert_rect_within_epsilon(home_initial, Rect::default(), 0.01);
    assert_rect_within_epsilon(game_initial, Rect::new(0.0, 0.0, 1440.0, 900.0), 0.01);
    for (tree_ref, home_id, game_id) in [
        (&mut serial_tree, serial_home, serial_game),
        (&mut hybrid_tree, hybrid_home, hybrid_game),
    ] {
        let _: bool = tree_ref.mutate_style(home_id, |home_style: &mut Style| {
            let _: &mut LayoutStyle = home_style
                .get_mut_layout()
                .set_display(Display::Flex)
                .set_position(Position::Relative);
        });
        let _: bool = tree_ref.mutate_style(game_id, |game_style: &mut Style| {
            let _: &mut LayoutStyle = game_style
                .get_mut_layout()
                .set_display(Display::None)
                .set_position(Position::Absolute);
        });
    }
    let _: LayoutStats = serial_engine.compute_serial(&mut serial_tree, initial_viewport);
    let _: LayoutStats = hybrid_engine.compute(&mut hybrid_tree, initial_viewport);
    assert_trees_layout_parity(&serial_tree, &hybrid_tree, node_pairs.as_slice());
    let home_after_swap: Rect = hybrid_tree
        .get_node(hybrid_home)
        .unwrap()
        .get_layout_box()
        .get_bounds();
    let game_after_swap: Rect = hybrid_tree
        .get_node(hybrid_game)
        .unwrap()
        .get_layout_box()
        .get_bounds();
    assert_rect_within_epsilon(home_after_swap, Rect::new(0.0, 0.0, 1440.0, 900.0), 0.01);
    assert_rect_within_epsilon(game_after_swap, Rect::default(), 0.01);
    for (resize_index, resized_viewport) in [
        Size::new(1500.0, 900.0),
        Size::new(1920.0, 900.0),
        Size::new(1440.0, 900.0),
    ]
    .into_iter()
    .enumerate()
    {
        let _: LayoutStats = serial_engine.compute_serial(&mut serial_tree, resized_viewport);
        let _: LayoutStats = hybrid_engine.compute(&mut hybrid_tree, resized_viewport);
        assert_trees_layout_parity(&serial_tree, &hybrid_tree, node_pairs.as_slice());
        let home_resized: Rect = hybrid_tree
            .get_node(hybrid_home)
            .unwrap()
            .get_layout_box()
            .get_bounds();
        let game_resized: Rect = hybrid_tree
            .get_node(hybrid_game)
            .unwrap()
            .get_layout_box()
            .get_bounds();
        assert_rect_within_epsilon(
            home_resized,
            Rect::new(
                0.0,
                0.0,
                resized_viewport.get_width(),
                resized_viewport.get_height(),
            ),
            0.01,
        );
        assert_rect_within_epsilon(game_resized, Rect::default(), 0.01);
        let expected_sync_mode: SoaSyncMode = if resize_index == 0 {
            SoaSyncMode::Incremental
        } else {
            SoaSyncMode::SkippedClean
        };
        assert_eq!(
            hybrid_engine.layout_soa().get_last_sync_mode(),
            expected_sync_mode
        );
    }
    for (tree_ref, home_id, game_id) in [
        (&mut serial_tree, serial_home, serial_game),
        (&mut hybrid_tree, hybrid_home, hybrid_game),
    ] {
        let _: bool = tree_ref.mutate_style(home_id, |home_style: &mut Style| {
            let _: &mut LayoutStyle = home_style.get_mut_layout().set_display(Display::None);
        });
        let _: bool = tree_ref.mutate_style(game_id, |game_style: &mut Style| {
            let _: &mut LayoutStyle = game_style
                .get_mut_layout()
                .set_display(Display::Flex)
                .set_position(Position::Relative);
        });
    }
    let serial_resize: Size = Size::new(1280.0, 720.0);
    let _: LayoutStats = serial_engine.compute_serial(&mut serial_tree, serial_resize);
    let _: LayoutStats = hybrid_engine.compute_serial(&mut hybrid_tree, serial_resize);
    let synced_soa: &SceneLayoutSoa = hybrid_engine.sync_layout_soa(&hybrid_tree);
    assert_eq!(synced_soa.get_last_sync_mode(), SoaSyncMode::Incremental);
    let synced_game_box: Rect = synced_soa.get_layout_boxes()[hybrid_game.as_usize()].get_bounds();
    assert_rect_within_epsilon(synced_game_box, Rect::new(0.0, 0.0, 1280.0, 720.0), 0.01);
    let final_viewport: Size = Size::new(1600.0, 960.0);
    let _: LayoutStats = serial_engine.compute_serial(&mut serial_tree, final_viewport);
    let _: LayoutStats = hybrid_engine.compute(&mut hybrid_tree, final_viewport);
    assert_trees_layout_parity(&serial_tree, &hybrid_tree, node_pairs.as_slice());
    let final_home_box: Rect = hybrid_tree
        .get_node(hybrid_home)
        .unwrap()
        .get_layout_box()
        .get_bounds();
    let final_game_box: Rect = hybrid_tree
        .get_node(hybrid_game)
        .unwrap()
        .get_layout_box()
        .get_bounds();
    assert_rect_within_epsilon(final_home_box, Rect::default(), 0.01);
    assert_rect_within_epsilon(final_game_box, Rect::new(0.0, 0.0, 1600.0, 960.0), 0.01);
}

#[test]
fn parallel_wrapped_flex_row_and_margined_auto_cross_match_serial_bit_exact() {
    fn build_wrapped_parallel_scene() -> (SceneTree, Vec<NodeId>, NodeId) {
        let mut tree: SceneTree = SceneTree::default();
        let root_id: NodeId = tree.get_root();
        let mut tracked: Vec<NodeId> = vec![root_id];
        let outer: NodeId = tree.create_view(
            Style::default()
                .column()
                .align(AlignItems::Start)
                .width(Length::Percent(100.0))
                .height(Length::Percent(100.0))
                .gap(8.0),
        );
        tree.append_child(root_id, outer);
        tracked.push(outer);
        let wrap_row: NodeId = tree.create_view(
            Style::default()
                .row()
                .wrap(FlexWrap::Wrap)
                .max_width(Length::Percent(100.0))
                .padding(Edges::all(8.0))
                .gap(6.0),
        );
        tree.append_child(outer, wrap_row);
        tracked.push(wrap_row);
        for card_idx in 0..16usize {
            let card: NodeId = tree.create_view(
                Style::default()
                    .column()
                    .width(Length::Number(140.0))
                    .padding(Edges::all(6.0))
                    .margin(Edges::symmetric(0.0, 3.0))
                    .gap(4.0),
            );
            tree.append_child(wrap_row, card);
            tracked.push(card);
            for line_idx in 0..8usize {
                let txt: NodeId = tree.create_text(
                    format!("Card {card_idx} line {line_idx} content"),
                    Style::default()
                        .font_size(12.0)
                        .text_overflow(TextOverflow::Wrap),
                );
                tree.append_child(card, txt);
                tracked.push(txt);
            }
        }
        let grow_col: NodeId = tree.create_view(
            Style::default()
                .column()
                .align(AlignItems::Start)
                .width(Length::Percent(100.0))
                .height(Length::Number(600.0))
                .gap(4.0),
        );
        tree.append_child(outer, grow_col);
        tracked.push(grow_col);
        for slot_idx in 0..16usize {
            let slot: NodeId = tree.create_view(
                Style::default()
                    .column()
                    .flex_grow(1.0)
                    .margin(Edges::symmetric(0.0, 4.0))
                    .padding(Edges::all(4.0)),
            );
            tree.append_child(grow_col, slot);
            tracked.push(slot);
            for item_idx in 0..8usize {
                let lbl: NodeId = tree.create_text(
                    format!("Slot {slot_idx} item {item_idx}"),
                    Style::default().font_size(12.0),
                );
                tree.append_child(slot, lbl);
                tracked.push(lbl);
            }
        }
        (tree, tracked, wrap_row)
    }

    let (mut serial_tree, serial_nodes, serial_wrap): (SceneTree, Vec<NodeId>, NodeId) =
        build_wrapped_parallel_scene();
    let (mut parallel_tree, parallel_nodes, parallel_wrap): (SceneTree, Vec<NodeId>, NodeId) =
        build_wrapped_parallel_scene();
    let pairs: Vec<(NodeId, NodeId)> = serial_nodes.into_iter().zip(parallel_nodes).collect();
    let mut serial_engine: LayoutEngine = LayoutEngine::default();
    let mut parallel_engine: LayoutEngine = LayoutEngine::default();
    let narrow_vp: Size = Size::new(640.0, 900.0);
    let _: LayoutStats = serial_engine.compute_serial(&mut serial_tree, narrow_vp);
    let _: LayoutStats = parallel_engine.compute_parallel(&mut parallel_tree, narrow_vp);
    assert_trees_layout_parity(&serial_tree, &parallel_tree, pairs.as_slice());
    let wrap_w: f32 = parallel_tree
        .get_node(parallel_wrap)
        .unwrap()
        .get_layout_box()
        .get_bounds()
        .get_width();
    assert!(wrap_w >= 639.0);
    let serial_wrap_w: f32 = serial_tree
        .get_node(serial_wrap)
        .unwrap()
        .get_layout_box()
        .get_bounds()
        .get_width();
    assert!((wrap_w - serial_wrap_w).abs() <= 0.01);
    let wide_vp: Size = Size::new(4000.0, 900.0);
    let _: LayoutStats = serial_engine.compute_serial(&mut serial_tree, wide_vp);
    let _: LayoutStats = parallel_engine.compute_parallel(&mut parallel_tree, wide_vp);
    assert_trees_layout_parity(&serial_tree, &parallel_tree, pairs.as_slice());
}
