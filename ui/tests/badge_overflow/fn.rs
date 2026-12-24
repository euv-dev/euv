use super::*;

fn find_badge_text_run(display_list: &DisplayList, label: &str) -> (Rect, TextStyle) {
    let mut found: Option<(Rect, TextStyle)> = None;
    for cmd in display_list.get_commands().iter() {
        if let DrawCommand::TextRun { rect, text, style } = cmd
            && text.as_str() == label
        {
            found = Some((*rect, *style));
            break;
        }
    }
    found.expect("expected DrawCommand::TextRun for EuvBadge label")
}

#[test]
fn euv_badge_short_label_remains_compact_without_ellipsis() {
    ReactiveRuntime::reset();
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Light);
    let label: &str = "Running";
    let mut win: WindowConfig = WindowConfig::default();
    let _: &mut WindowConfig = win.set_size(400, 200).set_render(RenderConfig::software());
    let mut config_spec: AppConfig = AppConfig::default();
    let _: &mut AppConfig = config_spec.set_window(win);
    let _: &mut AppConfig = config_spec.set_mode(AppMode::Headless);
    let mut app: App = App::new(config_spec).unwrap();
    let col_slot: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let badge_slot: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let col_writer: Rc<Cell<NodeId>> = Rc::clone(&col_slot);
    let badge_writer: Rc<Cell<NodeId>> = Rc::clone(&badge_slot);
    let _: NodeId = app.mount(move || {
        let badge_id: NodeId = EuvBadge::new(label.to_string(), EuvTone::Success, tokens).mount();
        badge_writer.set(badge_id);
        let col_style: Style = style! {
            Width::Size(Length::Number(240.0))
            Space::Padding(Edges::all(SPACE_SM))
        };
        let col_id: NodeId = view! {
            column {
                style: col_style
                { badge_id }
            }
        };
        col_writer.set(col_id);
        col_id
    });
    let _: FrameStats = app.step_frame().unwrap();
    let (col_content, badge_bounds, badge_content, txt_bounds): (Rect, Rect, Rect, Rect) =
        app.get_scene().with_read(
            |tree: &SceneTree| {
                let col_node: &SceneNode = tree.get_node(col_slot.get()).unwrap();
                let badge_node: &SceneNode = tree.get_node(badge_slot.get()).unwrap();
                let txt_id: NodeId = tree.children_iter(badge_slot.get()).next().unwrap();
                let txt_node: &SceneNode = tree.get_node(txt_id).unwrap();
                (
                    col_node.get_layout_box().get_content_bounds(),
                    badge_node.get_layout_box().get_bounds(),
                    badge_node.get_layout_box().get_content_bounds(),
                    txt_node.get_layout_box().get_bounds(),
                )
            },
            (
                Rect::default(),
                Rect::default(),
                Rect::default(),
                Rect::default(),
            ),
        );
    assert!(
        badge_bounds.get_width() > 20.0 && badge_bounds.get_width() < col_content.get_width() * 0.6,
        "short badge must stay compact FitContent, got badge_w={} col_inner_w={}",
        badge_bounds.get_width(),
        col_content.get_width()
    );
    assert!(
        badge_bounds.right() <= col_content.right() + 0.5,
        "short badge must stay inside parent bounds"
    );
    assert!(
        txt_bounds.right() <= badge_content.right() + 0.5,
        "short badge text must stay inside badge content bounds"
    );
    let (text_rect, text_style): (Rect, TextStyle) =
        find_badge_text_run(app.get_renderer().get_display_list(), label);
    let laid_out: TextLayoutResult =
        DeterministicTextMeasurer.measure(label, text_style, Some(text_rect.get_width().max(1.0)));
    assert_eq!(laid_out.get_lines().len(), 1);
    assert_eq!(laid_out.get_lines()[0].get_text().as_str(), label);
}

#[test]
fn euv_badge_long_label_in_narrow_column_clamps_to_parent_and_renders_ellipsis() {
    ReactiveRuntime::reset();
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Light);
    let label: &str = "Extremely Long Deployment Status Badge Label That Must Truncate";
    let mut win: WindowConfig = WindowConfig::default();
    let _: &mut WindowConfig = win.set_size(400, 200).set_render(RenderConfig::software());
    let mut config_spec: AppConfig = AppConfig::default();
    let _: &mut AppConfig = config_spec.set_window(win);
    let _: &mut AppConfig = config_spec.set_mode(AppMode::Headless);
    let mut app: App = App::new(config_spec).unwrap();
    let col_slot: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let badge_slot: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let col_writer: Rc<Cell<NodeId>> = Rc::clone(&col_slot);
    let badge_writer: Rc<Cell<NodeId>> = Rc::clone(&badge_slot);
    let _: NodeId = app.mount(move || {
        let badge_id: NodeId = EuvBadge::new(label.to_string(), EuvTone::Primary, tokens).mount();
        badge_writer.set(badge_id);
        let col_style: Style = style! {
            Width::Size(Length::Number(140.0))
            Space::Padding(Edges::all(SPACE_SM))
        };
        let col_id: NodeId = view! {
            column {
                style: col_style
                { badge_id }
            }
        };
        col_writer.set(col_id);
        col_id
    });
    let _: FrameStats = app.step_frame().unwrap();
    let (col_bounds, col_content, badge_bounds, badge_content, txt_bounds): (
        Rect,
        Rect,
        Rect,
        Rect,
        Rect,
    ) = app.get_scene().with_read(
        |tree: &SceneTree| {
            let col_node: &SceneNode = tree.get_node(col_slot.get()).unwrap();
            let badge_node: &SceneNode = tree.get_node(badge_slot.get()).unwrap();
            let txt_id: NodeId = tree.children_iter(badge_slot.get()).next().unwrap();
            let txt_node: &SceneNode = tree.get_node(txt_id).unwrap();
            (
                col_node.get_layout_box().get_bounds(),
                col_node.get_layout_box().get_content_bounds(),
                badge_node.get_layout_box().get_bounds(),
                badge_node.get_layout_box().get_content_bounds(),
                txt_node.get_layout_box().get_bounds(),
            )
        },
        (
            Rect::default(),
            Rect::default(),
            Rect::default(),
            Rect::default(),
            Rect::default(),
        ),
    );
    assert!(
        badge_bounds.right() <= col_content.right() + 0.5
            && badge_bounds.right() <= col_bounds.right() + 0.5,
        "long badge overflowed narrow column: badge_right={} col_content_right={} col_right={}",
        badge_bounds.right(),
        col_content.right(),
        col_bounds.right()
    );
    assert!(
        txt_bounds.right() <= badge_content.right() + 0.5,
        "long badge text overflowed badge content box: txt_right={} badge_content_right={}",
        txt_bounds.right(),
        badge_content.right()
    );
    let (text_rect, text_style): (Rect, TextStyle) =
        find_badge_text_run(app.get_renderer().get_display_list(), label);
    assert_eq!(text_style.get_overflow(), TextOverflow::Ellipsis);
    assert!(
        text_rect.right() <= badge_content.right() + 0.5,
        "rendered TextRun exceeded badge content box: run_right={} badge_content_right={}",
        text_rect.right(),
        badge_content.right()
    );
    let laid_out: TextLayoutResult =
        DeterministicTextMeasurer.measure(label, text_style, Some(text_rect.get_width().max(1.0)));
    assert_eq!(laid_out.get_lines().len(), 1);
    let rendered_text: &str = laid_out.get_lines()[0].get_text().as_str();
    assert!(
        rendered_text.ends_with("...") || rendered_text.ends_with('\u{2026}'),
        "long badge in narrow column must render ellipsis, got {:?}",
        rendered_text
    );
    assert!(
        laid_out.get_lines()[0].get_width() <= badge_content.get_width() + 0.5,
        "ellipsized text width {} must fit inside badge content width {}",
        laid_out.get_lines()[0].get_width(),
        badge_content.get_width()
    );
}

#[test]
fn euv_badge_long_label_in_narrow_row_with_sibling_shrinks_and_renders_ellipsis() {
    ReactiveRuntime::reset();
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Light);
    let label: &str = "Production Release Candidate v2.4.0-rc1";
    let mut win: WindowConfig = WindowConfig::default();
    let _: &mut WindowConfig = win.set_size(400, 200).set_render(RenderConfig::software());
    let mut config_spec: AppConfig = AppConfig::default();
    let _: &mut AppConfig = config_spec.set_window(win);
    let _: &mut AppConfig = config_spec.set_mode(AppMode::Headless);
    let mut app: App = App::new(config_spec).unwrap();
    let row_slot: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let sibling_slot: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let badge_slot: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let row_writer: Rc<Cell<NodeId>> = Rc::clone(&row_slot);
    let sibling_writer: Rc<Cell<NodeId>> = Rc::clone(&sibling_slot);
    let badge_writer: Rc<Cell<NodeId>> = Rc::clone(&badge_slot);
    let _: NodeId = app.mount(move || {
        let sibling_style: Style = style! {
            Width::Size(Length::Number(96.0))
            Height::Size(Length::Number(24.0))
            Flex::Shrink(FlexFactor::None)
        };
        let sibling_id: NodeId = view! {
            view {
                style: sibling_style
            }
        };
        sibling_writer.set(sibling_id);
        let badge_id: NodeId = EuvBadge::new(label.to_string(), EuvTone::Warning, tokens).mount();
        badge_writer.set(badge_id);
        let row_style: Style = style! {
            Width::Size(Length::Number(200.0))
            Space::Padding(Edges::symmetric(0.0, SPACE_SM))
            Space::Gap(Length::Number(SPACE_SM))
            Flex::AlignItems(AlignItems::Center)
        };
        let row_id: NodeId = view! {
            row {
                style: row_style
                { sibling_id }
                { badge_id }
            }
        };
        row_writer.set(row_id);
        row_id
    });
    let _: FrameStats = app.step_frame().unwrap();
    let (row_bounds, row_content, sibling_bounds, badge_bounds, badge_content, txt_bounds): (
        Rect,
        Rect,
        Rect,
        Rect,
        Rect,
        Rect,
    ) = app.get_scene().with_read(
        |tree: &SceneTree| {
            let row_node: &SceneNode = tree.get_node(row_slot.get()).unwrap();
            let sibling_node: &SceneNode = tree.get_node(sibling_slot.get()).unwrap();
            let badge_node: &SceneNode = tree.get_node(badge_slot.get()).unwrap();
            let txt_id: NodeId = tree.children_iter(badge_slot.get()).next().unwrap();
            let txt_node: &SceneNode = tree.get_node(txt_id).unwrap();
            (
                row_node.get_layout_box().get_bounds(),
                row_node.get_layout_box().get_content_bounds(),
                sibling_node.get_layout_box().get_bounds(),
                badge_node.get_layout_box().get_bounds(),
                badge_node.get_layout_box().get_content_bounds(),
                txt_node.get_layout_box().get_bounds(),
            )
        },
        (
            Rect::default(),
            Rect::default(),
            Rect::default(),
            Rect::default(),
            Rect::default(),
            Rect::default(),
        ),
    );
    assert!(
        badge_bounds.get_x() >= sibling_bounds.right() - 0.5,
        "badge must not overlap fixed sibling: badge_x={} sibling_right={}",
        badge_bounds.get_x(),
        sibling_bounds.right()
    );
    assert!(
        badge_bounds.right() <= row_content.right() + 0.5
            && badge_bounds.right() <= row_bounds.right() + 0.5,
        "long badge overflowed narrow row: badge_right={} row_content_right={} row_right={}",
        badge_bounds.right(),
        row_content.right(),
        row_bounds.right()
    );
    assert!(
        txt_bounds.right() <= badge_content.right() + 0.5,
        "long badge text overflowed shrunk badge content box: txt_right={} badge_content_right={}",
        txt_bounds.right(),
        badge_content.right()
    );
    let (text_rect, text_style): (Rect, TextStyle) =
        find_badge_text_run(app.get_renderer().get_display_list(), label);
    assert_eq!(text_style.get_overflow(), TextOverflow::Ellipsis);
    assert!(
        text_rect.right() <= badge_content.right() + 0.5,
        "rendered TextRun exceeded shrunk badge content box: run_right={} badge_content_right={}",
        text_rect.right(),
        badge_content.right()
    );
    let laid_out: TextLayoutResult =
        DeterministicTextMeasurer.measure(label, text_style, Some(text_rect.get_width().max(1.0)));
    assert_eq!(laid_out.get_lines().len(), 1);
    let rendered_text: &str = laid_out.get_lines()[0].get_text().as_str();
    assert!(
        rendered_text.ends_with("...") || rendered_text.ends_with('\u{2026}'),
        "long badge in narrow row must render ellipsis, got {:?}",
        rendered_text
    );
    assert!(
        laid_out.get_lines()[0].get_width() <= badge_content.get_width() + 0.5,
        "ellipsized text width {} must fit inside shrunk badge content width {}",
        laid_out.get_lines()[0].get_width(),
        badge_content.get_width()
    );
}
