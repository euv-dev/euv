use super::*;

fn step_fullscreen_frames(app: &mut App, count: usize) -> FrameStats {
    let mut last: FrameStats = FrameStats::default();
    for _ in 0..count {
        last = app
            .step_game_frame(1.0 / 60.0)
            .expect("step fullscreen verification frame");
    }
    last
}

fn find_enter_fullscreen_button_point(app: &mut App) -> Point {
    let enter_selector: UiSelector = UiSelector::All(vec![
        UiSelector::ByRole("Button".to_string()),
        UiSelector::ByA11yLabel(FULLSCREEN_BTN_ENTER_LABEL.to_string()),
    ]);
    let mut automator: UiAutomator<'_> = UiAutomator::new(app);
    let _: bool = automator.scroll_to_node(&enter_selector).is_ok();
    let _: FrameStats = step_fullscreen_frames(automator.app_mut(), 4);
    let matches: Vec<AiLayoutNode> = UiAutomator::new(app).query_all(&enter_selector);
    let target: AiLayoutNode = matches
        .into_iter()
        .find(|node: &AiLayoutNode| {
            let c: Point = node.get_screen_bounds().center();
            c.get_x() >= 0.0 && c.get_x() <= 1280.0 && c.get_y() >= 0.0 && c.get_y() <= 800.0
        })
        .expect("visible in-viewport enter fullscreen button");
    target.get_screen_bounds().center()
}

fn click_fullscreen_exit_realistic(app: &mut App, hold_frames: usize) -> ClickAuditResult {
    let mut automator: UiAutomator<'_> = UiAutomator::new(app);
    match automator.click_button_by_label_realistic(FULLSCREEN_BTN_EXIT_LABEL, hold_frames) {
        Ok(res) => res,
        Err(_) => automator
            .click_button_by_label_realistic("Close", hold_frames)
            .expect("realistic click fullscreen close button"),
    }
}

#[test]
fn fullscreen_enter_realistic_close_and_os_parity_across_routes_normal_and_reduced_motion() {
    let routes: [&str; 7] = [
        ROUTE_MARKDOWN,
        ROUTE_MERMAID,
        ROUTE_CHARTS,
        ROUTE_DATA,
        ROUTE_GAME,
        ROUTE_GAME_3D,
        ROUTE_WATER,
    ];
    let audit_cfg: UiAnomalyAuditConfig = UiAnomalyAuditConfig::default();
    for reduced_motion in [false, true] {
        ReactiveRuntime::reset();
        EuvFullscreenContext::reset();
        ThemeTokens::set_reduced_motion(reduced_motion);
        let (mut app, state): (App, ShowcaseState) =
            create_showcase_app_with_viewport(true, RenderMode::Software, 1280, 800, 1.0)
                .expect("create showcase app for fullscreen verification");
        let _: FrameStats = step_fullscreen_frames(&mut app, 4);
        for &route in routes.iter() {
            let _: bool = state.get_route().set_if_changed(route.to_string());
            let _: FrameStats = step_fullscreen_frames(&mut app, 18);
            let enter_pt: Point = find_enter_fullscreen_button_point(&mut app);
            let enter_click: ClickAuditResult = UiAutomator::new(&mut app)
                .click_realistic(enter_pt, 2)
                .expect("realistic click enter fullscreen");
            assert!(
                enter_click.passed(),
                "{route} (reduced_motion={reduced_motion}): enter click failed: {enter_click:?}"
            );
            let _: FrameStats = step_fullscreen_frames(&mut app, 18);
            assert!(
                EuvFullscreenContext::is_active(),
                "{route} (reduced_motion={reduced_motion}): fullscreen context must be active"
            );
            assert!(
                app.is_immersive_fullscreen(),
                "{route} (reduced_motion={reduced_motion}): app must be immersive fullscreen"
            );
            assert_ne!(
                app.get_window_state().get_fullscreen(),
                FullscreenMode::Windowed,
                "{route} (reduced_motion={reduced_motion}): window fullscreen mode must not be Windowed"
            );
            let open_audit: UiAnomalyReport = UiAnomalyAuditor::audit_app(&app, &audit_cfg);
            assert!(
                open_audit
                    .findings_for_rule(UiAnomalyRule::FullscreenStateParity)
                    .is_empty(),
                "{route} (reduced_motion={reduced_motion}): open parity violations: {:?}",
                open_audit.findings_for_rule(UiAnomalyRule::FullscreenStateParity)
            );
            assert!(
                open_audit
                    .findings_for_rule(UiAnomalyRule::OccludedInteractiveControl)
                    .is_empty(),
                "{route} (reduced_motion={reduced_motion}): occluded controls while open: {:?}",
                open_audit.findings_for_rule(UiAnomalyRule::OccludedInteractiveControl)
            );
            assert!(
                open_audit
                    .findings_for_rule(UiAnomalyRule::ExcessiveBackdropBlur)
                    .is_empty(),
                "{route} (reduced_motion={reduced_motion}): excessive backdrop blur while open: {:?}",
                open_audit.findings_for_rule(UiAnomalyRule::ExcessiveBackdropBlur)
            );
            let close_click: ClickAuditResult = click_fullscreen_exit_realistic(&mut app, 3);
            assert!(
                close_click.passed(),
                "{route} (reduced_motion={reduced_motion}): close click failed: {close_click:?}"
            );
            let _: FrameStats = step_fullscreen_frames(&mut app, 18);
            assert!(
                !EuvFullscreenContext::is_active(),
                "{route} (reduced_motion={reduced_motion}): fullscreen context must be inactive after close"
            );
            assert!(
                !app.is_immersive_fullscreen(),
                "{route} (reduced_motion={reduced_motion}): app must exit immersive fullscreen after close"
            );
            assert_eq!(
                app.get_window_state().get_fullscreen(),
                FullscreenMode::Windowed,
                "{route} (reduced_motion={reduced_motion}): window must return to Windowed after close"
            );
            let post_audit: UiAnomalyReport = UiAnomalyAuditor::audit_app(&app, &audit_cfg);
            assert!(
                post_audit
                    .findings_for_rule(UiAnomalyRule::FullscreenStateParity)
                    .is_empty(),
                "{route} (reduced_motion={reduced_motion}): post-close parity violations: {:?}",
                post_audit.findings_for_rule(UiAnomalyRule::FullscreenStateParity)
            );
            assert!(
                post_audit
                    .findings_for_rule(UiAnomalyRule::OccludedInteractiveControl)
                    .is_empty(),
                "{route} (reduced_motion={reduced_motion}): post-close occluded controls: {:?}",
                post_audit.findings_for_rule(UiAnomalyRule::OccludedInteractiveControl)
            );
            assert!(
                post_audit
                    .findings_for_rule(UiAnomalyRule::ExcessiveBackdropBlur)
                    .is_empty(),
                "{route} (reduced_motion={reduced_motion}): post-close excessive blur: {:?}",
                post_audit.findings_for_rule(UiAnomalyRule::ExcessiveBackdropBlur)
            );
        }
    }
    ThemeTokens::set_reduced_motion(false);
    EuvFullscreenContext::reset();
    ReactiveRuntime::reset();
}

#[test]
fn static_fullscreen_modals_settle_idle_without_continuous_dirty_frames_or_excessive_blur() {
    ReactiveRuntime::reset();
    EuvFullscreenContext::reset();
    ThemeTokens::set_reduced_motion(false);
    let (mut app, state): (App, ShowcaseState) =
        create_showcase_app_with_viewport(true, RenderMode::Software, 1280, 800, 1.0)
            .expect("create showcase app for static fullscreen idle audit");
    let _: FrameStats = step_fullscreen_frames(&mut app, 4);
    let static_routes: [&str; 4] = [ROUTE_MARKDOWN, ROUTE_MERMAID, ROUTE_CHARTS, ROUTE_DATA];
    let audit_cfg: UiAnomalyAuditConfig = UiAnomalyAuditConfig::default();
    for &route in static_routes.iter() {
        let _: bool = state.get_route().set_if_changed(route.to_string());
        let _: FrameStats = step_fullscreen_frames(&mut app, 18);
        let enter_pt: Point = find_enter_fullscreen_button_point(&mut app);
        let enter_click: ClickAuditResult = UiAutomator::new(&mut app)
            .click_realistic(enter_pt, 2)
            .expect("realistic click enter static fullscreen");
        assert!(enter_click.passed(), "{route}: enter click failed");
        let _: FrameStats = step_fullscreen_frames(&mut app, 18);
        let blur_audit: UiAnomalyReport = UiAnomalyAuditor::audit_app(&app, &audit_cfg);
        assert!(
            blur_audit
                .findings_for_rule(UiAnomalyRule::ExcessiveBackdropBlur)
                .is_empty(),
            "{route}: excessive backdrop blur in static fullscreen: {:?}",
            blur_audit.findings_for_rule(UiAnomalyRule::ExcessiveBackdropBlur)
        );
        let idle_audit: UiAnomalyReport = UiAnomalyAuditor::audit_idle_settle(&mut app, 18, 6, 0.0);
        assert!(
            idle_audit
                .findings_for_rule(UiAnomalyRule::ContinuousDirtyFrames)
                .is_empty(),
            "{route}: static fullscreen modal did not settle idle: {:?}",
            idle_audit.findings_for_rule(UiAnomalyRule::ContinuousDirtyFrames)
        );
        let close_click: ClickAuditResult = click_fullscreen_exit_realistic(&mut app, 3);
        assert!(close_click.passed(), "{route}: close click failed");
        let _: FrameStats = step_fullscreen_frames(&mut app, 18);
        assert!(!EuvFullscreenContext::is_active());
        assert!(!app.is_immersive_fullscreen());
        assert_eq!(
            app.get_window_state().get_fullscreen(),
            FullscreenMode::Windowed
        );
    }
    ThemeTokens::set_reduced_motion(false);
    EuvFullscreenContext::reset();
    ReactiveRuntime::reset();
}
