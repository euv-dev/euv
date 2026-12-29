use super::*;

#[test]
fn flexbox_layout_and_cache_skip_clean_subtrees() {
    let mut tree: SceneTree = SceneTree::default();
    let root: NodeId = tree.get_root();
    let row: NodeId = tree.create_view(
        Style::default()
            .row()
            .width(Length::Number(400.0))
            .height(Length::Number(100.0))
            .gap(20.0)
            .padding(Edges::all(10.0)),
    );
    let left: NodeId = tree.create_view(
        Style::default()
            .width(Length::Number(100.0))
            .height(Length::Number(40.0)),
    );
    let right: NodeId =
        tree.create_view(Style::default().flex_grow(1.0).height(Length::Number(40.0)));
    tree.append_child(row, left);
    tree.append_child(row, right);
    tree.append_child(root, row);
    let mut engine: LayoutEngine = LayoutEngine::default();
    let first: LayoutStats = engine.compute(&mut tree, Size::new(800.0, 600.0));
    assert!(first.get_nodes_computed() >= 4);
    let left_rect: Rect = tree.get_node(left).unwrap().get_layout_box().get_bounds();
    let right_rect: Rect = tree.get_node(right).unwrap().get_layout_box().get_bounds();
    assert!((left_rect.get_x() - 10.0).abs() < 0.01);
    assert!((left_rect.get_width() - 100.0).abs() < 0.01);
    assert!((right_rect.get_x() - 130.0).abs() < 0.01);
    assert!((right_rect.get_width() - 260.0).abs() < 0.01);
    let second: LayoutStats = engine.compute(&mut tree, Size::new(800.0, 600.0));
    assert_eq!(second.get_nodes_computed(), 0);
    assert_eq!(second.get_subtrees_skipped(), 1);
}

#[test]
fn grid_layout_and_zindex_hit_test_work() {
    let mut tree: SceneTree = SceneTree::default();
    let root: NodeId = tree.get_root();
    let grid: NodeId = tree.create_view(
        Style::default()
            .grid(2)
            .width(Length::Number(220.0))
            .gap(20.0),
    );
    let cell_a: NodeId = tree.create_view(Style::default().height(Length::Number(50.0)));
    let cell_b: NodeId = tree.create_view(Style::default().height(Length::Number(50.0)));
    let overlay: NodeId = tree.create_view(
        Style::default()
            .position(Position::Fixed)
            .inset(Some(0.0), None, None, Some(0.0))
            .width(Length::Number(220.0))
            .height(Length::Number(50.0))
            .z_index(100),
    );
    tree.append_child(grid, cell_a);
    tree.append_child(grid, cell_b);
    tree.append_child(root, grid);
    tree.append_child(root, overlay);
    let mut engine: LayoutEngine = LayoutEngine::default();
    let _: LayoutStats = engine.compute(&mut tree, Size::new(400.0, 300.0));
    let rect_b: Rect = tree.get_node(cell_b).unwrap().get_layout_box().get_bounds();
    assert!((rect_b.get_x() - 120.0).abs() < 0.01);
    assert!((rect_b.get_width() - 100.0).abs() < 0.01);
    assert_eq!(hit_test(&tree, Point::new(15.0, 15.0)), Some(overlay));
}

#[test]
fn flex_grow_sidebar_and_table_cells_never_overflow_viewport() {
    let mut tree: SceneTree = SceneTree::default();
    let root: NodeId = tree.get_root();
    let shell: NodeId = tree.create_view(
        Style::default()
            .row()
            .width(Length::Percent(100.0))
            .height(Length::Percent(100.0))
            .overflow(Overflow::Hidden),
    );
    let nav: NodeId = tree.create_view(
        Style::default()
            .column()
            .width(Length::Number(240.0))
            .height(Length::Percent(100.0)),
    );
    let main_area: NodeId = tree.create_scroll_view(
        Style::default()
            .column()
            .flex_grow(1.0)
            .height(Length::Percent(100.0))
            .padding(Edges::all(24.0)),
    );
    let table_row: NodeId = tree.create_view(Style::default().row().width(Length::Percent(100.0)));
    let cell_a: NodeId =
        tree.create_view(Style::default().flex_grow(1.0).overflow(Overflow::Hidden));
    let cell_b: NodeId =
        tree.create_view(Style::default().flex_grow(1.0).overflow(Overflow::Hidden));
    let txt_a: NodeId = tree.create_text("Target".to_string(), Style::default().font_size(13.0));
    let txt_b: NodeId = tree.create_text(
        "Metal / Vulkan".to_string(),
        Style::default().font_size(13.0),
    );
    tree.append_child(cell_a, txt_a);
    tree.append_child(cell_b, txt_b);
    tree.append_child(table_row, cell_a);
    tree.append_child(table_row, cell_b);
    tree.append_child(main_area, table_row);
    tree.append_child(shell, nav);
    tree.append_child(shell, main_area);
    tree.append_child(root, shell);
    let mut engine: LayoutEngine = LayoutEngine::default();
    let _: LayoutStats = engine.compute(&mut tree, Size::new(1200.0, 800.0));
    let main_b: Rect = tree
        .get_node(main_area)
        .unwrap()
        .get_layout_box()
        .get_bounds();
    let row_b: Rect = tree
        .get_node(table_row)
        .unwrap()
        .get_layout_box()
        .get_bounds();
    assert!((main_b.get_x() - 240.0).abs() < 0.01);
    assert!((main_b.get_width() - 960.0).abs() < 0.01);
    assert!(main_b.right() <= 1200.01);
    assert!(row_b.get_height() > 10.0 && row_b.get_height() < 60.0);
    assert!(row_b.right() <= 1200.01);
}

#[test]
fn word_boundary_text_wrap_and_uniform_baseline_glyph_advances_prevent_overlap() {
    let measurer: DeterministicTextMeasurer = DeterministicTextMeasurer;
    let style: TextStyle = TextStyle::default();
    let result: TextLayoutResult = measurer.measure("Hello Native World", style, Some(90.0));
    assert!(result.get_lines().len() >= 2);
    assert_eq!(result.get_lines()[0].get_text().as_str(), "Hello Native");
    let mut atlas: GlyphAtlas = GlyphAtlas::default();
    let provider: NativeSystemFont = NativeSystemFont::system();
    let g_cap: RasterizedGlyph = atlas
        .get_or_rasterize_with(GlyphKey::from_style('W', 28.0, FontWeight::Bold), &provider)
        .clone();
    let g_desc: RasterizedGlyph = atlas
        .get_or_rasterize_with(GlyphKey::from_style('g', 28.0, FontWeight::Bold), &provider)
        .clone();
    let g_narrow: RasterizedGlyph = atlas
        .get_or_rasterize_with(
            GlyphKey::from_style('i', 28.0, FontWeight::Normal),
            &provider,
        )
        .clone();
    assert!(g_cap.get_advance() > g_narrow.get_advance());
    assert!(g_cap.get_advance() >= 10);
    assert_eq!(g_cap.get_height(), g_desc.get_height());
}

#[test]
fn top_layer_portal_hit_test_and_overlay_scrollbar_commands_work_when_scrolled() {
    let mut tree: SceneTree = SceneTree::default();
    let root: NodeId = tree.get_root();
    let scroller: NodeId = tree.create_scroll_view(
        Style::default()
            .column()
            .width(Length::Number(400.0))
            .height(Length::Number(200.0))
            .padding(Edges::all(16.0)),
    );
    let tall_child: NodeId = tree.create_view(
        Style::default()
            .width(Length::Percent(100.0))
            .height(Length::Number(800.0)),
    );
    let portal: NodeId = tree.create_portal(
        Style::default()
            .position(Position::Fixed)
            .inset(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
            .width(Length::Percent(100.0))
            .height(Length::Percent(100.0))
            .justify(JustifyContent::Center)
            .align(AlignItems::Center)
            .z_index(1000),
    );
    let dialog_btn: NodeId = tree.create_view(
        Style::default()
            .width(Length::Number(120.0))
            .height(Length::Number(40.0))
            .background(Color::hex(0x18181B))
            .cursor(CursorIcon::Pointer),
    );
    tree.append_child(portal, dialog_btn);
    tree.append_child(scroller, tall_child);
    tree.append_child(scroller, portal);
    tree.append_child(root, scroller);
    let mut engine: LayoutEngine = LayoutEngine::default();
    let _: LayoutStats = engine.compute(&mut tree, Size::new(400.0, 200.0));
    tree.set_scroll_offset(scroller, Point::new(0.0, 300.0));
    assert_eq!(hit_test(&tree, Point::new(200.0, 100.0)), Some(dialog_btn));
    let mut dl_mobile: DisplayList = DisplayList::default();
    PaintPass::build(
        &tree,
        Size::new(400.0, 200.0),
        1.0,
        Color::hex(0xFFFFFF),
        &mut dl_mobile,
    );
    let mobile_scrollbars: usize = dl_mobile
        .get_commands()
        .iter()
        .filter(|cmd: &&DrawCommand| {
            matches!(
                cmd,
                DrawCommand::FillRoundedRect { rect, .. }
                    if rect.get_width() <= 6.5 && rect.get_x() > 380.0
            )
        })
        .count();
    assert_eq!(
        mobile_scrollbars, 0,
        "mobile compact viewports (< 640px) must hide scrollbars"
    );
    let mut dl_land_phone: DisplayList = DisplayList::default();
    PaintPass::build(
        &tree,
        Size::new(900.0, 411.0),
        1.0,
        Color::hex(0xFFFFFF),
        &mut dl_land_phone,
    );
    let land_phone_scrollbars: usize = dl_land_phone
        .get_commands()
        .iter()
        .filter(|cmd: &&DrawCommand| {
            matches!(
                cmd,
                DrawCommand::FillRoundedRect { rect, .. }
                    if rect.get_width() <= 6.5 && rect.get_x() > 380.0
            )
        })
        .count();
    assert_eq!(
        land_phone_scrollbars, 0,
        "landscape phone viewports must hide scrollbars"
    );
    let mut dl_foldable: DisplayList = DisplayList::default();
    PaintPass::build(
        &tree,
        Size::new(699.0, 1017.0),
        1.0,
        Color::hex(0xFFFFFF),
        &mut dl_foldable,
    );
    let foldable_scrollbars: usize = dl_foldable
        .get_commands()
        .iter()
        .filter(|cmd: &&DrawCommand| {
            matches!(
                cmd,
                DrawCommand::FillRoundedRect { rect, .. }
                    if rect.get_width() <= 6.5 && rect.get_x() > 380.0
            )
        })
        .count();
    assert_eq!(
        foldable_scrollbars, 0,
        "foldable mobile viewports (< 900px width) must hide scrollbars"
    );
    let mut display_list: DisplayList = DisplayList::default();
    PaintPass::build(
        &tree,
        Size::new(1440.0, 900.0),
        1.0,
        Color::hex(0xFFFFFF),
        &mut display_list,
    );
    let scrollbar_rects: usize = display_list
        .get_commands()
        .iter()
        .filter(|cmd: &&DrawCommand| {
            matches!(
                cmd,
                DrawCommand::FillRoundedRect { rect, .. }
                    if rect.get_width() <= 6.5 && rect.get_x() > 380.0
            )
        })
        .count();
    assert!(scrollbar_rects >= 1);
}

#[test]
fn percent_width_flex_child_does_not_resolve_percentage_twice() {
    let mut tree: SceneTree = SceneTree::default();
    let root: NodeId = tree.create_node(
        NodeKind::View,
        Style::default()
            .row()
            .width(Length::Percent(100.0))
            .height(Length::Percent(100.0)),
    );
    tree.set_root(root);
    let drawer: NodeId = tree.create_node(
        NodeKind::ScrollView,
        Style::default()
            .column()
            .width(Length::Percent(64.0))
            .max_width(Length::Number(232.0))
            .height(Length::Percent(100.0))
            .padding(Edges::all(16.0)),
    );
    let item: NodeId = tree.create_node(
        NodeKind::View,
        Style::default()
            .width(Length::Percent(100.0))
            .height(Length::Number(36.0)),
    );
    tree.append_child(drawer, item);
    tree.append_child(root, drawer);
    let mut engine: LayoutEngine = LayoutEngine::default();
    let _: LayoutStats = engine.compute(&mut tree, Size::new(411.0, 914.0));
    let drawer_w: f32 = tree
        .get_node(drawer)
        .expect("drawer node")
        .get_layout_box()
        .get_bounds()
        .get_width();
    let item_w: f32 = tree
        .get_node(item)
        .expect("item node")
        .get_layout_box()
        .get_bounds()
        .get_width();
    assert!((drawer_w - 232.0).abs() < 1.0, "drawer_w={drawer_w}");
    assert!((item_w - 200.0).abs() < 1.0, "item_w={item_w}");
}

#[test]
fn scroll_offset_preserved_across_freeze_resume_and_inplace_restyle() {
    let mut win: WindowConfig = WindowConfig::default();
    win.set_size(480, 320).set_render(RenderConfig::software());
    let mut config_spec: AppConfig = AppConfig::default();
    config_spec.set_window(win);
    let _: &mut AppConfig = config_spec.set_mode(AppMode::Headless);
    let mut app: App = App::new(config_spec).unwrap();
    let (page_a, scroll_a, page_b, scroll_b): (NodeId, NodeId, NodeId, NodeId) =
        app.get_scene().with_write(
            |tree: &mut SceneTree| {
                let root: NodeId = tree.get_root();
                let pa: NodeId = tree.create_view(
                    Style::default()
                        .column()
                        .width(Length::Percent(100.0))
                        .height(Length::Percent(100.0)),
                );
                let sa: NodeId = tree.create_scroll_view(
                    Style::default()
                        .column()
                        .width(Length::Number(400.0))
                        .height(Length::Number(220.0))
                        .background(COLOR_WHITE),
                );
                let content_a: NodeId = tree.create_view(
                    Style::default()
                        .width(Length::Number(960.0))
                        .height(Length::Number(1200.0))
                        .background(Color::hex(0xF1F5F9)),
                );
                tree.append_child(sa, content_a);
                tree.append_child(pa, sa);
                let pb: NodeId = tree.create_view(
                    Style::default()
                        .column()
                        .width(Length::Percent(100.0))
                        .height(Length::Percent(100.0))
                        .display(Display::None),
                );
                let sb: NodeId = tree.create_scroll_view(
                    Style::default()
                        .column()
                        .width(Length::Number(400.0))
                        .height(Length::Number(220.0))
                        .background(COLOR_WHITE),
                );
                let content_b: NodeId = tree.create_view(
                    Style::default()
                        .width(Length::Percent(100.0))
                        .height(Length::Number(1000.0)),
                );
                tree.append_child(sb, content_b);
                tree.append_child(pb, sb);
                tree.replace_children(root, vec![pa, pb]);
                (pa, sa, pb, sb)
            },
            (
                NodeId::default(),
                NodeId::default(),
                NodeId::default(),
                NodeId::default(),
            ),
        );
    let _: FrameStats = app.step_frame().unwrap();
    app.get_scene().with_write(
        |tree: &mut SceneTree| {
            tree.set_scroll_offset(scroll_a, Point::new(145.0, 320.0));
        },
        (),
    );
    app.get_scene().freeze_subtree(page_a);
    app.get_scene().resume_subtree(page_b);
    let _: FrameStats = app.step_frame().unwrap();
    let wid: WindowId = app.get_window_state().get_id();
    app.dispatch_window_event(WindowEvent::Scroll(wid, Point::new(0.0, 90.0)));
    let _: FrameStats = app.step_frame().unwrap();
    let (sa_frozen, sb_scrolled): (Point, Point) = app.get_scene().with_read(
        |tree: &SceneTree| {
            (
                tree.get_node(scroll_a)
                    .unwrap()
                    .get_layout_box()
                    .get_scroll_offset(),
                tree.get_node(scroll_b)
                    .unwrap()
                    .get_layout_box()
                    .get_scroll_offset(),
            )
        },
        (Point::default(), Point::default()),
    );
    assert!((sa_frozen.get_x() - 145.0).abs() < 0.01);
    assert!((sa_frozen.get_y() - 320.0).abs() < 0.01);
    assert!((sb_scrolled.get_y() - 90.0).abs() < 0.01);
    app.get_scene().with_write(
        |tree: &mut SceneTree| {
            let mut computed_style: Style = tree.get_node(scroll_a).unwrap().get_style();
            computed_style = computed_style
                .background(Color::hex(0x0F172A))
                .color(COLOR_WHITE);
            tree.set_style(scroll_a, computed_style);
        },
        (),
    );
    let _: FrameStats = app.step_frame().unwrap();
    app.get_scene().freeze_subtree(page_b);
    app.get_scene().resume_subtree(page_a);
    let _: FrameStats = app.step_frame().unwrap();
    let sa_resumed: Point = app.get_scene().with_read(
        |tree: &SceneTree| {
            tree.get_node(scroll_a)
                .unwrap()
                .get_layout_box()
                .get_scroll_offset()
        },
        Point::default(),
    );
    assert!((sa_resumed.get_x() - 145.0).abs() < 0.01);
    assert!((sa_resumed.get_y() - 320.0).abs() < 0.01);
    app.get_scene().with_write(
        |tree: &mut SceneTree| {
            let mut element_style: Style = tree.get_node(scroll_a).unwrap().get_style();
            element_style = element_style
                .background(Color::hex(0x1E293B))
                .color(Color::hex(0xE2E8F0));
            tree.set_style(scroll_a, element_style);
        },
        (),
    );
    let restyle_stats: FrameStats = app.step_frame().unwrap();
    assert_eq!(restyle_stats.get_layout_nodes(), 0);
    let sa_after_restyle: Point = app.get_scene().with_read(
        |tree: &SceneTree| {
            tree.get_node(scroll_a)
                .unwrap()
                .get_layout_box()
                .get_scroll_offset()
        },
        Point::default(),
    );
    assert!((sa_after_restyle.get_x() - 145.0).abs() < 0.01);
    assert!((sa_after_restyle.get_y() - 320.0).abs() < 0.01);
    app.get_scene().with_write(
        |tree: &mut SceneTree| {
            tree.set_scroll_offset(scroll_a, Point::default());
        },
        (),
    );
    let sa_reset: Point = app.get_scene().with_read(
        |tree: &SceneTree| {
            tree.get_node(scroll_a)
                .unwrap()
                .get_layout_box()
                .get_scroll_offset()
        },
        Point::new(99.0, 99.0),
    );
    assert_eq!(sa_reset, Point::default());
}

#[test]
fn nested_bidirectional_scroll_container_scrolls_both_axes_and_chains_leftover_to_parent() {
    let mut win: WindowConfig = WindowConfig::default();
    win.set_size(1280, 720).set_render(RenderConfig::software());
    let mut config_spec: AppConfig = AppConfig::default();
    config_spec.set_window(win);
    let _: &mut AppConfig = config_spec.set_mode(AppMode::Headless);
    let mut app: App = App::new(config_spec).unwrap();
    let (outer_sc, inner_sc): (NodeId, NodeId) = app.get_scene().with_write(
        |tree: &mut SceneTree| {
            let root: NodeId = tree.get_root();
            let outer: NodeId = tree.create_scroll_view(
                Style::default()
                    .column()
                    .width(Length::Percent(100.0))
                    .height(Length::Number(400.0))
                    .padding(Edges::all(16.0))
                    .gap(12.0),
            );
            let top_pad: NodeId = tree.create_view(
                Style::default()
                    .width(Length::Percent(100.0))
                    .height(Length::Number(40.0)),
            );
            let inner: NodeId = tree.create_scroll_view(
                Style::default()
                    .column()
                    .width(Length::Number(320.0))
                    .max_height(Length::Number(160.0))
                    .padding(Edges::all(8.0)),
            );
            let code_sheet: NodeId = tree.create_view(
                Style::default()
                    .column()
                    .min_width(Length::Number(900.0))
                    .gap(4.0),
            );
            for line_idx in 0..16u32 {
                let line: NodeId = tree.create_text(
                    format!("let line_{line_idx}: &str = \"long_horizontal_code_segment_for_overflow_testing\";"),
                    Style::default()
                        .font_size(13.0)
                        .text_overflow(TextOverflow::Clip),
                );
                tree.append_child(code_sheet, line);
            }
            let bottom_pad: NodeId = tree.create_view(
                Style::default()
                    .width(Length::Percent(100.0))
                    .height(Length::Number(900.0)),
            );
            tree.append_child(inner, code_sheet);
            tree.append_child(outer, top_pad);
            tree.append_child(outer, inner);
            tree.append_child(outer, bottom_pad);
            tree.replace_children(root, vec![outer]);
            (outer, inner)
        },
        (NodeId::default(), NodeId::default()),
    );
    let _: FrameStats = app.step_frame().unwrap();
    let (inner_max_x, inner_max_y, outer_max_y): (f32, f32, f32) = app.get_scene().with_read(
        |tree: &SceneTree| {
            let ib: LayoutBox = tree.get_node(inner_sc).unwrap().get_layout_box();
            let ob: LayoutBox = tree.get_node(outer_sc).unwrap().get_layout_box();
            (
                (ib.get_content_size().get_width() - ib.get_content_bounds().get_width()).max(0.0),
                (ib.get_content_size().get_height() - ib.get_content_bounds().get_height())
                    .max(0.0),
                (ob.get_content_size().get_height() - ob.get_content_bounds().get_height())
                    .max(0.0),
            )
        },
        (0.0, 0.0, 0.0),
    );
    assert!(inner_max_x > 500.0, "inner_max_x={inner_max_x}");
    assert!(inner_max_y > 150.0, "inner_max_y={inner_max_y}");
    assert!(outer_max_y > 500.0, "outer_max_y={outer_max_y}");
    let wid: WindowId = app.get_window_state().get_id();
    let inner_bounds: Rect = app.get_scene().node_screen_bounds(inner_sc).unwrap();
    let inside_inner: Point = Point::new(
        inner_bounds.get_x() + inner_bounds.get_width() * 0.5,
        inner_bounds.get_y() + inner_bounds.get_height() * 0.5,
    );
    app.dispatch_window_event(WindowEvent::PointerMove(
        wid,
        PointerEvent::new(
            1,
            PointerDevice::Mouse,
            inside_inner,
            PointerButton::Primary,
            0.0,
            Modifiers::default(),
        ),
    ));
    app.dispatch_window_event(WindowEvent::Scroll(wid, Point::new(120.0, 0.0)));
    let after_h: Point = app.get_scene().with_read(
        |tree: &SceneTree| {
            tree.get_node(inner_sc)
                .unwrap()
                .get_layout_box()
                .get_scroll_offset()
        },
        Point::default(),
    );
    assert!((after_h.get_x() - 120.0).abs() < 0.01);
    assert!(after_h.get_y().abs() < 0.01);
    app.dispatch_window_event(WindowEvent::PointerMove(
        wid,
        PointerEvent::new(
            1,
            PointerDevice::Mouse,
            inside_inner,
            PointerButton::Primary,
            0.0,
            Modifiers::new(true, false, false, false),
        ),
    ));
    app.dispatch_window_event(WindowEvent::Scroll(wid, Point::new(0.0, 80.0)));
    let after_shift: Point = app.get_scene().with_read(
        |tree: &SceneTree| {
            tree.get_node(inner_sc)
                .unwrap()
                .get_layout_box()
                .get_scroll_offset()
        },
        Point::default(),
    );
    assert!((after_shift.get_x() - 200.0).abs() < 0.01);
    app.dispatch_window_event(WindowEvent::PointerMove(
        wid,
        PointerEvent::new(
            1,
            PointerDevice::Mouse,
            inside_inner,
            PointerButton::Primary,
            0.0,
            Modifiers::default(),
        ),
    ));
    app.dispatch_window_event(WindowEvent::Scroll(wid, Point::new(0.0, 100.0)));
    let (inner_v1, outer_v1): (Point, Point) = app.get_scene().with_read(
        |tree: &SceneTree| {
            (
                tree.get_node(inner_sc)
                    .unwrap()
                    .get_layout_box()
                    .get_scroll_offset(),
                tree.get_node(outer_sc)
                    .unwrap()
                    .get_layout_box()
                    .get_scroll_offset(),
            )
        },
        (Point::default(), Point::default()),
    );
    assert!((inner_v1.get_y() - 100.0).abs() < 0.01);
    assert!(outer_v1.get_y().abs() < 0.01);
    app.dispatch_window_event(WindowEvent::Scroll(
        wid,
        Point::new(0.0, inner_max_y + 75.0),
    ));
    let (inner_v2, outer_v2): (Point, Point) = app.get_scene().with_read(
        |tree: &SceneTree| {
            (
                tree.get_node(inner_sc)
                    .unwrap()
                    .get_layout_box()
                    .get_scroll_offset(),
                tree.get_node(outer_sc)
                    .unwrap()
                    .get_layout_box()
                    .get_scroll_offset(),
            )
        },
        (Point::default(), Point::default()),
    );
    assert!((inner_v2.get_y() - inner_max_y).abs() < 0.5);
    assert!(
        outer_v2.get_y() > 50.0,
        "leftover vertical scroll must propagate to outer container: outer_y={}",
        outer_v2.get_y()
    );
    let mut display_list: DisplayList = DisplayList::default();
    app.get_scene().with_read(
        |tree: &SceneTree| {
            PaintPass::build(
                tree,
                Size::new(1280.0, 720.0),
                1.0,
                COLOR_WHITE,
                &mut display_list,
            );
        },
        (),
    );
    let inner_screen: Rect = app.get_scene().node_screen_bounds(inner_sc).unwrap();
    let has_v_thumb: bool = display_list.get_commands().iter().any(|cmd: &DrawCommand| {
        matches!(
            cmd,
            DrawCommand::FillRoundedRect { rect, .. }
                if rect.get_width() <= 6.5
                    && rect.get_height() >= 18.0
                    && rect.get_x() >= inner_screen.right() - 12.0
                    && rect.get_x() <= inner_screen.right()
                    && rect.get_y() >= inner_screen.get_y()
                    && rect.bottom() <= inner_screen.bottom()
        )
    });
    let has_h_thumb: bool = display_list.get_commands().iter().any(|cmd: &DrawCommand| {
        matches!(
            cmd,
            DrawCommand::FillRoundedRect { rect, .. }
                if rect.get_height() <= 6.5
                    && rect.get_width() >= 18.0
                    && rect.get_y() >= inner_screen.bottom() - 12.0
                    && rect.get_y() <= inner_screen.bottom()
                    && rect.get_x() >= inner_screen.get_x()
                    && rect.right() <= inner_screen.right()
        )
    });
    assert!(has_v_thumb, "expected vertical scrollbar thumb on inner_sc");
    assert!(
        has_h_thumb,
        "expected horizontal scrollbar thumb on inner_sc"
    );
    let h_bar_y: f32 = inner_screen.bottom() - 4.0;
    app.dispatch_window_event(WindowEvent::PointerDown(
        wid,
        PointerEvent::new(
            1,
            PointerDevice::Mouse,
            Point::new(inner_screen.get_x() + 110.0, h_bar_y),
            PointerButton::Primary,
            1.0,
            Modifiers::default(),
        ),
    ));
    app.dispatch_window_event(WindowEvent::PointerMove(
        wid,
        PointerEvent::new(
            1,
            PointerDevice::Mouse,
            Point::new(inner_screen.get_x() + 160.0, h_bar_y),
            PointerButton::Primary,
            1.0,
            Modifiers::default(),
        ),
    ));
    app.dispatch_window_event(WindowEvent::PointerUp(
        wid,
        PointerEvent::new(
            1,
            PointerDevice::Mouse,
            Point::new(inner_screen.get_x() + 160.0, h_bar_y),
            PointerButton::Primary,
            0.0,
            Modifiers::default(),
        ),
    ));
    let after_hbar_drag_x: f32 = app.get_scene().with_read(
        |tree: &SceneTree| {
            tree.get_node(inner_sc)
                .unwrap()
                .get_layout_box()
                .get_scroll_offset()
                .get_x()
        },
        0.0,
    );
    assert!(
        after_hbar_drag_x > 220.0 && after_hbar_drag_x < inner_max_x - 80.0,
        "dragging horizontal scrollbar must move scroll_x into middle range: got {after_hbar_drag_x}"
    );
    let touch_y: f32 = (inner_screen.get_y().max(0.0) + inner_screen.bottom() - 14.0) * 0.5;
    let touch_start: Point = Point::new(inner_screen.get_x() + 220.0, touch_y);
    let touch_end: Point = Point::new(inner_screen.get_x() + 140.0, touch_y);
    app.dispatch_window_event(WindowEvent::PointerDown(
        wid,
        PointerEvent::new(
            9,
            PointerDevice::Touch,
            touch_start,
            PointerButton::Primary,
            1.0,
            Modifiers::default(),
        ),
    ));
    app.dispatch_window_event(WindowEvent::PointerMove(
        wid,
        PointerEvent::new(
            9,
            PointerDevice::Touch,
            touch_end,
            PointerButton::Primary,
            1.0,
            Modifiers::default(),
        ),
    ));
    app.dispatch_window_event(WindowEvent::PointerUp(
        wid,
        PointerEvent::new(
            9,
            PointerDevice::Touch,
            touch_end,
            PointerButton::Primary,
            0.0,
            Modifiers::default(),
        ),
    ));
    let after_touch_x: f32 = app.get_scene().with_read(
        |tree: &SceneTree| {
            tree.get_node(inner_sc)
                .unwrap()
                .get_layout_box()
                .get_scroll_offset()
                .get_x()
        },
        0.0,
    );
    assert!(
        after_touch_x > after_hbar_drag_x + 20.0,
        "horizontal touch drag must scroll inner_sc: before={after_hbar_drag_x} after={after_touch_x}"
    );
}

#[test]
fn text_measurer_wrap_tolerates_float_rounding_and_chrome_round_trips() {
    let measurer: DeterministicTextMeasurer = DeterministicTextMeasurer;
    let badge_style: TextStyle = *TextStyle::default()
        .set_font_size(11.0)
        .set_weight(FontWeight::Bold);
    let math_unconstrained: TextLayoutResult = measurer.measure("MATH", badge_style, None);
    let math_w: f32 = math_unconstrained.get_size().get_width();
    let math_chrome_rt: f32 = (math_w + 16.0) - 16.0;
    let math_minus_ulp: f32 = f32::from_bits(math_w.to_bits().saturating_sub(2));
    for width_sample in [math_w, math_chrome_rt, math_minus_ulp, math_w - 0.01] {
        let re: TextLayoutResult = measurer.measure("MATH", badge_style, Some(width_sample));
        assert_eq!(re.get_lines().len(), 1);
        assert_eq!(re.get_lines()[0].get_text().as_str(), "MATH");
    }
    let body_style: TextStyle = *TextStyle::default().set_font_size(14.0);
    let samples: [&str; 3] = [
        "Avoid calling blocking synchronous I/O inside Legacy",
        "Render native GFM alerts, checklists, tables, and",
        "Trailing spaces must round-trip cleanly   ",
    ];
    for sample in samples {
        let base: TextLayoutResult = measurer.measure(sample, body_style, None);
        let base_w: f32 = base.get_size().get_width();
        let wrapped_single: TextLayoutResult = measurer.measure(sample, body_style, Some(1000.0));
        let stripped_w: f32 = wrapped_single.get_size().get_width();
        let chrome_rt: f32 = (stripped_w + 28.0) - 28.0;
        let minus_ulp: f32 = f32::from_bits(stripped_w.to_bits().saturating_sub(4));
        for width_sample in [base_w, stripped_w, chrome_rt, minus_ulp, stripped_w - 0.01] {
            let re: TextLayoutResult = measurer.measure(sample, body_style, Some(width_sample));
            assert_eq!(re.get_lines().len(), 1);
            assert_eq!(re.get_lines()[0].get_text().as_str(), sample.trim_end());
        }
    }
    let paragraph: &str = "Deterministic layout pass strips trailing spaces before line breaks and keeps Legacy intact";
    let pass1: TextLayoutResult = measurer.measure(paragraph, body_style, Some(220.0));
    assert!(pass1.get_lines().len() >= 2);
    let pass1_w: f32 = pass1.get_size().get_width();
    let pass1_chrome_rt: f32 = (pass1_w + 32.0) - 32.0;
    for width_sample in [pass1_w, pass1_chrome_rt, pass1_w - 0.01] {
        let pass2: TextLayoutResult = measurer.measure(paragraph, body_style, Some(width_sample));
        assert_eq!(pass2.get_lines().len(), pass1.get_lines().len());
        for (alpha_val, blue_val) in pass1.get_lines().iter().zip(pass2.get_lines().iter()) {
            assert_eq!(alpha_val.get_text(), blue_val.get_text());
        }
    }
    let mut tree: SceneTree = SceneTree::default();
    let root: NodeId = tree.get_root();
    let badge: NodeId =
        tree.create_view(Style::default().row().padding(Edges::symmetric(2.0, 8.0)));
    let badge_txt: NodeId = tree.create_text(
        "MATH".to_string(),
        Style::default()
            .font_size(11.0)
            .font_weight(FontWeight::Bold),
    );
    tree.append_child(badge, badge_txt);
    tree.append_child(root, badge);
    let mut engine: LayoutEngine = LayoutEngine::default();
    let _: LayoutStats = engine.compute(&mut tree, Size::new(400.0, 200.0));
    let txt_bounds: Rect = tree
        .get_node(badge_txt)
        .unwrap()
        .get_layout_box()
        .get_bounds();
    let render_pass: TextLayoutResult =
        measurer.measure("MATH", badge_style, Some(txt_bounds.get_width()));
    assert_eq!(render_pass.get_lines().len(), 1);
    assert_eq!(render_pass.get_lines()[0].get_text().as_str(), "MATH");
    assert!((render_pass.get_size().get_height() - txt_bounds.get_height()).abs() < 0.01);
}

#[test]
fn partial_layout_damage_matches_full_redraw_bit_exact_across_mutations() {
    fn build_scene(partial_enabled: bool) -> (App, NodeId, NodeId, NodeId, NodeId, NodeId, NodeId) {
        let mut win_cfg: WindowConfig = WindowConfig::default();
        win_cfg
            .set_size(640, 480)
            .set_render(RenderConfig::software());
        let mut config_spec: AppConfig = AppConfig::default();
        config_spec.set_window(win_cfg);
        let _: &mut AppConfig = config_spec.set_mode(AppMode::Headless);
        let mut app: App = App::new(config_spec).expect("headless app");
        app.set_partial_layout_damage(partial_enabled);
        app.set_telemetry_enabled(true);
        let mut ids: (NodeId, NodeId, NodeId, NodeId, NodeId, NodeId) = (
            NodeId::default(),
            NodeId::default(),
            NodeId::default(),
            NodeId::default(),
            NodeId::default(),
            NodeId::default(),
        );
        let _: NodeId = app.mount(|| {
            let mut ctx: Context = current_context();
            let root: NodeId = ctx.view(
                Style::default()
                    .column()
                    .width(Length::Number(640.0))
                    .height(Length::Number(480.0))
                    .padding(Edges::all(16.0))
                    .gap(12.0)
                    .background(Color::rgb(245, 247, 250)),
            );
            let move_row: NodeId = ctx.view(
                Style::default()
                    .row()
                    .width(Length::Number(608.0))
                    .height(Length::Number(80.0))
                    .gap(10.0)
                    .background(Color::rgb(232, 236, 244)),
            );
            let box_a: NodeId = ctx.view(
                Style::default()
                    .width(Length::Number(80.0))
                    .height(Length::Number(48.0))
                    .margin(Edges::new(8.0, 0.0, 0.0, 8.0))
                    .background(Color::rgb(59, 130, 246))
                    .border(2.0, Color::rgb(30, 64, 175))
                    .radius(8.0)
                    .shadow(Shadow::new(4.0, 6.0, 16.0, 3.0, Color::new(15, 23, 42, 90))),
            );
            let box_b: NodeId = ctx.view(
                Style::default()
                    .width(Length::Number(90.0))
                    .height(Length::Number(48.0))
                    .margin(Edges::new(8.0, 0.0, 0.0, 0.0))
                    .background(Color::rgb(16, 185, 129))
                    .radius(6.0),
            );
            let box_del: NodeId = ctx.view(
                Style::default()
                    .width(Length::Number(70.0))
                    .height(Length::Number(48.0))
                    .margin(Edges::new(8.0, 0.0, 0.0, 0.0))
                    .background(Color::rgb(239, 68, 68))
                    .shadow(Shadow::new(
                        2.0,
                        4.0,
                        12.0,
                        2.0,
                        Color::new(127, 29, 29, 80),
                    )),
            );
            ctx.append(move_row, box_a);
            ctx.append(move_row, box_b);
            ctx.append(move_row, box_del);
            let clip_card: NodeId = ctx.view(
                Style::default()
                    .row()
                    .width(Length::Number(260.0))
                    .height(Length::Number(96.0))
                    .overflow(Overflow::Hidden)
                    .radius(18.0)
                    .border(2.0, Color::rgb(71, 85, 105))
                    .background(Color::rgb(255, 255, 255))
                    .padding(Edges::all(8.0)),
            );
            let clip_child: NodeId = ctx.view(
                Style::default()
                    .width(Length::Number(120.0))
                    .height(Length::Number(84.0))
                    .background(Color::rgb(245, 158, 11)),
            );
            ctx.append(clip_card, clip_child);
            let scroll_box: NodeId = ctx.scroll_view(
                Style::default()
                    .column()
                    .width(Length::Number(240.0))
                    .height(Length::Number(120.0))
                    .gap(6.0)
                    .padding(Edges::all(6.0))
                    .border(1.0, Color::rgb(148, 163, 184))
                    .background(Color::rgb(255, 255, 255)),
            );
            for item_index in 0..8usize {
                let item: NodeId = ctx.view(
                    Style::default()
                        .width(Length::Number(210.0))
                        .height(Length::Number(34.0))
                        .background(if item_index % 2 == 0 {
                            Color::rgb(226, 232, 240)
                        } else {
                            Color::rgb(203, 213, 225)
                        })
                        .radius(4.0),
                );
                let label: NodeId = ctx.text(
                    format!("Row {item_index}"),
                    Style::default()
                        .font_size(12.0)
                        .color(Color::rgb(15, 23, 42)),
                );
                ctx.append(item, label);
                ctx.append(scroll_box, item);
            }
            ctx.append(root, move_row);
            ctx.append(root, clip_card);
            ctx.append(root, scroll_box);
            ids = (move_row, box_a, box_b, box_del, clip_child, scroll_box);
            root
        });
        let _: FrameStats = app.step_frame().expect("first frame");
        (app, ids.0, ids.1, ids.2, ids.3, ids.4, ids.5)
    }
    fn assert_pixel_parity(label: &str, partial_app: &App, full_app: &App) {
        let fb_p: &Framebuffer = partial_app
            .get_renderer()
            .framebuffer()
            .expect("partial fb");
        let fb_f: &Framebuffer = full_app.get_renderer().framebuffer().expect("full fb");
        assert_eq!(
            fb_p.get_width(),
            fb_f.get_width(),
            "{label}: width mismatch"
        );
        assert_eq!(
            fb_p.get_height(),
            fb_f.get_height(),
            "{label}: height mismatch"
        );
        assert_eq!(
            fb_p.get_pixels(),
            fb_f.get_pixels(),
            "{label}: partial layout damage framebuffer diverged from full redraw"
        );
    }
    let (mut app_p, row_p, a_p, b_p, del_p, clip_p, scroll_p): (
        App,
        NodeId,
        NodeId,
        NodeId,
        NodeId,
        NodeId,
        NodeId,
    ) = build_scene(true);
    let (mut app_f, row_f, a_f, b_f, del_f, clip_f, scroll_f): (
        App,
        NodeId,
        NodeId,
        NodeId,
        NodeId,
        NodeId,
        NodeId,
    ) = build_scene(false);
    assert_eq!(
        app_p.last_frame_telemetry().get_full_redraw_reason(),
        FullRedrawReason::FirstFrame
    );
    assert_pixel_parity("baseline", &app_p, &app_f);
    let _: FrameStats = app_p.step_frame().expect("idle frame");
    let idle_tel: FrameTelemetry = app_p.last_frame_telemetry();
    assert!(idle_tel.get_is_idle());
    assert_eq!(idle_tel.get_dirty_area_ratio(), 0.0);
    for (app, target) in [(&mut app_p, a_p), (&mut app_f, a_f)] {
        let _: bool = app
            .get_scene()
            .mutate_style(target, |computed_style: &mut Style| {
                let _: &mut LayoutStyle = computed_style
                    .get_mut_layout()
                    .set_width(Length::Number(140.0))
                    .set_margin(Edges::new(14.0, 0.0, 0.0, 28.0));
            });
        let _: FrameStats = app.step_frame().expect("move+grow");
    }
    let tel_grow: FrameTelemetry = app_p.last_frame_telemetry();
    assert_eq!(tel_grow.get_full_redraw_reason(), FullRedrawReason::None);
    assert!(
        tel_grow.get_dirty_area_ratio() > 0.0 && tel_grow.get_dirty_area_ratio() < 0.75,
        "expected surgical partial damage on move+grow, got ratio={}",
        tel_grow.get_dirty_area_ratio()
    );
    assert_pixel_parity("move_and_grow_with_shadow", &app_p, &app_f);
    for (app, target) in [(&mut app_p, a_p), (&mut app_f, a_f)] {
        let _: bool = app
            .get_scene()
            .mutate_style(target, |element_style: &mut Style| {
                let _: &mut LayoutStyle = element_style
                    .get_mut_layout()
                    .set_width(Length::Number(64.0))
                    .set_height(Length::Number(32.0))
                    .set_margin(Edges::new(4.0, 0.0, 0.0, 6.0));
                let _: &mut PaintStyle = element_style.get_mut_paint().set_shadow(None);
            });
        let _: FrameStats = app.step_frame().expect("shrink+no_shadow");
    }
    let tel_shrink: FrameTelemetry = app_p.last_frame_telemetry();
    assert_eq!(tel_shrink.get_full_redraw_reason(), FullRedrawReason::None);
    assert!(tel_shrink.get_dirty_area_ratio() < 0.75);
    assert_pixel_parity("shrink_and_remove_shadow", &app_p, &app_f);
    for (app, parent, victim) in [(&mut app_p, row_p, del_p), (&mut app_f, row_f, del_f)] {
        app.get_scene().remove_and_dispose_child(parent, victim);
        let _: FrameStats = app.step_frame().expect("delete");
    }
    let tel_del: FrameTelemetry = app_p.last_frame_telemetry();
    assert_eq!(tel_del.get_full_redraw_reason(), FullRedrawReason::None);
    assert!(tel_del.get_dirty_area_ratio() < 0.75);
    assert_pixel_parity("delete_node_with_shadow", &app_p, &app_f);
    for (app, target) in [(&mut app_p, clip_p), (&mut app_f, clip_f)] {
        let _: bool = app
            .get_scene()
            .mutate_style(target, |resolved_style: &mut Style| {
                let _: &mut LayoutStyle = resolved_style
                    .get_mut_layout()
                    .set_width(Length::Number(220.0))
                    .set_margin(Edges::new(0.0, 0.0, 0.0, 32.0));
            });
        let _: FrameStats = app.step_frame().expect("rounded_clip_move");
    }
    let tel_clip: FrameTelemetry = app_p.last_frame_telemetry();
    assert_eq!(tel_clip.get_full_redraw_reason(), FullRedrawReason::None);
    assert!(tel_clip.get_dirty_area_ratio() < 0.75);
    assert_pixel_parity("rounded_overflow_hidden_clip", &app_p, &app_f);
    for (app, scale_factor) in [(&mut app_p, scroll_p), (&mut app_f, scroll_f)] {
        app.get_scene().with_write(
            |tree: &mut SceneTree| {
                tree.set_scroll_offset(scale_factor, Point::new(0.0, 72.0));
            },
            (),
        );
        let _: FrameStats = app.step_frame().expect("scroll");
    }
    let tel_scroll: FrameTelemetry = app_p.last_frame_telemetry();
    assert_eq!(tel_scroll.get_full_redraw_reason(), FullRedrawReason::None);
    assert!(tel_scroll.get_dirty_area_ratio() < 0.75);
    assert_pixel_parity("scroll_container", &app_p, &app_f);
    for (app, target) in [(&mut app_p, b_p), (&mut app_f, b_f)] {
        let _: bool = app
            .get_scene()
            .mutate_style(target, |node_style: &mut Style| {
                let _: &mut LayoutStyle =
                    node_style.get_mut_layout().set_width(Length::Number(150.0));
            });
        let _: FrameStats = app.step_frame().expect("sibling_resize");
    }
    assert_eq!(
        app_p.last_frame_telemetry().get_full_redraw_reason(),
        FullRedrawReason::None
    );
    assert_pixel_parity("sibling_resize", &app_p, &app_f);
}

#[test]
fn layout_telemetry_separates_invalidations_passes_changed_passes_and_composite_only() {
    let mut tree: SceneTree = SceneTree::default();
    let root: NodeId = tree.get_root();
    let box_id: NodeId = tree.create_view(
        Style::default()
            .width(Length::Number(120.0))
            .height(Length::Number(60.0))
            .background(Color::rgb(59, 130, 246)),
    );
    tree.append_child(root, box_id);
    let mut engine: LayoutEngine = LayoutEngine::default();
    let box_size: Size = Size::new(400.0, 300.0);
    let s1: LayoutStats = engine.compute(&mut tree, box_size);
    assert!(s1.get_nodes_changed() >= 2);
    let t1: LayoutTelemetry = engine.layout_telemetry();
    assert_eq!(t1.get_passes(), 1);
    assert_eq!(t1.get_changed_passes(), 1);
    assert_eq!(t1.get_changed_nodes_total(), s1.get_nodes_changed() as u64);
    let inv_after_init: u64 = t1.get_invalidations();
    assert!(inv_after_init >= 1);
    let _: DamageRegion = tree.collect_paint_damage(1.0);
    let _: bool = tree.mutate_style(box_id, |computed_style: &mut Style| {
        let _: &mut PaintStyle = computed_style
            .get_mut_paint()
            .set_transform(Transform2D::new(24.0, 8.0, 1.0, 1.0, 0.0));
    });
    assert_eq!(tree.get_layout_invalidations(), inv_after_init);
    let bits_comp: u16 = tree.get_node(box_id).unwrap().get_dirty().get_bits();
    assert_ne!(bits_comp & DIRTY_COMPOSITE, 0);
    assert_eq!(bits_comp & DIRTY_PAINT, 0);
    let _: DamageRegion = tree.collect_paint_damage(1.0);
    assert!(tree.get_last_collect_composite_only());
    let s2: LayoutStats = engine.compute(&mut tree, box_size);
    assert_eq!(s2.get_nodes_computed(), 0);
    assert_eq!(s2.get_nodes_changed(), 0);
    let t2: LayoutTelemetry = engine.layout_telemetry();
    assert_eq!(t2.get_invalidations(), inv_after_init);
    assert_eq!(t2.get_passes(), 2);
    assert_eq!(t2.get_changed_passes(), 1);
    assert_eq!(t2.get_changed_nodes_total(), t1.get_changed_nodes_total());
    let _: bool = tree.mutate_style(box_id, |element_style: &mut Style| {
        let _: &mut LayoutStyle = element_style
            .get_mut_layout()
            .set_width(Length::Number(220.0));
    });
    assert!(tree.get_layout_invalidations() > inv_after_init);
    let s3: LayoutStats = engine.compute(&mut tree, box_size);
    assert!(s3.get_nodes_changed() >= 1);
    let t3: LayoutTelemetry = engine.layout_telemetry();
    assert_eq!(t3.get_passes(), 3);
    assert_eq!(t3.get_changed_passes(), 2);
    assert!(t3.get_changed_nodes_total() > t2.get_changed_nodes_total());
}

#[test]
fn deep_nested_multipass_flex_cold_layout_is_strict_on_and_edit_zero_clean_siblings() {
    let depth: usize = 14;
    let viewport: Size = Size::new(1280.0, 900.0);
    let mut tree_a: SceneTree = SceneTree::default();
    let root_a: NodeId = tree_a.get_root();
    let mut parent_a: NodeId = root_a;
    let mut clean_siblings_a: Vec<NodeId> = Vec::with_capacity(depth);
    let mut total_nodes_a: usize = 1;
    for level in 0..depth {
        let is_even: bool = level % 2 == 0;
        let container_style: Style = if is_even {
            Style::default()
                .row()
                .justify(JustifyContent::SpaceBetween)
                .align(AlignItems::Center)
                .padding(Edges::all(2.0))
                .gap(4.0)
        } else {
            Style::default()
                .column()
                .justify(JustifyContent::SpaceBetween)
                .align(AlignItems::Center)
                .padding(Edges::all(2.0))
                .gap(4.0)
        };
        let container: NodeId = tree_a.create_view(container_style);
        let sib_card: NodeId = tree_a.create_view(
            Style::default()
                .column()
                .width(Length::Number(48.0))
                .padding(Edges::all(2.0))
                .gap(2.0),
        );
        let sib_a: NodeId = tree_a.create_view(
            Style::default()
                .width(Length::Number(40.0))
                .height(Length::Number(12.0)),
        );
        let sib_b: NodeId = tree_a.create_view(
            Style::default()
                .width(Length::Number(40.0))
                .height(Length::Number(12.0)),
        );
        tree_a.append_child(sib_card, sib_a);
        tree_a.append_child(sib_card, sib_b);
        tree_a.append_child(container, sib_card);
        tree_a.append_child(parent_a, container);
        clean_siblings_a.push(sib_card);
        total_nodes_a += 4;
        parent_a = container;
    }
    let leaf_a: NodeId = tree_a.create_view(
        Style::default()
            .width(Length::Number(44.0))
            .height(Length::Number(20.0)),
    );
    tree_a.append_child(parent_a, leaf_a);
    total_nodes_a += 1;
    let mut engine_a: LayoutEngine = LayoutEngine::default();
    let cold_a: LayoutStats = engine_a.compute(&mut tree_a, viewport);
    assert!(
        cold_a.get_nodes_computed() <= total_nodes_a * 2,
        "depth-{depth} auto-sized multi-pass flex must be O(N), got {} for N={total_nodes_a}",
        cold_a.get_nodes_computed()
    );
    let clean_sizes_before: Vec<Size> = clean_siblings_a
        .iter()
        .copied()
        .map(|sid: NodeId| {
            let rect_bounds: Rect = tree_a.get_node(sid).unwrap().get_layout_box().get_bounds();
            Size::new(rect_bounds.get_width(), rect_bounds.get_height())
        })
        .collect();
    let _: bool = tree_a.mutate_style(leaf_a, |computed_style: &mut Style| {
        let _: &mut LayoutStyle = computed_style
            .get_mut_layout()
            .set_width(Length::Number(68.0));
    });
    let edit_a: LayoutStats = engine_a.compute(&mut tree_a, viewport);
    let split_a: SplitCacheStats = engine_a.split_cache_stats();
    let dirty_path_budget: usize = (depth + 2) * 2;
    assert!(
        edit_a.get_nodes_computed() <= dirty_path_budget,
        "1-node edit must compute 0 clean siblings: got {} > budget {dirty_path_budget}",
        edit_a.get_nodes_computed()
    );
    assert!(
        split_a.measure_hits() >= depth as u64,
        "expected >= {depth} clean-sibling measure hits, got {}",
        split_a.measure_hits()
    );
    assert!(
        split_a.final_hits() >= depth as u64,
        "expected >= {depth} clean-sibling final hits, got {}",
        split_a.final_hits()
    );
    for (idx, sid) in clean_siblings_a.iter().copied().enumerate() {
        let clip_bounds: Rect = tree_a.get_node(sid).unwrap().get_layout_box().get_bounds();
        assert!((clip_bounds.get_width() - clean_sizes_before[idx].get_width()).abs() < 0.01);
        assert!((clip_bounds.get_height() - clean_sizes_before[idx].get_height()).abs() < 0.01);
    }
    let new_leaf_w: f32 = tree_a
        .get_node(leaf_a)
        .unwrap()
        .get_layout_box()
        .get_bounds()
        .get_width();
    assert!((new_leaf_w - 68.0).abs() < 0.01);
    let mut tree_b: SceneTree = SceneTree::default();
    let root_b: NodeId = tree_b.get_root();
    let mut parent_b: NodeId = root_b;
    let mut total_nodes_b: usize = 1;
    for level in 0..depth {
        let wrapper: NodeId = tree_b.create_view(
            Style::default()
                .row()
                .flex_grow(1.0)
                .align(AlignItems::Stretch)
                .gap(2.0),
        );
        let fixed_sib: NodeId = tree_b.create_view(
            Style::default()
                .width(Length::Number(24.0))
                .height(Length::Number(18.0 + (level as f32))),
        );
        let sib_inner: NodeId = tree_b.create_view(
            Style::default()
                .width(Length::Number(16.0))
                .height(Length::Number(12.0)),
        );
        tree_b.append_child(fixed_sib, sib_inner);
        tree_b.append_child(wrapper, fixed_sib);
        tree_b.append_child(parent_b, wrapper);
        total_nodes_b += 3;
        parent_b = wrapper;
    }
    let leaf_b: NodeId =
        tree_b.create_view(Style::default().flex_grow(1.0).height(Length::Number(32.0)));
    tree_b.append_child(parent_b, leaf_b);
    total_nodes_b += 1;
    let mut engine_b: LayoutEngine = LayoutEngine::default();
    let cold_b: LayoutStats = engine_b.compute(&mut tree_b, viewport);
    assert!(
        cold_b.get_nodes_computed() <= total_nodes_b * 2,
        "depth-{depth} nested flex_grow+auto_cross cold layout must be O(N), got {} for N={total_nodes_b}",
        cold_b.get_nodes_computed()
    );
    let _: bool = tree_b.mutate_style(leaf_b, |element_style: &mut Style| {
        let _: &mut LayoutStyle = element_style
            .get_mut_layout()
            .set_height(Length::Number(42.0));
    });
    let edit_b: LayoutStats = engine_b.compute(&mut tree_b, viewport);
    let split_b: SplitCacheStats = engine_b.split_cache_stats();
    assert!(
        edit_b.get_nodes_computed() <= (depth + 3) * 2,
        "flex_grow 1-node edit must skip clean siblings, got {}",
        edit_b.get_nodes_computed()
    );
    assert!(split_b.measure_hits() >= depth as u64);
    assert!(split_b.final_hits() >= depth as u64);
}

#[test]
fn display_none_preserves_frozen_page_split_cache_in_o1_on_resume() {
    let mut tree: SceneTree = SceneTree::default();
    let root: NodeId = tree.get_root();
    let page_a: NodeId = tree.create_view(
        Style::default()
            .column()
            .width(Length::Percent(100.0))
            .height(Length::Percent(100.0))
            .gap(6.0)
            .padding(Edges::all(8.0)),
    );
    let mut sample_cards_a: Vec<NodeId> = Vec::new();
    for section_idx in 0..10usize {
        let section: NodeId = tree.create_view(
            Style::default()
                .row()
                .width(Length::Percent(100.0))
                .justify(JustifyContent::SpaceBetween)
                .align(AlignItems::Center)
                .gap(8.0),
        );
        for card_idx in 0..6usize {
            let card: NodeId = tree.create_view(
                Style::default()
                    .column()
                    .width(Length::Number(110.0))
                    .padding(Edges::all(4.0))
                    .gap(2.0),
            );
            let title: NodeId = tree.create_text(
                format!("Section {section_idx} Card {card_idx}"),
                Style::default().font_size(12.0),
            );
            let badge: NodeId = tree.create_view(
                Style::default()
                    .width(Length::Number(48.0))
                    .height(Length::Number(14.0)),
            );
            tree.append_child(card, title);
            tree.append_child(card, badge);
            tree.append_child(section, card);
            if card_idx == 0 {
                sample_cards_a.push(card);
            }
        }
        tree.append_child(page_a, section);
    }
    let page_b: NodeId = tree.create_view(
        Style::default()
            .column()
            .width(Length::Percent(100.0))
            .height(Length::Percent(100.0))
            .display(Display::None)
            .gap(4.0),
    );
    let mut b_children: Vec<NodeId> = Vec::new();
    for idx in 0..12usize {
        let item: NodeId = tree.create_view(
            Style::default()
                .row()
                .width(Length::Percent(100.0))
                .height(Length::Number(28.0)),
        );
        let label: NodeId = tree.create_text(
            format!("Frozen Page B Item {idx}"),
            Style::default().font_size(13.0),
        );
        tree.append_child(item, label);
        tree.append_child(page_b, item);
        b_children.push(label);
    }
    tree.append_child(root, page_a);
    tree.append_child(root, page_b);
    let box_size: Size = Size::new(960.0, 640.0);
    let mut engine: LayoutEngine = LayoutEngine::default();
    let init_stats: LayoutStats = engine.compute(&mut tree, box_size);
    assert!(init_stats.get_nodes_computed() >= 190);
    let expected_a_rects: Vec<Rect> = sample_cards_a
        .iter()
        .copied()
        .map(|id: NodeId| tree.get_node(id).unwrap().get_layout_box().get_bounds())
        .collect();
    let _: bool = tree.mutate_style(page_a, |computed_style: &mut Style| {
        let _: &mut LayoutStyle = computed_style.get_mut_layout().set_display(Display::None);
    });
    let _: bool = tree.mutate_style(page_b, |element_style: &mut Style| {
        let _: &mut LayoutStyle = element_style.get_mut_layout().set_display(Display::Flex);
    });
    let freeze_stats: LayoutStats = engine.compute(&mut tree, box_size);
    assert!(engine.split_cache_stats().display_none_skips() >= 1);
    assert_eq!(
        tree.get_node(page_a).unwrap().get_layout_box().get_bounds(),
        Rect::default()
    );
    assert!(
        freeze_stats.get_nodes_computed() < 40,
        "hiding 190+ node page_a must be O(1), computed={}",
        freeze_stats.get_nodes_computed()
    );
    let _: bool = tree.mutate_style(page_b, |resolved_style: &mut Style| {
        let _: &mut LayoutStyle = resolved_style.get_mut_layout().set_display(Display::None);
    });
    let _: bool = tree.mutate_style(page_a, |node_style: &mut Style| {
        let _: &mut LayoutStyle = node_style.get_mut_layout().set_display(Display::Flex);
    });
    let resume_stats: LayoutStats = engine.compute(&mut tree, box_size);
    let resume_split: SplitCacheStats = engine.split_cache_stats();
    assert!(
        resume_stats.get_nodes_computed() <= 6,
        "resuming frozen 190+ node page_a must hit warm caches with 0 descendant recomputes, got {}",
        resume_stats.get_nodes_computed()
    );
    assert!(resume_split.final_hits() >= 10);
    for (idx, card_id) in sample_cards_a.iter().copied().enumerate() {
        let actual: Rect = tree
            .get_node(card_id)
            .unwrap()
            .get_layout_box()
            .get_bounds();
        assert_eq!(actual, expected_a_rects[idx]);
    }
    tree.set_text(b_children[5], "Mutated While Frozen".to_string());
    let _: LayoutStats = engine.compute(&mut tree, box_size);
    let _: bool = tree.mutate_style(page_a, |active_style: &mut Style| {
        let _: &mut LayoutStyle = active_style.get_mut_layout().set_display(Display::None);
    });
    let _: bool = tree.mutate_style(page_b, |state_val: &mut Style| {
        let _: &mut LayoutStyle = state_val.get_mut_layout().set_display(Display::Flex);
    });
    let resume_b_stats: LayoutStats = engine.compute(&mut tree, box_size);
    assert!(
        resume_b_stats.get_nodes_computed() <= 10,
        "resuming page_b with 1 dirty descendant must recompute only the dirty path, got {}",
        resume_b_stats.get_nodes_computed()
    );
    assert!(engine.split_cache_stats().final_hits() >= 11);
}

#[test]
fn generation_stamped_snapshot_dedup_handles_repeated_passes_and_mutations_in_o1() {
    let mut tree: SceneTree = SceneTree::default();
    let root: NodeId = tree.get_root();
    let grid: NodeId = tree.create_view(
        Style::default()
            .grid(4)
            .width(Length::Number(440.0))
            .gap(8.0)
            .padding(Edges::all(8.0)),
    );
    let mut cells: Vec<NodeId> = Vec::new();
    for idx in 0..16usize {
        let cell: NodeId = tree.create_view(
            Style::default()
                .width(Length::Number(90.0))
                .height(Length::Number(32.0 + ((idx % 4) as f32) * 4.0)),
        );
        tree.append_child(grid, cell);
        cells.push(cell);
    }
    tree.append_child(root, grid);
    let box_size: Size = Size::new(600.0, 400.0);
    let mut engine: LayoutEngine = LayoutEngine::default();
    let _: LayoutStats = engine.compute(&mut tree, box_size);
    for step in 0..8usize {
        let target: NodeId = cells[step % cells.len()];
        let next_h: f32 = 48.0 + (step as f32) * 6.0;
        let _: bool = tree.mutate_style(target, |computed_style: &mut Style| {
            let _: &mut LayoutStyle = computed_style
                .get_mut_layout()
                .set_height(Length::Number(next_h));
        });
        let (node_style, report): (LayoutStats, LayoutDamageReport) =
            engine.compute_with_damage(&mut tree, box_size, 2.0);
        assert_eq!(report.fallback_kind, LAYOUT_FALLBACK_NONE);
        assert!(node_style.get_nodes_changed() >= 1);
        assert!(report.damage.bounds_rect().is_some());
    }
    let (idle_st, idle_report): (LayoutStats, LayoutDamageReport) =
        engine.compute_with_damage(&mut tree, box_size, 2.0);
    assert_eq!(idle_st.get_nodes_computed(), 0);
    assert_eq!(idle_report.fallback_kind, LAYOUT_FALLBACK_NONE);
    assert!(idle_report.damage.bounds_rect().is_none());
}

#[test]
fn interval_aware_text_size_cache_avoids_remeasure_and_rehash_above_max_content_width() {
    let measurer: DeterministicTextMeasurer = DeterministicTextMeasurer;
    let mut cache: TextSizeCache = TextSizeCache::default();
    let sample: &str = "Interval aware text cache keeps unwrapped layout probes strictly O(1)";
    let (ha, hb): (u64, u64) = TextSizeCache::hash_text_128(sample.as_bytes());
    let key: (u64, u64, u32) = (ha, hb, sample.len() as u32);
    let wrap_style: TextStyle = *TextStyle::default()
        .set_font_size(14.0)
        .set_overflow(TextOverflow::Wrap);
    let mut calls: usize = 0;
    let first: TextSizeMeasurement = cache.get_or_measure_hashed(
        sample,
        key,
        wrap_style,
        Some(1000.0),
        |raw: &str, text_style: TextStyle, limit: Option<f32>| {
            calls += 1;
            measurer.measure_size(raw, text_style, limit)
        },
    );
    assert_eq!(calls, 1);
    assert!(first.unwrapped);
    assert!(!first.cache_hit);
    let max_w: f32 = first.max_content_w;
    for probe_w in [900.0_f32, 750.0, 620.0, max_w + 1.0, max_w] {
        let hit: TextSizeMeasurement = cache.get_or_measure_hashed(
            sample,
            key,
            wrap_style,
            Some(probe_w),
            |raw: &str, node_text_style: TextStyle, limit: Option<f32>| {
                calls += 1;
                measurer.measure_size(raw, node_text_style, limit)
            },
        );
        assert_eq!(calls, 1);
        assert!(hit.cache_hit);
        assert_eq!(hit.size, first.size);
        assert_eq!(
            hit.size,
            measurer.measure_size(sample, wrap_style, Some(probe_w))
        );
    }
    let wrapped: TextSizeMeasurement = cache.get_or_measure_hashed(
        sample,
        key,
        wrap_style,
        Some(140.0),
        |raw: &str, node_style: TextStyle, limit: Option<f32>| {
            calls += 1;
            measurer.measure_size(raw, node_style, limit)
        },
    );
    assert_eq!(calls, 2);
    assert!(!wrapped.unwrapped);
    assert_eq!(
        wrapped.size,
        measurer.measure_size(sample, wrap_style, Some(140.0))
    );
    let wrapped_repeat: TextSizeMeasurement = cache.get_or_measure_hashed(
        sample,
        key,
        wrap_style,
        Some(140.0),
        |raw: &str, active_style: TextStyle, limit: Option<f32>| {
            calls += 1;
            measurer.measure_size(raw, active_style, limit)
        },
    );
    assert_eq!(calls, 2);
    assert!(wrapped_repeat.cache_hit);
    assert_eq!(wrapped_repeat.size, wrapped.size);
    let back_to_unwrapped: TextSizeMeasurement = cache.get_or_measure_hashed(
        sample,
        key,
        wrap_style,
        Some(max_w + 40.0),
        |raw: &str, state_val: TextStyle, limit: Option<f32>| {
            calls += 1;
            measurer.measure_size(raw, state_val, limit)
        },
    );
    assert_eq!(calls, 2);
    assert!(back_to_unwrapped.cache_hit);
    assert_eq!(back_to_unwrapped.size, first.size);
    let ellipsis_style: TextStyle = *TextStyle::default()
        .set_font_size(14.0)
        .set_overflow(TextOverflow::Ellipsis);
    let mut ell_calls: usize = 0;
    let ell_wide: TextSizeMeasurement = cache.get_or_measure_hashed(
        sample,
        key,
        ellipsis_style,
        Some(900.0),
        |raw: &str, text_style_primary: TextStyle, limit: Option<f32>| {
            ell_calls += 1;
            measurer.measure_size(raw, text_style_primary, limit)
        },
    );
    assert_eq!(ell_calls, 1);
    let ell_hit: TextSizeMeasurement = cache.get_or_measure_hashed(
        sample,
        key,
        ellipsis_style,
        Some(ell_wide.max_content_w + 2.0),
        |raw: &str, text_style_secondary: TextStyle, limit: Option<f32>| {
            ell_calls += 1;
            measurer.measure_size(raw, text_style_secondary, limit)
        },
    );
    assert_eq!(ell_calls, 1);
    assert!(ell_hit.cache_hit);
    let ell_narrow: TextSizeMeasurement = cache.get_or_measure_hashed(
        sample,
        key,
        ellipsis_style,
        Some(90.0),
        |raw: &str, text_style_next: TextStyle, limit: Option<f32>| {
            ell_calls += 1;
            measurer.measure_size(raw, text_style_next, limit)
        },
    );
    assert_eq!(ell_calls, 2);
    assert_eq!(
        ell_narrow.size,
        measurer.measure_size(sample, ellipsis_style, Some(90.0))
    );
    let mut tree: SceneTree = SceneTree::default();
    let root: NodeId = tree.get_root();
    let row: NodeId = tree.create_view(
        Style::default()
            .column()
            .width(Length::Percent(100.0))
            .gap(4.0),
    );
    for idx in 0..8usize {
        let txt: NodeId = tree.create_text(
            format!("Label {idx} short text"),
            Style::default().font_size(13.0),
        );
        tree.append_child(row, txt);
    }
    tree.append_child(root, row);
    let mut engine: LayoutEngine = LayoutEngine::default();
    let _: LayoutStats = engine.compute(&mut tree, Size::new(800.0, 600.0));
    let _: LayoutStats = engine.compute(&mut tree, Size::new(720.0, 600.0));
    let resize_stats: SplitCacheStats = engine.split_cache_stats();
    assert!(
        resize_stats.text_hash_reuses() >= 8,
        "expected >= 8 text hash reuses on resize, got {}",
        resize_stats.text_hash_reuses()
    );
    assert!(
        resize_stats.text_interval_hits() >= 8,
        "expected >= 8 interval text cache hits on resize, got {}",
        resize_stats.text_interval_hits()
    );
}

#[test]
fn spatial_hit_test_prunes_overflow_visible_subtrees_and_handles_large_z_lists() {
    let mut tree: SceneTree = SceneTree::default();
    let root: NodeId = tree.get_root();
    let wrapper: NodeId = tree.create_view(
        Style::default()
            .column()
            .width(Length::Number(400.0))
            .overflow(Overflow::Visible)
            .gap(4.0),
    );
    let mut first_target: NodeId = NodeId::default();
    let mut overflow_target: NodeId = NodeId::default();
    let mut hidden_panel: NodeId = NodeId::default();
    let mut overflow_panel: NodeId = NodeId::default();
    for p_idx in 0..20usize {
        let panel: NodeId = tree.create_view(
            Style::default()
                .column()
                .width(Length::Number(200.0))
                .height(Length::Number(30.0))
                .overflow(if p_idx == 1 {
                    Overflow::Hidden
                } else {
                    Overflow::Visible
                }),
        );
        for c_idx in 0..20usize {
            let child: NodeId = tree.create_view(
                Style::default()
                    .width(Length::Number(40.0))
                    .height(Length::Number(10.0)),
            );
            tree.append_child(panel, child);
            if p_idx == 0 && c_idx == 0 {
                first_target = child;
            }
        }
        if p_idx == 1 {
            hidden_panel = panel;
            let clipped_out: NodeId = tree.create_view(
                Style::default()
                    .position(Position::Absolute)
                    .inset(Some(0.0), None, None, Some(260.0))
                    .width(Length::Number(40.0))
                    .height(Length::Number(20.0)),
            );
            tree.append_child(panel, clipped_out);
        }
        if p_idx == 2 {
            overflow_panel = panel;
            let protruding: NodeId = tree.create_view(
                Style::default()
                    .position(Position::Absolute)
                    .inset(Some(4.0), None, None, Some(240.0))
                    .width(Length::Number(60.0))
                    .height(Length::Number(20.0)),
            );
            tree.append_child(panel, protruding);
            overflow_target = protruding;
        }
        tree.append_child(wrapper, panel);
    }
    tree.append_child(root, wrapper);
    let mut engine: LayoutEngine = LayoutEngine::default();
    let _: LayoutStats = engine.compute(&mut tree, Size::new(500.0, 900.0));
    let hidden_sb: Rect = engine.subtree_bounds(hidden_panel).unwrap();
    let hidden_own: Rect = tree
        .get_node(hidden_panel)
        .unwrap()
        .get_layout_box()
        .get_bounds();
    assert_eq!(hidden_sb, hidden_own);
    let overflow_sb: Rect = engine.subtree_bounds(overflow_panel).unwrap();
    assert!(overflow_sb.right() >= 299.0);
    let target_b: Rect = tree
        .get_node(first_target)
        .unwrap()
        .get_layout_box()
        .get_bounds();
    let target_pt: Point = Point::new(target_b.get_x() + 5.0, target_b.get_y() + 5.0);
    let (spatial_hit, visited): (Option<NodeId>, usize) =
        engine.hit_test_with_visited(&tree, target_pt);
    assert_eq!(spatial_hit, Some(first_target));
    assert_eq!(hit_test(&tree, target_pt), Some(first_target));
    assert!(
        visited < 80,
        "expected O(1) Overflow::Visible subtree pruning (< 80 visited of 420+ nodes), got {visited}"
    );
    let out_b: Rect = tree
        .get_node(overflow_target)
        .unwrap()
        .get_layout_box()
        .get_bounds();
    let out_pt: Point = Point::new(out_b.get_x() + 10.0, out_b.get_y() + 10.0);
    assert_eq!(engine.hit_test(&tree, out_pt), Some(overflow_target));
    assert_eq!(hit_test(&tree, out_pt), Some(overflow_target));
    let mut z_tree: SceneTree = SceneTree::default();
    let z_root: NodeId = z_tree.get_root();
    let z_stage: NodeId = z_tree.create_view(
        Style::default()
            .width(Length::Number(200.0))
            .height(Length::Number(200.0)),
    );
    let mut winner_outer: NodeId = NodeId::default();
    let mut winner_inner: NodeId = NodeId::default();
    for idx in 0..48usize {
        let z_val: i32 = if idx == 17 { 50 } else { (idx % 7) as i32 };
        let layer: NodeId = z_tree.create_view(
            Style::default()
                .position(Position::Absolute)
                .inset(Some(0.0), None, None, Some(0.0))
                .width(Length::Number(120.0))
                .height(Length::Number(120.0))
                .z_index(z_val),
        );
        if idx == 17 {
            winner_outer = layer;
            for sub in 0..40usize {
                let sub_z: i32 = if sub == 9 { 99 } else { (sub % 5) as i32 };
                let sub_layer: NodeId = z_tree.create_view(
                    Style::default()
                        .position(Position::Absolute)
                        .inset(Some(0.0), None, None, Some(0.0))
                        .width(Length::Number(80.0))
                        .height(Length::Number(80.0))
                        .z_index(sub_z),
                );
                if sub == 9 {
                    winner_inner = sub_layer;
                }
                z_tree.append_child(layer, sub_layer);
            }
        }
        z_tree.append_child(z_stage, layer);
    }
    z_tree.append_child(z_root, z_stage);
    let mut z_engine: LayoutEngine = LayoutEngine::default();
    let _: LayoutStats = z_engine.compute(&mut z_tree, Size::new(240.0, 240.0));
    assert_eq!(
        z_engine.hit_test(&z_tree, Point::new(40.0, 40.0)),
        Some(winner_inner)
    );
    assert_eq!(
        hit_test(&z_tree, Point::new(40.0, 40.0)),
        Some(winner_inner)
    );
    assert_eq!(
        z_engine.hit_test(&z_tree, Point::new(100.0, 100.0)),
        Some(winner_outer)
    );
    assert_eq!(
        hit_test(&z_tree, Point::new(100.0, 100.0)),
        Some(winner_outer)
    );
    let mut prefix_tree: SceneTree = SceneTree::default();
    let p_root: NodeId = prefix_tree.get_root();
    let p_box: NodeId = prefix_tree.create_view(
        Style::default()
            .width(Length::Number(200.0))
            .height(Length::Number(200.0)),
    );
    let high_early: NodeId = prefix_tree.create_view(
        Style::default()
            .position(Position::Absolute)
            .inset(Some(0.0), None, None, Some(0.0))
            .width(Length::Number(100.0))
            .height(Length::Number(100.0))
            .z_index(10),
    );
    let zero_late: NodeId = prefix_tree.create_view(
        Style::default()
            .position(Position::Absolute)
            .inset(Some(0.0), None, None, Some(0.0))
            .width(Length::Number(100.0))
            .height(Length::Number(100.0))
            .z_index(0),
    );
    prefix_tree.append_child(p_box, high_early);
    prefix_tree.append_child(p_box, zero_late);
    prefix_tree.append_child(p_root, p_box);
    let mut p_engine: LayoutEngine = LayoutEngine::default();
    let _: LayoutStats = p_engine.compute(&mut prefix_tree, Size::new(240.0, 240.0));
    assert_eq!(
        p_engine.hit_test(&prefix_tree, Point::new(20.0, 20.0)),
        Some(high_early)
    );
    assert_eq!(
        hit_test(&prefix_tree, Point::new(20.0, 20.0)),
        Some(high_early)
    );
    let mut portal_tree: SceneTree = SceneTree::default();
    let pt_root: NodeId = portal_tree.get_root();
    let mut top_portal: NodeId = NodeId::default();
    for idx in 0..60usize {
        let pz: i32 = if idx == 21 { 200 } else { (idx % 10) as i32 };
        let portal: NodeId = portal_tree.create_portal(
            Style::default()
                .position(Position::Fixed)
                .inset(Some(0.0), None, None, Some(0.0))
                .width(Length::Number(120.0))
                .height(Length::Number(120.0))
                .z_index(pz),
        );
        if idx == 21 {
            top_portal = portal;
        }
        portal_tree.append_child(pt_root, portal);
    }
    let mut pt_engine: LayoutEngine = LayoutEngine::default();
    let _: LayoutStats = pt_engine.compute(&mut portal_tree, Size::new(240.0, 240.0));
    assert_eq!(
        pt_engine.hit_test(&portal_tree, Point::new(30.0, 30.0)),
        Some(top_portal)
    );
    assert_eq!(
        hit_test(&portal_tree, Point::new(30.0, 30.0)),
        Some(top_portal)
    );
}

#[test]
fn overlay_scrollbar_reserves_zero_layout_space_and_preserves_child_clicks() {
    let mut config_spec: AppConfig = AppConfig::default();
    config_spec.set_window(WindowConfig::default().set_size(1280, 720).clone());
    let mut app: App =
        App::with_platform(config_spec, Box::new(HeadlessPlatform::default())).unwrap();
    let clicked: Rc<Cell<u32>> = Rc::new(Cell::new(0));
    let clicked_cb: Rc<Cell<u32>> = Rc::clone(&clicked);
    let scroller_ref: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let child_row_ref: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let edge_btn_ref: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let scroller_mount: Rc<Cell<NodeId>> = Rc::clone(&scroller_ref);
    let child_row_mount: Rc<Cell<NodeId>> = Rc::clone(&child_row_ref);
    let edge_btn_mount: Rc<Cell<NodeId>> = Rc::clone(&edge_btn_ref);
    let _: NodeId = app.mount(move || {
        let mut ctx: Context = current_context();
        let node_id: NodeId = ctx.scroll_view(
            Style::default()
                .column()
                .width(Length::Number(400.0))
                .height(Length::Number(200.0)),
        );
        scroller_mount.set(node_id);
        let row: NodeId = ctx.view(
            Style::default()
                .row()
                .width(Length::Percent(100.0))
                .height(Length::Number(44.0))
                .justify(JustifyContent::End)
                .align(AlignItems::Center),
        );
        child_row_mount.set(row);
        let target_node_id: NodeId = ctx.view(
            Style::default()
                .width(Length::Number(60.0))
                .height(Length::Number(32.0))
                .background(Color::hex(0x2563EB))
                .cursor(CursorIcon::Pointer),
        );
        edge_btn_mount.set(target_node_id);
        ctx.on_click(target_node_id, move |_: &Event| {
            clicked_cb.set(clicked_cb.get() + 1);
        });
        let filler: NodeId = ctx.view(
            Style::default()
                .width(Length::Percent(100.0))
                .height(Length::Number(800.0)),
        );
        ctx.append(row, target_node_id);
        ctx.append(node_id, row);
        ctx.append(node_id, filler);
        node_id
    });
    let _: FrameStats = app.step_frame().unwrap();
    let sc_id: NodeId = scroller_ref.get();
    let row_id: NodeId = child_row_ref.get();
    let btn_id: NodeId = edge_btn_ref.get();
    let (sc_content_w, row_w, btn_bounds): (f32, f32, Rect) = app.get_scene().with_read(
        |tree: &SceneTree| {
            let cw: f32 = tree
                .get_node(sc_id)
                .unwrap()
                .get_layout_box()
                .get_content_bounds()
                .get_width();
            let rw: f32 = tree
                .get_node(row_id)
                .unwrap()
                .get_layout_box()
                .get_bounds()
                .get_width();
            let bb: Rect = tree.node_screen_bounds(btn_id).unwrap();
            (cw, rw, bb)
        },
        (0.0, 0.0, Rect::default()),
    );
    assert!(
        (sc_content_w - 400.0).abs() <= 0.1 && (row_w - 400.0).abs() <= 0.1,
        "overlay scrollbar must reserve 0px layout width: sc_content_w={sc_content_w}, row_w={row_w}"
    );
    app.get_scene().with_write(
        |tree: &mut SceneTree| {
            if let Some(item_count) = tree.get_node_mut(sc_id) {
                item_count.get_mut_interaction().set_hovered(true);
            }
        },
        (),
    );
    let mut display_list: DisplayList = DisplayList::default();
    app.get_scene().with_read(
        |tree: &SceneTree| {
            PaintPass::build(
                tree,
                Size::new(1280.0, 720.0),
                2.0,
                Color::hex(0xFFFFFF),
                &mut display_list,
            );
        },
        (),
    );
    let scrollbar_cmds: Vec<Rect> = display_list
        .get_commands()
        .iter()
        .filter_map(|cmd: &DrawCommand| match cmd {
            DrawCommand::FillRoundedRect { rect, .. }
                if rect.get_width() <= 6.5 && rect.get_x() > 380.0 =>
            {
                Some(*rect)
            }
            _ => None,
        })
        .collect();
    assert_eq!(
        scrollbar_cmds.len(),
        1,
        "hovered overlay scrollbar must emit only the floating thumb without a full-height track gutter: {scrollbar_cmds:?}"
    );
    assert!(scrollbar_cmds[0].get_width() <= 5.0);
    let wid: WindowId = app.get_window_state().get_id();
    let click_pt: Point = Point::new(btn_bounds.right() - 10.0, btn_bounds.get_y() + 16.0);
    app.dispatch_window_event(WindowEvent::PointerDown(
        wid,
        PointerEvent::new(
            1,
            PointerDevice::Mouse,
            click_pt,
            PointerButton::Primary,
            1.0,
            Modifiers::default(),
        ),
    ));
    app.dispatch_window_event(WindowEvent::PointerUp(
        wid,
        PointerEvent::new(
            1,
            PointerDevice::Mouse,
            click_pt,
            PointerButton::Primary,
            0.0,
            Modifiers::default(),
        ),
    ));
    assert_eq!(
        clicked.get(),
        1,
        "clicking an interactive child 10px from the scroll edge must trigger child on_click instead of scrollbar grab"
    );
}

#[test]
fn length_fit_content_hugs_in_column_and_centers_vertically_in_row() {
    let mut layout_probe: LayoutStyle = LayoutStyle::default();
    let _: &mut LayoutStyle = layout_probe.set_width(Length::FitContent);
    assert_eq!(layout_probe.get_width(), Length::FitContent);
    assert_eq!(
        Length::FitContent.resolve(400.0, Size::new(800.0, 600.0)),
        None
    );
    let mut win: WindowConfig = WindowConfig::default();
    let _: &mut WindowConfig = win.set_size(480, 320).set_render(RenderConfig::software());
    let mut config_spec: AppConfig = AppConfig::default();
    let _: &mut AppConfig = config_spec.set_window(win);
    let _: &mut AppConfig = config_spec.set_mode(AppMode::Headless);
    let mut app: App = App::new(config_spec).unwrap();
    let (col_pill, row_node, row_pill): (NodeId, NodeId, NodeId) = app.get_scene().with_write(
        |tree: &mut SceneTree| {
            let root: NodeId = tree.get_root();
            let col: NodeId = tree.create_view(
                Style::default()
                    .column()
                    .width(Length::Number(400.0))
                    .gap(8.0),
            );
            let pill_style: Style = Style::default()
                .row()
                .width(Length::FitContent)
                .height(Length::Number(24.0))
                .padding(Edges::symmetric(0.0, 8.0))
                .justify(JustifyContent::Center)
                .align(AlignItems::Center);
            let pill_in_col: NodeId = tree.create_view(pill_style);
            let txt_col: NodeId =
                tree.create_text("Tag".to_string(), Style::default().font_size(12.0));
            tree.append_child(pill_in_col, txt_col);
            let row: NodeId = tree.create_view(
                Style::default()
                    .row()
                    .width(Length::Number(400.0))
                    .height(Length::Number(44.0))
                    .align(AlignItems::Center)
                    .gap(8.0),
            );
            let pill_in_row: NodeId = tree.create_view(pill_style);
            let txt_row: NodeId =
                tree.create_text("Unread".to_string(), Style::default().font_size(12.0));
            tree.append_child(pill_in_row, txt_row);
            tree.append_child(row, pill_in_row);
            tree.append_child(col, pill_in_col);
            tree.append_child(col, row);
            tree.replace_children(root, vec![col]);
            (pill_in_col, row, pill_in_row)
        },
        (NodeId::default(), NodeId::default(), NodeId::default()),
    );
    let _: FrameStats = app.step_frame().unwrap();
    let (col_pill_bounds, row_bounds, row_pill_bounds): (Rect, Rect, Rect) =
        app.get_scene().with_read(
            |tree: &SceneTree| {
                (
                    tree.node_screen_bounds(col_pill).unwrap_or_default(),
                    tree.node_screen_bounds(row_node).unwrap_or_default(),
                    tree.node_screen_bounds(row_pill).unwrap_or_default(),
                )
            },
            (Rect::default(), Rect::default(), Rect::default()),
        );
    assert!(
        col_pill_bounds.get_width() > 16.0 && col_pill_bounds.get_width() < 120.0,
        "FitContent pill inside Stretch column must hug content: w={}",
        col_pill_bounds.get_width()
    );
    let row_mid_vert: f32 = row_bounds.get_y() + row_bounds.get_height() * 0.5;
    let pill_mid_vert: f32 = row_pill_bounds.get_y() + row_pill_bounds.get_height() * 0.5;
    assert!(
        (row_mid_vert - pill_mid_vert).abs() <= 0.5,
        "FitContent pill inside AlignItems::Center row must center vertically: row_cy={row_mid_vert}, pill_cy={pill_mid_vert}"
    );
}

#[test]
fn context_schedule_timeout_fires_deterministically_and_honors_cancel() {
    let mut win: WindowConfig = WindowConfig::default();
    let _: &mut WindowConfig = win.set_size(320, 200).set_render(RenderConfig::software());
    let mut config_spec: AppConfig = AppConfig::default();
    let _: &mut AppConfig = config_spec.set_window(win);
    let _: &mut AppConfig = config_spec.set_mode(AppMode::Headless);
    let mut app: App = App::new(config_spec).unwrap();
    let fired_count: Rc<Cell<u32>> = Rc::new(Cell::new(0));
    let cancelled_count: Rc<Cell<u32>> = Rc::new(Cell::new(0));
    let fired_clone: Rc<Cell<u32>> = Rc::clone(&fired_count);
    let cancelled_clone: Rc<Cell<u32>> = Rc::clone(&cancelled_count);
    let ctx: Context = app.get_context().clone();
    let _: u64 = ctx.schedule_timeout(120, move || {
        fired_clone.set(fired_clone.get().saturating_add(1));
    });
    let cancel_id: u64 = ctx.schedule_timeout(120, move || {
        cancelled_clone.set(cancelled_clone.get().saturating_add(1));
    });
    ctx.cancel_timeout(cancel_id);
    assert!(ctx.next_timeout_delay_ms().is_some());
    for _ in 0..3usize {
        let _: FrameStats = app.step_game_frame(0.016).unwrap();
    }
    assert_eq!(fired_count.get(), 0);
    for _ in 0..10usize {
        let _: FrameStats = app.step_game_frame(0.016).unwrap();
    }
    assert_eq!(fired_count.get(), 1);
    assert_eq!(cancelled_count.get(), 0);
    assert_eq!(ctx.next_timeout_delay_ms(), None);
}

#[test]
fn single_line_clip_input_preserves_glyph_spacing_and_pans_long_value() {
    let mut win: WindowConfig = WindowConfig::default();
    let _: &mut WindowConfig = win.set_size(320, 120).set_render(RenderConfig::software());
    let mut config_spec: AppConfig = AppConfig::default();
    let _: &mut AppConfig = config_spec.set_window(win);
    let _: &mut AppConfig = config_spec.set_mode(AppMode::Headless);
    let mut app: App = App::new(config_spec).unwrap();
    let long_value: String = "alpha_beta_gamma_delta_epsilon_zeta_eta_theta_iota".to_string();
    let input_id: NodeId = app.get_scene().with_write(
        |tree: &mut SceneTree| {
            let root: NodeId = tree.get_root();
            let mut input_style: Style = Style::default()
                .width(Length::Number(140.0))
                .height(Length::Number(36.0))
                .padding(Edges::symmetric(0.0, 12.0))
                .font_size(14.0)
                .overflow(Overflow::Hidden);
            let _: &mut TextStyle = input_style
                .get_mut_text()
                .set_overflow(TextOverflow::Clip)
                .set_color(COLOR_BLACK);
            let mut input_state: InputNodeState = InputNodeState::text(long_value.as_str());
            let _: &mut InputNodeState = input_state.set_placeholder("Search...".to_string());
            let nid: NodeId = tree.create_input(input_state, input_style);
            if let Some(node) = tree.get_node_mut(nid) {
                let _: &mut InteractionState = node.get_mut_interaction().set_focused(true);
            }
            tree.replace_children(root, vec![nid]);
            nid
        },
        NodeId::default(),
    );
    let _: FrameStats = app.step_frame().unwrap();
    let mut display_list: DisplayList = DisplayList::default();
    app.get_scene().with_read(
        |tree: &SceneTree| {
            PaintPass::build(
                tree,
                Size::new(320.0, 120.0),
                2.0,
                COLOR_WHITE,
                &mut display_list,
            );
        },
        (),
    );
    let content_left: f32 = app.get_scene().with_read(
        |tree: &SceneTree| {
            tree.get_node(input_id)
                .unwrap()
                .get_layout_box()
                .get_content_bounds()
                .get_x()
        },
        0.0,
    );
    let drawn_text_rect: Option<Rect> =
        display_list
            .get_commands()
            .iter()
            .find_map(|cmd: &DrawCommand| {
                if let DrawCommand::TextRun { rect, text, .. } = cmd
                    && text.as_str() == long_value.as_str()
                {
                    Some(*rect)
                } else {
                    None
                }
            });
    let text_rect: Rect = drawn_text_rect.expect("input text command");
    assert!(
        text_rect.get_x() < content_left,
        "focused overflowing single-line input must pan left so caret stays visible: text_x={}, content_left={content_left}",
        text_rect.get_x()
    );
}

#[test]
fn flex_grow_align_self_stretch_centers_nested_row_and_syncs_window_events() {
    let mut win: WindowConfig = WindowConfig::default();
    let _: &mut WindowConfig = win.set_size(480, 200).set_render(RenderConfig::software());
    let mut config_spec: AppConfig = AppConfig::default();
    let _: &mut AppConfig = config_spec.set_window(win);
    let _: &mut AppConfig = config_spec.set_mode(AppMode::Headless);
    let mut app: App = App::new(config_spec).unwrap();
    let (outer_row, inner_text): (NodeId, NodeId) = app.get_scene().with_write(
        |tree: &mut SceneTree| {
            let root: NodeId = tree.get_root();
            let row_style: Style = Style::default()
                .row()
                .width(Length::Percent(100.0))
                .height(Length::Number(32.0))
                .align(AlignItems::Center);
            let row_node: NodeId = tree.create_view(row_style);
            let mut stretch_style: Style = Style::default()
                .row()
                .flex_grow(1.0)
                .flex_shrink(1.0)
                .align(AlignItems::Center);
            let _: &mut LayoutStyle = stretch_style
                .get_mut_layout()
                .set_min_width(Length::Number(0.0))
                .set_align_self(AlignSelf::Stretch);
            let left_group: NodeId = tree.create_view(stretch_style);
            let text_node: NodeId =
                tree.create_text("Centered".to_string(), Style::default().font_size(12.0));
            tree.append_child(left_group, text_node);
            tree.append_child(row_node, left_group);
            tree.replace_children(root, vec![row_node]);
            (row_node, text_node)
        },
        (NodeId::default(), NodeId::default()),
    );
    let _: FrameStats = app.step_frame().unwrap();
    let (row_bounds, text_bounds): (Rect, Rect) = app.get_scene().with_read(
        |tree: &SceneTree| {
            (
                tree.node_screen_bounds(outer_row).unwrap_or_default(),
                tree.node_screen_bounds(inner_text).unwrap_or_default(),
            )
        },
        (Rect::default(), Rect::default()),
    );
    let row_center: f32 = row_bounds.get_y() + row_bounds.get_height() * 0.5;
    let text_center: f32 = text_bounds.get_y() + text_bounds.get_height() * 0.5;
    assert!(
        (row_center - text_center).abs() <= 0.5,
        "FlexGrow + AlignSelf::Stretch row child must center vertically: row={row_center}, text={text_center}"
    );
    app.dispatch_window_event(WindowEvent::System(SystemEvent::SafeAreaChanged(
        SafeAreaInsets::new(44.0, 0.0, 34.0, 0.0),
    )));
    app.dispatch_window_event(WindowEvent::System(SystemEvent::ThemeChanged(
        ThemeMode::Dark,
    )));
    app.dispatch_window_event(WindowEvent::System(
        SystemEvent::KeyboardVisibilityChanged {
            visible: true,
            height: 280.0,
        },
    ));
    app.dispatch_window_event(WindowEvent::System(SystemEvent::LocaleChanged(
        "zh-CN".to_string(),
    )));
    let _: FrameStats = app.step_frame().unwrap();
    assert_eq!(app.get_context().safe_area().get_top(), 44.0);
    assert_eq!(app.get_context().theme_mode(), ThemeMode::Dark);
    assert!(app.get_context().keyboard_visible());
    assert_eq!(app.get_context().locale().as_str(), "zh-CN");
}

#[test]
fn indefinite_column_flex_grow_child_preserves_intrinsic_height_serial_and_parallel() {
    let build_scene: fn() -> (SceneTree, NodeId, NodeId) = || -> (SceneTree, NodeId, NodeId) {
        let mut tree: SceneTree = SceneTree::default();
        let root: NodeId = tree.get_root();
        let scroll: NodeId = tree.create_scroll_view(
            Style::default()
                .column()
                .width(Length::Number(800.0))
                .height(Length::Number(400.0))
                .overflow(Overflow::Scroll),
        );
        let wrapper_col: NodeId =
            tree.create_view(Style::default().column().width(Length::Percent(100.0)));
        let grow_col: NodeId = tree.create_view(
            Style::default()
                .column()
                .flex_grow(1.0)
                .flex_shrink(1.0)
                .width(Length::Percent(100.0)),
        );
        let tall_content: NodeId = tree.create_view(
            Style::default()
                .width(Length::Percent(100.0))
                .height(Length::Number(1200.0)),
        );
        tree.append_child(grow_col, tall_content);
        tree.append_child(wrapper_col, grow_col);
        tree.append_child(scroll, wrapper_col);
        tree.append_child(root, scroll);
        (tree, scroll, grow_col)
    };
    let viewport: Size = Size::new(800.0, 400.0);
    let (mut serial_tree, serial_scroll, serial_grow): (SceneTree, NodeId, NodeId) = build_scene();
    let mut serial_engine: LayoutEngine = LayoutEngine::default();
    let _: LayoutStats = serial_engine.compute_serial(&mut serial_tree, viewport);
    let serial_grow_h: f32 = serial_tree
        .get_node(serial_grow)
        .unwrap()
        .get_layout_box()
        .get_bounds()
        .get_height();
    let serial_scroll_content_h: f32 = serial_tree
        .get_node(serial_scroll)
        .unwrap()
        .get_layout_box()
        .get_content_size()
        .get_height();
    assert!(
        (serial_grow_h - 1200.0).abs() <= 0.5,
        "serial grow child collapsed: height={serial_grow_h}"
    );
    assert!(
        (serial_scroll_content_h - 1200.0).abs() <= 0.5,
        "serial scroll content collapsed: height={serial_scroll_content_h}"
    );
    let (mut parallel_tree, parallel_scroll, parallel_grow): (SceneTree, NodeId, NodeId) =
        build_scene();
    let mut parallel_engine: LayoutEngine = LayoutEngine::default();
    let _: LayoutStats = parallel_engine.compute_parallel(&mut parallel_tree, viewport);
    let parallel_grow_h: f32 = parallel_tree
        .get_node(parallel_grow)
        .unwrap()
        .get_layout_box()
        .get_bounds()
        .get_height();
    let parallel_scroll_content_h: f32 = parallel_tree
        .get_node(parallel_scroll)
        .unwrap()
        .get_layout_box()
        .get_content_size()
        .get_height();
    assert!(
        (parallel_grow_h - 1200.0).abs() <= 0.5,
        "parallel grow child collapsed: height={parallel_grow_h}"
    );
    assert!(
        (parallel_scroll_content_h - 1200.0).abs() <= 0.5,
        "parallel scroll content collapsed: height={parallel_scroll_content_h}"
    );
}

#[test]
fn dirty_leaf_in_large_fixed_row_list_relayouts_in_o_dirty_nodes() {
    let mut tree: SceneTree = SceneTree::default();
    let root: NodeId = tree.get_root();
    let mut root_style: Style = Style::default().column();
    let _: &mut LayoutStyle = root_style
        .get_mut_layout()
        .set_width(Length::Number(1280.0))
        .set_row_gap(4.0);
    tree.set_style(root, root_style);
    let mut row_style: Style = Style::default().row();
    let _: &mut LayoutStyle = row_style
        .get_mut_layout()
        .set_width(Length::Percent(100.0))
        .set_height(Length::Number(24.0));
    let mut text_style: Style = Style::default();
    let _: &mut TextStyle = text_style.get_mut_text().set_font_size(12.0);
    let mut target_label: NodeId = NodeId::default();
    let mut target_row: NodeId = NodeId::default();
    for idx in 0..2_000usize {
        let row: NodeId = tree.create_view(row_style);
        tree.append_child(root, row);
        let label: NodeId = tree.create_text(format!("Row {idx}"), text_style);
        tree.append_child(row, label);
        if idx == 1_000 {
            target_row = row;
            target_label = label;
        }
    }
    let viewport: Size = Size::new(1280.0, 800.0);
    let mut engine: LayoutEngine = LayoutEngine::default();
    let _: LayoutStats = engine.compute(&mut tree, viewport);
    let row_before: Rect = tree
        .get_node(target_row)
        .unwrap()
        .get_layout_box()
        .get_bounds();
    let _: bool = tree.mutate_style(target_label, |style: &mut Style| {
        let _: &mut LayoutStyle = style.get_mut_layout().set_width(Length::Number(220.0));
    });
    let stats: LayoutStats = engine.compute(&mut tree, viewport);
    let label_after: Rect = tree
        .get_node(target_label)
        .unwrap()
        .get_layout_box()
        .get_bounds();
    let row_after: Rect = tree
        .get_node(target_row)
        .unwrap()
        .get_layout_box()
        .get_bounds();
    assert!((label_after.get_width() - 220.0).abs() <= 0.01);
    assert_eq!(row_before, row_after);
    assert!(
        stats.get_nodes_computed() <= 4,
        "expected O(dirty) boundary relayout computing <= 4 nodes, got {}",
        stats.get_nodes_computed()
    );
    assert_eq!(
        engine.split_cache_stats().final_hits(),
        0,
        "boundary fast path must not probe 499 clean sibling rows"
    );
    assert!(
        stats.get_subtrees_skipped() >= 499,
        "expected >= 499 clean sibling rows skipped in O(1), got {}",
        stats.get_subtrees_skipped()
    );
}

#[test]
fn spatial_hit_test_1000_scroll_rows_visits_logarithmic_nodes_even_after_paint_mutation() {
    let mut tree: SceneTree = SceneTree::default();
    let root: NodeId = tree.get_root();
    let scroll: NodeId = tree.create_scroll_view(
        Style::default()
            .column()
            .width(Length::Number(800.0))
            .height(Length::Number(600.0))
            .overflow(Overflow::Scroll),
    );
    tree.append_child(root, scroll);
    let row_style: Style = Style::default()
        .row()
        .width(Length::Percent(100.0))
        .height(Length::Number(28.0));
    let mut rows: Vec<NodeId> = Vec::with_capacity(1_000);
    let mut labels: Vec<NodeId> = Vec::with_capacity(1_000);
    for idx in 0..1_000usize {
        let row: NodeId = tree.create_view(row_style);
        let label: NodeId =
            tree.create_text(format!("Row #{idx}"), Style::default().font_size(12.0));
        tree.append_child(row, label);
        tree.append_child(scroll, row);
        rows.push(row);
        labels.push(label);
    }
    let mut engine: LayoutEngine = LayoutEngine::default();
    let _: LayoutStats = engine.compute(&mut tree, Size::new(800.0, 600.0));
    let _: bool = tree.mutate_style(rows[0], |style: &mut Style| {
        let _: &mut PaintStyle = style
            .get_mut_paint()
            .set_background(Some(Color::rgb(40, 50, 70)));
    });
    let pt_top: Point = Point::new(16.0, 14.0);
    let (hit_top, visited_top): (Option<NodeId>, usize) =
        engine.hit_test_with_visited(&tree, pt_top);
    assert_eq!(hit_top, Some(labels[0]));
    assert_eq!(hit_test(&tree, pt_top), Some(labels[0]));
    assert!(
        visited_top <= 16,
        "expected O(log N) hit-test visits after paint mutation, got {visited_top}"
    );
    tree.set_scroll_offset(scroll, Point::new(0.0, 28.0 * 500.0));
    let pt_mid: Point = Point::new(16.0, 14.0);
    let (hit_mid, visited_mid): (Option<NodeId>, usize) =
        engine.hit_test_with_visited(&tree, pt_mid);
    assert_eq!(hit_mid, Some(labels[500]));
    assert_eq!(hit_test(&tree, pt_mid), Some(labels[500]));
    assert!(
        visited_mid <= 16,
        "expected O(log N) scrolled hit-test visits, got {visited_mid}"
    );
}

#[test]
fn parallel_layout_solver_wide_grid_reverse_wrap_stretch_and_overflow_paths() {
    let mut tree: SceneTree = SceneTree::default();
    let root: NodeId = tree.get_root();
    let col: NodeId = tree.create_view(
        Style::default()
            .column()
            .width(Length::Number(640.0))
            .gap(4.0),
    );
    let wide_grid: NodeId = tree.create_view(
        Style::default()
            .grid(3)
            .width(Length::Number(480.0))
            .gap(6.0),
    );
    for idx in 0..60usize {
        let cell: NodeId = tree.create_view(
            Style::default()
                .width(if idx % 3 == 0 {
                    Length::Number(100.0)
                } else {
                    Length::Auto
                })
                .height(Length::Number(if idx % 2 == 0 { 24.0 } else { 44.0 })),
        );
        tree.append_child(wide_grid, cell);
    }
    let small_grid: NodeId = tree.create_view(
        Style::default()
            .grid(2)
            .width(Length::Number(320.0))
            .gap(4.0),
    );
    for idx in 0..4usize {
        let cell: NodeId = tree.create_view(
            Style::default()
                .width(if idx == 0 {
                    Length::Number(90.0)
                } else {
                    Length::Auto
                })
                .height(Length::Number(if idx % 2 == 0 { 20.0 } else { 42.0 })),
        );
        tree.append_child(small_grid, cell);
    }
    let wide_stretch_col: NodeId = tree.create_view(
        Style::default()
            .column()
            .width(Length::Number(180.0))
            .align(AlignItems::Stretch)
            .gap(2.0),
    );
    for idx in 0..60usize {
        let child: NodeId = tree.create_view(
            Style::default()
                .width(if idx == 0 {
                    Length::Number(260.0)
                } else {
                    Length::Auto
                })
                .height(Length::Number(16.0))
                .margin(Edges::all(2.0)),
        );
        tree.append_child(wide_stretch_col, child);
    }
    let wide_rev_wrap: NodeId = tree.create_view(
        Style::default()
            .direction(FlexDirection::RowReverse)
            .wrap(FlexWrap::Wrap)
            .align(AlignItems::Stretch)
            .width(Length::Number(300.0))
            .gap(4.0),
    );
    for idx in 0..60usize {
        let mut item_style: Style = Style::default()
            .width(Length::Number(64.0))
            .height(Length::Number(if idx % 3 == 0 { 30.0 } else { 18.0 }))
            .flex_grow(if idx % 4 == 0 { 1.0 } else { 0.0 })
            .flex_shrink(1.0)
            .min_width(Length::Number(32.0))
            .max_width(Length::Number(140.0));
        if idx % 5 == 0 {
            let _: &mut LayoutStyle = item_style
                .get_mut_layout()
                .set_flex_basis(Length::Number(50.0));
        }
        let item: NodeId = tree.create_view(item_style);
        tree.append_child(wide_rev_wrap, item);
    }
    let abs_child: NodeId = tree.create_view(
        Style::default()
            .position(Position::Absolute)
            .inset(Some(4.0), None, None, Some(6.0))
            .width(Length::Number(24.0))
            .height(Length::Number(14.0)),
    );
    let fixed_child: NodeId = tree.create_view(
        Style::default()
            .position(Position::Fixed)
            .inset(Some(8.0), None, None, Some(8.0))
            .width(Length::Number(24.0))
            .height(Length::Number(14.0)),
    );
    let hidden_child: NodeId = tree.create_view(Style::default().display(Display::None));
    tree.append_child(wide_rev_wrap, abs_child);
    tree.append_child(wide_rev_wrap, fixed_child);
    tree.append_child(wide_rev_wrap, hidden_child);
    let small_rev: NodeId = tree.create_view(
        Style::default()
            .direction(FlexDirection::ColumnReverse)
            .width(Length::Number(200.0))
            .gap(2.0),
    );
    for idx in 0..4usize {
        let txt: NodeId = tree.create_text(format!("Rev {idx}"), Style::default().font_size(12.0));
        tree.append_child(small_rev, txt);
    }
    tree.append_child(col, wide_grid);
    tree.append_child(col, small_grid);
    tree.append_child(col, wide_stretch_col);
    tree.append_child(col, wide_rev_wrap);
    tree.append_child(col, small_rev);
    let mut extra_wide_last: NodeId = NodeId::default();
    for g_idx in 0..34usize {
        let group: NodeId = tree.create_view(
            Style::default()
                .column()
                .width(Length::Number(200.0))
                .display(if g_idx == 33 {
                    Display::None
                } else {
                    Display::Flex
                }),
        );
        for _ in 0..34usize {
            let row: NodeId = tree.create_view(
                Style::default()
                    .width(Length::Number(180.0))
                    .height(Length::Number(10.0)),
            );
            tree.append_child(group, row);
        }
        tree.append_child(col, group);
        extra_wide_last = group;
    }
    tree.append_child(root, col);
    let mut engine: LayoutEngine = LayoutEngine::default();
    let stats1: LayoutStats = engine.compute(&mut tree, Size::new(640.0, 900.0));
    assert!(stats1.get_nodes_computed() > 100);
    let _: bool = tree.mutate_style(small_rev, |style: &mut Style| {
        let _: &mut LayoutStyle = style.get_mut_layout().set_row_gap(6.0);
    });
    let stats2: LayoutStats = engine.compute(&mut tree, Size::new(640.0, 900.0));
    assert!(stats2.get_nodes_computed() > 0);
    let _: NodeId = extra_wide_last;
    let solver_a: ParallelLayoutSolver = ParallelLayoutSolver::default();
    let solver_b: ParallelLayoutSolver = solver_a.clone();
    assert_eq!(solver_b.last_stats(), solver_a.last_stats());
    let mut wrap_soa: SceneLayoutSoa = SceneLayoutSoa::default();
    wrap_soa.sync_from_tree(&tree);
    let mut wrap_arena: ParallelOutputArena = ParallelOutputArena::default();
    wrap_arena.prepare_from_soa(&wrap_soa);
    wrap_arena.pass_epoch = u32::MAX;
    wrap_arena.prepare_from_soa(&wrap_soa);
    assert_eq!(wrap_arena.pass_epoch, 1);
}

#[test]
fn scene_tree_spatial_index_recycling_halos_dirty_queue_overflow_and_transforms() {
    let mut tree: SceneTree = SceneTree::default();
    let root: NodeId = tree.get_root();
    let row_wrap: NodeId = tree.create_view(
        Style::default()
            .row()
            .width(Length::Number(1600.0))
            .height(Length::Number(60.0)),
    );
    let mut row_items: Vec<NodeId> = Vec::new();
    for idx in 0..60usize {
        let mut st: Style = Style::default()
            .width(Length::Number(40.0))
            .height(Length::Number(32.0));
        if idx == 1 {
            st = st.display(Display::None);
        } else if idx == 2 {
            let _: &mut PaintStyle = st.get_mut_paint().set_shadow(Some(Shadow::new(
                2.0,
                3.0,
                8.0,
                1.0,
                Color::rgba(0, 0, 0, 80),
            )));
        } else if idx == 3 {
            let _: &mut PaintStyle = st
                .get_mut_paint()
                .set_focus_ring(Some(Border::new(2.0, Color::rgb(60, 140, 255))));
        }
        let item: NodeId = tree.create_view(st);
        tree.append_child(row_wrap, item);
        row_items.push(item);
    }
    let disqualified_col: NodeId =
        tree.create_view(Style::default().column().width(Length::Number(200.0)));
    for idx in 0..60usize {
        let item: NodeId = tree.create_view(
            Style::default()
                .width(Length::Number(120.0))
                .height(Length::Number(12.0))
                .position(if idx == 5 {
                    Position::Fixed
                } else {
                    Position::Relative
                }),
        );
        tree.append_child(disqualified_col, item);
    }
    let z_col: NodeId = tree.create_view(Style::default().column().width(Length::Number(200.0)));
    for idx in 0..60usize {
        let item: NodeId = tree.create_view(
            Style::default()
                .width(Length::Number(120.0))
                .height(Length::Number(12.0))
                .z_index(if idx == 4 { 2 } else { 0 }),
        );
        tree.append_child(z_col, item);
    }
    let non_mono_col: NodeId =
        tree.create_view(Style::default().column().width(Length::Number(200.0)));
    for idx in 0..60usize {
        let item: NodeId = tree.create_view(
            Style::default()
                .width(Length::Number(120.0))
                .height(Length::Number(12.0))
                .margin(Edges::new(
                    if idx == 10 { -40.0 } else { 0.0 },
                    0.0,
                    0.0,
                    if idx == 10 { -40.0 } else { 0.0 },
                )),
        );
        tree.append_child(non_mono_col, item);
    }
    tree.append_child(root, row_wrap);
    tree.append_child(root, disqualified_col);
    tree.append_child(root, z_col);
    tree.append_child(root, non_mono_col);
    let mut engine: LayoutEngine = LayoutEngine::default();
    let _: LayoutStats = engine.compute(&mut tree, Size::new(1024.0, 768.0));
    assert!(tree.spatial_child_index(row_wrap).is_some());
    let x_vis: Option<&[NodeId]> =
        tree.spatial_visible_children(row_wrap, Rect::new(40.0, 0.0, 120.0, 60.0));
    assert!(x_vis.is_some());
    assert!(tree.spatial_child_index(disqualified_col).is_none());
    assert!(tree.spatial_child_index(z_col).is_none());
    assert!(tree.spatial_child_index(non_mono_col).is_none());
    tree.translate_subtree_bounds(row_items[0], 4.0, 2.0);
    tree.store_subtree_bounds(
        row_items[0].as_usize() + 8,
        0,
        Rect::new(0.0, 0.0, 10.0, 10.0),
    );
    let mut scaled_style: Style = *tree.get_node(row_wrap).unwrap().style_ref();
    let _: &mut PaintStyle = scaled_style
        .get_mut_paint()
        .set_transform(Transform2D::new(0.0, 0.0, 1.5, 1.5, 0.0));
    tree.set_style(row_wrap, scaled_style);
    tree.set_style(row_wrap, scaled_style);
    tree.set_style(NodeId::new(999_999, 1), scaled_style);
    let _: LayoutStats = engine.compute(&mut tree, Size::new(1024.0, 768.0));
    assert!(
        tree.spatial_visible_children(row_wrap, Rect::new(0.0, 0.0, 200.0, 60.0))
            .is_none()
    );
    let dead_item: NodeId = row_items[35];
    let _: DisposedSubtreePayload = tree.dispose_subtree_collect(dead_item);
    let recycled: NodeId = tree.create_view(Style::default().width(Length::Number(20.0)));
    assert_eq!(recycled.get_index(), dead_item.get_index());
    tree.append_child(row_wrap, recycled);
    let _: LayoutStats = engine.compute(&mut tree, Size::new(1024.0, 768.0));
    let mut overflow_nodes: Vec<NodeId> = Vec::with_capacity(DIRTY_LAYOUT_QUEUE_MAX + 8);
    for _ in 0..(DIRTY_LAYOUT_QUEUE_MAX + 8) {
        let node: NodeId = tree.create_view(Style::default().width(Length::Number(10.0)));
        tree.append_child(root, node);
        overflow_nodes.push(node);
    }
    let _: LayoutStats = engine.compute(&mut tree, Size::new(1024.0, 768.0));
    for &nid in overflow_nodes.iter() {
        tree.mark_dirty(nid, DIRTY_LAYOUT);
    }
    assert!(tree.get_dirty_layout_overflow());
    tree.clear_dirty_layout_queue();
    assert!(!tree.get_dirty_layout_overflow());
    let inp: NodeId = tree.create_input(InputNodeState::text("hello"), Style::default());
    tree.append_child(root, inp);
    let _: Vec<(EventHandler, Event)> = tree.update_focus(Some(inp));
    if let Some(node) = tree.get_node_mut(inp)
        && let NodeKind::Input(state) = node.get_mut_kind()
    {
        let _: &mut InputNodeState = state.set_preedit("comp".to_string());
    }
    let _: Vec<(EventHandler, Event)> = tree.update_focus(None);
    let cleared_preedit: String = tree
        .get_node(inp)
        .and_then(|n: &SceneNode| match n.get_kind() {
            NodeKind::Input(st) => Some(st.get_preedit().clone()),
            _ => None,
        })
        .unwrap_or_default();
    assert!(cleared_preedit.is_empty());
}

#[test]
fn flex_row_percent_child_with_grow_sibling_tightly_hugs_content_height_without_double_percent() {
    fn build_scene(pct: f32) -> (SceneTree, NodeId, NodeId, NodeId, NodeId, NodeId) {
        let mut tree: SceneTree = SceneTree::default();
        let root: NodeId = tree.get_root();
        let split_row: NodeId = tree.create_view(
            Style::default()
                .row()
                .width(Length::Percent(100.0))
                .align(AlignItems::Stretch)
                .border(1.0, Color::rgba(120, 120, 120, 255)),
        );
        let mut first_pane_style: Style = Style::default()
            .column()
            .width(Length::Percent(pct))
            .padding(Edges::all(8.0))
            .flex_shrink(0.0);
        let _: &mut LayoutStyle = first_pane_style
            .get_mut_layout()
            .set_align_self(AlignSelf::Stretch);
        let first_pane: NodeId = tree.create_view(first_pane_style);
        let first_card: NodeId = tree.create_view(
            Style::default()
                .column()
                .width(Length::Percent(100.0))
                .padding(Edges::all(12.0))
                .gap(8.0),
        );
        let first_text: NodeId = tree.create_text(
            "Drag the center handle or press arrow keys to resize. Double-click resets."
                .to_string(),
            Style::default().font_size(14.0),
        );
        let gutter: NodeId = tree.create_view(
            Style::default()
                .row()
                .width(Length::Number(10.0))
                .flex_shrink(0.0),
        );
        let mut second_pane_style: Style = Style::default()
            .column()
            .padding(Edges::all(8.0))
            .flex_grow(1.0)
            .flex_shrink(1.0);
        let _: &mut LayoutStyle = second_pane_style
            .get_mut_layout()
            .set_align_self(AlignSelf::Stretch);
        let second_pane: NodeId = tree.create_view(second_pane_style);
        let second_card: NodeId = tree.create_view(
            Style::default()
                .column()
                .width(Length::Percent(100.0))
                .padding(Edges::all(12.0))
                .gap(8.0),
        );
        let second_text: NodeId = tree.create_text(
            "Secondary pane expands smoothly while preserving min/max ratios.".to_string(),
            Style::default().font_size(14.0),
        );
        tree.append_child(first_card, first_text);
        tree.append_child(first_pane, first_card);
        tree.append_child(second_card, second_text);
        tree.append_child(second_pane, second_card);
        tree.append_child(split_row, first_pane);
        tree.append_child(split_row, gutter);
        tree.append_child(split_row, second_pane);
        tree.append_child(root, split_row);
        (
            tree,
            split_row,
            first_pane,
            first_card,
            second_pane,
            second_card,
        )
    }
    for &viewport_w in [324.0_f32, 740.0, 900.0].iter() {
        for &pct in [25.0_f32, 50.0, 75.0].iter() {
            let (mut serial_tree, s_row, s_first, s_fcard, s_second, s_scard): (
                SceneTree,
                NodeId,
                NodeId,
                NodeId,
                NodeId,
                NodeId,
            ) = build_scene(pct);
            let (mut parallel_tree, p_row, p_first, p_fcard, p_second, p_scard): (
                SceneTree,
                NodeId,
                NodeId,
                NodeId,
                NodeId,
                NodeId,
            ) = build_scene(pct);
            let viewport: Size = Size::new(viewport_w, 900.0);
            let mut serial_engine: LayoutEngine = LayoutEngine::default();
            let mut parallel_engine: LayoutEngine = LayoutEngine::default();
            let _: LayoutStats = serial_engine.compute_serial(&mut serial_tree, viewport);
            let _: LayoutStats = parallel_engine.compute(&mut parallel_tree, viewport);
            let s_row_rect: Rect = serial_tree
                .get_node(s_row)
                .unwrap()
                .get_layout_box()
                .get_bounds();
            let s_first_rect: Rect = serial_tree
                .get_node(s_first)
                .unwrap()
                .get_layout_box()
                .get_bounds();
            let s_fcard_rect: Rect = serial_tree
                .get_node(s_fcard)
                .unwrap()
                .get_layout_box()
                .get_bounds();
            let s_second_rect: Rect = serial_tree
                .get_node(s_second)
                .unwrap()
                .get_layout_box()
                .get_bounds();
            let s_scard_rect: Rect = serial_tree
                .get_node(s_scard)
                .unwrap()
                .get_layout_box()
                .get_bounds();
            let inner_row_w: f32 = viewport_w - 2.0;
            let expected_first_w: f32 = inner_row_w * (pct / 100.0);
            assert!(
                (s_first_rect.get_width() - expected_first_w).abs() <= 1.0,
                "first pane width must resolve once ({expected_first_w:.1}px), got {:.1}px at vw={viewport_w} pct={pct}",
                s_first_rect.get_width()
            );
            let expected_row_h: f32 =
                s_fcard_rect.get_height().max(s_scard_rect.get_height()) + 16.0 + 2.0;
            assert!(
                (s_row_rect.get_height() - expected_row_h).abs() <= 1.5,
                "split row height must tightly hug card height ({expected_row_h:.1}px), got {:.1}px at vw={viewport_w} pct={pct} (first_card={:.1}, second_card={:.1})",
                s_row_rect.get_height(),
                s_fcard_rect.get_height(),
                s_scard_rect.get_height()
            );
            assert!(
                (s_first_rect.get_height() - s_second_rect.get_height()).abs() <= 0.5,
                "stretched panes must match height at vw={viewport_w} pct={pct}"
            );
            for (s_id, p_id) in [
                (s_row, p_row),
                (s_first, p_first),
                (s_fcard, p_fcard),
                (s_second, p_second),
                (s_scard, p_scard),
            ]
            .into_iter()
            {
                let sb: Rect = serial_tree
                    .get_node(s_id)
                    .unwrap()
                    .get_layout_box()
                    .get_bounds();
                let pb: Rect = parallel_tree
                    .get_node(p_id)
                    .unwrap()
                    .get_layout_box()
                    .get_bounds();
                assert!(
                    (sb.get_width() - pb.get_width()).abs() <= 0.01
                        && (sb.get_height() - pb.get_height()).abs() <= 0.01,
                    "serial vs parallel parity mismatch at vw={viewport_w} pct={pct}: serial={sb:?} parallel={pb:?}"
                );
            }
        }
    }
}

#[test]
fn layout_engine_sanitizes_nan_inf_negative_and_zero_viewports_scales_and_constraints() {
    fn build_degenerate_tree() -> (SceneTree, Vec<NodeId>) {
        let mut tree: SceneTree = SceneTree::default();
        let root: NodeId = tree.get_root();
        let mut nan_box_style: Style = Style::default()
            .column()
            .width(Length::Number(f32::NAN))
            .height(Length::Number(f32::INFINITY))
            .padding(Edges::all(f32::NAN))
            .border(f32::NAN, Color::rgba(0, 0, 0, 255));
        let _: &mut LayoutStyle = nan_box_style
            .get_mut_layout()
            .set_min_width(Length::Number(f32::NAN))
            .set_max_width(Length::Number(f32::INFINITY))
            .set_min_height(Length::Number(-25.0))
            .set_max_height(Length::Number(f32::NAN))
            .set_aspect_ratio(Some(f32::NAN));
        let nan_box: NodeId = tree.create_view(nan_box_style);
        let mut inf_ratio_style: Style = Style::default()
            .width(Length::Number(120.0))
            .padding(Edges::new(-5.0, f32::INFINITY, f32::NEG_INFINITY, 4.0));
        let _: &mut LayoutStyle = inf_ratio_style
            .get_mut_layout()
            .set_aspect_ratio(Some(f32::INFINITY));
        let inf_ratio_box: NodeId = tree.create_view(inf_ratio_style);
        let mut neg_ratio_style: Style = Style::default().height(Length::Number(80.0));
        let _: &mut LayoutStyle = neg_ratio_style
            .get_mut_layout()
            .set_aspect_ratio(Some(-2.0));
        let neg_ratio_box: NodeId = tree.create_view(neg_ratio_style);
        let mut valid_ratio_style: Style = Style::default().width(Length::Number(100.0));
        let _: &mut LayoutStyle = valid_ratio_style
            .get_mut_layout()
            .set_aspect_ratio(Some(2.0));
        let valid_ratio_box: NodeId = tree.create_view(valid_ratio_style);
        let mut valid_h_ratio_style: Style = Style::default().height(Length::Number(60.0));
        let _: &mut LayoutStyle = valid_h_ratio_style
            .get_mut_layout()
            .set_align_self(AlignSelf::Start)
            .set_aspect_ratio(Some(1.5));
        let valid_h_ratio_box: NodeId = tree.create_view(valid_h_ratio_style);
        let label: NodeId =
            tree.create_text("Sanitized".to_string(), Style::default().font_size(14.0));
        tree.append_child(nan_box, label);
        tree.append_children(
            root,
            &[
                nan_box,
                inf_ratio_box,
                neg_ratio_box,
                valid_ratio_box,
                valid_h_ratio_box,
            ],
        );
        (
            tree,
            vec![
                root,
                nan_box,
                inf_ratio_box,
                neg_ratio_box,
                valid_ratio_box,
                valid_h_ratio_box,
                label,
            ],
        )
    }
    let test_viewports: [Size; 6] = [
        Size::new(f32::NAN, f32::NAN),
        Size::new(f32::INFINITY, f32::NEG_INFINITY),
        Size::new(-120.0, -40.0),
        Size::new(0.0, 0.0),
        Size::new(1.0e12, 1.0e12),
        Size::new(640.0, 480.0),
    ];
    let test_scales: [f32; 6] = [f32::NAN, 0.0, -2.0, f32::INFINITY, 0.1, 2.0];
    let mut serial_engine: LayoutEngine = LayoutEngine::default();
    let mut parallel_engine: LayoutEngine = LayoutEngine::default();
    for (idx, viewport) in test_viewports.into_iter().enumerate() {
        let (mut serial_tree, serial_ids): (SceneTree, Vec<NodeId>) = build_degenerate_tree();
        let (mut parallel_tree, parallel_ids): (SceneTree, Vec<NodeId>) = build_degenerate_tree();
        let _: LayoutStats = serial_engine.compute_serial(&mut serial_tree, viewport);
        let _: LayoutStats = parallel_engine.compute_parallel(&mut parallel_tree, viewport);
        let _: (LayoutStats, LayoutDamageReport) =
            serial_engine.compute_with_damage(&mut serial_tree, viewport, test_scales[idx]);
        let _: LayoutStats = serial_engine.compute(&mut serial_tree, viewport);
        for (&sid, &pid) in serial_ids.iter().zip(parallel_ids.iter()) {
            let sb: Rect = serial_tree
                .get_node(sid)
                .unwrap()
                .get_layout_box()
                .get_bounds();
            let pb: Rect = parallel_tree
                .get_node(pid)
                .unwrap()
                .get_layout_box()
                .get_bounds();
            assert!(
                sb.get_x().is_finite()
                    && sb.get_y().is_finite()
                    && sb.get_width().is_finite()
                    && sb.get_height().is_finite()
                    && sb.get_width() >= 0.0
                    && sb.get_height() >= 0.0,
                "serial bounds must stay finite non-negative for viewport={viewport:?}, got {sb:?}"
            );
            assert!(
                pb.get_x().is_finite()
                    && pb.get_y().is_finite()
                    && pb.get_width().is_finite()
                    && pb.get_height().is_finite()
                    && pb.get_width() >= 0.0
                    && pb.get_height() >= 0.0,
                "parallel bounds must stay finite non-negative for viewport={viewport:?}, got {pb:?}"
            );
        }
    }
    let (mut tree_valid, ids_valid): (SceneTree, Vec<NodeId>) = build_degenerate_tree();
    let _: LayoutStats = serial_engine.compute_serial(&mut tree_valid, Size::new(640.0, 480.0));
    let valid_w_rect: Rect = tree_valid
        .get_node(ids_valid[4])
        .unwrap()
        .get_layout_box()
        .get_bounds();
    let valid_h_rect: Rect = tree_valid
        .get_node(ids_valid[5])
        .unwrap()
        .get_layout_box()
        .get_bounds();
    assert!((valid_w_rect.get_width() - 100.0).abs() <= 0.1);
    assert!((valid_w_rect.get_height() - 50.0).abs() <= 0.1);
    assert!((valid_h_rect.get_width() - 90.0).abs() <= 0.1);
    assert!((valid_h_rect.get_height() - 60.0).abs() <= 0.1);
}

#[test]
fn style_domain_enums_and_fluent_builders_apply_cleanly_with_full_parity() {
    let accent: Color = Color::hex(0x2563EB);
    let fg: Color = Color::hex(0x111827);
    let sel_bg: Color = Color::rgba(37, 99, 235, 80);
    let grad: LinearGradient = LinearGradient::new(90.0, accent, fg);
    let shadow: Shadow = Shadow::new(0.0, 4.0, 12.0, 0.0, accent);
    let border: Border = Border::new(1.5, accent);
    let focus_ring: Border = Border::new(2.0, accent);
    let corner_radius: CornerRadius = CornerRadius::new(4.0, 6.0, 8.0, 10.0);
    let transform: Transform2D = Transform2D::new(5.0, -3.0, 1.1, 0.9, 0.25);
    let inset: Inset = Inset::new(Some(1.0), Some(2.0), Some(3.0), Some(4.0));
    assert_eq!(inset.try_get_top(), Some(1.0));
    assert_eq!(inset.try_get_right(), Some(2.0));
    assert_eq!(inset.try_get_bottom(), Some(3.0));
    assert_eq!(inset.try_get_left(), Some(4.0));
    let mut style: Style = Style::default();
    Flex::Direction(FlexDirection::Column).apply_in_place(&mut style);
    Flex::Wrap(FlexWrap::Wrap).apply_in_place(&mut style);
    Flex::AlignItems(AlignItems::Center).apply_in_place(&mut style);
    Flex::AlignSelf(AlignSelf::End).apply_in_place(&mut style);
    Flex::JustifyContent(JustifyContent::SpaceBetween).apply_in_place(&mut style);
    Flex::Grow(FlexFactor::Number(2.0)).apply_in_place(&mut style);
    Flex::Shrink(FlexFactor::Number(0.5)).apply_in_place(&mut style);
    Flex::Basis(Length::Percent(50.0)).apply_in_place(&mut style);
    Layout::Position(Position::Absolute).apply_in_place(&mut style);
    Layout::Overflow(Overflow::Hidden).apply_in_place(&mut style);
    Layout::ZIndex(ZIndex::Layer(9)).apply_in_place(&mut style);
    Layout::GridColumns(GridTracks::Count(3)).apply_in_place(&mut style);
    Layout::Transform(transform).apply_in_place(&mut style);
    Width::Size(Length::Number(320.0)).apply_in_place(&mut style);
    Height::Size(Length::Number(180.0)).apply_in_place(&mut style);
    Width::Min(Length::Number(120.0)).apply_in_place(&mut style);
    Height::Min(Length::Number(64.0)).apply_in_place(&mut style);
    Width::Max(Length::Number(640.0)).apply_in_place(&mut style);
    Height::Max(Length::Number(480.0)).apply_in_place(&mut style);
    Aspect::Ratio(Ratio::Number(1.5)).apply_in_place(&mut style);
    Space::Padding(Edges::all(12.0)).apply_in_place(&mut style);
    Space::Margin(Edges::symmetric(4.0, 8.0)).apply_in_place(&mut style);
    Space::Gap(Length::Number(10.0)).apply_in_place(&mut style);
    assert!((style.get_layout().get_row_gap() - 10.0).abs() < f32::EPSILON);
    assert!((style.get_layout().get_column_gap() - 10.0).abs() < f32::EPSILON);
    Space::RowGap(Length::Number(14.0)).apply_in_place(&mut style);
    Space::ColumnGap(Length::Number(18.0)).apply_in_place(&mut style);
    Space::Inset(inset).apply_in_place(&mut style);
    Paint::Background(accent).apply_in_place(&mut style);
    Paint::Gradient(grad).apply_in_place(&mut style);
    Paint::Border(border).apply_in_place(&mut style);
    Paint::FocusRing(focus_ring).apply_in_place(&mut style);
    Paint::Radius(Length::Number(8.0)).apply_in_place(&mut style);
    assert_eq!(style.get_paint().get_radius(), CornerRadius::all(8.0));
    Paint::CornerRadius(corner_radius).apply_in_place(&mut style);
    Paint::Shadow(shadow).apply_in_place(&mut style);
    Paint::Opacity(Opacity::Number(0.75)).apply_in_place(&mut style);
    Text::Color(fg).apply_in_place(&mut style);
    Text::Size(Length::Number(16.0)).apply_in_place(&mut style);
    Text::Weight(FontWeight::SemiBold).apply_in_place(&mut style);
    Text::Family(FontFamily::Monospace).apply_in_place(&mut style);
    Text::Align(TextAlign::Center).apply_in_place(&mut style);
    Text::Overflow(TextOverflow::Ellipsis).apply_in_place(&mut style);
    Text::LineHeight(LineHeight::Number(1.4)).apply_in_place(&mut style);
    Text::LetterSpacing(Length::Number(0.5)).apply_in_place(&mut style);
    Text::Italic(Toggle::On).apply_in_place(&mut style);
    Text::Underline(Toggle::On).apply_in_place(&mut style);
    Text::Strikethrough(Toggle::On).apply_in_place(&mut style);
    Text::Selectable(Toggle::On).apply_in_place(&mut style);
    Text::SelectionColor(sel_bg).apply_in_place(&mut style);
    Interact::Cursor(CursorIcon::Pointer).apply_in_place(&mut style);
    Interact::PointerEvents(PointerEvents::None).apply_in_place(&mut style);
    Interact::StopScroll(Toggle::On).apply_in_place(&mut style);
    Interact::StopEvent(Toggle::On).apply_in_place(&mut style);
    let fluent: Style = Style::default()
        .direction(FlexDirection::Column)
        .wrap(FlexWrap::Wrap)
        .align(AlignItems::Center)
        .align_self(AlignSelf::End)
        .justify(JustifyContent::SpaceBetween)
        .flex_grow(2.0)
        .flex_shrink(0.5)
        .flex_basis(Length::Percent(50.0))
        .position(Position::Absolute)
        .overflow(Overflow::Hidden)
        .z_index(9)
        .grid(3)
        .transform(transform)
        .width(Length::Number(320.0))
        .height(Length::Number(180.0))
        .min_width(Length::Number(120.0))
        .min_height(Length::Number(64.0))
        .max_width(Length::Number(640.0))
        .max_height(Length::Number(480.0))
        .aspect_ratio(1.5)
        .padding(Edges::all(12.0))
        .margin(Edges::symmetric(4.0, 8.0))
        .row_gap(14.0)
        .column_gap(18.0)
        .inset(Some(1.0), Some(2.0), Some(3.0), Some(4.0))
        .background(accent)
        .gradient(grad)
        .border(1.5, accent)
        .focus_ring(focus_ring)
        .corner_radius(corner_radius)
        .shadow(shadow)
        .opacity(0.75)
        .color(fg)
        .font_size(16.0)
        .font_weight(FontWeight::SemiBold)
        .font_family(FontFamily::Monospace)
        .text_align(TextAlign::Center)
        .text_overflow(TextOverflow::Ellipsis)
        .line_height(1.4)
        .letter_spacing(0.5)
        .italic(true)
        .underline(true)
        .strikethrough(true)
        .selectable(true)
        .selection_color(sel_bg)
        .cursor(CursorIcon::Pointer)
        .pointer_events(PointerEvents::None)
        .stop_scroll_propagation(true)
        .stop_event_propagation(true);
    assert_eq!(style, fluent);
    assert_eq!(style.get_layout().get_width(), Length::Number(320.0));
    assert_eq!(style.get_layout().get_height(), Length::Number(180.0));
    assert_eq!(style.get_layout().get_min_width(), Length::Number(120.0));
    assert_eq!(style.get_layout().get_min_height(), Length::Number(64.0));
    assert_eq!(style.get_layout().get_max_width(), Length::Number(640.0));
    assert_eq!(style.get_layout().get_max_height(), Length::Number(480.0));
    assert_eq!(style.get_layout().get_flex_basis(), Length::Percent(50.0));
    assert_eq!(style.get_layout().aspect_ratio_value(), Some(1.5));
    assert_eq!(style.get_layout().get_padding(), Edges::all(12.0));
    assert_eq!(style.get_layout().get_margin(), Edges::symmetric(4.0, 8.0));
    assert!((style.get_layout().get_row_gap() - 14.0).abs() < f32::EPSILON);
    assert!((style.get_layout().get_column_gap() - 18.0).abs() < f32::EPSILON);
    assert!((style.get_layout().get_flex_grow() - 2.0).abs() < f32::EPSILON);
    assert!((style.get_layout().get_flex_shrink() - 0.5).abs() < f32::EPSILON);
    assert_eq!(style.get_layout().get_z_index(), 9);
    assert_eq!(style.get_layout().get_grid_columns(), 3);
    assert_eq!(style.get_layout().get_display(), Display::Grid);
    assert_eq!(style.get_layout().top_offset(), Some(1.0));
    assert_eq!(style.get_layout().right_offset(), Some(2.0));
    assert_eq!(style.get_layout().bottom_offset(), Some(3.0));
    assert_eq!(style.get_layout().left_offset(), Some(4.0));
    assert_eq!(style.get_paint().background_color(), Some(accent));
    assert_eq!(style.get_paint().get_radius(), corner_radius);
    assert_eq!(style.get_paint().focus_ring_border(), Some(focus_ring));
    assert!((style.get_paint().get_opacity() - 0.75).abs() < f32::EPSILON);
    assert!(style.get_paint().get_stop_scroll_propagation());
    assert!(style.get_paint().get_stop_event_propagation());
    assert_eq!(style.get_text().get_color(), fg);
    assert!((style.get_text().get_font_size() - 16.0).abs() < f32::EPSILON);
    assert!((style.get_text().get_line_height() - 1.4).abs() < f32::EPSILON);
    assert!((style.get_text().get_letter_spacing() - 0.5).abs() < f32::EPSILON);
    assert!(style.get_text().get_italic());
    assert!(style.get_text().get_underline());
    assert!(style.get_text().get_strikethrough());
    assert_eq!(
        style.get_text().text_select_mode(),
        Some(TextSelectMode::SelectAndCopy)
    );
    assert_eq!(style.get_text().selection_color(), Some(sel_bg));
}

#[test]
fn layout_native_text_metrics_allocates_exact_non_overlapping_boxes_for_mixed_inline_runs() {
    let font: NativeSystemFont = NativeSystemFont::system();
    let tokens: [(&str, FontWeight, FontFamily); 6] = [
        ("中文说明：", FontWeight::Normal, FontFamily::Sans),
        ("Euv(Mix)", FontWeight::Bold, FontFamily::Sans),
        ("→", FontWeight::Normal, FontFamily::Sans),
        ("code_fn()", FontWeight::Normal, FontFamily::Monospace),
        ("©™℃㎡", FontWeight::Normal, FontFamily::Sans),
        ("🚀完成！", FontWeight::Bold, FontFamily::Sans),
    ];
    let scale: f32 = 2.0;
    with_native_text_metrics(true, scale, || {
        let mut tree: SceneTree = SceneTree::default();
        let root: NodeId = tree.get_root();
        let mut row_style: Style = Style::default().row().width(Length::Number(720.0));
        row_style.layout.set_flex_wrap(FlexWrap::Wrap);
        let row: NodeId = tree.create_view(row_style);
        let mut child_ids: Vec<NodeId> = Vec::with_capacity(tokens.len());
        for &(label, weight, family) in tokens.iter() {
            let child: NodeId = tree.create_text(
                label.to_string(),
                Style::default()
                    .font_size(14.0)
                    .font_weight(weight)
                    .font_family(family)
                    .flex_shrink(0.0)
                    .text_overflow(TextOverflow::Clip),
            );
            tree.append_child(row, child);
            child_ids.push(child);
        }
        tree.append_child(root, row);
        let mut engine: LayoutEngine = LayoutEngine::default();
        let _: LayoutStats = engine.compute(&mut tree, Size::new(800.0, 400.0));
        let mut prev_right: f32 = 0.0;
        for (idx, &cid) in child_ids.iter().enumerate() {
            let node: &SceneNode = tree.get_node(cid).unwrap();
            let bounds: Rect = node.get_layout_box().get_bounds();
            let text_style: TextStyle = *node.style_ref().text_ref();
            let label: &str = tokens[idx].0;
            let mut sum_phys: f32 = 0.0;
            for ch in label.chars() {
                let key: GlyphKey =
                    GlyphKey::from_text_style(ch, text_style.get_font_size() * scale, text_style);
                let glyph: RasterizedGlyph =
                    font.rasterize(key).unwrap_or_else(|| rasterize_glyph(key));
                sum_phys += glyph.advance_px();
            }
            let expected_logical_w: f32 = sum_phys / scale;
            assert!(
                (bounds.get_width() - expected_logical_w).abs() <= 0.6,
                "token {label:?} box_w={} expected_native_w={expected_logical_w}",
                bounds.get_width()
            );
            if idx > 0 {
                assert!(
                    bounds.get_x() + 0.01 >= prev_right,
                    "token {idx} ({label:?}) overlapped previous token: x={} prev_right={prev_right}",
                    bounds.get_x()
                );
            }
            prev_right = bounds.right();
        }
    });
}

#[test]
fn text_size_cache_wrap_epsilon_boundary_never_poisons_narrower_wrap_height() {
    let sample: &str = "AI Schema v2 live JSON tree preview, DevBridge endpoint status, UiAutomator action runner, and layout anomaly checks.";
    let style: TextStyle = *TextStyle::default().set_font_size(14.0);
    let measurer: DeterministicTextMeasurer = DeterministicTextMeasurer;
    let unwrapped_w: f32 = measurer.measure_size(sample, style, None).get_width();
    let epsilon_limit: f32 = unwrapped_w - 0.02;
    let mut cache: TextSizeCache = TextSizeCache::default();
    let hashes: (u64, u64) = TextSizeCache::hash_text_128(sample.as_bytes());
    let text_key: (u64, u64, u32) = (hashes.0, hashes.1, sample.len() as u32);
    let at_boundary: TextSizeMeasurement = cache.get_or_measure_hashed(
        sample,
        text_key,
        style,
        Some(epsilon_limit),
        |raw: &str, text_style: TextStyle, limit: Option<f32>| {
            measurer.measure_size(raw, text_style, limit)
        },
    );
    assert!(at_boundary.unwrapped);
    let at_mobile: TextSizeMeasurement = cache.get_or_measure_hashed(
        sample,
        text_key,
        style,
        Some(374.0),
        |raw: &str, text_style: TextStyle, limit: Option<f32>| {
            measurer.measure_size(raw, text_style, limit)
        },
    );
    let expected_mobile: Size = measurer.measure_size(sample, style, Some(374.0));
    assert!(!at_mobile.unwrapped);
    assert!(
        (at_mobile.size.get_height() - expected_mobile.get_height()).abs() <= 0.05,
        "cached mobile height={} expected={}",
        at_mobile.size.get_height(),
        expected_mobile.get_height()
    );
    assert!(at_mobile.size.get_height() >= 58.0);
}

#[test]
fn non_blur_portal_and_bulk_growth_layout_damage_paths() {
    let mut tree: SceneTree = SceneTree::default();
    let root: NodeId = tree.get_root();
    let viewport: Size = Size::new(800.0, 600.0);
    let mut engine: LayoutEngine = LayoutEngine::default();
    let bg_style: Style = Style::default()
        .width(Length::Number(800.0))
        .height(Length::Number(600.0));
    let bg_id: NodeId = tree.create_view(bg_style);
    tree.append_child(root, bg_id);

    let mut plain_portal_st: Style = Style::default();
    plain_portal_st
        .get_mut_layout()
        .set_position(Position::Fixed)
        .set_left(Some(40.0))
        .set_top(Some(40.0))
        .set_width(Length::Number(180.0))
        .set_height(Length::Number(90.0));
    let plain_portal: NodeId = tree.create_portal(plain_portal_st);
    tree.append_child(root, plain_portal);

    let mut blur_portal_st: Style = Style::default();
    blur_portal_st
        .get_mut_layout()
        .set_position(Position::Fixed)
        .set_left(Some(320.0))
        .set_top(Some(40.0))
        .set_width(Length::Number(180.0))
        .set_height(Length::Number(90.0));
    let blur_portal: NodeId = tree.create_portal(blur_portal_st);
    tree.append_child(root, blur_portal);
    tree.set_backdrop_blur(blur_portal, 12.0);

    let _: (LayoutStats, LayoutDamageReport) = engine.compute_with_damage(&mut tree, viewport, 1.0);
    let _: (DamageRegion, bool) = tree.collect_surgical_paint_damage(1.0, true);

    if let Some(node) = tree.get_node_mut(plain_portal) {
        let _: &mut LayoutStyle = node
            .get_mut_style()
            .get_mut_layout()
            .set_left(Some(60.0))
            .set_top(Some(80.0));
    }
    tree.mark_dirty(plain_portal, DIRTY_LAYOUT | DIRTY_PAINT);
    let (_, plain_report): (LayoutStats, LayoutDamageReport) =
        engine.compute_with_damage(&mut tree, viewport, 1.0);
    assert_eq!(plain_report.fallback_kind, LAYOUT_FALLBACK_NONE);
    assert!(!plain_report.damage.get_full_damage());
    assert!(plain_report.damage.rect_count > 0);

    if let Some(node) = tree.get_node_mut(blur_portal) {
        let _: &mut LayoutStyle = node
            .get_mut_style()
            .get_mut_layout()
            .set_left(Some(340.0))
            .set_top(Some(70.0));
    }
    tree.mark_dirty(blur_portal, DIRTY_LAYOUT | DIRTY_PAINT);
    let (_, blur_report): (LayoutStats, LayoutDamageReport) =
        engine.compute_with_damage(&mut tree, viewport, 1.0);
    assert_eq!(blur_report.fallback_kind, LAYOUT_FALLBACK_PORTAL);
    assert!(blur_report.damage.get_full_damage());

    let mut zero_bounds_style: Style = Style::default();
    zero_bounds_style
        .get_mut_layout()
        .set_width(Length::Number(0.0))
        .set_height(Length::Number(0.0));
    let zero_node: NodeId = tree.create_view(zero_bounds_style);
    tree.append_child(bg_id, zero_node);
    let _: (LayoutStats, LayoutDamageReport) = engine.compute_with_damage(&mut tree, viewport, 1.0);
    let _: (DamageRegion, bool) = tree.collect_surgical_paint_damage(1.0, true);
    tree.mark_dirty(zero_node, DIRTY_PAINT);
    let (zero_dmg, _): (DamageRegion, bool) = tree.collect_surgical_paint_damage(1.0, true);
    assert!(zero_dmg.get_full_damage());

    let mut batch: Vec<NodeId> = Vec::with_capacity(PARALLEL_LAYOUT_TREE_THRESHOLD + 8);
    let child_style: Style = Style::default()
        .width(Length::Number(20.0))
        .height(Length::Number(20.0));
    for _ in 0..(PARALLEL_LAYOUT_TREE_THRESHOLD + 8) {
        batch.push(tree.create_view(child_style));
    }
    tree.append_children(bg_id, &batch);
    let (_, bulk_report): (LayoutStats, LayoutDamageReport) =
        engine.compute_with_damage(&mut tree, viewport, 1.0);
    assert_eq!(bulk_report.fallback_kind, LAYOUT_FALLBACK_OVERFLOW);
    assert!(bulk_report.damage.get_full_damage());
}

#[test]
fn layout_round3_flex_zero_free_parallel_resize_and_coalesced_grid_stretch() {
    let mut tree: SceneTree = SceneTree::default();
    let root: NodeId = tree.get_root();
    let mut grid_style: Style = Style::default()
        .width(Length::Number(300.0))
        .height(Length::Auto);
    let _: &mut LayoutStyle = grid_style
        .get_mut_layout()
        .set_display(Display::Grid)
        .set_grid_columns(2);
    let grid_id: NodeId = tree.create_view(grid_style);
    let c0_style: Style = Style::default()
        .width(Length::Number(40.0))
        .height(Length::Number(30.0));
    let c1_style: Style = Style::default()
        .width(Length::Number(40.0))
        .height(Length::Number(80.0));
    let c0: NodeId = tree.create_view(c0_style);
    let c1: NodeId = tree.create_view(c1_style);
    tree.append_child(grid_id, c0);
    tree.append_child(grid_id, c1);
    tree.append_child(root, grid_id);
    let mut row_style: Style = Style::default()
        .width(Length::Number(200.0))
        .height(Length::Auto);
    let _: &mut LayoutStyle = row_style
        .get_mut_layout()
        .set_flex_direction(FlexDirection::Row);
    let row_exact: NodeId = tree.create_view(row_style);
    let mut grow_exact_st: Style = Style::default()
        .width(Length::Number(200.0))
        .height(Length::Auto);
    let _: &mut LayoutStyle = grow_exact_st.get_mut_layout().set_flex_grow(1.0);
    let g_exact: NodeId = tree.create_view(grow_exact_st);
    tree.append_child(row_exact, g_exact);
    tree.append_child(root, row_exact);
    let row_free: NodeId = tree.create_view(row_style);
    let mut grow_free_st: Style = Style::default()
        .width(Length::Number(60.0))
        .height(Length::Auto);
    let _: &mut LayoutStyle = grow_free_st.get_mut_layout().set_flex_grow(1.0);
    let g_free: NodeId = tree.create_view(grow_free_st);
    tree.append_child(row_free, g_free);
    tree.append_child(root, row_free);
    let mut engine: LayoutEngine = LayoutEngine::default();
    let _: LayoutStats = engine.compute(&mut tree, Size::new(600.0, 400.0));
    let c0_bounds: Rect = tree
        .get_node(c0)
        .expect("grid c0")
        .get_layout_box()
        .get_bounds();
    let c1_bounds: Rect = tree
        .get_node(c1)
        .expect("grid c1")
        .get_layout_box()
        .get_bounds();
    assert!((c0_bounds.get_width() - 150.0).abs() < 1.0);
    assert!((c0_bounds.get_height() - 80.0).abs() < 1.0);
    assert!((c1_bounds.get_width() - 150.0).abs() < 1.0);
    assert!((c1_bounds.get_height() - 80.0).abs() < 1.0);
    let g_free_w: f32 = tree
        .get_node(g_free)
        .expect("grow free")
        .get_layout_box()
        .get_bounds()
        .get_width();
    assert!((g_free_w - 200.0).abs() < 1.0);
    let mut big_nodes: Vec<NodeId> = Vec::with_capacity(PARALLEL_LAYOUT_TREE_THRESHOLD + 8);
    let leaf_st: Style = Style::default()
        .width(Length::Number(16.0))
        .height(Length::Number(16.0));
    for _ in 0..(PARALLEL_LAYOUT_TREE_THRESHOLD + 8) {
        big_nodes.push(tree.create_view(leaf_st));
    }
    tree.append_children(root, &big_nodes);
    let _: (LayoutStats, LayoutDamageReport) =
        engine.compute_with_damage(&mut tree, Size::new(600.0, 400.0), 1.0);
    let (_, resize_rep): (LayoutStats, LayoutDamageReport) =
        engine.compute_with_damage(&mut tree, Size::new(920.0, 640.0), 1.0);
    assert_eq!(resize_rep.fallback_kind, LAYOUT_FALLBACK_OVERFLOW);
    assert!(resize_rep.damage.get_full_damage());
}

#[test]
fn round6_grid_templates_spans_sticky_baseline_and_motion_engine() {
    assert_eq!(size_of::<LayoutStyle>(), 112);
    assert_eq!(GridTrackTemplate::lookup(0), None);
    assert_eq!(GridTrackTemplate::parse(""), None);
    assert_eq!(GridTrackTemplate::parse("   "), None);
    assert_eq!(GridTrackTemplate::parse("bad_token"), None);
    let empty_tpl: GridTrackTemplate = GridTrackTemplate::from_tracks(&[]);
    assert_eq!(empty_tpl.get_count(), 1);
    let eq_tpl: GridTrackTemplate = GridTrackTemplate::parse("3").expect("equal 3");
    assert_eq!(eq_tpl, GridTrackTemplate::equal(3));
    let rep_tpl: GridTrackTemplate =
        GridTrackTemplate::parse("repeat(2, 100px) 1fr").expect("repeat template");
    assert_eq!(rep_tpl.get_count(), 3);
    let (rep_w, rep_n): ([f32; MAX_GRID_TEMPLATE_TRACKS], usize) =
        rep_tpl.resolve_widths(520.0, 10.0);
    assert_eq!(rep_n, 3);
    assert!((rep_w[0] - 100.0).abs() < 0.5);
    assert!((rep_w[1] - 100.0).abs() < 0.5);
    assert!((rep_w[2] - 300.0).abs() < 0.5);
    let mm_tpl: GridTrackTemplate =
        GridTrackTemplate::parse("minmax(120px, 1fr) minmax(80px, 160px) auto 140")
            .expect("minmax auto template");
    let (mm_w, mm_n): ([f32; MAX_GRID_TEMPLATE_TRACKS], usize) = mm_tpl.resolve_widths(830.0, 10.0);
    assert_eq!(mm_n, 4);
    assert!(mm_w[0] >= 120.0);
    assert!((mm_w[1] - 160.0).abs() < 0.5);
    assert!(mm_w[2] >= 40.0);
    assert!((mm_w[3] - 140.0).abs() < 0.5);
    let id_a: u16 = rep_tpl.intern();
    let id_b: u16 = rep_tpl.intern();
    assert!(id_a > 0);
    assert_eq!(id_a, id_b);
    assert_eq!(GridTrackTemplate::lookup(id_a), Some(rep_tpl));
    assert_eq!(GridTracks::Single.count(), 1);
    assert_eq!(GridTracks::Count(0).count(), 1);
    assert_eq!(GridTracks::Single.template_id(), 0);
    assert_eq!(GridTracks::template(""), GridTracks::Single);
    let tpl_tracks: GridTracks = GridTracks::template("160px 1fr 2fr");
    assert_eq!(tpl_tracks.count(), 3);
    assert!(tpl_tracks.template_id() > 0);
    assert_eq!(GridSpan::Single.columns(), 1);
    assert_eq!(GridSpan::Columns(0).columns(), 1);
    assert_eq!(GridSpan::Columns(2).columns(), 2);
    let build_grid_scene: fn() -> (SceneTree, NodeId, Vec<NodeId>) = || {
        let mut tree: SceneTree = SceneTree::default();
        let root: NodeId = tree.get_root();
        let mut grid_st: Style = Style::default()
            .apply(Layout::GridColumns(GridTracks::template("160px 1fr 2fr")))
            .width(Length::Number(780.0))
            .gap(10.0);
        let _: &mut LayoutStyle = grid_st
            .get_mut_layout()
            .set_grid_template(GridTrackTemplate::parse("160px 1fr 2fr").unwrap());
        let grid: NodeId = tree.create_view(grid_st);
        let c0: NodeId = tree.create_view(Style::default().height(Length::Number(40.0)));
        let c1: NodeId = tree.create_view(
            Style::default()
                .apply(Layout::GridSpan(GridSpan::Columns(2)))
                .height(Length::Number(60.0)),
        );
        let c2: NodeId = tree.create_view(
            Style::default()
                .apply(Layout::GridSpan(GridSpan::Columns(2)))
                .height(Length::Number(36.0)),
        );
        let c3: NodeId = tree.create_view(
            Style::default()
                .apply(Layout::GridSpan(GridSpan::Columns(2)))
                .height(Length::Number(48.0)),
        );
        tree.append_children(grid, &[c0, c1, c2, c3]);
        tree.append_child(root, grid);
        (tree, grid, vec![c0, c1, c2, c3])
    };
    let (mut serial_grid_tree, _, s_cells): (SceneTree, NodeId, Vec<NodeId>) = build_grid_scene();
    let (mut par_grid_tree, _, p_cells): (SceneTree, NodeId, Vec<NodeId>) = build_grid_scene();
    let mut s_eng: LayoutEngine = LayoutEngine::default();
    let mut p_eng: LayoutEngine = LayoutEngine::default();
    let _: LayoutStats = s_eng.compute_serial(&mut serial_grid_tree, Size::new(800.0, 600.0));
    let _: LayoutStats = p_eng.compute_parallel(&mut par_grid_tree, Size::new(800.0, 600.0));
    for idx in 0..4usize {
        let sb: Rect = serial_grid_tree
            .get_node(s_cells[idx])
            .unwrap()
            .get_layout_box()
            .get_bounds();
        let pb: Rect = par_grid_tree
            .get_node(p_cells[idx])
            .unwrap()
            .get_layout_box()
            .get_bounds();
        assert!((sb.get_x() - pb.get_x()).abs() < 0.5);
        assert!((sb.get_y() - pb.get_y()).abs() < 0.5);
        assert!((sb.get_width() - pb.get_width()).abs() < 0.5);
        assert!((sb.get_height() - pb.get_height()).abs() < 0.5);
    }
    let c0_r: Rect = serial_grid_tree
        .get_node(s_cells[0])
        .unwrap()
        .get_layout_box()
        .get_bounds();
    let c1_r: Rect = serial_grid_tree
        .get_node(s_cells[1])
        .unwrap()
        .get_layout_box()
        .get_bounds();
    let c2_r: Rect = serial_grid_tree
        .get_node(s_cells[2])
        .unwrap()
        .get_layout_box()
        .get_bounds();
    let c3_r: Rect = serial_grid_tree
        .get_node(s_cells[3])
        .unwrap()
        .get_layout_box()
        .get_bounds();
    assert!((c0_r.get_width() - 160.0).abs() < 0.5);
    assert!((c1_r.get_width() - 610.0).abs() < 0.5);
    assert!((c0_r.get_height() - 60.0).abs() < 0.5);
    assert!((c2_r.get_width() - 370.0).abs() < 0.5);
    assert!(c3_r.get_y() > c2_r.get_y() + 30.0);
    let mut wide_tpl_tree: SceneTree = SceneTree::default();
    let wide_root: NodeId = wide_tpl_tree.get_root();
    let wide_tpl_grid: NodeId = wide_tpl_tree.create_view(
        Style::default()
            .apply(Layout::GridColumns(GridTracks::template("120px 1fr 2fr")))
            .width(Length::Number(740.0))
            .gap(10.0),
    );
    for idx in 0..60usize {
        let cell: NodeId =
            wide_tpl_tree.create_view(Style::default().height(Length::Number(if idx % 2 == 0 {
                24.0
            } else {
                36.0
            })));
        wide_tpl_tree.append_child(wide_tpl_grid, cell);
    }
    wide_tpl_tree.append_child(wide_root, wide_tpl_grid);
    let _: LayoutStats = p_eng.compute_parallel(&mut wide_tpl_tree, Size::new(800.0, 900.0));
    let mut sticky_tree: SceneTree = SceneTree::default();
    let s_root: NodeId = sticky_tree.get_root();
    let scroller: NodeId = sticky_tree.create_scroll_view(
        Style::default()
            .column()
            .width(Length::Number(400.0))
            .height(Length::Number(200.0))
            .overflow(Overflow::Scroll),
    );
    let section: NodeId = sticky_tree.create_view(
        Style::default()
            .column()
            .width(Length::Number(800.0))
            .height(Length::Number(700.0)),
    );
    let sticky_top: NodeId = sticky_tree.create_view(
        Style::default()
            .position(Position::Sticky)
            .inset(Some(12.0), None, None, Some(6.0))
            .width(Length::Number(200.0))
            .height(Length::Number(40.0))
            .background(Color::rgb(30, 80, 160)),
    );
    let sticky_bot: NodeId = sticky_tree.create_view(
        Style::default()
            .position(Position::Sticky)
            .inset(None, Some(8.0), Some(10.0), None)
            .width(Length::Number(180.0))
            .height(Length::Number(32.0))
            .background(Color::rgb(60, 120, 90)),
    );
    let filler: NodeId = sticky_tree.create_view(
        Style::default()
            .width(Length::Number(600.0))
            .height(Length::Number(560.0)),
    );
    sticky_tree.append_children(section, &[sticky_top, filler, sticky_bot]);
    sticky_tree.append_child(scroller, section);
    sticky_tree.append_child(s_root, scroller);
    let _: LayoutStats = s_eng.compute(&mut sticky_tree, Size::new(400.0, 200.0));
    let no_scroll_off: Point = LayoutEngine::compute_sticky_offset(
        &sticky_tree,
        s_root,
        Rect::new(0.0, 0.0, 100.0, 40.0),
        sticky_tree
            .get_node(sticky_top)
            .unwrap()
            .style_ref()
            .layout_ref(),
    );
    assert_eq!(no_scroll_off, Point::new(0.0, 0.0));
    sticky_tree.set_scroll_offset(scroller, Point::new(50.0, 150.0));
    let top_raw: Rect = sticky_tree
        .get_node(sticky_top)
        .unwrap()
        .get_layout_box()
        .get_bounds();
    let top_off: Point = LayoutEngine::compute_sticky_offset(
        &sticky_tree,
        sticky_top,
        top_raw,
        sticky_tree
            .get_node(sticky_top)
            .unwrap()
            .style_ref()
            .layout_ref(),
    );
    assert!((top_off.get_y() - 162.0).abs() < 0.5);
    assert!((top_off.get_x() - 56.0).abs() < 0.5);
    let hit_sticky: Option<NodeId> =
        LayoutEngine::hit_test_tree(&sticky_tree, Point::new(20.0, 24.0));
    assert_eq!(hit_sticky, Some(sticky_top));
    let bot_raw: Rect = sticky_tree
        .get_node(sticky_bot)
        .unwrap()
        .get_layout_box()
        .get_bounds();
    let bot_off: Point = LayoutEngine::compute_sticky_offset(
        &sticky_tree,
        sticky_bot,
        bot_raw,
        sticky_tree
            .get_node(sticky_bot)
            .unwrap()
            .style_ref()
            .layout_ref(),
    );
    assert!(bot_off.get_y() <= 0.0);
    let mut dl: DisplayList = DisplayList::default();
    PaintPass::build(
        &sticky_tree,
        Size::new(400.0, 200.0),
        1.0,
        COLOR_WHITE,
        &mut dl,
    );
    assert!(!dl.get_commands().is_empty());
    let build_baseline_scene: fn() -> (SceneTree, NodeId, NodeId, NodeId) = || {
        let mut tree: SceneTree = SceneTree::default();
        let root: NodeId = tree.get_root();
        let row: NodeId = tree.create_view(
            Style::default()
                .row()
                .width(Length::Number(500.0))
                .align(AlignItems::Baseline)
                .gap(8.0),
        );
        let big_t: NodeId = tree.create_text("Hero".to_string(), Style::default().font_size(28.0));
        let small_t: NodeId =
            tree.create_text("caption".to_string(), Style::default().font_size(12.0));
        let mut self_box_st: Style = Style::default()
            .width(Length::Number(24.0))
            .height(Length::Number(18.0));
        let _: &mut LayoutStyle = self_box_st
            .get_mut_layout()
            .set_align_self(AlignSelf::Baseline);
        let plain_box: NodeId = tree.create_view(self_box_st);
        tree.append_children(row, &[big_t, small_t, plain_box]);
        tree.append_child(root, row);
        (tree, big_t, small_t, plain_box)
    };
    let (mut bl_serial, s_big, s_small, _): (SceneTree, NodeId, NodeId, NodeId) =
        build_baseline_scene();
    let (mut bl_par, p_big, p_small, _): (SceneTree, NodeId, NodeId, NodeId) =
        build_baseline_scene();
    let _: LayoutStats = s_eng.compute_serial(&mut bl_serial, Size::new(500.0, 200.0));
    let _: LayoutStats = p_eng.compute_parallel(&mut bl_par, Size::new(500.0, 200.0));
    let s_big_y: f32 = bl_serial
        .get_node(s_big)
        .unwrap()
        .get_layout_box()
        .get_bounds()
        .get_y();
    let s_small_y: f32 = bl_serial
        .get_node(s_small)
        .unwrap()
        .get_layout_box()
        .get_bounds()
        .get_y();
    let p_big_y: f32 = bl_par
        .get_node(p_big)
        .unwrap()
        .get_layout_box()
        .get_bounds()
        .get_y();
    let p_small_y: f32 = bl_par
        .get_node(p_small)
        .unwrap()
        .get_layout_box()
        .get_bounds()
        .get_y();
    assert!(s_small_y > s_big_y + 4.0);
    assert!((s_small_y - p_small_y).abs() < 0.5);
    assert!((s_big_y - p_big_y).abs() < 0.5);
    assert!(!ReducedMotion::System.resolve(false));
    assert!(ReducedMotion::System.resolve(true));
    assert!(ReducedMotion::Enabled.resolve(false));
    assert!(!ReducedMotion::Disabled.resolve(true));
    let _g: SpringConfig = SpringConfig::gentle();
    let _b: SpringConfig = SpringConfig::bouncy();
    let _st: SpringConfig = SpringConfig::stiff();
    let mut spring: SpringState = SpringState::at(0.0, SpringConfig::default());
    assert!(spring.is_settled());
    assert_eq!(spring.step_with_motion(0.0, false), 0.0);
    let _: &mut SpringState = spring.retarget(100.0);
    for _ in 0..8 {
        let _: f32 = spring.step_with_motion(1.0 / 120.0, false);
    }
    let mid_vel: f32 = spring.get_velocity();
    assert!(mid_vel > 10.0);
    let _: &mut SpringState = spring.retarget(25.0);
    assert_eq!(spring.get_velocity(), mid_vel);
    let _: &mut SpringState = spring.add_velocity(20.0);
    for _ in 0..300 {
        let _: f32 = spring.step_with_motion(1.0 / 120.0, false);
    }
    assert!(spring.is_settled());
    assert!((spring.get_value() - 25.0).abs() < 0.01);
    let _: &mut SpringState = spring.retarget(80.0);
    assert_eq!(spring.step_with_motion(0.016, true), 80.0);
    assert_eq!(spring.get_velocity(), 0.0);
    let empty_kf: KeyframeTrack = KeyframeTrack::from_stops(Vec::new(), 1.0, KeyframeRepeat::Once);
    assert_eq!(empty_kf.sample_with_motion(false), 0.0);
    let one_kf: KeyframeTrack = KeyframeTrack::from_stops(
        vec![KeyframeStop::new(0.5, 42.0, Easing::Linear)],
        1.0,
        KeyframeRepeat::Once,
    );
    assert_eq!(one_kf.sample_with_motion(false), 42.0);
    let mut once_kf: KeyframeTrack = KeyframeTrack::from_stops(
        vec![
            KeyframeStop::new(1.0, 100.0, Easing::Linear),
            KeyframeStop::new(0.0, 0.0, Easing::Linear),
            KeyframeStop::new(0.5, 50.0, Easing::EaseOutCubic),
        ],
        1.0,
        KeyframeRepeat::Once,
    );
    assert!((once_kf.sample_with_motion(false) - 0.0).abs() < 0.01);
    assert!((once_kf.sample_with_motion(true) - 100.0).abs() < 0.01);
    let mid_v: f32 = once_kf.advance_with_motion(0.25, false);
    assert!(mid_v > 0.0 && mid_v < 50.0);
    for _ in 0..12 {
        let _: f32 = once_kf.advance_with_motion(0.1, false);
    }
    assert!((once_kf.sample_with_motion(false) - 100.0).abs() < 0.01);
    once_kf.reset();
    assert_eq!(once_kf.get_elapsed(), 0.0);
    let mut loop_kf: KeyframeTrack = KeyframeTrack::from_stops(
        vec![
            KeyframeStop::new(0.0, 0.0, Easing::Linear),
            KeyframeStop::new(1.0, 10.0, Easing::Linear),
        ],
        0.1,
        KeyframeRepeat::Loop,
    );
    let _: f32 = loop_kf.advance_with_motion(0.05, false);
    assert!((loop_kf.sample_with_motion(false) - 5.0).abs() < 0.1);
    let mut pp_kf: KeyframeTrack = KeyframeTrack::from_stops(
        vec![
            KeyframeStop::new(0.0, 0.0, Easing::Linear),
            KeyframeStop::new(1.0, 10.0, Easing::Linear),
        ],
        0.1,
        KeyframeRepeat::PingPong,
    );
    let _: f32 = pp_kf.advance_with_motion(0.05, false);
    assert!((pp_kf.sample_with_motion(false) - 5.0).abs() < 0.1);
    let _: f32 = pp_kf.advance_with_motion(0.08, false);
    assert!((pp_kf.sample_with_motion(false) - 7.0).abs() < 0.2);
    let flip_snap: FlipSnapshot = FlipSnapshot::capture(&serial_grid_tree, &s_cells);
    assert_eq!(flip_snap.len(), 4);
    assert!(!flip_snap.is_empty());
    let _: bool = serial_grid_tree.mutate_style(s_cells[0], |st: &mut Style| {
        let _: &mut LayoutStyle = st.get_mut_layout().set_height(Length::Number(110.0));
    });
    let _: LayoutStats = s_eng.compute_serial(&mut serial_grid_tree, Size::new(800.0, 600.0));
    assert_eq!(
        flip_snap.play_with_motion(&mut serial_grid_tree, 0.2, Easing::SpringSnappy, true),
        0
    );
    let animated_count: usize =
        flip_snap.play_with_motion(&mut serial_grid_tree, 0.2, Easing::SpringSnappy, false);
    assert!(animated_count >= 2);
    assert!(serial_grid_tree.tick_transitions(0.05));
    let mut par_span_grid_tree: SceneTree = SceneTree::default();
    let par_span_root: NodeId = par_span_grid_tree.get_root();
    let par_span_grid: NodeId = par_span_grid_tree.create_view(
        Style::default()
            .apply(Layout::GridColumns(GridTracks::template("120px 1fr 2fr")))
            .width(Length::Number(740.0))
            .gap(10.0),
    );
    for idx in 0..60usize {
        let mut cell_st: Style =
            Style::default().height(Length::Number(if idx % 2 == 0 { 24.0 } else { 42.0 }));
        if idx == 1 || idx == 5 {
            cell_st = cell_st.apply(Layout::GridSpan(GridSpan::Columns(2)));
        }
        let cell: NodeId = par_span_grid_tree.create_view(cell_st);
        par_span_grid_tree.append_child(par_span_grid, cell);
    }
    par_span_grid_tree.append_child(par_span_root, par_span_grid);
    let _: LayoutStats = p_eng.compute_parallel(&mut par_span_grid_tree, Size::new(800.0, 1200.0));
    let mut par_bl_tree: SceneTree = SceneTree::default();
    let par_bl_root: NodeId = par_bl_tree.get_root();
    let par_bl_row: NodeId = par_bl_tree.create_view(
        Style::default()
            .row()
            .width(Length::Number(600.0))
            .align(AlignItems::Baseline)
            .gap(4.0),
    );
    let mut par_bl_children: Vec<NodeId> = Vec::with_capacity(56);
    for idx in 0..56usize {
        let child: NodeId = if idx % 3 == 0 {
            par_bl_tree.create_text(
                "Hero".to_string(),
                Style::default().font_size(24.0).flex_shrink(1.0),
            )
        } else if idx % 3 == 1 {
            par_bl_tree.create_text(
                "cap".to_string(),
                Style::default().font_size(12.0).flex_shrink(1.0),
            )
        } else {
            let mut box_st: Style = Style::default()
                .width(Length::Number(14.0))
                .height(Length::Number(18.0))
                .flex_shrink(1.0);
            let _: &mut LayoutStyle = box_st.get_mut_layout().set_align_self(AlignSelf::Baseline);
            par_bl_tree.create_view(box_st)
        };
        par_bl_children.push(child);
    }
    par_bl_tree.append_children(par_bl_row, &par_bl_children);
    par_bl_tree.append_child(par_bl_root, par_bl_row);
    let _: LayoutStats = p_eng.compute_parallel(&mut par_bl_tree, Size::new(600.0, 200.0));
    let par_big_y: f32 = par_bl_tree
        .get_node(par_bl_children[0])
        .unwrap()
        .get_layout_box()
        .get_bounds()
        .get_y();
    let par_small_y: f32 = par_bl_tree
        .get_node(par_bl_children[1])
        .unwrap()
        .get_layout_box()
        .get_bounds()
        .get_y();
    assert!(par_small_y > par_big_y + 2.0);
    let prev_rm: ReducedMotion = ReducedMotion::global();
    ReducedMotion::set_global(ReducedMotion::Enabled);
    let mut rm_tr: NodeTransition = NodeTransition::for_node(s_cells[0]);
    let _: &mut NodeTransition = rm_tr
        .set_duration(0.25)
        .set_easing(Easing::Linear)
        .set_from_tx(0.0)
        .set_to_tx(20.0)
        .set_from_ty(0.0)
        .set_to_ty(12.0)
        .set_from_scale(0.8)
        .set_to_scale(1.0);
    serial_grid_tree.start_transition(rm_tr);
    ReducedMotion::set_global(prev_rm);
    assert!(serial_grid_tree.tick_transitions(0.016) || !serial_grid_tree.has_active_transitions());
}

#[test]
fn wrapped_auto_width_flex_row_and_text_expand_to_available_width_while_single_line_stays_compact()
{
    let mut tree: SceneTree = SceneTree::default();
    let root: NodeId = tree.get_root();
    let col: NodeId = tree.create_view(
        Style::default()
            .column()
            .width(Length::Number(600.0))
            .align(AlignItems::Start)
            .gap(8.0),
    );
    let short_bubble: NodeId = tree.create_view(
        Style::default()
            .column()
            .align(AlignItems::Start)
            .max_width(Length::Percent(100.0))
            .padding(Edges::symmetric(8.0, 12.0)),
    );
    let short_text: NodeId = tree.create_text(
        "你好".to_string(),
        Style::default()
            .font_size(14.0)
            .text_overflow(TextOverflow::Wrap),
    );
    tree.append_child(short_bubble, short_text);
    let explicit_nl_bubble: NodeId = tree.create_view(
        Style::default()
            .column()
            .align(AlignItems::Start)
            .max_width(Length::Percent(100.0))
            .padding(Edges::symmetric(8.0, 12.0)),
    );
    let explicit_nl_text: NodeId = tree.create_text(
        "hi\nby".to_string(),
        Style::default()
            .font_size(14.0)
            .text_overflow(TextOverflow::Wrap),
    );
    tree.append_child(explicit_nl_bubble, explicit_nl_text);
    let long_text_bubble: NodeId = tree.create_view(
        Style::default()
            .column()
            .align(AlignItems::Start)
            .max_width(Length::Percent(100.0))
            .padding(Edges::symmetric(8.0, 12.0)),
    );
    let long_text: NodeId = tree.create_text(
        "Upstream HTTP 400 from https://api.openai.com/v1/chat/completions: Unsupported parameter max_tokens is not supported with this model. Use max_completion_tokens instead.".to_string(),
        Style::default()
            .font_size(14.0)
            .text_overflow(TextOverflow::Wrap),
    );
    tree.append_child(long_text_bubble, long_text);
    let wrap_row_bubble: NodeId = tree.create_view(
        Style::default()
            .row()
            .wrap(FlexWrap::Wrap)
            .max_width(Length::Percent(100.0))
            .padding(Edges::symmetric(8.0, 12.0))
            .gap(6.0),
    );
    let prefix_chip: NodeId = tree.create_view(
        Style::default()
            .width(Length::Number(240.0))
            .height(Length::Number(20.0))
            .flex_shrink(0.0),
    );
    let url_chip: NodeId = tree.create_view(
        Style::default()
            .width(Length::Number(380.0))
            .height(Length::Number(20.0))
            .flex_shrink(0.0),
    );
    tree.append_child(wrap_row_bubble, prefix_chip);
    tree.append_child(wrap_row_bubble, url_chip);
    let single_row_bubble: NodeId = tree.create_view(
        Style::default()
            .row()
            .wrap(FlexWrap::Wrap)
            .max_width(Length::Percent(100.0))
            .padding(Edges::symmetric(8.0, 12.0))
            .gap(6.0),
    );
    let small_a: NodeId = tree.create_view(
        Style::default()
            .width(Length::Number(40.0))
            .height(Length::Number(20.0))
            .flex_shrink(0.0),
    );
    let small_b: NodeId = tree.create_view(
        Style::default()
            .width(Length::Number(50.0))
            .height(Length::Number(20.0))
            .flex_shrink(0.0),
    );
    tree.append_child(single_row_bubble, small_a);
    tree.append_child(single_row_bubble, small_b);
    let margined_wrap_row: NodeId = tree.create_view(
        Style::default()
            .row()
            .wrap(FlexWrap::Wrap)
            .width(Length::Number(218.0))
            .overflow(Overflow::Hidden),
    );
    let margined_chip: NodeId = tree.create_view(
        Style::default()
            .row()
            .flex_shrink(0.0)
            .max_width(Length::Percent(100.0))
            .padding(Edges::symmetric(1.0, 6.0))
            .margin(Edges::symmetric(0.0, 3.0))
            .border(1.0, Color::rgba(80, 80, 80, 255))
            .overflow(Overflow::Hidden),
    );
    let margined_chip_text: NodeId = tree.create_text(
        "https://api.openai.com/v1/chat/completions/very-long-inline-code-chip-payload".to_string(),
        Style::default()
            .font_size(12.0)
            .text_overflow(TextOverflow::Wrap),
    );
    tree.append_child(margined_chip, margined_chip_text);
    tree.append_child(margined_wrap_row, margined_chip);
    tree.append_child(col, short_bubble);
    tree.append_child(col, explicit_nl_bubble);
    tree.append_child(col, long_text_bubble);
    tree.append_child(col, wrap_row_bubble);
    tree.append_child(col, single_row_bubble);
    tree.append_child(col, margined_wrap_row);
    tree.append_child(root, col);
    let mut engine: LayoutEngine = LayoutEngine::default();
    let _: LayoutStats = engine.compute(&mut tree, Size::new(600.0, 600.0));
    let margined_row_rect: Rect = tree
        .get_node(margined_wrap_row)
        .unwrap()
        .get_layout_box()
        .get_bounds();
    let margined_chip_rect: Rect = tree
        .get_node(margined_chip)
        .unwrap()
        .get_layout_box()
        .get_bounds();
    assert!(
        margined_chip_rect.get_x() + margined_chip_rect.get_width() + 3.0
            <= margined_row_rect.get_x() + margined_row_rect.get_width() + 0.5,
        "margined wrapped chip must stay within container right edge: chip={margined_chip_rect:?} row={margined_row_rect:?}"
    );
    let short_w: f32 = tree
        .get_node(short_bubble)
        .unwrap()
        .get_layout_box()
        .get_bounds()
        .get_width();
    let explicit_nl_w: f32 = tree
        .get_node(explicit_nl_bubble)
        .unwrap()
        .get_layout_box()
        .get_bounds()
        .get_width();
    let long_w: f32 = tree
        .get_node(long_text_bubble)
        .unwrap()
        .get_layout_box()
        .get_bounds()
        .get_width();
    let wrap_row_w: f32 = tree
        .get_node(wrap_row_bubble)
        .unwrap()
        .get_layout_box()
        .get_bounds()
        .get_width();
    let single_row_w: f32 = tree
        .get_node(single_row_bubble)
        .unwrap()
        .get_layout_box()
        .get_bounds()
        .get_width();
    assert!(
        short_w < 120.0,
        "short bubble should stay compact: {short_w}"
    );
    assert!(
        explicit_nl_w < 120.0,
        "explicit newline short bubble should stay compact: {explicit_nl_w}"
    );
    assert!(
        long_w >= 599.0,
        "soft-wrapped text bubble should expand to available width 600: {long_w}"
    );
    assert!(
        wrap_row_w >= 599.0,
        "multi-line wrapped flex row bubble should expand to available width 600: {wrap_row_w}"
    );
    assert!(
        single_row_w < 150.0,
        "single-line wrapped flex row should stay compact: {single_row_w}"
    );
}
