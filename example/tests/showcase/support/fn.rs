use super::*;

pub(crate) fn find_text_center_in_x_range(app: &App, label: &str, min_x: f32, max_x: f32) -> Point {
    app.get_scene().with_read(
        |tree: &SceneTree| {
            for (idx, node) in tree.get_nodes().iter().enumerate() {
                if !node.get_alive() {
                    continue;
                }
                let nid: NodeId = NodeId::new(idx as u32, node.get_generation());
                if !tree.is_node_visible(nid) {
                    continue;
                }
                if let NodeKind::Text(text) = node.get_kind()
                    && text.as_str() == label
                {
                    let bounds: Rect = tree
                        .node_screen_bounds(nid)
                        .unwrap_or_else(|| node.get_layout_box().get_bounds());
                    if bounds.get_width() > 0.0 && bounds.get_height() > 0.0 {
                        let cx: f32 = bounds.get_x() + bounds.get_width() * 0.5;
                        if cx >= min_x && cx <= max_x {
                            return Point::new(cx, bounds.get_y() + bounds.get_height() * 0.5);
                        }
                    }
                }
            }
            Point::new(-1.0, -1.0)
        },
        Point::new(-1.0, -1.0),
    )
}

pub(crate) fn find_text_center(app: &App, label: &str) -> Point {
    find_text_center_in_x_range(app, label, f32::NEG_INFINITY, f32::INFINITY)
}

pub(crate) fn find_input_center_by_placeholder(app: &App, placeholder: &str) -> Point {
    app.get_scene().with_read(
        |tree: &SceneTree| {
            for node in tree.get_nodes().iter() {
                if !node.get_alive() || node.get_style().get_layout().get_display() == Display::None
                {
                    continue;
                }
                if let NodeKind::Input(input_state) = node.get_kind()
                    && input_state.get_placeholder().as_str() == placeholder
                {
                    let bounds: Rect = node.get_layout_box().get_bounds();
                    if bounds.get_width() > 0.0 && bounds.get_height() > 0.0 {
                        return Point::new(
                            bounds.get_x() + bounds.get_width() * 0.5,
                            bounds.get_y() + bounds.get_height() * 0.5,
                        );
                    }
                }
            }
            Point::new(-1.0, -1.0)
        },
        Point::new(-1.0, -1.0),
    )
}

pub(crate) fn click_at(app: &mut App, point: Point) -> FrameStats {
    assert!(
        point.get_x() >= 0.0 && point.get_y() >= 0.0,
        "target widget was not laid out on screen"
    );
    let wid: WindowId = app.get_window_state().get_id();
    let point_coords: PointerEvent = PointerEvent::mouse(point.get_x(), point.get_y());
    app.dispatch_window_event(WindowEvent::PointerMove(wid, point_coords));
    app.dispatch_window_event(WindowEvent::PointerDown(wid, point_coords));
    app.dispatch_window_event(WindowEvent::PointerUp(wid, point_coords));
    app.step_frame().unwrap()
}

pub(crate) fn click_label(app: &mut App, label: &str) -> FrameStats {
    let point_coords: Point = find_text_center(app, label);
    assert!(
        point_coords.get_x() >= 0.0,
        "expected visible clickable label `{label}` in laid-out scene"
    );
    click_at(app, point_coords)
}

pub(crate) fn scroll_and_click_label(app: &mut App, label: &str) -> FrameStats {
    let mut point_coords: Point = find_text_center(app, label);
    assert!(
        point_coords.get_x() >= 0.0,
        "expected clickable label `{label}` in laid-out scene"
    );
    if point_coords.get_y() > 670.0 || point_coords.get_y() < 40.0 {
        let wid: WindowId = app.get_window_state().get_id();
        app.dispatch_window_event(WindowEvent::PointerMove(
            wid,
            PointerEvent::mouse(600.0, 400.0),
        ));
        app.dispatch_window_event(WindowEvent::Scroll(
            wid,
            Point::new(0.0, point_coords.get_y() - 360.0),
        ));
        let _: FrameStats = app.step_frame().unwrap();
        point_coords = find_text_center(app, label);
    }
    click_at(app, point_coords)
}

pub(crate) fn open_nav_and_click(app: &mut App, label: &str) -> FrameStats {
    let view_w: f32 = app.get_window_state().get_logical_width();
    let view_h: f32 = app.get_window_state().get_logical_height();
    let is_desktop: bool = EuvShellLayoutMode::from_viewport_width(view_w).is_desktop();
    let mut point_coords: Point = if is_desktop {
        find_text_center_in_x_range(app, label, 0.0, SHELL_DESKTOP_SIDEBAR_WIDTH)
    } else {
        let topbar_hidden: bool = app.get_scene().with_read(
            |tree: &SceneTree| {
                for (idx, item_count) in tree.get_nodes().iter().enumerate() {
                    if !item_count.get_alive() {
                        continue;
                    }
                    let nid: NodeId = NodeId::new(idx as u32, item_count.get_generation());
                    if item_count.style_ref().get_layout().get_z_index() == Z_INDEX_CHROME
                        && !matches!(item_count.get_kind(), NodeKind::ScrollView)
                        && tree.child_count(nid) == 2
                    {
                        return item_count.style_ref().get_layout().get_display() == Display::None
                            || item_count.style_ref().get_paint().get_pointer_events()
                                == PointerEvents::None;
                    }
                }
                false
            },
            false,
        );
        if topbar_hidden {
            let wid: WindowId = app.get_window_state().get_id();
            app.dispatch_window_event(WindowEvent::PointerMove(
                wid,
                PointerEvent::mouse(32.0, 200.0),
            ));
            app.dispatch_window_event(WindowEvent::Scroll(wid, Point::new(0.0, -48.0)));
            let _: FrameStats = app.step_frame().unwrap();
            for _ in 0..24 {
                let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
            }
        }
        let menu_pt: Point = find_a11y_center(app, "Menu");
        let _: FrameStats = click_at(app, menu_pt);
        for _ in 0..20 {
            let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
        }
        find_text_center(app, label)
    };
    assert!(
        point_coords.get_x() >= 0.0,
        "expected navigation label `{label}`"
    );
    let mut attempts: u32 = 0;
    while (point_coords.get_y() > view_h - 72.0 || point_coords.get_y() < 64.0) && attempts < 8 {
        let wid: WindowId = app.get_window_state().get_id();
        app.dispatch_window_event(WindowEvent::PointerMove(
            wid,
            PointerEvent::mouse(point_coords.get_x(), view_h * 0.5),
        ));
        app.dispatch_window_event(WindowEvent::Scroll(
            wid,
            Point::new(0.0, point_coords.get_y() - view_h * 0.5),
        ));
        for _ in 0..12 {
            let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
        }
        point_coords = if is_desktop {
            find_text_center_in_x_range(app, label, 0.0, SHELL_DESKTOP_SIDEBAR_WIDTH)
        } else {
            find_text_center(app, label)
        };
        attempts += 1;
    }
    let stats: FrameStats = click_at(app, point_coords);
    for _ in 0..20 {
        let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    }
    stats
}

pub(crate) fn find_a11y_center(app: &App, label: &str) -> Point {
    app.get_scene().with_read(
        |tree: &SceneTree| {
            for (idx, node) in tree.get_nodes().iter().enumerate() {
                if !node.get_alive() {
                    continue;
                }
                let nid: NodeId = NodeId::new(idx as u32, node.get_generation());
                if !tree.is_node_visible(nid) {
                    continue;
                }
                if node
                    .a11y_props_ref()
                    .is_some_and(|alpha_val: &A11yProps| alpha_val.get_label() == label)
                    && let Some(bounds) = tree.node_screen_bounds(nid)
                    && bounds.get_width() > 0.0
                    && bounds.get_height() > 0.0
                {
                    return Point::new(
                        bounds.get_x() + bounds.get_width() * 0.5,
                        bounds.get_y() + bounds.get_height() * 0.5,
                    );
                }
            }
            Point::new(-1.0, -1.0)
        },
        Point::new(-1.0, -1.0),
    )
}
