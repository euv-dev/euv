use super::*;

fn build_portal_tree() -> (SceneTree, NodeId, NodeId) {
    let mut tree: SceneTree = SceneTree::default();
    let root: NodeId = tree.get_root();
    let mut root_style: Style = Style::default().column();
    root_style.get_mut_layout().set_width(Length::Number(320.0));
    root_style
        .get_mut_layout()
        .set_height(Length::Number(240.0));
    root_style
        .get_mut_paint()
        .set_background(Some(Color::rgb(248, 250, 252)));
    tree.set_style(root, root_style);
    let mut card_style: Style = Style::default();
    card_style.get_mut_layout().set_width(Length::Number(120.0));
    card_style.get_mut_layout().set_height(Length::Number(80.0));
    card_style
        .get_mut_paint()
        .set_background(Some(Color::rgb(37, 99, 235)));
    let card: NodeId = tree.create_view(card_style);
    tree.append_child(root, card);
    let mut portal_style: Style = Style::default();
    portal_style.get_mut_layout().set_position(Position::Fixed);
    portal_style.get_mut_layout().set_top(Some(0.0));
    portal_style.get_mut_layout().set_left(Some(0.0));
    portal_style
        .get_mut_layout()
        .set_width(Length::Number(320.0));
    portal_style
        .get_mut_layout()
        .set_height(Length::Number(240.0));
    portal_style
        .get_mut_paint()
        .set_background(Some(Color::rgba(15, 23, 42, 40)));
    let portal: NodeId = tree.create_portal(portal_style);
    tree.append_child(root, portal);
    let mut panel_style: Style = Style::default();
    panel_style
        .get_mut_layout()
        .set_width(Length::Number(240.0));
    panel_style
        .get_mut_layout()
        .set_height(Length::Number(240.0));
    panel_style
        .get_mut_layout()
        .set_margin(Edges::symmetric(0.0, -240.0));
    panel_style
        .get_mut_paint()
        .set_background(Some(Color::rgb(255, 255, 255)));
    panel_style.get_mut_paint().set_shadow(Some(Shadow::new(
        8.0,
        0.0,
        16.0,
        0.0,
        Color::rgba(15, 23, 42, 45),
    )));
    let panel: NodeId = tree.create_view(panel_style);
    tree.append_child(portal, panel);
    (tree, portal, panel)
}

fn render_portal_frame(
    tree: &mut SceneTree,
    panel: NodeId,
    left: f32,
    layout_engine: &mut LayoutEngine,
    display_list: &mut DisplayList,
    renderer: &mut SoftwareRenderer,
) -> u64 {
    let mut style: Style = tree.get_node(panel).expect("portal panel").get_style();
    style
        .get_mut_layout()
        .set_margin(Edges::symmetric(0.0, left));
    tree.set_style(panel, style);
    let _: LayoutStats = layout_engine.compute(tree, Size::new(320.0, 240.0));
    PaintPass::build(
        tree,
        Size::new(320.0, 240.0),
        1.0,
        COLOR_WHITE,
        display_list,
    );
    let (_, shaded): (usize, usize) = renderer.render(display_list, DamageRegion::full());
    assert!(shaded > 0);
    renderer.get_framebuffer().fnv1a_hash()
}

#[test]
#[cfg(not(target_arch = "wasm32"))]
fn four_k_no_effect_resize_keeps_portal_base_cache_unallocated() {
    let mut renderer: SoftwareRenderer =
        SoftwareRenderer::with_config(8, 8, RenderConfig::software());
    let mut display_list: DisplayList = DisplayList::default();
    display_list.reset(Size::new(3840.0, 2160.0), 1.0);
    display_list.push(DrawCommand::Clear(COLOR_WHITE));
    assert_eq!(renderer.base_cache_capacity(), 0);
    let (_, shaded): (usize, usize) =
        renderer.render_with_physical_size(&display_list, DamageRegion::full(), Some((3840, 2160)));
    assert!(shaded > 0);
    assert_eq!(renderer.base_cache_capacity(), 0);
    assert!(renderer.allocated_framebuffer_bytes() >= 3840 * 2160 * 4);
}

#[test]
fn backdrop_blur_allocates_scratch_on_demand_and_reuses_it() {
    let mut renderer: SoftwareRenderer =
        SoftwareRenderer::with_config(64, 64, RenderConfig::software());
    let mut display_list: DisplayList = DisplayList::default();
    display_list.reset(Size::new(64.0, 64.0), 1.0);
    display_list.push(DrawCommand::Clear(COLOR_WHITE));
    display_list.push(DrawCommand::BackdropBlur {
        rect: Rect::new(8.0, 8.0, 48.0, 48.0),
        radius: CornerRadius::new(4.0, 4.0, 4.0, 4.0),
        blur_radius: 6.0,
    });
    assert_eq!(renderer.blur_scratch_capacity(), 0);
    let (_, first_shaded): (usize, usize) = renderer.render(&display_list, DamageRegion::full());
    assert!(first_shaded > 0);
    let scratch_capacity: usize = renderer.blur_scratch_capacity();
    assert!(scratch_capacity > 0);
    let (_, second_shaded): (usize, usize) = renderer.render(&display_list, DamageRegion::full());
    assert!(second_shaded > 0);
    assert_eq!(renderer.blur_scratch_capacity(), scratch_capacity);
    assert_eq!(renderer.base_cache_capacity(), 0);
}

#[test]
fn portal_animation_reuses_portal_and_clip_scratch_after_warmup() {
    let (mut tree, _, panel): (SceneTree, NodeId, NodeId) = build_portal_tree();
    let mut layout_engine: LayoutEngine = LayoutEngine::default();
    let mut display_list: DisplayList = DisplayList::default();
    let mut renderer: SoftwareRenderer =
        SoftwareRenderer::with_config(320, 240, RenderConfig::software());
    for frame in 0..180usize {
        let left: f32 = -240.0 + 240.0 * ((frame % 90) as f32 / 89.0);
        let _: u64 = render_portal_frame(
            &mut tree,
            panel,
            left,
            &mut layout_engine,
            &mut display_list,
            &mut renderer,
        );
    }
    let base_capacity: usize = renderer.base_cache_capacity();
    let clip_capacity: usize = renderer.clip_scratch_capacity();
    assert!(base_capacity >= 320 * 240 * 4);
    assert!(clip_capacity > 0);
    let closed_hash: u64 = render_portal_frame(
        &mut tree,
        panel,
        -240.0,
        &mut layout_engine,
        &mut display_list,
        &mut renderer,
    );
    let open_hash: u64 = render_portal_frame(
        &mut tree,
        panel,
        0.0,
        &mut layout_engine,
        &mut display_list,
        &mut renderer,
    );
    assert_ne!(closed_hash, open_hash);
    for frame in 0..90usize {
        let left: f32 = -240.0 + 240.0 * (frame as f32 / 89.0);
        let _: u64 = render_portal_frame(
            &mut tree,
            panel,
            left,
            &mut layout_engine,
            &mut display_list,
            &mut renderer,
        );
    }
    assert_eq!(renderer.base_cache_capacity(), base_capacity);
    assert_eq!(renderer.clip_scratch_capacity(), clip_capacity);
}

#[test]
fn portal_base_cache_resize_matches_fresh_renderer_and_retains_capacity() {
    let (mut tree, portal, panel): (SceneTree, NodeId, NodeId) = build_portal_tree();
    let mut layout_engine: LayoutEngine = LayoutEngine::default();
    let mut display_list: DisplayList = DisplayList::default();
    let mut renderer: SoftwareRenderer =
        SoftwareRenderer::with_config(320, 240, RenderConfig::software());
    for _ in 0..3usize {
        let _: u64 = render_portal_frame(
            &mut tree,
            panel,
            0.0,
            &mut layout_engine,
            &mut display_list,
            &mut renderer,
        );
    }
    let root: NodeId = tree.get_root();
    let mut root_style: Style = tree.get_node(root).expect("scene root").get_style();
    root_style.get_mut_layout().set_width(Length::Number(640.0));
    root_style
        .get_mut_layout()
        .set_height(Length::Number(480.0));
    tree.set_style(root, root_style);
    let mut portal_style: Style = tree.get_node(portal).expect("portal").get_style();
    portal_style
        .get_mut_layout()
        .set_width(Length::Number(640.0));
    portal_style
        .get_mut_layout()
        .set_height(Length::Number(480.0));
    tree.set_style(portal, portal_style);
    let mut panel_style: Style = tree.get_node(panel).expect("portal panel").get_style();
    panel_style
        .get_mut_layout()
        .set_height(Length::Number(480.0));
    tree.set_style(panel, panel_style);
    let _: LayoutStats = layout_engine.compute(&mut tree, Size::new(640.0, 480.0));
    PaintPass::build(
        &tree,
        Size::new(640.0, 480.0),
        1.0,
        COLOR_WHITE,
        &mut display_list,
    );
    for _ in 0..3usize {
        let _: (usize, usize) = renderer.render_with_physical_size(
            &display_list,
            DamageRegion::full(),
            Some((640, 480)),
        );
    }
    let mut fresh_renderer: SoftwareRenderer =
        SoftwareRenderer::with_config(640, 480, RenderConfig::software());
    for _ in 0..3usize {
        let _: (usize, usize) = fresh_renderer.render_with_physical_size(
            &display_list,
            DamageRegion::full(),
            Some((640, 480)),
        );
    }
    assert_eq!(
        renderer.get_framebuffer().fnv1a_hash(),
        fresh_renderer.get_framebuffer().fnv1a_hash()
    );
    let resized_capacity: usize = renderer.base_cache_capacity();
    assert!(resized_capacity >= 640 * 480 * 4);
    for _ in 0..3usize {
        let _: (usize, usize) = renderer.render_with_physical_size(
            &display_list,
            DamageRegion::full(),
            Some((640, 480)),
        );
    }
    assert_eq!(renderer.base_cache_capacity(), resized_capacity);
}

#[test]
fn warmed_portal_animation_has_zero_steady_state_allocations() {
    let (mut tree, _, panel): (SceneTree, NodeId, NodeId) = build_portal_tree();
    let mut layout_engine: LayoutEngine = LayoutEngine::default();
    let mut display_list: DisplayList = DisplayList::default();
    let mut renderer: SoftwareRenderer =
        SoftwareRenderer::with_config(320, 240, RenderConfig::software());
    for frame in 0..180usize {
        let left: f32 = -240.0 + 240.0 * ((frame % 90) as f32 / 89.0);
        let _: u64 = render_portal_frame(
            &mut tree,
            panel,
            left,
            &mut layout_engine,
            &mut display_list,
            &mut renderer,
        );
    }
    allocation_probe::r#fn::begin_allocations();
    for frame in 0..90usize {
        let left: f32 = -240.0 + 240.0 * (frame as f32 / 89.0);
        let _: u64 = render_portal_frame(
            &mut tree,
            panel,
            left,
            &mut layout_engine,
            &mut display_list,
            &mut renderer,
        );
    }
    let (allocation_count, allocation_bytes): (u64, u64) =
        allocation_probe::r#fn::end_allocations();
    assert_eq!(allocation_count, 0, "portal allocations={allocation_count}");
    assert_eq!(allocation_bytes, 0, "portal bytes={allocation_bytes}");
}

#[test]
fn cancel_subtree_transitions_allocates_nothing_and_preserves_outside_work() {
    let (mut tree, portal, panel): (SceneTree, NodeId, NodeId) = build_portal_tree();
    let root: NodeId = tree.get_root();
    let outside: NodeId = tree.create_view(Style::default());
    tree.append_child(root, outside);
    tree.start_transition(NodeTransition::route_slide_enter(panel, 120.0));
    tree.start_transition(NodeTransition::route_slide_enter(outside, 120.0));
    allocation_probe::r#fn::begin_allocations();
    tree.cancel_subtree_transitions(portal);
    let (allocation_count, allocation_bytes): (u64, u64) =
        allocation_probe::r#fn::end_allocations();
    assert_eq!(
        allocation_count, 0,
        "transition allocations={allocation_count}"
    );
    assert_eq!(allocation_bytes, 0, "transition bytes={allocation_bytes}");
    assert_eq!(tree.get_transitions().len(), 1);
    assert_eq!(tree.get_transitions()[0].get_node(), outside);
}
