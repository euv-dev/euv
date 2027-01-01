use super::*;

/// Returns the currently active `ReactiveHostHooks`, preferring per-thread overrides over global hooks.
///
/// # Returns
///
/// - `ReactiveHostHooks` - Active host hook table (all `None` when running standalone).
#[must_use]
#[inline(always)]
pub(crate) fn active_host_hooks() -> ReactiveHostHooks {
    if let Ok(Some(local_hooks)) = THREAD_REACTIVE_HOST_HOOKS.try_with(Cell::get) {
        return local_hooks;
    }
    let ptr: *mut ReactiveHostHooks = GLOBAL_REACTIVE_HOST_HOOKS.load(Ordering::Acquire);
    if ptr.is_null() {
        ReactiveHostHooks::default()
    } else {
        // SAFETY: `GLOBAL_REACTIVE_HOST_HOOKS` only stores `&'static ReactiveHostHooks` pointers registered via `install_global_host_hooks`.
        unsafe { *ptr }
    }
}

/// Captures the active host isolation context via `ReactiveHostHooks`, returning `None` in standalone mode.
///
/// # Returns
///
/// - `Option<ReactiveIsolationContext>` - Captured isolation context token if active.
#[must_use]
#[inline(always)]
pub(crate) fn capture_host_isolation_context() -> Option<ReactiveIsolationContext> {
    let hooks: ReactiveHostHooks = active_host_hooks();
    hooks
        .get_capture_isolation_context()
        .and_then(|hook: CaptureIsolationContextHook| hook())
}

/// Notifies the host that reactive work (effect scheduling or scope resume) requires a frame or wake.
#[inline(always)]
pub(crate) fn notify_host_work_scheduled() {
    let hooks: ReactiveHostHooks = active_host_hooks();
    if let Some(hook) = hooks.get_on_work_scheduled() {
        hook();
    }
}

/// Returns `true` when the active host requests deferring `flush_effects()`.
///
/// # Returns
///
/// - `bool` - `true` when effect flushing must be deferred.
#[must_use]
#[inline(always)]
pub(crate) fn is_host_flush_deferred() -> bool {
    let hooks: ReactiveHostHooks = active_host_hooks();
    hooks
        .get_is_flush_deferred()
        .is_some_and(|hook: fn() -> bool| hook())
}

/// Notifies the active host that `flush_effects()` deferred execution.
#[inline(always)]
pub(crate) fn notify_host_flush_deferred() {
    let hooks: ReactiveHostHooks = active_host_hooks();
    if let Some(hook) = hooks.get_on_flush_deferred() {
        hook();
    }
}

/// Wraps a multi-effect flush batch via `ReactiveHostHooks::run_flush_batch` when installed.
///
/// # Arguments
///
/// - `&mut dyn FnMut()` - Batch execution closure draining pending effects.
#[inline(always)]
pub(crate) fn run_host_flush_batch(operation: &mut dyn FnMut()) {
    let hooks: ReactiveHostHooks = active_host_hooks();
    if let Some(hook) = hooks.get_run_flush_batch() {
        hook(operation);
    } else {
        operation();
    }
}

/// Reports a cleanup panic message to the active host hook if registered.
///
/// # Arguments
///
/// - `String` - Extracted panic message from a failed scope cleanup closure.
pub(crate) fn report_host_cleanup_fault(message: String) {
    let hooks: ReactiveHostHooks = active_host_hooks();
    if let Some(hook) = hooks.get_report_cleanup_fault() {
        hook(message);
    }
}

/// Extracts a human-readable message from a caught Rust panic payload.
///
/// # Arguments
///
/// - `&(dyn Any + Send)` - Borrowed panic payload captured by `catch_unwind`.
///
/// # Returns
///
/// - `String` - Extracted panic string or deterministic fallback message.
#[must_use]
pub(crate) fn extract_reactive_panic_message(payload: &(dyn Any + Send)) -> String {
    if let Some(static_msg) = payload.downcast_ref::<&str>() {
        return (*static_msg).to_string();
    }
    if let Some(owned_msg) = payload.downcast_ref::<String>() {
        return owned_msg.clone();
    }
    REACTIVE_UNKNOWN_PANIC_PAYLOAD.to_string()
}

/// Runs a scope cleanup closure inside `catch_unwind`, returning `Err(message)` if it panics.
///
/// # Arguments
///
/// - `Box<dyn FnOnce()>` - Cleanup closure to execute safely.
///
/// # Returns
///
/// - `Result<(), String>` - `Ok(())` on normal completion or `Err(message)` on panic.
pub(crate) fn run_cleanup_isolated(cleanup: Box<dyn FnOnce()>) -> Result<(), String> {
    match catch_unwind(AssertUnwindSafe(cleanup)) {
        Ok(()) => Ok(()),
        Err(payload) => Err(extract_reactive_panic_message(payload.as_ref())),
    }
}

/// Encodes a signal arena index as a packed source edge tag (`bit 31 = 0`).
///
/// # Arguments
///
/// - `u32` - Zero-based signal slot index.
///
/// # Returns
///
/// - `u32` - Packed source tag identifying the signal.
#[must_use]
#[inline(always)]
pub(crate) const fn encode_signal_source_tag(index: u32) -> u32 {
    index & EDGE_INDEX_MASK
}

/// Encodes a memo arena index as a packed source edge tag (`bit 31 = 1`).
///
/// # Arguments
///
/// - `u32` - Zero-based memo slot index.
///
/// # Returns
///
/// - `u32` - Packed source tag identifying the memo.
#[must_use]
#[inline(always)]
pub(crate) const fn encode_memo_source_tag(index: u32) -> u32 {
    (index & EDGE_INDEX_MASK) | EDGE_KIND_BIT
}

/// Returns `true` when a packed source edge tag refers to a memo rather than a signal.
///
/// # Arguments
///
/// - `u32` - Packed source edge tag.
///
/// # Returns
///
/// - `bool` - `true` for memo sources, `false` for signal sources.
#[must_use]
#[inline(always)]
pub(crate) const fn is_memo_source_tag(tag: u32) -> bool {
    (tag & EDGE_KIND_BIT) != 0
}

/// Encodes a memo arena index as a packed subscriber edge tag (`bit 31 = 0`).
///
/// # Arguments
///
/// - `u32` - Zero-based memo slot index.
///
/// # Returns
///
/// - `u32` - Packed subscriber tag identifying the memo.
#[must_use]
#[inline(always)]
pub(crate) const fn encode_memo_sub_tag(index: u32) -> u32 {
    index & EDGE_INDEX_MASK
}

/// Encodes an effect arena index as a packed subscriber edge tag (`bit 31 = 1`).
///
/// # Arguments
///
/// - `u32` - Zero-based effect slot index.
///
/// # Returns
///
/// - `u32` - Packed subscriber tag identifying the effect.
#[must_use]
#[inline(always)]
pub(crate) const fn encode_effect_sub_tag(index: u32) -> u32 {
    (index & EDGE_INDEX_MASK) | EDGE_KIND_BIT
}

/// Returns `true` when a packed subscriber edge tag refers to an effect rather than a memo.
///
/// # Arguments
///
/// - `u32` - Packed subscriber edge tag.
///
/// # Returns
///
/// - `bool` - `true` for effect subscribers, `false` for memo subscribers.
#[must_use]
#[inline(always)]
pub(crate) const fn is_effect_sub_tag(tag: u32) -> bool {
    (tag & EDGE_KIND_BIT) != 0
}

/// Extracts the zero-based arena slot index from a packed source or subscriber tag.
///
/// # Arguments
///
/// - `u32` - Packed source or subscriber tag.
///
/// # Returns
///
/// - `usize` - Zero-based arena slot index.
#[must_use]
#[inline(always)]
pub(crate) const fn decode_edge_tag_index(tag: u32) -> usize {
    (tag & EDGE_INDEX_MASK) as usize
}

/// Combines `(source_tag, sub_tag)` into a compact 64-bit key for `ReactiveRuntime::edge_index`.
///
/// # Arguments
///
/// - `u32` - Packed source tag.
/// - `u32` - Packed subscriber tag.
///
/// # Returns
///
/// - `u64` - Unique composite lookup key.
#[must_use]
#[inline(always)]
pub(crate) const fn edge_index_key(source_tag: u32, sub_tag: u32) -> u64 {
    ((source_tag as u64) << 32) | (sub_tag as u64)
}

/// Returns whether the thread-local reactive runtime currently has queued pending effects to flush.
///
/// # Returns
///
/// - `bool` - `true` when `pending_effects` may be non-empty.
#[must_use]
#[inline(always)]
pub(crate) fn has_pending_effects_fast() -> bool {
    HAS_PENDING_EFFECTS.try_with(Cell::get).unwrap_or(true)
}

/// Updates the thread-local pending-effect fast flag to match `pending_effects` occupancy.
///
/// # Arguments
///
/// - `bool` - Whether at least one effect is pending flush.
#[inline(always)]
pub(crate) fn set_has_pending_effects(active: bool) {
    let _: Result<(), _> = HAS_PENDING_EFFECTS.try_with(|flag: &Cell<bool>| {
        flag.set(active);
    });
}

/// Returns whether the thread-local reactive runtime currently has an active tracking observer frame.
///
/// # Returns
///
/// - `bool` - `true` when reactive reads should record dependencies.
#[must_use]
#[inline(always)]
pub(crate) fn is_tracking_active() -> bool {
    TRACKING_ACTIVE
        .try_with(|flag: &Cell<bool>| flag.get())
        .unwrap_or(false)
}

/// Updates the fast-path `TRACKING_ACTIVE` thread-local flag and returns its previous value.
///
/// # Arguments
///
/// - `bool` - New active tracking state.
///
/// # Returns
///
/// - `bool` - Previous active tracking state.
#[inline(always)]
pub(crate) fn set_tracking_active(active: bool) -> bool {
    TRACKING_ACTIVE
        .try_with(|flag: &Cell<bool>| flag.replace(active))
        .unwrap_or(false)
}

/// Returns the current nesting depth of active shared `RefCell::try_borrow()` signal reads.
///
/// # Returns
///
/// - `u32` - Current shared borrow nesting depth (`0` when no `with_ref` borrow is active).
#[must_use]
#[inline(always)]
pub(crate) fn ref_borrow_depth() -> u32 {
    REF_BORROW_DEPTH
        .try_with(|depth: &Cell<u32>| depth.get())
        .unwrap_or(0)
}

/// Records `dependency` immediately when unborrowed, or queues it in `PENDING_REF_TRACKS` while inside a nested `with_ref` borrow.
///
/// # Arguments
///
/// - `DependencyId` - Reactive source read by the active observer.
#[inline]
pub(crate) fn track_or_defer_dependency(dependency: DependencyId) {
    if !is_tracking_active() {
        return;
    }
    if ref_borrow_depth() == 0 {
        with_runtime(
            |runtime_ref: &mut ReactiveRuntime| {
                runtime_ref.track_dependency(dependency);
            },
            (),
        );
        return;
    }
    let _: Result<(), _> = PENDING_REF_TRACKS.try_with(|cell: &RefCell<Vec<DependencyId>>| {
        if let Ok(mut pending) = cell.try_borrow_mut() {
            pending.push(dependency);
        }
    });
}

/// Flushes any deferred dependency reads recorded during nested `with_ref` calls once the outermost shared borrow releases.
#[inline]
pub(crate) fn flush_pending_ref_tracks() {
    let mut staged: Vec<DependencyId> = PENDING_REF_TRACKS
        .try_with(|cell: &RefCell<Vec<DependencyId>>| {
            let is_empty: bool = cell
                .try_borrow()
                .map(|guard: Ref<'_, Vec<DependencyId>>| guard.is_empty())
                .unwrap_or(true);
            if is_empty {
                return Vec::new();
            }
            match cell.try_borrow_mut() {
                Ok(mut guard) => take(&mut *guard),
                Err(_) => Vec::new(),
            }
        })
        .unwrap_or_default();
    if staged.is_empty() {
        return;
    }
    if is_tracking_active() {
        with_runtime(
            |runtime_ref: &mut ReactiveRuntime| {
                for dep in staged.drain(..) {
                    runtime_ref.track_dependency(dep);
                }
            },
            (),
        );
    } else {
        staged.clear();
    }
    let _: Result<(), _> = PENDING_REF_TRACKS.try_with(|cell: &RefCell<Vec<DependencyId>>| {
        if let Ok(mut guard) = cell.try_borrow_mut()
            && guard.is_empty()
            && staged.capacity() > guard.capacity()
        {
            *guard = staged;
        }
    });
}

/// Executes a closure with mutable access to the thread-local reactive runtime.
///
/// # Arguments
///
/// - `CallbackFn` - Closure receiving `&mut ReactiveRuntime`.
/// - `ReturnValue` - Fallback return value used if the runtime cannot be borrowed.
///
/// # Returns
///
/// - `ReturnValue` - Closure result or fallback value.
#[inline(always)]
pub(crate) fn with_runtime<CallbackFn, ReturnValue>(
    operation: CallbackFn,
    fallback: ReturnValue,
) -> ReturnValue
where
    CallbackFn: FnOnce(&mut ReactiveRuntime) -> ReturnValue,
{
    REACTIVE_RUNTIME
        .try_with(
            |cell: &RefCell<ReactiveRuntime>| match cell.try_borrow_mut() {
                Ok(mut guard) => Some(operation(&mut guard)),
                Err(_) => None,
            },
        )
        .ok()
        .flatten()
        .unwrap_or(fallback)
}

/// Executes a read-only closure with shared `RefCell::try_borrow()` access to the thread-local reactive runtime.
///
/// # Arguments
///
/// - `CallbackFn` - Read-only closure receiving `&ReactiveRuntime`.
/// - `ReturnValue` - Fallback return value used if the runtime is mutably borrowed.
///
/// # Returns
///
/// - `ReturnValue` - Closure result or fallback value.
#[inline(always)]
pub(crate) fn with_runtime_ref<CallbackFn, ReturnValue>(
    operation: CallbackFn,
    fallback: ReturnValue,
) -> ReturnValue
where
    CallbackFn: FnOnce(&ReactiveRuntime) -> ReturnValue,
{
    REACTIVE_RUNTIME
        .try_with(|cell: &RefCell<ReactiveRuntime>| match cell.try_borrow() {
            Ok(guard) => Some(operation(&guard)),
            Err(_) => None,
        })
        .ok()
        .flatten()
        .unwrap_or(fallback)
}

/// Borrows a signal's stored `&T` directly via shared `RefCell::try_borrow()` without cloning, supporting nested read-only borrows.
///
/// # Arguments
///
/// - `SignalId` - Signal identifier to borrow.
/// - `bool` - Whether to record dependency tracking on the active observer.
/// - `CallbackFn` - Read-only closure invoked with `&T`.
///
/// # Returns
///
/// - `Option<ReturnValue>` - Closure result when the signal is alive, matches `T`, and the runtime is not mutably borrowed.
#[inline]
pub(crate) fn read_signal_with_ref<ValueType, CallbackFn, ReturnValue>(
    id: SignalId,
    tracked: bool,
    reader: CallbackFn,
) -> Option<ReturnValue>
where
    ValueType: 'static,
    CallbackFn: FnOnce(&ValueType) -> ReturnValue,
{
    if tracked {
        track_or_defer_dependency(DependencyId::Signal(id));
    }
    let _ref_guard: RefBorrowGuard = RefBorrowGuard::enter();
    let slot: SlotId = id.slot();
    REACTIVE_RUNTIME
        .try_with(|cell: &RefCell<ReactiveRuntime>| {
            let guard: Ref<'_, ReactiveRuntime> = cell.try_borrow().ok()?;
            let entry: &SignalEntry = guard.get_signals().get(slot.as_usize())?;
            if entry.get_generation() != slot.get_generation() {
                return None;
            }
            let value: &ValueType = entry.get_value().downcast_ref::<ValueType>()?;
            Some(reader(value))
        })
        .ok()
        .flatten()
}

/// Borrows a memo's cached `&T` directly via shared `RefCell::try_borrow()` without cloning, evaluating lazily first when unborrowed.
///
/// # Arguments
///
/// - `MemoId` - Memo identifier to borrow.
/// - `ReaderFn` - Read-only closure invoked with `&T`.
///
/// # Returns
///
/// - `Option<ReturnValue>` - Closure result when the memo is alive, clean, and matches `T`.
#[inline]
pub(crate) fn read_memo_with_ref<ValueType, ReaderFn, ReturnValue>(
    id: MemoId,
    reader: ReaderFn,
) -> Option<ReturnValue>
where
    ValueType: 'static,
    ReaderFn: FnOnce(&ValueType) -> ReturnValue,
{
    if ref_borrow_depth() == 0 {
        let needs_eval: bool = with_runtime_ref(
            |runtime_ref: &ReactiveRuntime| {
                let slot: SlotId = id.slot();
                runtime_ref
                    .get_memos()
                    .get(slot.as_usize())
                    .is_some_and(|entry: &MemoEntry| {
                        entry.get_generation() == slot.get_generation()
                            && entry.get_alive()
                            && entry.get_state() != NodeState::Clean
                    })
            },
            false,
        );
        if needs_eval {
            let _: bool = evaluate_memo(id);
        }
    }
    track_or_defer_dependency(DependencyId::Memo(id));
    let _ref_guard: RefBorrowGuard = RefBorrowGuard::enter();
    let slot: SlotId = id.slot();
    REACTIVE_RUNTIME
        .try_with(|cell: &RefCell<ReactiveRuntime>| {
            let guard: Ref<'_, ReactiveRuntime> = cell.try_borrow().ok()?;
            let entry: &MemoEntry = guard.get_memos().get(slot.as_usize())?;
            if entry.get_generation() != slot.get_generation()
                || entry.get_state() != NodeState::Clean
            {
                return None;
            }
            let value: &ValueType = entry.get_value().downcast_ref::<ValueType>()?;
            Some(reader(value))
        })
        .ok()
        .flatten()
}

/// Pull-verifies upstream `MemoId` dependencies for a `NodeState::Check` memo, short-circuiting on the first change.
///
/// # Arguments
///
/// - `MemoCheckDeps` - Zero-allocation inline or cursor-sliced upstream memo dependency snapshot.
///
/// # Returns
///
/// - `bool` - `true` as soon as any upstream memo recomputes to a changed value.
fn verify_check_memos(deps: MemoCheckDeps) -> bool {
    match deps {
        MemoCheckDeps::Inline(buf, count) => {
            let len: usize = count as usize;
            for parent_memo in buf.iter().copied().take(len) {
                if evaluate_memo(parent_memo) {
                    return true;
                }
            }
            false
        }
        MemoCheckDeps::Spill(start, end) => {
            let mut changed: bool = false;
            let mut cursor: usize = start;
            while cursor < end {
                let parent_opt: Option<MemoId> = with_runtime_ref(
                    |runtime_ref: &ReactiveRuntime| {
                        runtime_ref.get_check_scratch().get(cursor).copied()
                    },
                    None,
                );
                if let Some(parent_memo) = parent_opt
                    && evaluate_memo(parent_memo)
                {
                    changed = true;
                    break;
                }
                cursor += 1;
            }
            with_runtime(
                |render_target: &mut ReactiveRuntime| {
                    render_target.get_mut_check_scratch().truncate(start);
                },
                (),
            );
            changed
        }
    }
}

/// Stages a dirty or verified-changed memo for recomputation by taking its owned closure, SBO slot, and isolation token.
///
/// # Arguments
///
/// - `&mut ReactiveRuntime` - Mutable thread-local reactive runtime.
/// - `MemoId` - Target memo identifier to stage.
///
/// # Returns
///
/// - `Option<StagedMemo>` - Taken compute callback, prior value slot, and optional isolation token if alive and not re-entrant.
#[inline(always)]
fn stage_memo_compute(runtime_ref: &mut ReactiveRuntime, id: MemoId) -> Option<StagedMemo> {
    let slot: SlotId = id.slot();
    let idx: usize = slot.as_usize();
    let (compute, prev_value, owner_isolation): StagedMemo = {
        let entry: &mut MemoEntry = runtime_ref.get_mut_memos().get_mut(idx)?;
        if entry.get_generation() != slot.get_generation() || !entry.get_alive() {
            return None;
        }
        let compute: MemoComputeFn = entry.compute.take()?;
        let prev_value: SignalSlot = entry.get_mut_value().take();
        let owner_isolation: Option<ReactiveIsolationContext> = entry.owner_isolation.clone();
        (compute, prev_value, owner_isolation)
    };
    if !runtime_ref.begin_tracking(SubscriberId::Memo(id)) {
        if let Some(entry) = runtime_ref.get_mut_memos().get_mut(idx) {
            entry.set_compute(Some(compute));
            entry.set_value(prev_value);
        }
        return None;
    }
    Some((compute, prev_value, owner_isolation))
}

/// Commits a recomputed memo value and restores its owned compute closure, marking it clean and propagating dirtiness if changed.
///
/// # Arguments
///
/// - `&mut ReactiveRuntime` - Mutable thread-local reactive runtime.
/// - `MemoId` - Target memo identifier to commit.
/// - `MemoComputeFn` - Owned compute closure to restore into the memo entry.
/// - `SignalSlot` - Newly computed SBO value slot.
/// - `bool` - Whether the memo's computed output changed.
///
/// # Returns
///
/// - `bool` - `true` when the memo slot was still alive and committed.
#[inline(always)]
fn finish_memo_commit(
    runtime_ref: &mut ReactiveRuntime,
    id: MemoId,
    compute: MemoComputeFn,
    value_slot: SignalSlot,
    changed: bool,
) -> bool {
    let slot: SlotId = id.slot();
    let idx: usize = slot.as_usize();
    runtime_ref.finish_tracking();
    let (alive, target): (bool, DirtyTarget) =
        if let Some(entry) = runtime_ref.get_mut_memos().get_mut(idx) {
            if entry.get_generation() != slot.get_generation() || !entry.get_alive() {
                (false, DirtyTarget::Empty)
            } else {
                entry.set_compute(Some(compute));
                entry.set_value(value_slot);
                entry.set_state(NodeState::Clean);
                if changed {
                    let next_ver: u64 = entry.get_version().wrapping_add(1);
                    entry.set_version(next_ver);
                    let sub_head: u32 = entry.get_sub_head();
                    (true, runtime_ref.dirty_target_from_head(sub_head))
                } else {
                    (true, DirtyTarget::Empty)
                }
            }
        } else {
            (false, DirtyTarget::Empty)
        };
    if !alive {
        return false;
    }
    runtime_ref.bump_clean_epoch();
    if !matches!(target, DirtyTarget::Empty) {
        runtime_ref.propagate_memo_dirty(idx, target);
    }
    true
}

/// Evaluates `compute` against `value_slot`, isolating panics when inside or owned by a host isolation context without extra runtime borrows.
///
/// # Arguments
///
/// - `&mut MemoComputeFn` - Owned type-erased recomputation closure.
/// - `Option<ReactiveIsolationContext>` - Pre-captured memo owner isolation token.
/// - `&mut SignalSlot` - Mutable cached value slot passed to `compute`.
///
/// # Returns
///
/// - `Option<bool>` - `Some(changed)` on success, or `None` when faulted.
fn run_memo_compute_isolated(
    compute: &mut MemoComputeFn,
    owner_isolation: Option<ReactiveIsolationContext>,
    value_slot: &mut SignalSlot,
) -> Option<bool> {
    let isolation_opt: Option<ReactiveIsolationContext> =
        capture_host_isolation_context().or(owner_isolation);
    let Some(isolation_ctx) = isolation_opt else {
        return Some(compute(value_slot));
    };
    let hooks: ReactiveHostHooks = active_host_hooks();
    let Some(run_hook) = hooks.get_run_isolated_in_context() else {
        return Some(compute(value_slot));
    };
    let mut output: Option<bool> = None;
    let exec_res: Result<(), String> = run_hook(&isolation_ctx, &mut || {
        output = Some(compute(value_slot));
    });
    match exec_res {
        Ok(()) => output,
        Err(err_msg) => {
            if let Some(report_hook) = hooks.get_report_isolated_fault() {
                report_hook(&isolation_ctx, err_msg);
            }
            None
        }
    }
}

/// Reads a typed `Memo<T>` using fused runtime borrows (1 borrow on `Clean`, 2 borrows on `Dirty` or unchanged `Check`).
///
/// # Arguments
///
/// - `MemoId` - Target memo identifier to read and track.
///
/// # Returns
///
/// - `Option<ValueType>` - Current computed value if alive and matching type `T`.
#[must_use]
pub(crate) fn read_memo_fused<ValueType>(id: MemoId) -> Option<ValueType>
where
    ValueType: Clone + 'static,
{
    if ref_borrow_depth() > 0 {
        return read_memo_with_ref::<ValueType, _, ValueType>(id, |val: &ValueType| val.clone());
    }
    let slot: SlotId = id.slot();
    let idx: usize = slot.as_usize();
    let prep: MemoReadPrep<ValueType> = with_runtime(
        |runtime_ref: &mut ReactiveRuntime| {
            let state: NodeState = {
                let Some(entry) = runtime_ref.get_memos().get(idx) else {
                    return MemoReadPrep::Dead;
                };
                if entry.get_generation() != slot.get_generation() || !entry.get_alive() {
                    return MemoReadPrep::Dead;
                }
                entry.get_state()
            };
            match state {
                NodeState::Clean => {
                    let val: Option<ValueType> = runtime_ref.get_memos()[idx]
                        .get_value()
                        .downcast_ref::<ValueType>()
                        .cloned();
                    runtime_ref.track_dependency(DependencyId::Memo(id));
                    MemoReadPrep::Ready(val)
                }
                NodeState::Dirty => match stage_memo_compute(runtime_ref, id) {
                    Some((compute, prev_value, owner_iso)) => {
                        MemoReadPrep::Compute(compute, prev_value, owner_iso)
                    }
                    None => MemoReadPrep::Dead,
                },
                NodeState::Check => {
                    if let Some(check_deps) = runtime_ref.collect_check_memos(idx) {
                        MemoReadPrep::Check(check_deps)
                    } else {
                        let val: Option<ValueType> = {
                            let entry: &mut MemoEntry = &mut runtime_ref.get_mut_memos()[idx];
                            entry.set_state(NodeState::Clean);
                            entry.get_value().downcast_ref::<ValueType>().cloned()
                        };
                        runtime_ref.bump_clean_epoch();
                        runtime_ref.track_dependency(DependencyId::Memo(id));
                        MemoReadPrep::Ready(val)
                    }
                }
            }
        },
        MemoReadPrep::Dead,
    );
    let (compute, mut value_slot, owner_iso): StagedMemo = match prep {
        MemoReadPrep::Dead => return None,
        MemoReadPrep::Ready(val) => return val,
        MemoReadPrep::Compute(compute, prev_value, owner_iso) => (compute, prev_value, owner_iso),
        MemoReadPrep::Check(deps) => {
            if !verify_check_memos(deps) {
                return with_runtime(
                    |render_target: &mut ReactiveRuntime| {
                        let val: Option<ValueType> = {
                            let entry: &mut MemoEntry =
                                render_target.get_mut_memos().get_mut(idx)?;
                            if entry.get_generation() != slot.get_generation() || !entry.get_alive()
                            {
                                return None;
                            }
                            entry.set_state(NodeState::Clean);
                            entry.get_value().downcast_ref::<ValueType>().cloned()
                        };
                        render_target.bump_clean_epoch();
                        render_target.track_dependency(DependencyId::Memo(id));
                        val
                    },
                    None,
                );
            }
            with_runtime(
                |runtime_ref: &mut ReactiveRuntime| stage_memo_compute(runtime_ref, id),
                None,
            )?
        }
    };
    let mut guard: TrackingGuard = TrackingGuard::new();
    let mut restore_guard: MemoRestoreGuard = MemoRestoreGuard::new(id, compute);
    let eval_result: Option<bool> = match restore_guard.compute.as_mut() {
        Some(func) => run_memo_compute_isolated(func, owner_iso, &mut value_slot),
        None => None,
    };
    let restored_compute: Option<MemoComputeFn> = restore_guard.take();
    guard.disarm();
    match (eval_result, restored_compute) {
        (Some(changed), Some(compute_fn)) => with_runtime(
            |runtime_ref_primary: &mut ReactiveRuntime| {
                let out_val: Option<ValueType> = value_slot.downcast_ref::<ValueType>().cloned();
                if !finish_memo_commit(runtime_ref_primary, id, compute_fn, value_slot, changed) {
                    return None;
                }
                runtime_ref_primary.track_dependency(DependencyId::Memo(id));
                out_val
            },
            None,
        ),
        (_, compute_opt) => with_runtime(
            |runtime_ref_secondary: &mut ReactiveRuntime| {
                runtime_ref_secondary.abort_tracking();
                let out_val: Option<ValueType> = value_slot.downcast_ref::<ValueType>().cloned();
                let alive: bool = if let Some(entry) =
                    runtime_ref_secondary.get_mut_memos().get_mut(idx)
                    && entry.get_generation() == slot.get_generation()
                    && entry.get_alive()
                {
                    if let Some(compute_fn) = compute_opt {
                        entry.set_compute(Some(compute_fn));
                    }
                    entry.set_value(value_slot);
                    true
                } else {
                    false
                };
                if !alive {
                    return None;
                }
                runtime_ref_secondary.track_dependency(DependencyId::Memo(id));
                out_val
            },
            None,
        ),
    }
}

/// Evaluates a memo if dirty or check-marked, updating its cached SBO slot outside any `RefCell` borrow.
///
/// # Arguments
///
/// - `MemoId` - Memo identifier to refresh.
///
/// # Returns
///
/// - `bool` - True when the memo value changed during recomputation.
pub(crate) fn evaluate_memo(id: MemoId) -> bool {
    let slot: SlotId = id.slot();
    let idx: usize = slot.as_usize();
    let prep: MemoEvalPrep = with_runtime(
        |runtime_ref: &mut ReactiveRuntime| {
            let state: NodeState = {
                let Some(entry) = runtime_ref.get_memos().get(idx) else {
                    return MemoEvalPrep::Clean;
                };
                if entry.get_generation() != slot.get_generation() || !entry.get_alive() {
                    return MemoEvalPrep::Clean;
                }
                entry.get_state()
            };
            match state {
                NodeState::Clean => MemoEvalPrep::Clean,
                NodeState::Dirty => match stage_memo_compute(runtime_ref, id) {
                    Some((compute, prev_value, owner_iso)) => {
                        MemoEvalPrep::Compute(compute, prev_value, owner_iso)
                    }
                    None => MemoEvalPrep::Clean,
                },
                NodeState::Check => {
                    if let Some(check_deps) = runtime_ref.collect_check_memos(idx) {
                        MemoEvalPrep::Check(check_deps)
                    } else {
                        runtime_ref.get_mut_memos()[idx].set_state(NodeState::Clean);
                        runtime_ref.bump_clean_epoch();
                        MemoEvalPrep::Clean
                    }
                }
            }
        },
        MemoEvalPrep::Clean,
    );
    let (compute, mut value_slot, owner_iso): StagedMemo = match prep {
        MemoEvalPrep::Clean => return false,
        MemoEvalPrep::Compute(compute, prev_value, owner_iso) => (compute, prev_value, owner_iso),
        MemoEvalPrep::Check(deps) => {
            if !verify_check_memos(deps) {
                with_runtime(
                    |render_target: &mut ReactiveRuntime| {
                        let cleaned: bool = if let Some(entry) =
                            render_target.get_mut_memos().get_mut(idx)
                            && entry.get_generation() == slot.get_generation()
                            && entry.get_alive()
                        {
                            entry.set_state(NodeState::Clean);
                            true
                        } else {
                            false
                        };
                        if cleaned {
                            render_target.bump_clean_epoch();
                        }
                    },
                    (),
                );
                return false;
            }
            let Some(staged_memo) = with_runtime(
                |runtime_ref: &mut ReactiveRuntime| stage_memo_compute(runtime_ref, id),
                None,
            ) else {
                return false;
            };
            staged_memo
        }
    };
    let mut guard: TrackingGuard = TrackingGuard::new();
    let mut restore_guard: MemoRestoreGuard = MemoRestoreGuard::new(id, compute);
    let eval_opt: Option<bool> = match restore_guard.compute.as_mut() {
        Some(func) => run_memo_compute_isolated(func, owner_iso, &mut value_slot),
        None => None,
    };
    let restored_compute: Option<MemoComputeFn> = restore_guard.take();
    guard.disarm();
    match (eval_opt, restored_compute) {
        (Some(changed), Some(compute_fn)) => {
            with_runtime(
                |runtime_ref_secondary: &mut ReactiveRuntime| {
                    let _: bool = finish_memo_commit(
                        runtime_ref_secondary,
                        id,
                        compute_fn,
                        value_slot,
                        changed,
                    );
                },
                (),
            );
            changed
        }
        (_, compute_opt) => {
            with_runtime(
                |runtime_ref_primary: &mut ReactiveRuntime| {
                    runtime_ref_primary.abort_tracking();
                    if let Some(entry) = runtime_ref_primary.get_mut_memos().get_mut(idx)
                        && entry.get_generation() == slot.get_generation()
                        && entry.get_alive()
                    {
                        if let Some(func) = compute_opt {
                            entry.set_compute(Some(func));
                        }
                        entry.set_value(value_slot);
                    }
                },
                (),
            );
            false
        }
    }
}

/// Runs a single effect outside any `RefCell` borrow while tracking its dependencies via epoch mark-and-sweep.
///
/// # Arguments
///
/// - `EffectId` - Effect identifier to execute.
pub(crate) fn run_effect(id: EffectId) {
    let slot: SlotId = id.slot();
    let idx: usize = slot.as_usize();
    let staged_opt: Option<StagedEffect> = with_runtime(
        |runtime_ref: &mut ReactiveRuntime| {
            let (callback_fn, owner_isolation): StagedEffect = {
                let entry: &mut EffectEntry = runtime_ref.get_mut_effects().get_mut(idx)?;
                if entry.get_generation() != slot.get_generation() || !entry.get_alive() {
                    return None;
                }
                entry.set_scheduled(false);
                let cb: EffectCallback = entry.callback.take()?;
                let isolation: Option<ReactiveIsolationContext> = entry.owner_isolation.clone();
                (cb, isolation)
            };
            runtime_ref.bump_clean_epoch();
            if !runtime_ref.begin_tracking(SubscriberId::Effect(id)) {
                if let Some(entry) = runtime_ref.get_mut_effects().get_mut(idx) {
                    entry.set_callback(Some(callback_fn));
                }
                return None;
            }
            Some((callback_fn, owner_isolation))
        },
        None,
    );
    let Some((callback, owner_isolation)) = staged_opt else {
        return;
    };
    let mut guard: TrackingGuard = TrackingGuard::new();
    let mut restore_guard: EffectRestoreGuard = EffectRestoreGuard::new(id, callback);
    let Some(isolation_ctx) = owner_isolation else {
        if let Some(func) = restore_guard.callback.as_mut() {
            func();
        }
        let restored_cb: Option<EffectCallback> = restore_guard.take();
        guard.disarm();
        with_runtime(
            |render_target: &mut ReactiveRuntime| {
                if let Some(cb) = restored_cb
                    && let Some(entry) = render_target.get_mut_effects().get_mut(idx)
                    && entry.get_generation() == slot.get_generation()
                    && entry.get_alive()
                {
                    entry.set_callback(Some(cb));
                }
                render_target.finish_tracking();
            },
            (),
        );
        return;
    };
    let hooks: ReactiveHostHooks = active_host_hooks();
    let Some(run_hook) = hooks.get_run_isolated_in_context() else {
        if let Some(func) = restore_guard.callback.as_mut() {
            func();
        }
        let restored_cb: Option<EffectCallback> = restore_guard.take();
        guard.disarm();
        with_runtime(
            |render_target: &mut ReactiveRuntime| {
                if let Some(cb) = restored_cb
                    && let Some(entry) = render_target.get_mut_effects().get_mut(idx)
                    && entry.get_generation() == slot.get_generation()
                    && entry.get_alive()
                {
                    entry.set_callback(Some(cb));
                }
                render_target.finish_tracking();
            },
            (),
        );
        return;
    };
    let exec_res: Result<(), String> = run_hook(&isolation_ctx, &mut || {
        if let Some(func) = restore_guard.callback.as_mut() {
            func();
        }
    });
    let restored_cb: Option<EffectCallback> = restore_guard.take();
    guard.disarm();
    match exec_res {
        Ok(()) => {
            with_runtime(
                |render_target: &mut ReactiveRuntime| {
                    if let Some(cb) = restored_cb
                        && let Some(entry) = render_target.get_mut_effects().get_mut(idx)
                        && entry.get_generation() == slot.get_generation()
                        && entry.get_alive()
                    {
                        entry.set_callback(Some(cb));
                    }
                    render_target.finish_tracking();
                },
                (),
            );
        }
        Err(err_msg) => {
            with_runtime(
                |render_target: &mut ReactiveRuntime| {
                    if let Some(cb) = restored_cb
                        && let Some(entry) = render_target.get_mut_effects().get_mut(idx)
                        && entry.get_generation() == slot.get_generation()
                        && entry.get_alive()
                    {
                        entry.set_callback(Some(cb));
                    }
                    render_target.abort_tracking();
                },
                (),
            );
            if let Some(report_hook) = hooks.get_report_isolated_fault() {
                report_hook(&isolation_ctx, err_msg);
            }
        }
    }
}

/// Flushes all pending reactive effects in topological depth order when not inside a batch.
pub(crate) fn flush_effects() {
    if !has_pending_effects_fast() {
        return;
    }
    if is_host_flush_deferred() {
        notify_host_flush_deferred();
        return;
    }
    let mut step: FlushStep = with_runtime(
        |runtime_ref: &mut ReactiveRuntime| {
            if runtime_ref.get_batch_depth() > 0
                || runtime_ref.get_flushing()
                || runtime_ref.get_pending_effects().is_empty()
            {
                return FlushStep::Done;
            }
            runtime_ref.set_flushing(true);
            runtime_ref.drain_pending_flush_step(Vec::new())
        },
        FlushStep::Done,
    );
    if matches!(step, FlushStep::Done) {
        return;
    }
    let mut flush_guard: FlushGuard = FlushGuard::new();
    let mut reusable_batch: Vec<(u32, EffectId)> = Vec::new();
    let mut iterations: usize = 0;
    loop {
        match step {
            FlushStep::Done => break,
            FlushStep::Single(eff_id) => {
                run_effect(eff_id);
            }
            FlushStep::Batch(mut batch, is_sorted) => {
                if !is_sorted {
                    if batch.len() <= FLUSH_INSERTION_SORT_MAX {
                        let len: usize = batch.len();
                        for i in 1..len {
                            let item: (u32, EffectId) = batch[i];
                            let mut j: usize = i;
                            while j > 0 && batch[j - 1].0 > item.0 {
                                batch[j] = batch[j - 1];
                                j -= 1;
                            }
                            batch[j] = item;
                        }
                    } else {
                        batch.sort_unstable_by_key(|pair: &(u32, EffectId)| {
                            (pair.0, pair.1.slot().get_index())
                        });
                    }
                }
                run_host_flush_batch(&mut || {
                    for (_, eff_id) in batch.drain(..) {
                        run_effect(eff_id);
                    }
                });
                reusable_batch = batch;
            }
        }
        iterations += 1;
        if iterations >= MAX_FLUSH_ITERATIONS {
            with_runtime(
                |render_target: &mut ReactiveRuntime| {
                    if reusable_batch.capacity()
                        > render_target.get_flush_batch_scratch().capacity()
                    {
                        render_target.set_flush_batch_scratch(reusable_batch);
                    }
                    render_target.set_flushing(false);
                },
                (),
            );
            flush_guard.disarm();
            break;
        }
        let passed_batch: Vec<(u32, EffectId)> = take(&mut reusable_batch);
        step = with_runtime(
            |raytrace_val: &mut ReactiveRuntime| {
                raytrace_val.drain_pending_flush_step(passed_batch)
            },
            FlushStep::Done,
        );
    }
    flush_guard.disarm();
}

/// Coalesces multiple signal writes inside `operation` into a single reactive flush pass.
///
/// # Arguments
///
/// - `CallbackFn` - Closure executing reactive writes.
///
/// # Returns
///
/// - `ReturnValue` - Value returned by `operation`.
pub(crate) fn batch<CallbackFn, ReturnValue>(operation: CallbackFn) -> ReturnValue
where
    CallbackFn: FnOnce() -> ReturnValue,
{
    let mut batch_guard: BatchGuard = BatchGuard::enter();
    let result: ReturnValue = operation();
    let should_flush: bool = batch_guard.finish();
    if should_flush {
        flush_effects();
    }
    result
}

/// Executes `operation` without tracking any reactive signal or memo reads (panic-safe and nested-`with_ref` safe).
///
/// # Arguments
///
/// - `CallbackFn` - Closure whose reactive reads should remain untracked.
///
/// # Returns
///
/// - `ReturnValue` - Value returned by `operation`.
pub(crate) fn untracked<CallbackFn, ReturnValue>(operation: CallbackFn) -> ReturnValue
where
    CallbackFn: FnOnce() -> ReturnValue,
{
    let _guard: UntrackedGuard = UntrackedGuard::enter();
    operation()
}

/// Registers a cleanup callback on the currently active reactive scope.
///
/// # Arguments
///
/// - `CallbackFn` - Cleanup callback executed once when the active scope disposes.
pub(crate) fn on_cleanup<CallbackFn>(cleanup: CallbackFn)
where
    CallbackFn: FnOnce() + 'static,
{
    with_runtime(
        |runtime_ref: &mut ReactiveRuntime| {
            runtime_ref.register_cleanup(cleanup);
        },
        (),
    );
}

/// Returns diagnostic statistics for the current thread's reactive runtime.
///
/// # Returns
///
/// - `ReactiveStats` - Snapshot of live signals, memos, effects, scopes, and clock.
#[must_use]
pub(crate) fn reactive_stats() -> ReactiveStats {
    with_runtime_ref(
        |runtime_ref: &ReactiveRuntime| runtime_ref.stats(),
        ReactiveStats::default(),
    )
}

/// Returns edge slab and arena capacity metrics for the current thread's reactive runtime.
///
/// # Returns
///
/// - `ReactiveGraphMetrics` - Snapshot of live edge count, total edge allocations, and arena capacities.
#[must_use]
pub(crate) fn reactive_graph_metrics() -> ReactiveGraphMetrics {
    with_runtime_ref(
        |runtime_ref: &ReactiveRuntime| runtime_ref.graph_metrics(),
        ReactiveGraphMetrics::default(),
    )
}

/// Returns the active per-thread reactive runtime epoch incremented on every `reset_reactive_runtime`.
///
/// # Returns
///
/// - `u64` - Active monotonic runtime epoch (`0` if thread-local storage is tearing down).
#[inline]
#[must_use]
pub(crate) fn current_runtime_epoch() -> u64 {
    RUNTIME_EPOCH.try_with(Cell::get).unwrap_or(0)
}

/// Resets the current thread's reactive runtime to an empty slim cold-start state.
pub(crate) fn reset_reactive_runtime() {
    let _: Result<(), _> = RUNTIME_EPOCH.try_with(|epoch: &Cell<u64>| {
        let next: u64 = epoch.get().wrapping_add(1).max(1);
        epoch.set(next);
    });
    let hooks: ReactiveHostHooks = active_host_hooks();
    if let Some(on_reset) = hooks.get_on_runtime_reset() {
        on_reset();
    }
    let _: bool = set_tracking_active(false);
    set_has_pending_effects(false);
    let _: Result<(), _> = REF_BORROW_DEPTH.try_with(|depth: &Cell<u32>| {
        depth.set(0);
    });
    let _: Result<(), _> = PENDING_REF_TRACKS.try_with(|cell: &RefCell<Vec<DependencyId>>| {
        if let Ok(mut pending) = cell.try_borrow_mut() {
            pending.clear();
        }
    });
    with_runtime(
        |runtime_ref: &mut ReactiveRuntime| {
            let next_gen: u32 = runtime_ref.next_epoch_generation();
            let mut fresh: ReactiveRuntime = ReactiveRuntime::default();
            let _: &mut ReactiveRuntime = fresh.set_initial_generation(next_gen);
            *runtime_ref = fresh;
        },
        (),
    );
}
