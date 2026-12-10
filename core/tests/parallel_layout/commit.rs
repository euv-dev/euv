use super::*;

fn build_parallel_commit_fixture() -> (SceneTree, SceneLayoutSoa, ParallelOutputArena) {
    let mut tree: SceneTree = SceneTree::default();
    let root_id: NodeId = tree.get_root();
    for _ in 0..1_024 {
        let child_id: NodeId = tree.create_view(Style::default());
        tree.append_child(root_id, child_id);
    }
    let mut soa: SceneLayoutSoa = SceneLayoutSoa::default();
    let _: SoaSyncMode = soa.sync_from_tree(&tree);
    let mut arena: ParallelOutputArena = ParallelOutputArena::default();
    arena.prepare_from_soa(&soa);
    for (index, result) in arena.results.iter_mut().enumerate() {
        result.written_epoch = arena.pass_epoch;
        result.size = Size::new(10.0 + index as f32, 20.0 + index as f32);
        arena.boxes[index] = LayoutBox::new(
            Rect::new(1.0 + index as f32, 2.0 + index as f32, 10.0, 20.0),
            Rect::default(),
            Size::new(10.0, 20.0),
            Point::default(),
        );
        arena.subtree_bounds[index] = Rect::new(0.0, 0.0, 100.0, 100.0);
    }
    (tree, soa, arena)
}

fn assert_parallel_commit_unchanged(
    tree: &SceneTree,
    soa: &SceneLayoutSoa,
    before_boxes: &[LayoutBox],
    before_tree_boxes: &[LayoutBox],
    before_dirty: &[u16],
    before_gpu: &[GpuLayoutNodeOutput],
) {
    assert_eq!(soa.get_layout_boxes(), before_boxes);
    assert_eq!(soa.get_dirty_masks(), before_dirty);
    assert_eq!(soa.get_gpu_outputs(), before_gpu);
    let actual_tree_boxes: Vec<LayoutBox> = tree
        .get_nodes()
        .iter()
        .map(|node: &SceneNode| node.get_layout_box())
        .collect();
    assert_eq!(actual_tree_boxes, before_tree_boxes);
}

#[test]
fn parallel_commit_zero_cap_is_noop() {
    let (mut tree, mut soa, mut arena): (SceneTree, SceneLayoutSoa, ParallelOutputArena) =
        build_parallel_commit_fixture();
    let before_boxes: Vec<LayoutBox> = soa.get_layout_boxes().to_vec();
    let before_tree_boxes: Vec<LayoutBox> = tree
        .get_nodes()
        .iter()
        .map(|node: &SceneNode| node.get_layout_box())
        .collect();
    let before_dirty: Vec<u16> = soa.get_dirty_masks().to_vec();
    let before_gpu: Vec<GpuLayoutNodeOutput> = soa.get_gpu_outputs().to_vec();
    arena.active_len = 0;
    let mut cache: SplitLayoutCache = SplitLayoutCache::default();
    ParallelLayoutSolver::commit_arena_to_tree(&mut tree, &mut soa, &arena, &mut cache);
    assert_parallel_commit_unchanged(
        &tree,
        &soa,
        &before_boxes,
        &before_tree_boxes,
        &before_dirty,
        &before_gpu,
    );
}

#[test]
fn parallel_commit_short_buffer_is_noop() {
    let (mut tree, mut soa, mut arena): (SceneTree, SceneLayoutSoa, ParallelOutputArena) =
        build_parallel_commit_fixture();
    let before_boxes: Vec<LayoutBox> = soa.get_layout_boxes().to_vec();
    let before_tree_boxes: Vec<LayoutBox> = tree
        .get_nodes()
        .iter()
        .map(|node: &SceneNode| node.get_layout_box())
        .collect();
    let before_dirty: Vec<u16> = soa.get_dirty_masks().to_vec();
    let before_gpu: Vec<GpuLayoutNodeOutput> = soa.get_gpu_outputs().to_vec();
    arena.results.truncate(1);
    let mut cache: SplitLayoutCache = SplitLayoutCache::default();
    ParallelLayoutSolver::commit_arena_to_tree(&mut tree, &mut soa, &arena, &mut cache);
    assert_parallel_commit_unchanged(
        &tree,
        &soa,
        &before_boxes,
        &before_tree_boxes,
        &before_dirty,
        &before_gpu,
    );
}

#[test]
fn parallel_commit_oob_mapping_is_noop() {
    let (mut tree, mut soa, arena): (SceneTree, SceneLayoutSoa, ParallelOutputArena) =
        build_parallel_commit_fixture();
    let before_boxes: Vec<LayoutBox> = soa.get_layout_boxes().to_vec();
    let before_tree_boxes: Vec<LayoutBox> = tree
        .get_nodes()
        .iter()
        .map(|node: &SceneNode| node.get_layout_box())
        .collect();
    let before_dirty: Vec<u16> = soa.get_dirty_masks().to_vec();
    let before_gpu: Vec<GpuLayoutNodeOutput> = soa.get_gpu_outputs().to_vec();
    soa.topology.bfs_to_arena[1] = arena.active_len as u32;
    let mut cache: SplitLayoutCache = SplitLayoutCache::default();
    ParallelLayoutSolver::commit_arena_to_tree(&mut tree, &mut soa, &arena, &mut cache);
    assert_parallel_commit_unchanged(
        &tree,
        &soa,
        &before_boxes,
        &before_tree_boxes,
        &before_dirty,
        &before_gpu,
    );
}

#[test]
fn parallel_commit_duplicate_mapping_is_noop() {
    let (mut tree, mut soa, arena): (SceneTree, SceneLayoutSoa, ParallelOutputArena) =
        build_parallel_commit_fixture();
    let before_boxes: Vec<LayoutBox> = soa.get_layout_boxes().to_vec();
    let before_tree_boxes: Vec<LayoutBox> = tree
        .get_nodes()
        .iter()
        .map(|node: &SceneNode| node.get_layout_box())
        .collect();
    let before_dirty: Vec<u16> = soa.get_dirty_masks().to_vec();
    let before_gpu: Vec<GpuLayoutNodeOutput> = soa.get_gpu_outputs().to_vec();
    soa.topology.bfs_to_arena[1] = soa.topology.bfs_to_arena[0];
    let mut cache: SplitLayoutCache = SplitLayoutCache::default();
    ParallelLayoutSolver::commit_arena_to_tree(&mut tree, &mut soa, &arena, &mut cache);
    assert_parallel_commit_unchanged(
        &tree,
        &soa,
        &before_boxes,
        &before_tree_boxes,
        &before_dirty,
        &before_gpu,
    );
}
