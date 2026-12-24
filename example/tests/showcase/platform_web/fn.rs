use super::*;

#[test]
fn normalize_web_hash_route_handles_edge_cases_and_dynamic_routes() {
    ReactiveRuntime::reset();
    assert_eq!(ShowcaseState::normalize_web_hash_route(""), ROUTE_OVERVIEW);
    assert_eq!(ShowcaseState::normalize_web_hash_route("#"), ROUTE_OVERVIEW);
    assert_eq!(
        ShowcaseState::normalize_web_hash_route("#/"),
        ROUTE_OVERVIEW
    );
    assert_eq!(
        ShowcaseState::normalize_web_hash_route("   ###///  "),
        ROUTE_OVERVIEW
    );
    assert_eq!(
        ShowcaseState::normalize_web_hash_route("#/charts"),
        ROUTE_CHARTS
    );
    assert_eq!(
        ShowcaseState::normalize_web_hash_route("#/charts?x=1&y=2"),
        ROUTE_CHARTS
    );
    assert_eq!(
        ShowcaseState::normalize_web_hash_route("#/charts#legend"),
        ROUTE_CHARTS
    );
    assert_eq!(
        ShowcaseState::normalize_web_hash_route("#///charts///"),
        ROUTE_CHARTS
    );
    assert_eq!(
        ShowcaseState::normalize_web_hash_route("charts"),
        ROUTE_CHARTS
    );
    assert_eq!(
        ShowcaseState::normalize_web_hash_route("#/settings?tab=perf"),
        ROUTE_SETTINGS
    );
    assert_eq!(
        ShowcaseState::normalize_web_hash_route("#/unknown"),
        ROUTE_OVERVIEW
    );
    assert_eq!(
        ShowcaseState::normalize_web_hash_route("#/unknown/nested?q=1"),
        ROUTE_OVERVIEW
    );
    let hub: DynamicUpdateHub = DynamicUpdateHub::default();
    let mut update: DynamicPageUpdate = DynamicPageUpdate::new(
        ROUTE_PROMO_LIVE.to_string(),
        "Promo Live".to_string(),
        1,
        DynamicNodeSpec::text("live".to_string()),
    );
    let _: &mut DynamicPageUpdate = update.sign();
    let _: u64 = hub.apply_page(update).unwrap();
    assert_eq!(
        ShowcaseState::resolve_web_hash_route("#/promo-live?utm=nav", Some(&hub)),
        ROUTE_PROMO_LIVE
    );
    assert_eq!(
        ShowcaseState::resolve_web_hash_route("#/still-unknown", Some(&hub)),
        ROUTE_OVERVIEW
    );
    ReactiveRuntime::reset();
}

fn push_showcase_route_entry(
    state: &ShowcaseState,
    history_stack: &mut Vec<String>,
    history_idx: &mut usize,
    target: &str,
    app_ref: &mut App,
) -> u64 {
    let _: bool = state.get_route().set_if_changed(target.to_string());
    history_stack.truncate(*history_idx + 1);
    history_stack.push(format!("#{target}"));
    *history_idx = history_stack.len() - 1;
    app_ref.step_frame().unwrap().get_frame_hash()
}

#[test]
fn showcase_history_back_forward_updates_ui_and_clears_overlays_and_fullscreen() {
    ReactiveRuntime::reset();
    let (mut app, state): (App, ShowcaseState) =
        create_showcase_app(true, RenderMode::Software).unwrap();
    let frame_home: FrameStats = app.step_frame().unwrap();
    assert_ne!(frame_home.get_frame_hash(), 0);
    assert_eq!(state.get_route().get_untracked(), ROUTE_OVERVIEW);
    let mut history_stack: Vec<String> = vec![String::new()];
    let mut history_idx: usize = 0;
    let hash_charts: u64 = push_showcase_route_entry(
        &state,
        &mut history_stack,
        &mut history_idx,
        ROUTE_CHARTS,
        &mut app,
    );
    let hash_themes: u64 = push_showcase_route_entry(
        &state,
        &mut history_stack,
        &mut history_idx,
        ROUTE_THEMES,
        &mut app,
    );
    let hash_overlays: u64 = push_showcase_route_entry(
        &state,
        &mut history_stack,
        &mut history_idx,
        ROUTE_OVERLAYS,
        &mut app,
    );
    assert_ne!(hash_charts, hash_themes);
    assert_ne!(hash_themes, hash_overlays);
    assert_eq!(history_stack.len(), 4);
    let _: bool = state.get_cmd_palette_open().set_if_changed(true);
    let _: bool = state.get_modal_open().set_if_changed(true);
    EuvFullscreenContext::enter();
    app.set_immersive_fullscreen(true);
    assert!(EuvFullscreenContext::is_active());
    assert!(app.is_immersive_fullscreen());
    history_idx -= 1;
    let back_1: String =
        ShowcaseState::apply_history_route(&mut app, &state, &history_stack[history_idx]);
    assert_eq!(back_1, ROUTE_THEMES);
    assert_eq!(state.get_route().get_untracked(), ROUTE_THEMES);
    assert!(!state.get_cmd_palette_open().get_untracked());
    assert!(!EuvFullscreenContext::is_active());
    assert!(!app.is_immersive_fullscreen());
    assert_eq!(history_stack.len(), 4);
    let frame_back_themes: FrameStats = app.step_frame().unwrap();
    assert_ne!(frame_back_themes.get_frame_hash(), 0);
    assert_ne!(frame_back_themes.get_frame_hash(), hash_overlays);
    history_idx -= 1;
    let back_2: String =
        ShowcaseState::apply_history_route(&mut app, &state, &history_stack[history_idx]);
    assert_eq!(back_2, ROUTE_CHARTS);
    assert_eq!(state.get_route().get_untracked(), ROUTE_CHARTS);
    let frame_back_charts: FrameStats = app.step_frame().unwrap();
    assert_ne!(
        frame_back_charts.get_frame_hash(),
        frame_back_themes.get_frame_hash()
    );
    history_idx -= 1;
    let back_3: String =
        ShowcaseState::apply_history_route(&mut app, &state, &history_stack[history_idx]);
    assert_eq!(back_3, ROUTE_OVERVIEW);
    assert_eq!(state.get_route().get_untracked(), ROUTE_OVERVIEW);
    let frame_back_home: FrameStats = app.step_frame().unwrap();
    assert_ne!(
        frame_back_home.get_frame_hash(),
        frame_back_charts.get_frame_hash()
    );
    history_idx += 1;
    let fwd_1: String =
        ShowcaseState::apply_history_route(&mut app, &state, &history_stack[history_idx]);
    assert_eq!(fwd_1, ROUTE_CHARTS);
    let frame_fwd_charts: FrameStats = app.step_frame().unwrap();
    assert_ne!(
        frame_fwd_charts.get_frame_hash(),
        frame_back_home.get_frame_hash()
    );
    history_idx += 1;
    let fwd_2: String =
        ShowcaseState::apply_history_route(&mut app, &state, &history_stack[history_idx]);
    assert_eq!(fwd_2, ROUTE_THEMES);
    let frame_fwd_themes: FrameStats = app.step_frame().unwrap();
    assert_ne!(
        frame_fwd_themes.get_frame_hash(),
        frame_fwd_charts.get_frame_hash()
    );
    ReactiveRuntime::reset();
}

#[test]
fn web_keyboard_modifier_text_input_gating_respects_ctrl_meta_and_ime() {
    let none: Modifiers = Modifiers::default();
    let shift: Modifiers = Modifiers::new(true, false, false, false);
    let ctrl: Modifiers = Modifiers::new(false, true, false, false);
    let meta: Modifiers = Modifiers::new(false, false, false, true);
    assert!(ShowcaseState::web_should_dispatch_text_input(
        false, none, "a"
    ));
    assert!(ShowcaseState::web_should_dispatch_text_input(
        false, shift, "A"
    ));
    assert!(!ShowcaseState::web_should_dispatch_text_input(
        false, ctrl, "c"
    ));
    assert!(!ShowcaseState::web_should_dispatch_text_input(
        false, meta, "k"
    ));
    assert!(!ShowcaseState::web_should_dispatch_text_input(
        false, ctrl, "a"
    ));
    assert!(!ShowcaseState::web_should_dispatch_text_input(
        false, meta, "v"
    ));
    assert!(!ShowcaseState::web_should_dispatch_text_input(
        true, none, "a"
    ));
    assert!(!ShowcaseState::web_should_dispatch_text_input(
        false, none, "Enter"
    ));
    assert!(ShowcaseState::web_is_ime_composition_key(true, "n", 78));
    assert!(ShowcaseState::web_is_ime_composition_key(
        false, "Process", 229
    ));
    assert!(ShowcaseState::web_is_ime_composition_key(false, "a", 229));
    assert!(!ShowcaseState::web_is_ime_composition_key(false, "a", 65));
    assert!(!ShowcaseState::web_is_ime_composition_key(
        false,
        "ArrowLeft",
        37
    ));
}

#[test]
fn external_fullscreen_exit_dismisses_component_portal_and_restores_inline_layout() {
    ReactiveRuntime::reset();
    EuvOverlayStack::clear();
    EuvFullscreenContext::reset();
    let mut config_spec: AppConfig = AppConfig::default();
    let mut win: WindowConfig = WindowConfig::default();
    win.set_size(1280, 800).set_render(RenderConfig::software());
    config_spec.set_window(win);
    let _: &mut AppConfig = config_spec.set_mode(AppMode::Headless);
    let mut app: App = App::new(config_spec).unwrap();
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Light);
    let fs_open: Signal<bool> = Signal::new(false);
    let mut inline_node: NodeId = NodeId::default();
    let mut portal_node: NodeId = NodeId::default();
    let _: NodeId = app.mount(|| {
        let ctx: Context = Context::current();
        EuvFullscreenContext::bind(&ctx);
        let column_style: Style = style! {
            Width::Size(Length::Percent(100.0))
            Height::Size(Length::Percent(100.0))
        };
        let view_style: Style = style! {
            Width::Size(Length::Number(420.0))
            Height::Size(Length::Number(240.0))
            Paint::Background(tokens.get_palette().get_card())
        };
        let portal_style: Style = style! {
            Layout::Position(Position::Fixed)
            Space::Inset(Inset::new(Some(0.0), Some(0.0), Some(0.0), Some(0.0)))
            Width::Size(Length::Percent(100.0))
            Height::Size(Length::Percent(100.0))
            Layout::ZIndex(ZIndex::Layer(Z_INDEX_FULLSCREEN))
            Layout::Display(Display::None)
            Interact::PointerEvents(PointerEvents::None)
            Paint::Background(tokens.get_palette().get_background())
        };
        let root: NodeId = view! {
            column {
                style: column_style
                view {
                    node_ref: inline_node
                    style: view_style
                }
                portal {
                    node_ref: portal_node
                    style: portal_style
                }
            }
        };
        let handle: SceneHandle = ctx.get_scene().clone();
        let prev: Rc<Cell<bool>> = Rc::new(Cell::new(false));
        let acquired: Rc<Cell<bool>> = Rc::new(Cell::new(false));
        let (scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
            let _: Effect =
                EuvOverlayStack::bind_signal(fs_open, "test-fullscreen", Z_INDEX_FULLSCREEN);
            Effect::new(move || {
                let open_now: bool = fs_open.get();
                if open_now != prev.replace(open_now) {
                    if open_now {
                        if !acquired.replace(true) {
                            EuvFullscreenContext::enter();
                        }
                    } else if acquired.replace(false) {
                        EuvFullscreenContext::exit();
                    }
                }
                handle.with_write(
                    |tree: &mut SceneTree| {
                        if let Some(item_count) = tree.get_node_mut(inline_node) {
                            item_count
                                .get_mut_style()
                                .get_mut_layout()
                                .set_display(if open_now {
                                    Display::None
                                } else {
                                    Display::Flex
                                });
                            tree.mark_dirty(inline_node, DIRTY_LAYOUT | DIRTY_PAINT);
                        }
                        if let Some(node_entry) = tree.get_node_mut(portal_node) {
                            let computed_style: &mut Style = node_entry.get_mut_style();
                            computed_style.get_mut_layout().set_display(if open_now {
                                Display::Flex
                            } else {
                                Display::None
                            });
                            computed_style
                                .get_mut_paint()
                                .set_pointer_events(if open_now {
                                    PointerEvents::Auto
                                } else {
                                    PointerEvents::None
                                });
                            tree.mark_dirty(portal_node, DIRTY_LAYOUT | DIRTY_PAINT);
                        }
                    },
                    (),
                );
            })
        });
        ctx.get_scene().with_write(
            |tree: &mut SceneTree| {
                tree.attach_scope(root, scope);
            },
            (),
        );
        root
    });
    let _: FrameStats = app.step_frame().unwrap();
    assert!(!fs_open.get_untracked());
    assert!(!EuvOverlayStack::has_fullscreen());
    assert!(!EuvFullscreenContext::is_active());
    let _: bool = fs_open.set_if_changed(true);
    let _: FrameStats = app.step_frame().unwrap();
    assert!(fs_open.get_untracked());
    assert!(EuvOverlayStack::has_fullscreen());
    assert!(EuvFullscreenContext::is_active());
    assert!(app.is_immersive_fullscreen());
    app.set_immersive_fullscreen(false);
    let _: FrameStats = app.step_frame().unwrap();
    assert!(!fs_open.get_untracked());
    assert!(!EuvOverlayStack::has_fullscreen());
    assert!(!EuvFullscreenContext::is_active());
    assert!(!app.is_immersive_fullscreen());
    let (inline_disp, portal_disp, portal_pe): (Display, Display, PointerEvents) =
        app.get_scene().with_read(
            |tree: &SceneTree| {
                let i_d: Display = tree
                    .get_node(inline_node)
                    .map(|scene_node: &SceneNode| scene_node.style_ref().get_layout().get_display())
                    .unwrap_or(Display::None);
                let p_d: Display = tree
                    .get_node(portal_node)
                    .map(|target_node: &SceneNode| {
                        target_node.style_ref().get_layout().get_display()
                    })
                    .unwrap_or(Display::Flex);
                let p_pe: PointerEvents = tree
                    .get_node(portal_node)
                    .map(|normal_vec: &SceneNode| {
                        normal_vec.style_ref().get_paint().get_pointer_events()
                    })
                    .unwrap_or(PointerEvents::Auto);
                (i_d, p_d, p_pe)
            },
            (Display::None, Display::Flex, PointerEvents::Auto),
        );
    assert_eq!(inline_disp, Display::Flex);
    assert_eq!(portal_disp, Display::None);
    assert_eq!(portal_pe, PointerEvents::None);
    EuvOverlayStack::clear();
    EuvFullscreenContext::reset();
    ReactiveRuntime::reset();
}

#[test]
fn web_shell_and_core_css_suppress_tap_highlight_blue_overlay() {
    let manifest_dir: &Path = Path::new(env!("CARGO_MANIFEST_DIR"));
    let repo_root: &Path = manifest_dir.parent().unwrap();
    let build_web: String =
        fs::read_to_string(repo_root.join("cli/src/builder/web/const.rs")).unwrap();
    assert!(build_web.contains("-webkit-tap-highlight-color:transparent"));
    assert!(build_web.contains("-webkit-touch-callout:none"));
    assert!(build_web.contains("user-select:none"));
    assert!(build_web.contains("canvas:focus,canvas:focus-visible{outline:none;}"));
    let web_const: String =
        fs::read_to_string(repo_root.join("core/src/platform/web/const.rs")).unwrap();
    assert!(web_const.contains("-webkit-tap-highlight-color:transparent"));
    assert!(web_const.contains("-webkit-touch-callout:none"));
    assert!(web_const.contains("euv-web-reset"));
    let web_fn: String = fs::read_to_string(repo_root.join("core/src/platform/web/fn.rs")).unwrap();
    assert!(web_fn.contains("web_ensure_reset_stylesheet"));
    assert!(web_fn.contains("WEB_CURSOR_DEFAULT"));
    assert!(!web_fn.contains("{WEB_CANVAS_STYLE_PREFIX}{WEB_CURSOR_POINTER}"));
}

#[test]
fn command_palette_modal_stays_within_viewport_bounds_without_overflow() {
    ReactiveRuntime::reset();
    EuvOverlayStack::clear();
    EuvFullscreenContext::reset();
    let (mut app, state): (App, ShowcaseState) =
        create_showcase_app_with_viewport(true, RenderMode::Software, 390, 844, 2.0).unwrap();
    let _: FrameStats = app.step_frame().unwrap();
    let _: bool = state.get_cmd_palette_open().set_if_changed(true);
    for _ in 0..8 {
        let _: FrameStats = app.step_game_frame(0.05).unwrap();
    }
    let dialog_bottom: f32 = app.get_scene().with_read(
        |tree: &SceneTree| {
            let mut max_bottom: f32 = 0.0;
            for node in tree.get_nodes().iter() {
                if !node.get_alive() {
                    continue;
                }
                let is_dialog: bool = node
                    .a11y_props_ref()
                    .is_some_and(|alpha_val: &A11yProps| alpha_val.get_role() == A11yRole::Dialog);
                if is_dialog {
                    let rect_bounds: Rect = node.get_layout_box().get_bounds();
                    max_bottom = max_bottom.max(rect_bounds.get_y() + rect_bounds.get_height());
                }
            }
            max_bottom
        },
        0.0,
    );
    assert!(dialog_bottom > 100.0);
    assert!(dialog_bottom <= 844.0);
    EuvOverlayStack::clear();
    EuvFullscreenContext::reset();
    ReactiveRuntime::reset();
}

fn search_edge_colors(frame: &Framebuffer, scale: f32, rect: Rect, offset: f32) -> [Color; 4] {
    let mid_x: f32 = rect.get_x() + rect.get_width() * 0.5;
    let mid_y: f32 = rect.get_y() + rect.get_height() * 0.5;
    [
        (mid_x, rect.get_y() - offset),
        (mid_x, rect.bottom() + offset),
        (rect.get_x() - offset, mid_y),
        (rect.right() + offset, mid_y),
    ]
    .map(|(x, y): (f32, f32)| {
        frame
            .get_pixel((x * scale).floor() as u32, (y * scale).floor() as u32)
            .unwrap()
    })
}

fn assert_command_search_paint(app: &App, tokens: ThemeTokens, focused: bool) {
    let card: Color = tokens.get_palette().get_card();
    let ring: f32 = tokens.get_geometry().get_ring_width();
    let rect: Rect = app.get_scene().with_read(
        |tree: &SceneTree| {
            let (idx, field): (usize, &SceneNode) = tree
                .get_nodes()
                .iter()
                .enumerate()
                .find(|(_, node): &(usize, &SceneNode)| {
                    node.get_alive()
                        && node.a11y_props_ref().is_some_and(|props: &A11yProps| {
                            props.get_role() == A11yRole::TextInput
                                && props.get_label() == "Type a route or action..."
                        })
                })
                .expect("command search input");
            let id: NodeId = NodeId::new(idx as u32, field.get_generation());
            assert!(tree.is_node_visible(id));
            assert_eq!(field.get_interaction().get_focused(), focused);
            let paint: PaintStyle = field.style_ref().get_paint();
            assert_eq!(paint.background_color(), Some(card));
            assert_eq!(paint.focus_ring_border().unwrap().get_width(), ring);
            assert_eq!(
                field.style_ref().get_layout().get_overflow(),
                Overflow::Hidden
            );
            let command: NodeId = field.parent_id().unwrap();
            let list: NodeId = tree
                .children_iter(command)
                .find(|child: &NodeId| {
                    matches!(
                        tree.get_node(*child).unwrap().get_kind(),
                        NodeKind::ScrollView
                    )
                })
                .expect("command list");
            for nid in [command, list] {
                assert_eq!(
                    tree.get_node(nid)
                        .unwrap()
                        .style_ref()
                        .get_paint()
                        .background_color(),
                    None
                );
            }
            let modal: &SceneNode = tree
                .get_node(tree.get_node(command).unwrap().parent_id().unwrap())
                .unwrap();
            assert_eq!(modal.a11y_props_ref().unwrap().get_role(), A11yRole::Dialog);
            assert_eq!(
                modal.style_ref().get_layout().get_padding(),
                Edges::all(SPACE_XL)
            );
            assert_eq!(modal.style_ref().get_paint().background_color(), Some(card));
            tree.node_screen_bounds(id).unwrap()
        },
        Rect::default(),
    );
    let frame: &Framebuffer = app.get_renderer().framebuffer().unwrap();
    let scale: f32 = app.get_window_state().get_scale_factor();
    assert_eq!(
        search_edge_colors(frame, scale, rect, ring + 2.0),
        [card; 4],
        "unexpected search surround"
    );
    let edges: [Color; 4] = search_edge_colors(frame, scale, rect, ring * 0.5);
    if focused {
        assert!(
            edges.iter().all(|color: &Color| *color != card),
            "clipped focus ring: {edges:?}"
        );
        assert_eq!(edges, [edges[0]; 4], "inconsistent focus ring");
    } else {
        assert_eq!(edges, [card; 4], "unexpected idle fill");
    }
}

#[test]
fn command_palette_search_surround_matches_modal_in_light_and_dark() {
    for (width, height, scale) in [(1280, 800, 1.0), (390, 844, 2.0)] {
        ReactiveRuntime::reset();
        EuvOverlayStack::clear();
        EuvFullscreenContext::reset();
        let (mut app, state): (App, ShowcaseState) =
            create_showcase_app_with_viewport(true, RenderMode::Software, width, height, scale)
                .unwrap();
        let _: FrameStats = app.step_frame().unwrap();
        let _: bool = state.get_cmd_palette_open().set_if_changed(true);
        for _ in 0..8 {
            let _: FrameStats = app.step_game_frame(0.05).unwrap();
        }
        assert_command_search_paint(&app, state.get_theme().current_tokens(), false);
        let center: Point = find_a11y_center(&app, "Type a route or action...");
        let _: FrameStats = click_at(&mut app, center);
        assert_command_search_paint(&app, state.get_theme().current_tokens(), true);
        let wid: WindowId = app.get_window_state().get_id();
        app.dispatch_window_event(WindowEvent::TextInput(wid, "a".to_string()));
        for mode in [ThemeMode::Dark, ThemeMode::Light] {
            if state.get_theme().get_mode().get_untracked() != mode {
                state.toggle_theme_mode();
            }
            state.next_scheme();
            for _ in 0..8 {
                let _: FrameStats = app.step_game_frame(0.05).unwrap();
            }
            assert_eq!(state.get_cmd_palette_query().get_untracked(), "a");
            assert_command_search_paint(&app, state.get_theme().current_tokens(), true);
        }
        for open in [false, true] {
            let _: bool = state.get_cmd_palette_open().set_if_changed(open);
            for _ in 0..8 {
                let _: FrameStats = app.step_game_frame(0.05).unwrap();
            }
        }
        let center: Point = find_a11y_center(&app, "Type a route or action...");
        let _: FrameStats = click_at(&mut app, center);
        assert_command_search_paint(&app, state.get_theme().current_tokens(), true);
        EuvOverlayStack::clear();
        EuvFullscreenContext::reset();
    }
    ReactiveRuntime::reset();
}

#[test]
fn viewport_resize_flushes_effects_and_signals_redraw_immediately_without_input() {
    ReactiveRuntime::reset();
    EuvOverlayStack::clear();
    EuvFullscreenContext::reset();
    let (mut app, _state): (App, ShowcaseState) =
        create_showcase_app_with_viewport(true, RenderMode::Software, 1440, 900, 2.0).unwrap();
    let f_desk: FrameStats = app.step_frame().unwrap();
    let _: bool = Context::take_frame_needed();
    app.set_exact_physical_viewport(780, 1688, 2.0);
    assert!(Context::is_frame_needed());
    assert_eq!(
        app.get_context().get_breakpoint().get_untracked(),
        Breakpoint::Compact
    );
    let f_mob: FrameStats = app.step_frame().unwrap();
    assert_ne!(f_desk.get_frame_hash(), f_mob.get_frame_hash());
    let _: bool = Context::take_frame_needed();
    app.set_exact_physical_viewport(2880, 1800, 2.0);
    assert!(Context::is_frame_needed());
    assert_eq!(
        app.get_context().get_breakpoint().get_untracked(),
        Breakpoint::Expanded
    );
    let f_desk_back: FrameStats = app.step_frame().unwrap();
    assert_ne!(f_mob.get_frame_hash(), f_desk_back.get_frame_hash());
    EuvOverlayStack::clear();
    EuvFullscreenContext::reset();
    ReactiveRuntime::reset();
}

#[test]
fn showcase_navbar_transitions_to_idle_when_static_and_stays_idle_after_benign_events() {
    ReactiveRuntime::reset();
    EuvOverlayStack::clear();
    EuvFullscreenContext::reset();
    let (mut app, state): (App, ShowcaseState) =
        create_showcase_app_with_viewport(true, RenderMode::Software, 1280, 800, 2.0).unwrap();
    let wid: WindowId = app.get_window_state().get_id();
    let mobile_safe_area: SafeAreaInsets = SafeAreaInsets::new(42.0, 0.0, 24.0, 0.0);
    app.update_display_refresh_rate_hz(120.0);
    app.dispatch_window_event(WindowEvent::SafeAreaChanged(wid, mobile_safe_area));
    for route in [
        ROUTE_OVERVIEW,
        ROUTE_SETTINGS,
        ROUTE_FORMS,
        ROUTE_AI_STUDIO,
        ROUTE_CHARTS,
        ROUTE_RENDER,
        ROUTE_WINDOW,
        ROUTE_SYSTEM,
    ] {
        let _: bool = state.get_route().set_if_changed(route.to_string());
        for _ in 0..24usize {
            let _: FrameStats = app.step_game_frame(0.05).unwrap();
            ReactiveRuntime::flush_effects();
            if !app.has_dirty_scene() && !app.has_active_animations() {
                break;
            }
        }
        let _: bool = Context::take_frame_needed();
        let active_theme: ThemeMode = app.get_window_state().get_system_theme();
        let active_scale: f32 = app.get_window_state().get_scale_factor();
        app.dispatch_window_event(WindowEvent::SafeAreaChanged(wid, mobile_safe_area));
        app.dispatch_window_event(WindowEvent::ThemeChanged(wid, active_theme));
        app.dispatch_window_event(WindowEvent::Resized(wid, 1280, 800, active_scale));
        app.update_display_refresh_rate_hz(120.0);
        assert!(
            !app.has_active_animations()
                && !app.has_active_scroll_motion()
                && !app.has_dirty_scene()
                && !app.get_idle_badge_paint_pending()
                && !app.get_scene().has_active_transitions(),
            "route={route} anim={} scroll={} dirty={} idle={} idle_badge_pending={} transitions={}",
            app.has_active_animations(),
            app.has_active_scroll_motion(),
            app.has_dirty_scene(),
            app.is_idle(),
            app.get_idle_badge_paint_pending(),
            app.get_scene().has_active_transitions()
        );
        assert!(!app.is_idle());
        let mut entered_idle: bool = false;
        for _ in 0..8usize {
            let _: bool = Context::take_frame_needed();
            if app.transition_to_idle_if_settled() {
                entered_idle = true;
                break;
            }
        }
        assert!(entered_idle);
        app.dispatch_window_event(WindowEvent::System(SystemEvent::DeviceMotion(
            DeviceMotionSample::default(),
        )));
        app.dispatch_window_event(WindowEvent::Focused(wid, true));
        app.dispatch_window_event(WindowEvent::SafeAreaChanged(wid, mobile_safe_area));
        app.dispatch_window_event(WindowEvent::ThemeChanged(wid, active_theme));
        app.dispatch_window_event(WindowEvent::Resized(wid, 1280, 800, active_scale));
        let _: FrameStats = app.step_frame().unwrap();
        let _: bool = Context::take_frame_needed();
        assert!(app.is_idle());
        assert!(app.get_context().get_is_idle().get_untracked());
        assert_eq!(app.get_context().get_live_fps().get_untracked(), 0.0);
        assert_eq!(app.get_context().get_present_fps().get_untracked(), 0.0);
        app.dispatch_window_event(WindowEvent::SafeAreaChanged(wid, mobile_safe_area));
        app.dispatch_window_event(WindowEvent::ThemeChanged(wid, active_theme));
        app.dispatch_window_event(WindowEvent::Resized(wid, 1280, 800, active_scale));
        app.update_display_refresh_rate_hz(120.0);
        if route != ROUTE_WINDOW {
            app.update_display_refresh_rate_hz(60.0);
            app.update_display_refresh_rate_hz(120.0);
        }
        assert!(
            app.is_idle()
                && !app.has_active_animations()
                && !app.has_active_scroll_motion()
                && !app.has_dirty_scene()
                && !app.get_idle_badge_paint_pending(),
            "route={route} woke up after idle: idle={} anim={} scroll={} dirty={} pending={}",
            app.is_idle(),
            app.has_active_animations(),
            app.has_active_scroll_motion(),
            app.has_dirty_scene(),
            app.get_idle_badge_paint_pending()
        );
        let idle_labels: Vec<String> = app.get_scene().with_read(
            |tree: &SceneTree| {
                let mut labels: Vec<String> = Vec::new();
                let mut stack: Vec<NodeId> = vec![tree.get_root()];
                while let Some(nid) = stack.pop() {
                    if let Some(node) = tree.get_node(nid) {
                        if !node.get_alive() {
                            continue;
                        }
                        let is_fps_pill: bool = node
                            .a11y_props_ref()
                            .is_some_and(|props: &A11yProps| props.get_label() == "Live FPS");
                        if is_fps_pill {
                            for child_id in tree.children_vec(nid).into_iter() {
                                if let Some(child_node) = tree.get_node(child_id)
                                    && let NodeKind::Text(content) = child_node.get_kind()
                                {
                                    labels.push(content.clone());
                                }
                            }
                        }
                        for child_id in tree.children_vec(nid).into_iter() {
                            stack.push(child_id);
                        }
                    }
                }
                labels
            },
            Vec::new(),
        );
        assert!(!idle_labels.is_empty());
        assert!(
            idle_labels
                .iter()
                .all(|label: &String| label.starts_with("Idle")),
            "route {route} navbar FPS badge must display Idle when static, got {idle_labels:?}"
        );
    }
    EuvOverlayStack::clear();
    EuvFullscreenContext::reset();
    ReactiveRuntime::reset();
}

#[test]
fn web_dom_key_mapping_never_aliases_modifiers_or_named_keys_to_printable_chars() {
    assert_eq!(
        ShowcaseState::map_web_dom_key("Shift", "ShiftLeft"),
        KeyCode::Unknown
    );
    assert_eq!(
        ShowcaseState::map_web_dom_key("Shift", "ShiftRight"),
        KeyCode::Unknown
    );
    assert_eq!(
        ShowcaseState::map_web_dom_key("Control", "ControlLeft"),
        KeyCode::Unknown
    );
    assert_eq!(
        ShowcaseState::map_web_dom_key("Control", "ControlRight"),
        KeyCode::Unknown
    );
    assert_eq!(
        ShowcaseState::map_web_dom_key("Alt", "AltLeft"),
        KeyCode::Unknown
    );
    assert_eq!(
        ShowcaseState::map_web_dom_key("Alt", "AltRight"),
        KeyCode::Unknown
    );
    assert_eq!(
        ShowcaseState::map_web_dom_key("Meta", "MetaLeft"),
        KeyCode::Unknown
    );
    assert_eq!(
        ShowcaseState::map_web_dom_key("Meta", "MetaRight"),
        KeyCode::Unknown
    );
    assert_eq!(
        ShowcaseState::map_web_dom_key("CapsLock", "CapsLock"),
        KeyCode::Unknown
    );
    assert_eq!(
        ShowcaseState::map_web_dom_key("F12", "F12"),
        KeyCode::Unknown
    );
    assert_eq!(
        ShowcaseState::map_web_dom_key("Unidentified", ""),
        KeyCode::Unknown
    );
    assert_eq!(ShowcaseState::map_web_dom_key("Dead", ""), KeyCode::Unknown);
    assert_eq!(
        ShowcaseState::map_web_dom_key("s", "KeyS"),
        KeyCode::Character('s')
    );
    assert_eq!(
        ShowcaseState::map_web_dom_key("S", "KeyS"),
        KeyCode::Character('s')
    );
    assert_eq!(
        ShowcaseState::map_web_dom_key("w", "KeyW"),
        KeyCode::Character('w')
    );
    assert_eq!(ShowcaseState::map_web_dom_key(" ", "Space"), KeyCode::Space);
    assert_eq!(
        ShowcaseState::map_web_dom_key("Escape", "Escape"),
        KeyCode::Escape
    );
    assert_eq!(
        ShowcaseState::map_web_dom_key("1", "Digit1"),
        KeyCode::Character('1')
    );
}

#[test]
fn web_deferred_event_queue_preserves_fifo_order_and_bounds_overflow() {
    let mut queue: WebDeferredEventQueue = WebDeferredEventQueue::default();
    assert!(queue.is_empty());
    assert_eq!(queue.len(), 0);
    assert_eq!(queue.dropped_overflow_count(), 0);
    queue.push(WebDeferredEvent::PointerDown(PointerEvent::mouse(
        12.0, 24.0,
    )));
    queue.push(WebDeferredEvent::KeyDown {
        key: "Enter".to_string(),
        code: "Enter".to_string(),
        mods: Modifiers::default(),
        repeat: false,
        ime_active: false,
    });
    queue.push(WebDeferredEvent::TextInput("hello".to_string()));
    queue.push(WebDeferredEvent::ThemeChanged(ThemeMode::Dark));
    queue.push(WebDeferredEvent::FullscreenExited);
    queue.push(WebDeferredEvent::FontsReady);
    assert_eq!(queue.len(), 6);
    let mut drained: Vec<WebDeferredEvent> = Vec::new();
    let drained_count: usize = queue.drain_into(&mut drained);
    assert_eq!(drained_count, 6);
    assert!(queue.is_empty());
    assert_eq!(drained.len(), 6);
    assert!(matches!(drained[0], WebDeferredEvent::PointerDown(_)));
    assert!(matches!(
        drained[1],
        WebDeferredEvent::KeyDown { ref code, .. } if code == "Enter"
    ));
    assert!(matches!(drained[2], WebDeferredEvent::TextInput(ref s) if s == "hello"));
    assert!(matches!(
        drained[3],
        WebDeferredEvent::ThemeChanged(ThemeMode::Dark)
    ));
    assert!(matches!(drained[4], WebDeferredEvent::FullscreenExited));
    assert!(matches!(drained[5], WebDeferredEvent::FontsReady));
    let total_push: usize = WEB_DEFERRED_EVENT_CAP + 15;
    for idx in 0..total_push {
        queue.push(WebDeferredEvent::PointerCancel(idx as u64));
    }
    assert_eq!(queue.len(), WEB_DEFERRED_EVENT_CAP);
    assert_eq!(queue.dropped_overflow_count(), 15);
    drained.clear();
    let _: usize = queue.drain_into(&mut drained);
    assert_eq!(drained.len(), WEB_DEFERRED_EVENT_CAP);
    assert!(matches!(
        drained.first(),
        Some(WebDeferredEvent::PointerCancel(15))
    ));
    assert!(matches!(
        drained.last(),
        Some(WebDeferredEvent::PointerCancel(pointer_id)) if *pointer_id == (total_push - 1) as u64
    ));
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn web_platform_and_app_contain_zero_eval_function_constructors() {
    let manifest_dir: PathBuf = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let web_app_fn: String = fs::read_to_string(manifest_dir.join("src/app/fn.rs")).unwrap();
    assert!(!web_app_fn.contains("Function::new_with_args"));
    assert!(!web_app_fn.contains("Function::new_no_args"));
    let core_web_fn: String =
        fs::read_to_string(manifest_dir.join("../core/src/platform/web/fn.rs")).unwrap();
    assert!(!core_web_fn.contains("Function::new_with_args"));
    assert!(!core_web_fn.contains("Function::new_no_args"));
}

#[test]
fn mobile_web_showcase_top_bar_sits_flush_across_landscape_and_preserves_cutouts() {
    ReactiveRuntime::reset();
    ThemeTokens::set_reduced_motion(true);
    EuvOverlayStack::clear();
    EuvFullscreenContext::reset();
    let land_safe: SafeAreaInsets = SafeAreaInsets::new(0.0, 59.0, 21.0, 59.0);
    let (mut app, _): (App, ShowcaseState) = ShowcaseState::create_app_for_platform_with_viewport(
        PlatformKind::Web,
        RenderMode::Software,
        844,
        390,
        3.0,
        land_safe,
    )
    .expect("showcase mobile web landscape app");
    let wid: WindowId = app.get_window_state().get_id();
    let _: FrameStats = app.step_frame().unwrap();
    let _: FrameStats = app.step_frame().unwrap();
    let inspect_top_bar: fn(&App) -> Option<(Rect, Edges)> =
        |app_ref: &App| -> Option<(Rect, Edges)> {
            app_ref.get_scene().with_read(
                |tree: &SceneTree| {
                    for (idx, node) in tree.get_nodes().iter().enumerate() {
                        if !node.get_alive() {
                            continue;
                        }
                        let nid: NodeId = NodeId::new(idx as u32, node.get_generation());
                        let lay: LayoutStyle = node.style_ref().get_layout();
                        if lay.get_z_index() == Z_INDEX_CHROME
                            && lay.get_display() == Display::Flex
                            && tree.is_node_visible(nid)
                            && let Some(top_bar_id) = tree.children_iter(nid).next()
                            && let Some(top_bar_node) = tree.get_node(top_bar_id)
                            && let Some(top_bar_rect) = tree.node_screen_bounds(top_bar_id)
                            && top_bar_rect.get_width() >= 300.0
                            && top_bar_rect.get_height() >= 36.0
                            && top_bar_rect.get_height() <= 160.0
                        {
                            return Some((
                                top_bar_rect,
                                top_bar_node.style_ref().get_layout().get_padding(),
                            ));
                        }
                    }
                    None
                },
                None,
            )
        };
    let (bar_rect, bar_pad): (Rect, Edges) =
        inspect_top_bar(&app).expect("showcase mobile web top bar must be visible");
    assert!(
        bar_rect.get_y().abs() < 0.01 && bar_pad.get_top().abs() < 0.01,
        "showcase mobile web landscape top bar must sit flush at Canvas y=0 with 0 top padding, got rect={bar_rect:?} pad={bar_pad:?}"
    );
    assert!(
        (bar_rect.get_height() - MOBILE_HEADER_HEIGHT).abs() < 0.01,
        "showcase mobile web top bar must keep MOBILE_HEADER_HEIGHT (44dp), got {}",
        bar_rect.get_height()
    );
    assert!(
        bar_pad.get_left() >= 59.0 && bar_pad.get_right() >= 59.0,
        "showcase mobile web top bar must preserve side safe-area insets, got {bar_pad:?}"
    );
    let notch_safe: SafeAreaInsets = SafeAreaInsets::new(59.0, 0.0, 34.0, 0.0);
    app.dispatch_window_event(WindowEvent::Resized(wid, 390, 844, 3.0));
    app.dispatch_window_event(WindowEvent::SafeAreaChanged(wid, notch_safe));
    let _: FrameStats = app.step_frame().unwrap();
    let _: FrameStats = app.step_frame().unwrap();
    let (_, notch_pad): (Rect, Edges) =
        inspect_top_bar(&app).expect("showcase notched web top bar must be visible");
    assert!(
        notch_pad.get_top() >= 59.0,
        "showcase real top safe area must still keep controls below obstruction, got {notch_pad:?}"
    );
    EuvOverlayStack::clear();
    EuvFullscreenContext::reset();
    ReactiveRuntime::reset();
}

#[test]
fn web_showcase_routes_have_zero_vertical_layout_oscillation_across_scroll_and_hover() {
    for (vp_w, vp_h, label) in [
        (390u32, 844u32, "mobile_web"),
        (1280u32, 800u32, "desktop_web"),
    ] {
        ReactiveRuntime::reset();
        ThemeTokens::set_reduced_motion(false);
        EuvOverlayStack::clear();
        EuvFullscreenContext::reset();
        let (mut app, state): (App, ShowcaseState) =
            ShowcaseState::create_app_for_platform_with_viewport(
                PlatformKind::Web,
                RenderMode::Software,
                vp_w,
                vp_h,
                2.0,
                SafeAreaInsets::default(),
            )
            .expect("web showcase oscillation probe app");
        let wid: WindowId = app.get_window_state().get_id();
        let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
        let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
        for spec in SHOWCASE_ROUTES.iter() {
            let route: &str = spec.get_path();
            if matches!(
                route,
                "/game" | "/game3d" | "/water" | "/blender-studio" | "/stress"
            ) {
                continue;
            }
            let _: bool = state.get_route().set_if_changed(route.to_string());
            for _ in 0..4 {
                let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
            }
            let cx: f32 = (vp_w as f32) * 0.5;
            let cy: f32 = (vp_h as f32) * 0.5;
            app.dispatch_window_event(WindowEvent::PointerMove(wid, PointerEvent::mouse(cx, cy)));
            for step_idx in 0..16 {
                app.dispatch_window_event(WindowEvent::Scroll(wid, Point::new(0.0, 90.0)));
                let mut scroll_trace: Vec<Vec<(NodeId, f32)>> = Vec::with_capacity(6);
                let mut node_y_trace: Vec<Vec<(NodeId, f32)>> = Vec::with_capacity(6);
                for _ in 0..6 {
                    let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
                    let scrolls: Vec<(NodeId, f32)> = app.get_scene().with_read(
                        |tree: &SceneTree| {
                            tree.scroll_nodes()
                                .iter()
                                .filter_map(|&sid: &NodeId| {
                                    if !tree.is_node_visible(sid) {
                                        return None;
                                    }
                                    tree.get_node(sid).map(|sn: &SceneNode| {
                                        let sy: f32 = sn
                                            .virtual_scroll_metrics()
                                            .map(|(v_off, _): (f32, f32)| v_off)
                                            .unwrap_or_else(|| {
                                                sn.get_layout_box().get_scroll_offset().get_y()
                                            });
                                        (sid, sy)
                                    })
                                })
                                .collect()
                        },
                        Vec::new(),
                    );
                    let ys: Vec<(NodeId, f32)> = app.get_scene().with_read(
                        |tree: &SceneTree| {
                            tree.get_nodes()
                                .iter()
                                .enumerate()
                                .filter_map(|(i, n): (usize, &SceneNode)| {
                                    if !n.get_alive() {
                                        return None;
                                    }
                                    let nid: NodeId = NodeId::new(i as u32, n.get_generation());
                                    if !tree.is_node_visible(nid) {
                                        return None;
                                    }
                                    if let Some(pid) = n.parent_id()
                                        && tree.get_node(pid).is_some_and(|p: &SceneNode| {
                                            p.virtual_scroll_metrics().is_some()
                                        })
                                    {
                                        return None;
                                    }
                                    let r: Rect = tree.node_screen_bounds(nid)?;
                                    if r.get_width() < 20.0 || r.get_height() < 20.0 {
                                        return None;
                                    }
                                    if r.bottom() < 0.0 || r.get_y() > (vp_h as f32) {
                                        return None;
                                    }
                                    Some((nid, r.get_y()))
                                })
                                .take(80)
                                .collect()
                        },
                        Vec::new(),
                    );
                    scroll_trace.push(scrolls);
                    node_y_trace.push(ys);
                }
                for frame_i in 2..scroll_trace.len() {
                    for &(sid, y2) in scroll_trace[frame_i].iter() {
                        let Some(&(_, y1)) =
                            scroll_trace[frame_i - 1].iter().find(|&&(id, _)| id == sid)
                        else {
                            continue;
                        };
                        let Some(&(_, y0)) =
                            scroll_trace[frame_i - 2].iter().find(|&&(id, _)| id == sid)
                        else {
                            continue;
                        };
                        let d1: f32 = y1 - y0;
                        let d2: f32 = y2 - y1;
                        assert!(
                            !(d1.abs() > 0.5 && d2.abs() > 0.5 && d1 * d2 < 0.0),
                            "scroll_y oscillated on {label} route={route} step={step_idx} node={sid:?}: y0={y0:.2} y1={y1:.2} y2={y2:.2}"
                        );
                    }
                    for &(nid, y2) in node_y_trace[frame_i].iter() {
                        let Some(&(_, y1)) =
                            node_y_trace[frame_i - 1].iter().find(|&&(id, _)| id == nid)
                        else {
                            continue;
                        };
                        let Some(&(_, y0)) =
                            node_y_trace[frame_i - 2].iter().find(|&&(id, _)| id == nid)
                        else {
                            continue;
                        };
                        let d1: f32 = y1 - y0;
                        let d2: f32 = y2 - y1;
                        assert!(
                            !(d1.abs() > 1.0 && d2.abs() > 1.0 && d1 * d2 < 0.0),
                            "layout y oscillated on {label} route={route} step={step_idx} node={nid:?}: y0={y0:.2} y1={y1:.2} y2={y2:.2}"
                        );
                    }
                }
            }
        }
        EuvOverlayStack::clear();
        EuvFullscreenContext::reset();
        ReactiveRuntime::reset();
    }
}

#[test]
fn web_settings_adaptive_card_does_not_oscillate_across_skipped_frames() {
    ReactiveRuntime::reset();
    ThemeTokens::set_reduced_motion(true);
    EuvOverlayStack::clear();
    EuvFullscreenContext::reset();
    let mut direct_stats: FrameStats = FrameStats::default();
    let _: &mut FrameStats = direct_stats
        .set_active_mode(RenderMode::Hardware)
        .set_gpu_direct_draw(true);
    direct_stats.record_present_outcome(PresentOutcome::Presented);
    assert_eq!(
        ShowcaseState::resolve_web_live_presentation_path(&direct_stats, false),
        Some(ShowcaseWebPresentationPath::GpuDirect)
    );
    let mut skipped_stats: FrameStats = direct_stats;
    let _: &mut FrameStats = skipped_stats.set_gpu_direct_draw(false);
    skipped_stats.record_present_outcome(PresentOutcome::SkippedNoDamage);
    assert_eq!(
        ShowcaseState::resolve_web_live_presentation_path(&skipped_stats, true),
        None
    );
    assert_eq!(
        ShowcaseState::resolve_web_live_presentation_path(&skipped_stats, false),
        None
    );

    let (mut app, state): (App, ShowcaseState) =
        ShowcaseState::create_app_for_platform_with_viewport(
            PlatformKind::Web,
            RenderMode::Software,
            390,
            844,
            2.0,
            SafeAreaInsets::default(),
        )
        .expect("settings web stability app");
    let _: bool = state.get_route().set_if_changed(ROUTE_SETTINGS.to_string());
    for _ in 0..40 {
        let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
        if app.is_idle() {
            break;
        }
    }
    let mut coord: ShowcaseWebDualCanvasCoordinator =
        ShowcaseWebDualCanvasCoordinator::with_initial_path(
            ShowcaseWebPresentationPath::GpuDirect,
            390,
            844,
        );
    coord.set_cpu_mirror_active(false);
    state.sync_adaptive_from_web_coordinator(&mut app, &coord);
    for _ in 0..10 {
        let _: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
        if app.is_idle() {
            break;
        }
    }
    assert!(app.is_idle());
    let initial_backend: String = state.get_adaptive_active_backend().get_untracked();
    let initial_upload: String = state.get_adaptive_upload_strategy().get_untracked();
    assert_eq!(initial_backend, ADAPTIVE_BACKEND_WEBGL2_DIRECT);
    assert_eq!(initial_upload, ADAPTIVE_UPLOAD_DIRECT_GPU);
    for _ in 0..10 {
        let stats: FrameStats = app.step_game_frame(1.0 / 60.0).unwrap();
        if let Some(next_path) =
            ShowcaseState::resolve_web_live_presentation_path(&stats, app.is_idle())
        {
            coord.get_mut_active().set_path(next_path);
            coord.set_cpu_mirror_active(next_path.uses_cpu_mirror());
        }
        state.sync_adaptive_from_web_coordinator(&mut app, &coord);
    }
    assert_eq!(
        state.get_adaptive_active_backend().get_untracked(),
        initial_backend
    );
    assert_eq!(
        state.get_adaptive_upload_strategy().get_untracked(),
        initial_upload
    );
    EuvOverlayStack::clear();
    EuvFullscreenContext::reset();
    ReactiveRuntime::reset();
}
