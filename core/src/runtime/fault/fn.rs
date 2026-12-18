use super::*;

/// Extracts a human-readable message from an arbitrary Rust panic payload.
///
/// # Arguments
///
/// - `&(dyn Any + Send)` - Borrowed panic payload captured by `catch_unwind`.
///
/// # Returns
///
/// - `String` - Extracted panic string or a deterministic fallback message.
#[must_use]
pub(crate) fn extract_panic_message(payload: &(dyn Any + Send)) -> String {
    if let Some(static_message) = payload.downcast_ref::<&str>() {
        return (*static_message).to_string();
    }
    if let Some(owned_message) = payload.downcast_ref::<String>() {
        return owned_message.clone();
    }
    FAULT_UNKNOWN_PAYLOAD.to_string()
}

/// Runs `operation` inside `catch_unwind` and converts any panic payload into an extracted error string.
///
/// # Arguments
///
/// - `CallbackFn` - Closure executed inside panic isolation.
///
/// # Returns
///
/// - `Result<ReturnValue, String>` - `Ok(value)` on normal completion or `Err(message)` if `operation` panicked.
pub(crate) fn run_isolated<CallbackFn, ReturnValue>(
    operation: CallbackFn,
) -> Result<ReturnValue, String>
where
    CallbackFn: FnOnce() -> ReturnValue,
{
    install_panic_forensics_hook();
    match catch_unwind(AssertUnwindSafe(operation)) {
        Ok(value) => Ok(value),
        Err(payload) => Err(extract_panic_message(payload.as_ref())),
    }
}

/// Returns the innermost active scene error boundary tripper, using a 1-cycle fast path when none is active.
///
/// # Returns
///
/// - `Option<Rc<ErrorBoundaryTripper>>` - Enclosing boundary tripper, or `None` outside any error boundary.
#[must_use]
#[inline(always)]
pub(crate) fn current_active_error_boundary() -> Option<Rc<ErrorBoundaryTripper>> {
    let active: bool = HAS_ACTIVE_ERROR_BOUNDARY
        .try_with(Cell::get)
        .unwrap_or(false);
    if !active {
        return None;
    }
    ACTIVE_ERROR_BOUNDARY_STACK
        .try_with(|stack: &RefCell<Vec<Rc<ErrorBoundaryTripper>>>| {
            stack
                .try_borrow()
                .ok()
                .and_then(|entries: Ref<'_, Vec<Rc<ErrorBoundaryTripper>>>| entries.last().cloned())
        })
        .ok()
        .flatten()
}

/// Executes `operation` with `tripper` pushed as the innermost active scene error boundary.
///
/// # Arguments
///
/// - `Rc<ErrorBoundaryTripper>` - Boundary tripper to bind as active during `operation`.
/// - `CallbackFn` - Closure executed inside the error boundary scope.
///
/// # Returns
///
/// - `ReturnValue` - Value returned by `operation`.
pub(crate) fn with_active_error_boundary<CallbackFn, ReturnValue>(
    tripper: Rc<ErrorBoundaryTripper>,
    operation: CallbackFn,
) -> ReturnValue
where
    CallbackFn: FnOnce() -> ReturnValue,
{
    let _guard: ErrorBoundaryScopeGuard = ErrorBoundaryScopeGuard::enter(tripper);
    operation()
}

/// Reports a fault directly to the innermost active scene error boundary without unwinding.
///
/// Defers delivery to `PENDING_PAINT_FAULTS` while a `SceneTree` borrow is active so callers
/// inside paint hooks or `panic = "abort"` targets isolate faults cleanly.
///
/// # Arguments
///
/// - `FaultOrigin` - Runtime execution phase where the fault originated.
/// - `String` - Diagnostic fault message.
///
/// # Returns
///
/// - `bool` - `true` when an active non-disposed error boundary accepted the fault.
pub(crate) fn report_active_error_boundary_fault(origin: FaultOrigin, message: String) -> bool {
    let Some(tripper) = current_active_error_boundary() else {
        return false;
    };
    if tripper.is_disposed() {
        return false;
    }
    if is_scene_borrowed() {
        queue_pending_paint_fault(tripper, message);
    } else {
        tripper.trip(origin, message);
    }
    true
}

/// Queues a canvas paint panic for post-borrow boundary tripping once `PaintPass` releases `&SceneTree`.
///
/// # Arguments
///
/// - `Rc<ErrorBoundaryTripper>` - Enclosing boundary tripper owning the failed canvas node.
/// - `String` - Extracted panic payload message.
pub(crate) fn queue_pending_paint_fault(tripper: Rc<ErrorBoundaryTripper>, message: String) {
    let _: Result<(), _> = PENDING_PAINT_FAULTS.try_with(
        |queue: &RefCell<Vec<(Rc<ErrorBoundaryTripper>, String)>>| {
            if let Ok(mut items) = queue.try_borrow_mut() {
                items.push((tripper, message));
            }
        },
    );
    let _: Result<(), _> = HAS_PENDING_PAINT_FAULTS.try_with(|flag: &Cell<bool>| {
        flag.set(true);
    });
}

/// Returns `true` when one or more canvas paint faults await post-render boundary tripping.
///
/// # Returns
///
/// - `bool` - Whether deferred paint faults are queued.
#[must_use]
#[inline(always)]
pub(crate) fn has_pending_paint_faults() -> bool {
    HAS_PENDING_PAINT_FAULTS
        .try_with(Cell::get)
        .unwrap_or(false)
}

/// Drains all deferred canvas paint faults outside any `SceneTree` borrow and trips their boundaries.
///
/// # Returns
///
/// - `usize` - Number of boundaries tripped by drained paint faults.
pub(crate) fn drain_pending_paint_faults() -> usize {
    if !has_pending_paint_faults() {
        return 0;
    }
    let _: Result<(), _> = HAS_PENDING_PAINT_FAULTS.try_with(|flag: &Cell<bool>| {
        flag.set(false);
    });
    let drained: Vec<(Rc<ErrorBoundaryTripper>, String)> = PENDING_PAINT_FAULTS
        .try_with(|queue: &RefCell<Vec<(Rc<ErrorBoundaryTripper>, String)>>| {
            queue
                .try_borrow_mut()
                .map(
                    |mut items: RefMut<'_, Vec<(Rc<ErrorBoundaryTripper>, String)>>| {
                        take(&mut *items)
                    },
                )
                .unwrap_or_default()
        })
        .unwrap_or_default();
    let mut tripped: usize = 0;
    for (tripper, message) in drained.into_iter() {
        if !tripper.is_disposed() {
            tripper.trip(FaultOrigin::RenderHook, message);
            tripped = tripped.saturating_add(1);
        }
    }
    tripped
}

/// Clears thread-local error boundary stacks and pending paint faults on reactive runtime reset.
pub(crate) fn reset_error_boundary_tls() {
    let _: Result<(), _> = HAS_ACTIVE_ERROR_BOUNDARY.try_with(|flag: &Cell<bool>| {
        flag.set(false);
    });
    let _: Result<(), _> =
        ACTIVE_ERROR_BOUNDARY_STACK.try_with(|stack: &RefCell<Vec<Rc<ErrorBoundaryTripper>>>| {
            if let Ok(mut entries) = stack.try_borrow_mut() {
                entries.clear();
            }
        });
    let _: Result<(), _> = HAS_PENDING_PAINT_FAULTS.try_with(|flag: &Cell<bool>| {
        flag.set(false);
    });
    let _: Result<(), _> = PENDING_PAINT_FAULTS.try_with(
        |queue: &RefCell<Vec<(Rc<ErrorBoundaryTripper>, String)>>| {
            if let Ok(mut items) = queue.try_borrow_mut() {
                items.clear();
            }
        },
    );
}
