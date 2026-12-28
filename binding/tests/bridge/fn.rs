use super::*;

#[test]
fn suspense_boundary_mounts_and_switches_pending_revalidating_ready() {
    ReactiveRuntime::reset();
    ReactiveBridge::ensure_installed();
    let res: Resource<i32> = Resource::idle();
    let (gen1, _tok1): (u64, ResourceCancelToken) = res.begin_load();
    let boundary: SuspenseBoundary = SuspenseBoundary::empty();
    boundary.track_resource(&res);
    let scene: SceneHandle = SceneHandle::new_tree();
    let mut ctx: Context = Context::new(scene.clone(), PlatformKind::Headless);
    let host: NodeId = boundary.mount(
        &mut ctx,
        Style::default(),
        |fb_ctx: &mut Context| fb_ctx.text("loading".to_string(), Style::default()),
        move |ok_ctx: &mut Context, revalidating: bool| {
            let label: String = if revalidating {
                "revalidating".to_string()
            } else {
                format!("ready:{}", res.latest().unwrap_or_default())
            };
            ok_ctx.text(label, Style::default())
        },
    );
    fn read_host_text(scene: &SceneHandle, host: NodeId) -> String {
        scene.with_read(
            |tree: &SceneTree| {
                let first: Option<NodeId> = tree.children_iter(host).next();
                first
                    .and_then(|cid: NodeId| tree.get_node(cid))
                    .and_then(|node: &SceneNode| match node.get_kind() {
                        NodeKind::Text(text) => Some(text.clone()),
                        _ => None,
                    })
                    .unwrap_or_default()
            },
            String::new(),
        )
    }
    assert_eq!(read_host_text(&scene, host), "loading");
    let _: bool = res.resolve(gen1, 42);
    ReactiveRuntime::flush_effects();
    assert_eq!(read_host_text(&scene, host), "ready:42");
    let (gen2, _tok2): (u64, ResourceCancelToken) = res.begin_load();
    ReactiveRuntime::flush_effects();
    assert_eq!(read_host_text(&scene, host), "revalidating");
    let _: bool = res.resolve(gen2, 99);
    ReactiveRuntime::flush_effects();
    assert_eq!(read_host_text(&scene, host), "ready:99");
}

#[test]
fn context_and_router_bidirectional_signals_sync_and_recover_across_runtime_reset() {
    ReactiveRuntime::reset();
    ReactiveBridge::ensure_installed();
    let scene: SceneHandle = SceneHandle::new_tree();
    let ctx: Context = Context::new(scene, PlatformKind::Headless);
    let theme_sig: Signal<ThemeMode> = ctx.get_theme_mode();
    let observed_themes: Rc<RefCell<Vec<ThemeMode>>> = Rc::new(RefCell::new(Vec::new()));
    let obs_clone: Rc<RefCell<Vec<ThemeMode>>> = Rc::clone(&observed_themes);
    let ctx_for_eff: Context = ctx.clone();
    let _eff: Effect = Effect::new(move || {
        let mode: ThemeMode = ctx_for_eff.theme_mode();
        if let Ok(mut guard) = obs_clone.try_borrow_mut() {
            guard.push(mode);
        }
    });
    assert_eq!(observed_themes.borrow().as_slice(), &[ThemeMode::Light]);
    let _: bool = ctx.set_theme_mode(ThemeMode::Dark);
    ReactiveRuntime::flush_effects();
    assert_eq!(theme_sig.get_untracked(), ThemeMode::Dark);
    assert_eq!(
        observed_themes.borrow().as_slice(),
        &[ThemeMode::Light, ThemeMode::Dark]
    );
    let _: bool = theme_sig.set(ThemeMode::Light);
    ReactiveRuntime::flush_effects();
    assert_eq!(ctx.theme_mode(), ThemeMode::Light);
    let mut router: Router = Router::at("/home".to_string());
    let route_sig: Signal<String> = router.get_current();
    assert_eq!(route_sig.get_untracked(), "/home");
    router.push("/settings".to_string());
    ReactiveRuntime::flush_effects();
    assert_eq!(route_sig.get_untracked(), "/settings");
    let _: bool = route_sig.set("/profile".to_string());
    ReactiveRuntime::flush_effects();
    assert_eq!(router.path(), "/profile");
    ReactiveRuntime::reset();
    let fresh_theme_sig: Signal<ThemeMode> = ctx.get_theme_mode();
    assert_eq!(fresh_theme_sig.get_untracked(), ThemeMode::Light);
    let _: bool = ctx.set_theme_mode(ThemeMode::Dark);
    ReactiveRuntime::flush_effects();
    assert_eq!(fresh_theme_sig.get_untracked(), ThemeMode::Dark);
    let fresh_route_sig: Signal<String> = router.get_current();
    assert_eq!(fresh_route_sig.get_untracked(), "/profile");
    router.push("/docs".to_string());
    ReactiveRuntime::flush_effects();
    assert_eq!(fresh_route_sig.get_untracked(), "/docs");
}

#[test]
fn reactive_scene_scope_attachment_and_macro_runtime_bindings_work() {
    ReactiveRuntime::reset();
    ReactiveBridge::ensure_installed();
    let mut win: WindowConfig = WindowConfig::default();
    let _: &mut WindowConfig = win.set_size(320, 240).set_render(RenderConfig::software());
    let mut cfg: AppConfig = AppConfig::default();
    let _: &mut AppConfig = cfg.set_window(win);
    let _: &mut AppConfig = cfg.set_mode(AppMode::Headless);
    let mut app: App = App::new(cfg).unwrap();
    let label_sig: Signal<String> = Signal::new("Initial".to_string());
    let disposed: Rc<Cell<bool>> = Rc::new(Cell::new(false));
    let disp_clone: Rc<Cell<bool>> = Rc::clone(&disposed);
    let text_holder: Rc<Cell<NodeId>> = Rc::new(Cell::new(NodeId::default()));
    let holder_clone: Rc<Cell<NodeId>> = Rc::clone(&text_holder);
    let root_id: NodeId = app.mount(move || {
        ReactiveRuntime::on_cleanup(move || {
            disp_clone.set(true);
        });
        let node: NodeId =
            ReactiveBinding::mount_reactive_text(Style::default(), move || label_sig.get());
        holder_clone.set(node);
        let static_node: NodeId =
            ReactiveTextContent::mount_text_current("Static", Style::default());
        let mut ctx: Context = Context::current();
        let root: NodeId = ctx.view(Style::default());
        ctx.append(root, node);
        ctx.append(root, static_node);
        root
    });
    let _: FrameStats = app.step_frame().unwrap();
    fn read_text(app_ref: &App, node_id: NodeId) -> String {
        app_ref.get_scene().with_read(
            |tree: &SceneTree| {
                tree.get_node(node_id)
                    .and_then(|n: &SceneNode| match n.get_kind() {
                        NodeKind::Text(val) => Some(val.clone()),
                        _ => None,
                    })
                    .unwrap_or_default()
            },
            String::new(),
        )
    }
    assert_eq!(read_text(&app, text_holder.get()), "Initial");
    let has_scope: bool = app
        .get_scene()
        .with_read(|tree: &SceneTree| tree.has_scope(text_holder.get()), false);
    assert!(has_scope);
    let subtree_scopes: Vec<ScopeId> = app.get_scene().with_read(
        |tree: &SceneTree| tree.collect_subtree_scope_ids(root_id),
        Vec::new(),
    );
    assert!(!subtree_scopes.is_empty());
    let _: bool = label_sig.set("Updated".to_string());
    let _: FrameStats = app.step_frame().unwrap();
    assert_eq!(read_text(&app, text_holder.get()), "Updated");
    drop(app);
    assert!(disposed.get());
}

#[test]
fn reactive_fluid_bind_device_motion_and_ui_dispatcher_batching_work() {
    ReactiveRuntime::reset();
    ReactiveBridge::ensure_installed();
    let sample_sig: Signal<DeviceMotionSample> = Signal::new(DeviceMotionSample::from_gravity(
        STANDARD_GRAVITY_MPS2,
        0.0,
        0.0,
    ));
    let scene: GyroLiquidGameScene = GyroLiquidGameScene::default();
    scene.bind_device_motion(sample_sig);
    let dispatcher: UiDispatcher = UiDispatcher::default();
    let counter: Signal<i32> = Signal::new(10_i32);
    let runs: Rc<Cell<usize>> = Rc::new(Cell::new(0));
    let runs_clone: Rc<Cell<usize>> = Rc::clone(&runs);
    let _eff: Effect = Effect::new(move || {
        let _: i32 = counter.get();
        runs_clone.set(runs_clone.get() + 1);
    });
    assert_eq!(runs.get(), 1);
    let disp_bg: UiDispatcher = dispatcher.clone();
    let join: JoinHandle<()> = thread::spawn(move || {
        assert!(
            disp_bg
                .dispatch(move || {
                    let _: bool = counter.set(21_i32);
                })
                .is_ok()
        );
        assert!(
            disp_bg
                .dispatch(move || {
                    let _: bool = counter.set(42_i32);
                })
                .is_ok()
        );
    });
    assert!(join.join().is_ok());
    let _: UiDrainSummary = dispatcher.drain_all();
    assert_eq!(counter.get(), 42_i32);
    assert_eq!(runs.get(), 2);
}
