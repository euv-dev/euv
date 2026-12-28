use super::*;

#[test]
fn reactive_host_hooks_control_isolation_deferral_reset_and_cleanup_faults() {
    thread_local! {
        static TEST_DEFER_FLUSH: Cell<bool> = const { Cell::new(false) };
        static TEST_DEFER_COUNT: Cell<usize> = const { Cell::new(0) };
        static TEST_WORK_COUNT: Cell<usize> = const { Cell::new(0) };
        static TEST_RESET_COUNT: Cell<usize> = const { Cell::new(0) };
        static TEST_ISOLATION_ACTIVE: Cell<bool> = const { Cell::new(false) };
        static TEST_ISOLATED_FAULTS: RefCell<Vec<String>> = const { RefCell::new(Vec::new()) };
        static TEST_CLEANUP_FAULTS: RefCell<Vec<String>> = const { RefCell::new(Vec::new()) };
    }
    fn capture_ctx() -> Option<ReactiveIsolationContext> {
        if TEST_ISOLATION_ACTIVE.with(Cell::get) {
            Some(Rc::new(77u32))
        } else {
            None
        }
    }
    fn run_isolated(_ctx: &ReactiveIsolationContext, f: &mut dyn FnMut()) -> Result<(), String> {
        match catch_unwind(AssertUnwindSafe(f)) {
            Ok(()) => Ok(()),
            Err(_) => Err("isolated-panic".to_string()),
        }
    }
    fn report_isolated(_ctx: &ReactiveIsolationContext, msg: String) {
        TEST_ISOLATED_FAULTS.with(|log: &RefCell<Vec<String>>| {
            log.borrow_mut().push(msg);
        });
    }
    fn report_cleanup(msg: String) {
        TEST_CLEANUP_FAULTS.with(|log: &RefCell<Vec<String>>| {
            log.borrow_mut().push(msg);
        });
    }
    fn is_deferred() -> bool {
        TEST_DEFER_FLUSH.with(Cell::get)
    }
    fn on_deferred() {
        TEST_DEFER_COUNT.with(|c: &Cell<usize>| c.set(c.get() + 1));
    }
    fn on_work() {
        TEST_WORK_COUNT.with(|c: &Cell<usize>| c.set(c.get() + 1));
    }
    fn on_reset() {
        TEST_RESET_COUNT.with(|c: &Cell<usize>| c.set(c.get() + 1));
    }
    TEST_DEFER_FLUSH.with(|c: &Cell<bool>| c.set(false));
    TEST_DEFER_COUNT.with(|c: &Cell<usize>| c.set(0));
    TEST_WORK_COUNT.with(|c: &Cell<usize>| c.set(0));
    TEST_RESET_COUNT.with(|c: &Cell<usize>| c.set(0));
    TEST_ISOLATION_ACTIVE.with(|c: &Cell<bool>| c.set(false));
    TEST_ISOLATED_FAULTS.with(|log: &RefCell<Vec<String>>| log.borrow_mut().clear());
    TEST_CLEANUP_FAULTS.with(|log: &RefCell<Vec<String>>| log.borrow_mut().clear());
    let mut hooks: ReactiveHostHooks = ReactiveHostHooks::default();
    let _: &mut ReactiveHostHooks = hooks
        .set_capture_isolation_context(Some(capture_ctx))
        .set_run_isolated_in_context(Some(run_isolated))
        .set_report_isolated_fault(Some(report_isolated))
        .set_report_cleanup_fault(Some(report_cleanup))
        .set_is_flush_deferred(Some(is_deferred))
        .set_on_flush_deferred(Some(on_deferred))
        .set_on_work_scheduled(Some(on_work))
        .set_on_runtime_reset(Some(on_reset));
    ReactiveRuntime::set_thread_host_hooks(Some(hooks));
    let epoch_before: u64 = ReactiveRuntime::current_epoch();
    ReactiveRuntime::reset();
    let epoch_after: u64 = ReactiveRuntime::current_epoch();
    assert_ne!(epoch_before, epoch_after);
    assert_eq!(TEST_RESET_COUNT.with(Cell::get), 1);
    let sig: Signal<i32> = Signal::new(1);
    let seen: Rc<Cell<i32>> = Rc::new(Cell::new(0));
    let seen_c: Rc<Cell<i32>> = Rc::clone(&seen);
    let _eff: Effect = Effect::new(move || {
        assert!(ReactiveRuntime::is_tracking_active());
        seen_c.set(sig.get());
    });
    assert!(!ReactiveRuntime::is_tracking_active());
    assert_eq!(seen.get(), 1);
    TEST_DEFER_FLUSH.with(|c: &Cell<bool>| c.set(true));
    let _: bool = sig.set(2);
    assert_eq!(seen.get(), 1);
    assert!(ReactiveRuntime::has_pending_effects());
    assert!(TEST_DEFER_COUNT.with(Cell::get) >= 1);
    assert!(TEST_WORK_COUNT.with(Cell::get) >= 1);
    TEST_DEFER_FLUSH.with(|c: &Cell<bool>| c.set(false));
    ReactiveRuntime::flush_effects();
    assert_eq!(seen.get(), 2);
    assert!(!ReactiveRuntime::has_pending_effects());
    TEST_ISOLATION_ACTIVE.with(|c: &Cell<bool>| c.set(true));
    let boom_sig: Signal<bool> = Signal::new(false);
    let _iso_eff: Effect = Effect::new(move || {
        if boom_sig.get() {
            panic!("isolated effect crash");
        }
    });
    let _: bool = boom_sig.set(true);
    assert_eq!(
        TEST_ISOLATED_FAULTS.with(|log: &RefCell<Vec<String>>| log.borrow().len()),
        1
    );
    let (scope, (sid_raw, inside_sid)): (Scope, (u64, Option<ScopeId>)) = Scope::run(|s: Scope| {
        ReactiveRuntime::on_cleanup(|| {
            panic!("cleanup crash");
        });
        (s.id().to_raw_u64(), ReactiveRuntime::current_scope_id())
    });
    assert_eq!(inside_sid, Some(scope.id()));
    assert_eq!(ScopeId::from_raw_u64(sid_raw), scope.id());
    assert!(ReactiveRuntime::is_scope_in_subtree(scope.id(), scope.id()));
    let frozen: Vec<ScopeId> = ReactiveRuntime::freeze_unfrozen_scopes(&[scope.id()]);
    assert_eq!(frozen, vec![scope.id()]);
    assert!(ReactiveRuntime::is_scope_effectively_frozen(scope.id()));
    let _: bool = ReactiveRuntime::resume_scopes(&frozen);
    assert!(!ReactiveRuntime::is_scope_effectively_frozen(scope.id()));
    scope.dispose();
    assert_eq!(
        TEST_CLEANUP_FAULTS.with(|log: &RefCell<Vec<String>>| log.borrow().len()),
        1
    );
    ReactiveRuntime::set_thread_host_hooks(None);
}
