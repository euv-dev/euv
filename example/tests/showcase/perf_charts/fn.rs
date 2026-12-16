use super::*;

#[test]
fn charts_page_lazily_materializes_only_visible_cards_until_scrolled() {
    ReactiveRuntime::reset();
    let (mut app, state): (App, ShowcaseState) =
        create_showcase_app(true, RenderMode::Software).unwrap();
    let wid: WindowId = app.get_window_state().get_id();
    let _: FrameStats = app.step_frame().unwrap();
    let mat_before: u64 = EuvEChart::lazy_materialize_count();
    let _: bool = state.get_route().set_if_changed(ROUTE_CHARTS.to_string());
    let _: FrameStats = app.step_frame().unwrap();
    let _: FrameStats = app.step_frame().unwrap();
    let mat_initial: u64 = EuvEChart::lazy_materialize_count().saturating_sub(mat_before);
    assert!(mat_initial >= 1);
    assert!(mat_initial <= 8);
    app.dispatch_window_event(WindowEvent::PointerMove(
        wid,
        PointerEvent::mouse(640.0, 400.0),
    ));
    for _ in 0..5usize {
        app.dispatch_window_event(WindowEvent::Scroll(wid, Point::new(0.0, 360.0)));
        let _: FrameStats = app.step_frame().unwrap();
    }
    let mat_after_scroll: u64 = EuvEChart::lazy_materialize_count().saturating_sub(mat_before);
    assert!(mat_after_scroll > mat_initial);
}
