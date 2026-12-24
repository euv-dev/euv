use super::*;

fn mount_list(total_items: usize, initial_scroll: f32) -> VirtualListHarness {
    ReactiveRuntime::reset();
    let tokens: ThemeTokens = ThemeTokens::resolve(DesignScheme::Shadcn, ThemeMode::Light);
    let scroll_y: Signal<f32> = Signal::new(initial_scroll);
    let builds: Rc<Cell<usize>> = Rc::new(Cell::new(0));
    let builder_builds: Rc<Cell<usize>> = Rc::clone(&builds);
    let nodes: Rc<RefCell<HashMap<usize, NodeId>>> = Rc::new(RefCell::new(HashMap::new()));
    let builder_nodes: Rc<RefCell<HashMap<usize, NodeId>>> = Rc::clone(&nodes);
    let handle_cell: Rc<RefCell<Option<EuvVirtualListHandle>>> = Rc::new(RefCell::new(None));
    let mount_handle: Rc<RefCell<Option<EuvVirtualListHandle>>> = Rc::clone(&handle_cell);
    let builder_handle_cell: Rc<RefCell<Option<EuvVirtualListHandle>>> =
        Rc::new(RefCell::new(None));
    let builder_handle_for_row: Rc<RefCell<Option<EuvVirtualListHandle>>> =
        Rc::clone(&builder_handle_cell);
    let builder_handle_store: Rc<RefCell<Option<EuvVirtualListHandle>>> =
        Rc::clone(&builder_handle_cell);
    let mut window: WindowConfig = WindowConfig::default();
    window
        .set_size(320, 240)
        .set_render(RenderConfig::software());
    let mut config: AppConfig = AppConfig::default();
    config.set_window(window);
    let _: &mut AppConfig = config.set_mode(AppMode::Headless);
    let mut app: App = match App::new(config) {
        Ok(app) => app,
        Err(error) => panic!("{}", error),
    };
    let _: NodeId = app.mount(move || {
        let list: EuvVirtualList = EuvVirtualList::new(total_items, 10.0, scroll_y, tokens)
            .viewport_height(40.0)
            .overscan(1);
        let handle: EuvVirtualListHandle = list.mount_with_handle(move |index: usize| {
            let handle_guard: Ref<'_, Option<EuvVirtualListHandle>> =
                builder_handle_for_row.borrow();
            if let Some(active_handle) = handle_guard.as_ref() {
                let _: Option<NodeId> = active_handle.row_node(index);
                let _: bool = active_handle.patch_row(index, |_: &mut SceneTree, _: NodeId| {});
            }
            builder_builds.set(builder_builds.get() + 1);
            let row_style: Style = style! {
                Height::Size(Length::Number(10.0))
            };
            let row: NodeId = view! {
                row {
                    style: row_style
                    text { { format!("Row {index}") } }
                }
            };
            builder_nodes.borrow_mut().insert(index, row);
            row
        });
        let root: NodeId = handle.root();
        *builder_handle_store.borrow_mut() = Some(handle.clone());
        *mount_handle.borrow_mut() = Some(handle);
        root
    });
    let _: FrameStats = match app.step_frame() {
        Ok(stats) => stats,
        Err(error) => panic!("{}", error),
    };
    let handle: EuvVirtualListHandle = match handle_cell.borrow_mut().take() {
        Some(handle) => handle,
        None => panic!("missing virtual list handle"),
    };
    (app, scroll_y, handle, builds, nodes)
}

#[test]
fn unchanged_visible_range_rebuilds_zero_rows_without_slot_growth() {
    let (_app, scroll_y, handle, builds, nodes): VirtualListHarness = mount_list(100, 20.0);
    let initial_builds: usize = builds.get();
    let initial_nodes: HashMap<usize, NodeId> = nodes.borrow().clone();
    let initial_capacity: usize = handle.window.borrow().capacity();
    let control_scroll: Signal<f32> = Signal::new(20.0);
    let _: Effect = Effect::new(move || {
        let _: f32 = control_scroll.get();
    });
    ReactiveRuntime::flush_effects();
    begin_allocation_tracking();
    let _: bool = control_scroll.set(20.5);
    ReactiveRuntime::flush_effects();
    let control_allocations: usize = end_allocation_tracking();
    begin_allocation_tracking();
    let _: bool = scroll_y.set(20.5);
    ReactiveRuntime::flush_effects();
    let unchanged_allocations: usize = end_allocation_tracking();
    assert_eq!(
        unchanged_allocations, control_allocations,
        "unchanged visible range sync must add no allocations beyond reactive dispatch"
    );
    assert_eq!(builds.get(), initial_builds);
    assert_eq!(handle.window.borrow().capacity(), initial_capacity);
    for index in 1..7 {
        assert_eq!(handle.row_node(index), initial_nodes.get(&index).copied());
    }
}

#[test]
fn shifted_visible_range_retains_overlapping_row_nodes() {
    let (_app, scroll_y, handle, builds, nodes): VirtualListHarness = mount_list(100, 20.0);
    let initial_builds: usize = builds.get();
    let initial_nodes: HashMap<usize, NodeId> = nodes.borrow().clone();
    let _: bool = scroll_y.set(30.0);
    ReactiveRuntime::flush_effects();
    assert_eq!(builds.get(), initial_builds + 1);
    assert!(handle.row_node(0).is_none());
    assert!(handle.row_node(1).is_none());
    for index in 2..7 {
        assert_eq!(handle.row_node(index), initial_nodes.get(&index).copied());
    }
    assert!(handle.row_node(7).is_some());
}

#[test]
fn reentrant_window_borrow_retries_without_missing_or_duplicate_rows() {
    let (app, scroll_y, handle, builds, _nodes): VirtualListHarness = mount_list(100, 20.0);
    ReactiveRuntime::flush_effects();
    let initial_builds: usize = builds.get();
    let initial_capacity: usize = handle.window.borrow().capacity();
    let reentrant: RefMut<'_, VecDeque<(usize, Scope, NodeId)>> = handle.window.borrow_mut();
    assert!(handle.row_node(1).is_none());
    assert!(!handle.patch_row(1, |_: &mut SceneTree, _: NodeId| {}));
    let _: bool = scroll_y.set(30.0);
    ReactiveRuntime::flush_effects();
    sleep(Duration::from_millis(2));
    let first_retry: usize = app.get_context().drain_due_timeouts();
    assert_eq!(first_retry, 1);
    drop(reentrant);
    sleep(Duration::from_millis(2));
    let second_retry: usize = app.get_context().drain_due_timeouts();
    assert_eq!(second_retry, 1);
    ReactiveRuntime::flush_effects();
    assert!(builds.get() > initial_builds);
    assert_eq!(handle.window.borrow().capacity(), initial_capacity);
    for index in 0..100 {
        assert_eq!(handle.row_node(index).is_some(), (2..8).contains(&index));
    }
    let window: Ref<'_, VecDeque<(usize, Scope, NodeId)>> = handle.window.borrow();
    let indices: Vec<usize> = window
        .iter()
        .map(|entry: &(usize, Scope, NodeId)| entry.0)
        .collect();
    assert_eq!(indices, vec![2, 3, 4, 5, 6, 7]);
    assert!(handle.patch_row(2, |tree: &mut SceneTree, node: NodeId| {
        tree.mark_dirty(node, DIRTY_PAINT);
    }));
}

#[test]
fn repeated_shift_reuses_scratch_buffers_after_warmup() {
    let (_app, scroll_y, _handle, _builds, _nodes): VirtualListHarness = mount_list(100, 0.0);
    ReactiveRuntime::flush_effects();
    let _: bool = scroll_y.set(10.0);
    ReactiveRuntime::flush_effects();
    let _: bool = scroll_y.set(20.0);
    begin_allocation_tracking();
    ReactiveRuntime::flush_effects();
    let first_shift_allocations: usize = end_allocation_tracking();
    let _: bool = scroll_y.set(30.0);
    begin_allocation_tracking();
    ReactiveRuntime::flush_effects();
    let repeated_shift_allocations: usize = end_allocation_tracking();
    assert_eq!(
        repeated_shift_allocations, first_shift_allocations,
        "repeated shifts should reuse scratch buffers after the first shift"
    );
}
