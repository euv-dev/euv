use super::*;

#[test]
fn webview_sheet_defers_native_attach_until_slide_up_settles_with_zero_frame0_dispatch() {
    ReactiveRuntime::reset();
    EuvOverlayStack::clear();
    reset_fullscreen_state();
    set_reduced_motion(false);
    SystemCapabilities::clear_link_action_history();
    let mut win: WindowConfig = WindowConfig::default();
    win.set_size(430, 844).set_render(RenderConfig::software());
    let mut cfg: AppConfig = AppConfig::default();
    cfg.set_window(win);
    let safe_insets: SafeAreaInsets = SafeAreaInsets::new(47.0, 0.0, 34.0, 0.0);
    let backend: Box<dyn PlatformBackend> = Box::new(HeadlessPlatform::emulating(
        PlatformKind::Ios,
        3.0,
        safe_insets,
    ));
    let mut app: App = App::with_platform(cfg, backend).unwrap();
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Dark);
    let open_sig: Signal<bool> = Signal::new(false);
    let url_sig: Signal<String> = Signal::new("https://euv-dev.github.io/euv/".to_string());
    let scrim_cell: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let scrim_out: Rc<Cell<NodeId>> = Rc::clone(&scrim_cell);
    let _: NodeId = app.mount(move || {
        let sheet_node: NodeId = view! {
            EuvWebViewSheet {
                open: open_sig
                url: url_sig
                title: "Zero Hitch Docs".to_string()
                tokens: tokens
            }
        };
        scrim_out.set(sheet_node);
        sheet_node
    });
    let _: FrameStats = app.step_frame().unwrap();
    assert!(!SystemCapabilities::is_webview_sheet_native_attached());
    assert!(!SystemCapabilities::has_pending_webview_sheet_open());
    assert_eq!(
        SystemCapabilities::webview_sheet_native_dispatch_counts(),
        (0, 0, 0)
    );
    let _: bool = open_sig.set(true);
    assert!(SystemCapabilities::has_pending_webview_sheet_open());
    assert!(!SystemCapabilities::is_webview_sheet_native_attached());
    assert_eq!(
        SystemCapabilities::webview_sheet_native_dispatch_counts(),
        (0, 0, 0)
    );
    assert_eq!(
        SystemCapabilities::active_webview_sheet_target().map(|pair: (String, String)| pair.0),
        Some("https://euv-dev.github.io/euv/".to_string())
    );
    let _: FrameStats = app.step_game_frame(0.0).unwrap();
    assert!(SystemCapabilities::has_pending_webview_sheet_open());
    assert!(!SystemCapabilities::is_webview_sheet_native_attached());
    assert_eq!(
        SystemCapabilities::webview_sheet_native_dispatch_counts(),
        (0, 0, 0)
    );
    for _ in 0..8usize {
        let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    }
    let scrim_id: NodeId = scrim_cell.get();
    let (mid_disp, mid_trans): (Display, bool) = app.get_scene().with_read(
        |tree: &SceneTree| {
            let disp: Display = tree
                .get_node(scrim_id)
                .map(|node_ref: &SceneNode| node_ref.style_ref().get_layout().get_display())
                .unwrap_or(Display::None);
            (disp, tree.has_active_transitions())
        },
        (Display::None, false),
    );
    assert_eq!(mid_disp, Display::Flex);
    assert!(mid_trans);
    assert!(SystemCapabilities::has_pending_webview_sheet_open());
    assert!(!SystemCapabilities::is_webview_sheet_native_attached());
    assert_eq!(
        SystemCapabilities::webview_sheet_native_dispatch_counts(),
        (0, 0, 0)
    );
    for _ in 0..24usize {
        let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    }
    assert!(!SystemCapabilities::has_pending_webview_sheet_open());
    assert!(SystemCapabilities::is_webview_sheet_native_attached());
    assert_eq!(
        SystemCapabilities::webview_sheet_native_dispatch_counts(),
        (1, 1, 0)
    );
    for _ in 0..20usize {
        let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    }
    assert_eq!(
        SystemCapabilities::webview_sheet_native_dispatch_counts(),
        (1, 1, 0)
    );
    let _: bool = SystemCapabilities::close_webview_sheet_bridge();
    ReactiveRuntime::reset();
}

#[test]
fn webview_sheet_early_close_before_settle_cancels_pending_attach_with_zero_native_calls() {
    ReactiveRuntime::reset();
    EuvOverlayStack::clear();
    reset_fullscreen_state();
    set_reduced_motion(false);
    SystemCapabilities::clear_link_action_history();
    let mut win: WindowConfig = WindowConfig::default();
    win.set_size(430, 844).set_render(RenderConfig::software());
    let mut cfg: AppConfig = AppConfig::default();
    cfg.set_window(win);
    let _: &mut AppConfig = cfg.set_mode(AppMode::Headless);
    let mut app: App = App::new(cfg).unwrap();
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Light);
    let open_sig: Signal<bool> = Signal::new(false);
    let url_sig: Signal<String> = Signal::new("https://euv-dev.github.io/euv/".to_string());
    let scrim_cell: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let scrim_out: Rc<Cell<NodeId>> = Rc::clone(&scrim_cell);
    let _: NodeId = app.mount(move || {
        let sheet_node: NodeId = view! {
            EuvWebViewSheet {
                open: open_sig
                url: url_sig
                title: "Early Cancel".to_string()
                tokens: tokens
            }
        };
        scrim_out.set(sheet_node);
        sheet_node
    });
    let _: FrameStats = app.step_frame().unwrap();
    let _: bool = open_sig.set(true);
    for _ in 0..4usize {
        let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    }
    assert!(SystemCapabilities::has_pending_webview_sheet_open());
    assert!(!SystemCapabilities::is_webview_sheet_native_attached());
    assert_eq!(
        SystemCapabilities::webview_sheet_native_dispatch_counts(),
        (0, 0, 0)
    );
    let _: bool = open_sig.set(false);
    assert!(!SystemCapabilities::has_pending_webview_sheet_open());
    for _ in 0..35usize {
        let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    }
    let scrim_id: NodeId = scrim_cell.get();
    let final_disp: Display = app.get_scene().with_read(
        |tree: &SceneTree| {
            tree.get_node(scrim_id)
                .map(|node_ref: &SceneNode| node_ref.style_ref().get_layout().get_display())
                .unwrap_or(Display::Flex)
        },
        Display::Flex,
    );
    assert_eq!(final_disp, Display::None);
    assert!(!SystemCapabilities::is_webview_sheet_native_attached());
    assert!(!SystemCapabilities::has_pending_webview_sheet_open());
    assert!(SystemCapabilities::active_webview_sheet_target().is_none());
    assert!(SystemCapabilities::last_webview_sheet_frame().is_none());
    assert_eq!(
        SystemCapabilities::webview_sheet_native_dispatch_counts(),
        (0, 0, 0)
    );
    ReactiveRuntime::reset();
}

#[test]
fn webview_sheet_repeated_open_close_cycles_across_180hz_app_state_and_route_visits() {
    ReactiveRuntime::reset();
    EuvOverlayStack::clear();
    reset_fullscreen_state();
    set_reduced_motion(false);
    SystemCapabilities::clear_link_action_history();
    let theme: UiThemeState = UiThemeState::new(DesignScheme::Shadcn, ThemeMode::Light);
    let tokens: ThemeTokens = ReactiveRuntime::untracked(|| theme.get_tokens().get());
    let router: EuvRouter = EuvRouter::new("/").with_default_retention(PageRetention::Freeze);
    let router_mount: EuvRouter = router.clone();
    let theme_mount: UiThemeState = theme.clone();
    let order: Vec<String> = vec!["/".to_string(), "/docs".to_string()];
    let open_sig: Signal<bool> = Signal::new(false);
    let url_sig: Signal<String> = Signal::new("https://euv-dev.github.io/euv/".to_string());
    let scrim_cell: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let scrim_capture: Rc<Cell<NodeId>> = Rc::clone(&scrim_cell);
    let mut win_cfg: WindowConfig = WindowConfig::default();
    win_cfg
        .set_size(1280, 800)
        .set_render(RenderConfig::software());
    let mut app_cfg: AppConfig = AppConfig::default();
    app_cfg.set_window(win_cfg);
    let _: &mut AppConfig = app_cfg.set_mode(AppMode::Headless);
    let mut app: App = App::new(app_cfg).unwrap();
    let _: NodeId = app.mount(move || {
        {
            let mut outlet_val: EuvRouterOutlet =
                router_mount.outlet(move |route_match: &EuvRouteMatch| {
                    let page_style: Style = style! {
                        Width::Size(Length::Percent(100.0))
                        Height::Size(Length::Percent(100.0))
                    };
                    if route_match.get_path() == "/docs" {
                        let sheet_node: NodeId = view! {
                            EuvWebViewSheet {
                                open: open_sig
                                url: url_sig
                                title: "Repeated Docs".to_string()
                                tokens: tokens
                            }
                        };
                        scrim_capture.set(sheet_node);
                        view! {
                            column {
                                style: page_style
                                text { "Docs Route" }
                                { sheet_node }
                            }
                        }
                    } else {
                        view! {
                            column {
                                style: page_style
                                text { "Home Route" }
                            }
                        }
                    }
                });
            let _: &mut EuvRouterOutlet = outlet_val.set_theme(Some(theme_mount));
            let _: &mut EuvRouterOutlet = outlet_val.set_route_order(order);
            outlet_val
        }
        .mount()
    });
    let _: FrameStats = app.step_frame().unwrap();
    router.push("/docs");
    for _ in 0..20usize {
        let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    }
    let _: bool = open_sig.set(true);
    let _: FrameStats = app.step_game_frame(1.0 / 180.0).unwrap();
    assert_eq!(
        SystemCapabilities::webview_sheet_native_dispatch_counts(),
        (0, 0, 0)
    );
    for _ in 0..90usize {
        let _: FrameStats = app.step_game_frame(1.0 / 180.0).unwrap();
    }
    assert!(SystemCapabilities::is_webview_sheet_native_attached());
    let (opens_1, frames_1, closes_1): (u64, u64, u64) =
        SystemCapabilities::webview_sheet_native_dispatch_counts();
    assert_eq!(opens_1, 1);
    assert_eq!(frames_1, 1);
    assert_eq!(closes_1, 0);
    let _: bool = open_sig.set(false);
    for _ in 0..90usize {
        let _: FrameStats = app.step_game_frame(1.0 / 180.0).unwrap();
    }
    assert!(!SystemCapabilities::is_webview_sheet_native_attached());
    let (opens_1c, _, closes_1c): (u64, u64, u64) =
        SystemCapabilities::webview_sheet_native_dispatch_counts();
    assert_eq!(opens_1c, 1);
    assert_eq!(closes_1c, 1);
    app.dispatch_system_event(SystemEvent::Inactive);
    let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    let _: bool = open_sig.set(true);
    let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    assert!(!SystemCapabilities::is_webview_sheet_native_attached());
    for _ in 0..35usize {
        let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    }
    assert!(SystemCapabilities::is_webview_sheet_native_attached());
    let (opens_2, _, closes_2): (u64, u64, u64) =
        SystemCapabilities::webview_sheet_native_dispatch_counts();
    assert_eq!(opens_2, 2);
    assert_eq!(closes_2, 1);
    let _: bool = open_sig.set(false);
    for _ in 0..35usize {
        let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    }
    assert!(!SystemCapabilities::is_webview_sheet_native_attached());
    app.dispatch_system_event(SystemEvent::Foreground);
    router.push("/");
    for _ in 0..20usize {
        let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    }
    router.push("/docs");
    for _ in 0..20usize {
        let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    }
    let _: bool = open_sig.set(true);
    for _ in 0..35usize {
        let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    }
    assert!(SystemCapabilities::is_webview_sheet_native_attached());
    let (opens_3, _, closes_3): (u64, u64, u64) =
        SystemCapabilities::webview_sheet_native_dispatch_counts();
    assert_eq!(opens_3, 3);
    assert_eq!(closes_3, 2);
    let wid: WindowId = app.get_window_state().get_id();
    let scrim_id: NodeId = scrim_cell.get();
    app.get_scene().with_write(
        |tree: &mut SceneTree| {
            tree.get_mut_focus().set_focused(Some(scrim_id));
        },
        (),
    );
    app.dispatch_window_event(WindowEvent::KeyDown(
        wid,
        KeyEvent::new(KeyCode::Escape, Modifiers::default(), false),
    ));
    for _ in 0..35usize {
        let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    }
    assert!(!open_sig.get_untracked());
    assert!(!SystemCapabilities::is_webview_sheet_native_attached());
    let (opens_final, _, closes_final): (u64, u64, u64) =
        SystemCapabilities::webview_sheet_native_dispatch_counts();
    assert_eq!(opens_final, 3);
    assert_eq!(closes_final, 3);
    assert_eq!(EuvOverlayStack::active_count(), 0);
    ReactiveRuntime::reset();
}

#[test]
fn webview_sheet_live_url_change_reload_and_url_validation_work_immediately() {
    ReactiveRuntime::reset();
    EuvOverlayStack::clear();
    reset_fullscreen_state();
    set_reduced_motion(false);
    SystemCapabilities::clear_link_action_history();
    let mut win: WindowConfig = WindowConfig::default();
    win.set_size(430, 844).set_render(RenderConfig::software());
    let mut cfg: AppConfig = AppConfig::default();
    cfg.set_window(win);
    let _: &mut AppConfig = cfg.set_mode(AppMode::Headless);
    let mut app: App = App::new(cfg).unwrap();
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Light);
    let open_sig: Signal<bool> = Signal::new(false);
    let url_sig: Signal<String> = Signal::new("https://euv-dev.github.io/euv/".to_string());
    let _: NodeId = app.mount(move || {
        view! {
            EuvWebViewSheet {
                open: open_sig
                url: url_sig
                title: "Immediate Updates".to_string()
                tokens: tokens
            }
        }
    });
    let _: FrameStats = app.step_frame().unwrap();
    let _: bool = open_sig.set(true);
    for _ in 0..30usize {
        let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    }
    assert!(SystemCapabilities::is_webview_sheet_native_attached());
    let (opens_before_nav, _, _): (u64, u64, u64) =
        SystemCapabilities::webview_sheet_native_dispatch_counts();
    assert_eq!(opens_before_nav, 1);
    let _: bool = url_sig.set("https://euv-dev.github.io/euv/guide".to_string());
    assert!(!SystemCapabilities::has_pending_webview_sheet_open());
    assert!(SystemCapabilities::is_webview_sheet_native_attached());
    let (opens_after_nav, _, _): (u64, u64, u64) =
        SystemCapabilities::webview_sheet_native_dispatch_counts();
    assert_eq!(opens_after_nav, 2);
    assert_eq!(
        SystemCapabilities::active_webview_sheet_target().map(|pair: (String, String)| pair.0),
        Some("https://euv-dev.github.io/euv/guide".to_string())
    );
    assert!(!SystemCapabilities::open_webview_sheet_bridge_deferred(
        "javascript:alert(1)",
        "Blocked"
    ));
    assert!(!SystemCapabilities::open_webview_sheet_bridge_deferred(
        "file:///etc/passwd",
        "Blocked"
    ));
    assert_eq!(
        SystemCapabilities::webview_sheet_native_dispatch_counts().0,
        2
    );
    let _: bool = open_sig.set(false);
    for _ in 0..35usize {
        let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    }
    assert!(!SystemCapabilities::is_webview_sheet_native_attached());
    let _: bool = open_sig.set(true);
    let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    assert!(SystemCapabilities::has_pending_webview_sheet_open());
    assert!(!SystemCapabilities::is_webview_sheet_native_attached());
    assert!(SystemCapabilities::reload_webview_sheet_bridge());
    assert!(!SystemCapabilities::has_pending_webview_sheet_open());
    assert!(SystemCapabilities::is_webview_sheet_native_attached());
    assert_eq!(
        SystemCapabilities::webview_sheet_native_dispatch_counts().0,
        3
    );
    let _: bool = SystemCapabilities::close_webview_sheet_bridge();
    ReactiveRuntime::reset();
}

#[test]
fn webview_sheet_frame_sync_deduplicates_identical_updates_cleanly() {
    SystemCapabilities::clear_link_action_history();
    assert!(SystemCapabilities::open_webview_sheet_bridge(
        "https://euv-dev.github.io/euv/",
        "Dedup Test"
    ));
    assert_eq!(
        SystemCapabilities::webview_sheet_native_dispatch_counts(),
        (1, 0, 0)
    );
    let base_rect: Rect = Rect::new(16.0, 240.0, 398.0, 560.0);
    assert!(SystemCapabilities::sync_webview_sheet_frame(base_rect, 1.0));
    assert_eq!(
        SystemCapabilities::webview_sheet_native_dispatch_counts(),
        (1, 1, 0)
    );
    assert!(!SystemCapabilities::sync_webview_sheet_frame(
        base_rect, 1.0
    ));
    assert_eq!(
        SystemCapabilities::webview_sheet_native_dispatch_counts(),
        (1, 1, 0)
    );
    let jitter_rect: Rect = Rect::new(16.12, 240.18, 398.10, 560.05);
    assert!(!SystemCapabilities::sync_webview_sheet_frame(
        jitter_rect,
        0.997
    ));
    assert_eq!(
        SystemCapabilities::webview_sheet_native_dispatch_counts(),
        (1, 1, 0)
    );
    let moved_rect: Rect = Rect::new(16.0, 244.0, 398.0, 560.0);
    assert!(SystemCapabilities::sync_webview_sheet_frame(
        moved_rect, 1.0
    ));
    assert_eq!(
        SystemCapabilities::webview_sheet_native_dispatch_counts(),
        (1, 2, 0)
    );
    assert!(!SystemCapabilities::sync_webview_sheet_frame(
        moved_rect, 1.0
    ));
    assert_eq!(
        SystemCapabilities::webview_sheet_native_dispatch_counts(),
        (1, 2, 0)
    );
    assert!(SystemCapabilities::sync_webview_sheet_frame(
        moved_rect, 0.50
    ));
    assert_eq!(
        SystemCapabilities::webview_sheet_native_dispatch_counts(),
        (1, 3, 0)
    );
    assert!(!SystemCapabilities::sync_webview_sheet_frame(
        moved_rect, 0.502
    ));
    assert_eq!(
        SystemCapabilities::webview_sheet_native_dispatch_counts(),
        (1, 3, 0)
    );
    let _: bool = SystemCapabilities::close_webview_sheet_bridge();
    assert_eq!(
        SystemCapabilities::webview_sheet_native_dispatch_counts(),
        (1, 3, 1)
    );
    assert!(!SystemCapabilities::close_webview_sheet_bridge());
    assert_eq!(
        SystemCapabilities::webview_sheet_native_dispatch_counts(),
        (1, 3, 1)
    );
}

#[test]
fn webview_sheet_mid_close_reopen_reuses_attached_native_webview_without_duplicate_open() {
    ReactiveRuntime::reset();
    EuvOverlayStack::clear();
    reset_fullscreen_state();
    set_reduced_motion(false);
    SystemCapabilities::clear_link_action_history();
    let mut win: WindowConfig = WindowConfig::default();
    win.set_size(430, 844).set_render(RenderConfig::software());
    let mut cfg: AppConfig = AppConfig::default();
    cfg.set_window(win);
    let _: &mut AppConfig = cfg.set_mode(AppMode::Headless);
    let mut app: App = App::new(cfg).unwrap();
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Dark);
    let open_sig: Signal<bool> = Signal::new(false);
    let url_sig: Signal<String> = Signal::new("https://euv-dev.github.io/euv/".to_string());
    let _: NodeId = app.mount(move || {
        view! {
            EuvWebViewSheet {
                open: open_sig
                url: url_sig
                title: "Mid Close Reuse".to_string()
                tokens: tokens
            }
        }
    });
    let _: FrameStats = app.step_frame().unwrap();
    let _: bool = open_sig.set(true);
    for _ in 0..30usize {
        let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    }
    assert!(SystemCapabilities::is_webview_sheet_native_attached());
    assert_eq!(
        SystemCapabilities::webview_sheet_native_dispatch_counts().0,
        1
    );
    let _: bool = open_sig.set(false);
    let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    assert!(SystemCapabilities::is_webview_sheet_native_attached());
    let _: bool = open_sig.set(true);
    assert!(!SystemCapabilities::has_pending_webview_sheet_open());
    for _ in 0..30usize {
        let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    }
    assert!(SystemCapabilities::is_webview_sheet_native_attached());
    assert_eq!(
        SystemCapabilities::webview_sheet_native_dispatch_counts().0,
        1
    );
    assert_eq!(
        SystemCapabilities::webview_sheet_native_dispatch_counts().2,
        0
    );
    let _: bool = open_sig.set(false);
    for _ in 0..35usize {
        let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
    }
    assert!(!SystemCapabilities::is_webview_sheet_native_attached());
    assert_eq!(
        SystemCapabilities::webview_sheet_native_dispatch_counts().2,
        1
    );
    ReactiveRuntime::reset();
}
