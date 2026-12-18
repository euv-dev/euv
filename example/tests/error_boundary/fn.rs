use super::*;

fn example_find_text_center(tree: &SceneTree, target: &str) -> Option<Point> {
    let mut stack: Vec<NodeId> = vec![tree.get_root()];
    while let Some(nid) = stack.pop() {
        if let Some(node) = tree.get_node(nid) {
            if let NodeKind::Text(text) = node.get_kind()
                && text == target
            {
                let b: Rect = node.get_layout_box().get_bounds();
                return Some(Point::new(
                    b.get_x() + b.get_width() * 0.5,
                    b.get_y() + b.get_height() * 0.5,
                ));
            }
            for child in tree.children_iter(nid) {
                stack.push(child);
            }
        }
    }
    None
}

fn example_collect_texts(tree: &SceneTree) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    let mut stack: Vec<NodeId> = vec![tree.get_root()];
    while let Some(nid) = stack.pop() {
        if let Some(node) = tree.get_node(nid) {
            if let NodeKind::Text(text) = node.get_kind() {
                out.push(text.clone());
            }
            for child in tree.children_iter(nid) {
                stack.push(child);
            }
        }
    }
    out
}

fn example_click(app: &mut App, wid: WindowId, pt: Point) {
    app.dispatch_window_event(WindowEvent::PointerDown(
        wid,
        PointerEvent::new(
            1,
            PointerDevice::Mouse,
            pt,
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
            pt,
            PointerButton::Primary,
            0.0,
            Modifiers::default(),
        ),
    ));
}

#[test]
fn showcase_error_boundary_page_isolates_all_crash_modes_and_preserves_siblings() {
    ReactiveRuntime::reset();
    let state: ShowcaseState = ShowcaseState::new_with_hub(DynamicUpdateHub::default(), false);
    let tokens: ThemeTokens = ReactiveRuntime::untracked(|| state.get_theme().get_tokens().get());
    let mut cfg: AppConfig = AppConfig::default();
    cfg.set_window(WindowConfig::default().set_size(1280, 1800).clone());
    let mut app: App = App::headless(cfg).unwrap();
    let wid: WindowId = app.get_window_state().get_id();
    let _: NodeId = app.mount(move || mount_error_boundary_page(&state, tokens));
    let _: FrameStats = app.step_frame().unwrap();
    let ping_pt: Point = app
        .get_scene()
        .with_read(
            |tree: &SceneTree| example_find_text_center(tree, "Ping Sibling (+1)"),
            None,
        )
        .expect("Ping Sibling button should mount");
    example_click(&mut app, wid, ping_pt);
    let _: FrameStats = app.step_frame().unwrap();
    let crash_event_pt: Point = app
        .get_scene()
        .with_read(
            |tree: &SceneTree| example_find_text_center(tree, "Crash Click"),
            None,
        )
        .expect("Crash Click button should mount");
    example_click(&mut app, wid, crash_event_pt);
    let _: FrameStats = app.step_frame().unwrap();
    let crash_canvas_pt: Point = app
        .get_scene()
        .with_read(
            |tree: &SceneTree| example_find_text_center(tree, "Crash Canvas Paint"),
            None,
        )
        .expect("Crash Canvas Paint button should mount");
    example_click(&mut app, wid, crash_canvas_pt);
    let _: FrameStats = app.step_frame().unwrap();
    let crash_inner_pt: Point = app
        .get_scene()
        .with_read(
            |tree: &SceneTree| example_find_text_center(tree, "Crash Inner Only"),
            None,
        )
        .expect("Crash Inner Only button should mount");
    example_click(&mut app, wid, crash_inner_pt);
    let _: FrameStats = app.step_frame().unwrap();
    example_click(&mut app, wid, ping_pt);
    let _: FrameStats = app.step_frame().unwrap();
    let after_texts: Vec<String> = app.get_scene().with_read(example_collect_texts, Vec::new());
    assert!(
        after_texts
            .iter()
            .any(|line: &String| line.contains("Sibling Pings: 2")),
        "sibling counter should remain responsive after 3 crashes: {after_texts:?}"
    );
    assert!(
        after_texts
            .iter()
            .any(|line: &String| line.contains("Intercepted Faults: 3")),
        "expected 3 intercepted faults in telemetry summary: {after_texts:?}"
    );
    assert!(
        after_texts
            .iter()
            .any(|line: &String| line.contains("Outer Boundary Pings:")),
        "outer nested boundary should remain healthy when inner crashes"
    );
    let reset_all_pt: Point = app
        .get_scene()
        .with_read(
            |tree: &SceneTree| example_find_text_center(tree, "Reset All Boundaries"),
            None,
        )
        .expect("Reset All Boundaries button should exist");
    example_click(&mut app, wid, reset_all_pt);
    let _: FrameStats = app.step_frame().unwrap();
    let recovered_texts: Vec<String> = app.get_scene().with_read(example_collect_texts, Vec::new());
    assert!(
        recovered_texts
            .iter()
            .any(|line: &String| line == "Crash Click"),
        "event boundary should recover after Reset All"
    );
    assert!(
        recovered_texts
            .iter()
            .any(|line: &String| line == "Crash Inner Only"),
        "inner nested boundary should recover after Reset All"
    );
}
