use super::*;

/// Default healthy `ErrorBoundary` configured with standard history and trip limits.
impl Default for ErrorBoundary {
    /// Creates a default healthy `ErrorBoundary`.
    ///
    /// # Returns
    ///
    /// - `Self` - Healthy error boundary using default limits.
    fn default() -> Self {
        Self::with_limits(
            FAULT_DEFAULT_SCOPE,
            DEFAULT_MAX_CONSECUTIVE_FAULTS,
            DEFAULT_FAULT_HISTORY_LIMIT,
        )
    }
}

/// Fault-isolation execution, recovery, and telemetry methods for `ErrorBoundary`.
impl ErrorBoundary {
    /// Creates a named `ErrorBoundary` with default consecutive-fault and history limits.
    ///
    /// # Arguments
    ///
    /// - `NameType` - Diagnostic boundary name.
    ///
    /// # Returns
    ///
    /// - `Self` - Healthy named error boundary.
    #[must_use]
    pub fn named<NameType>(name: NameType) -> Self
    where
        NameType: Into<String>,
    {
        Self::with_limits(
            name,
            DEFAULT_MAX_CONSECUTIVE_FAULTS,
            DEFAULT_FAULT_HISTORY_LIMIT,
        )
    }

    /// Returns `true` when the active build supports Rust stack unwinding (`panic = "unwind"`).
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when `catch_unwind` can intercept panics; `false` under `panic = "abort"`.
    #[must_use]
    pub const fn is_panic_unwind_supported() -> bool {
        cfg!(panic = "unwind")
    }

    /// Reports a fault directly to the innermost enclosing error boundary without requiring stack unwinding.
    ///
    /// # Arguments
    ///
    /// - `FaultOrigin` - Runtime execution phase where the fault originated.
    /// - `String` - Human-readable fault diagnostic message.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when an active enclosing error boundary accepted the fault.
    pub fn report_active_fault(origin: FaultOrigin, message: String) -> bool {
        report_active_error_boundary_fault(origin, message)
    }

    /// Runs `operation` inside `catch_unwind` with panic forensics installed, returning `Err(message)` on panic.
    ///
    /// # Arguments
    ///
    /// - `CallbackFn` - Closure to execute safely.
    ///
    /// # Returns
    ///
    /// - `Result<ReturnValue, String>` - Closure result or extracted panic payload message.
    pub fn run_isolated<CallbackFn, ReturnValue>(
        operation: CallbackFn,
    ) -> Result<ReturnValue, String>
    where
        CallbackFn: FnOnce() -> ReturnValue,
    {
        run_isolated(operation)
    }

    /// Executes `operation` with `tripper` pushed as the active enclosing error boundary on this thread.
    ///
    /// # Arguments
    ///
    /// - `Rc<ErrorBoundaryTripper>` - Active boundary tripper.
    /// - `CallbackFn` - Protected closure to execute.
    ///
    /// # Returns
    ///
    /// - `ReturnValue` - Value returned by `operation`.
    pub fn with_active_tripper<CallbackFn, ReturnValue>(
        tripper: Rc<ErrorBoundaryTripper>,
        operation: CallbackFn,
    ) -> ReturnValue
    where
        CallbackFn: FnOnce() -> ReturnValue,
    {
        with_active_error_boundary(tripper, operation)
    }

    /// Captures the innermost active error boundary as a type-erased token for external bridge hooks.
    ///
    /// # Returns
    ///
    /// - `Option<Rc<dyn Any>>` - Type-erased `Rc<ErrorBoundaryTripper>` token if an error boundary is active.
    #[must_use]
    pub fn current_isolation_token() -> Option<Rc<dyn Any>> {
        current_active_error_boundary()
            .map(|tripper: Rc<ErrorBoundaryTripper>| -> Rc<dyn Any> { tripper })
    }

    /// Runs `operation` isolated inside the boundary identified by `token`, returning `Err(message)` on panic.
    ///
    /// # Arguments
    ///
    /// - `&Rc<dyn Any>` - Token returned by `current_isolation_token`.
    /// - `&mut dyn FnMut()` - Borrowed closure to execute inside the boundary.
    ///
    /// # Returns
    ///
    /// - `Result<(), String>` - `Ok(())` on normal completion or `Err(message)` on panic.
    pub fn run_isolated_with_token(
        token: &Rc<dyn Any>,
        operation: &mut dyn FnMut(),
    ) -> Result<(), String> {
        let Some(tripper) = Rc::clone(token).downcast::<ErrorBoundaryTripper>().ok() else {
            return run_isolated(operation);
        };
        if tripper.is_disposed() {
            return Ok(());
        }
        with_active_error_boundary(tripper, || run_isolated(operation))
    }

    /// Trips the boundary identified by `token` with `origin` and `message` unless disposed.
    ///
    /// # Arguments
    ///
    /// - `&Rc<dyn Any>` - Token returned by `current_isolation_token`.
    /// - `FaultOrigin` - Runtime phase where the fault occurred.
    /// - `String` - Diagnostic fault message.
    pub fn report_fault_with_token(token: &Rc<dyn Any>, origin: FaultOrigin, message: String) {
        if let Ok(tripper) = Rc::clone(token).downcast::<ErrorBoundaryTripper>()
            && !tripper.is_disposed()
        {
            tripper.trip(origin, message);
        }
    }

    /// Reports a cleanup fault to the currently active error boundary, if any.
    ///
    /// # Arguments
    ///
    /// - `String` - Extracted cleanup panic message.
    pub fn report_cleanup_fault(message: String) {
        let _: bool = report_active_error_boundary_fault(FaultOrigin::UserCallback, message);
    }

    /// Clears thread-local active error boundary stacks and pending paint faults.
    pub fn reset_thread_tls() {
        reset_error_boundary_tls();
    }

    /// Returns the emergency fallback text prefix emitted when a boundary fallback builder itself panics.
    ///
    /// # Returns
    ///
    /// - `&'static str` - Emergency fallback message prefix.
    #[must_use]
    pub const fn emergency_prefix() -> &'static str {
        ERROR_BOUNDARY_EMERGENCY_PREFIX
    }

    /// Creates a named `ErrorBoundary` with explicit consecutive-fault trip threshold and history capacity.
    ///
    /// # Arguments
    ///
    /// - `NameType` - Diagnostic boundary name.
    /// - `u32` - Consecutive panic threshold triggering `ErrorBoundaryState::Tripped` (clamped to `>= 1`).
    /// - `usize` - Maximum number of recent `FaultRecord` items kept in memory.
    ///
    /// # Returns
    ///
    /// - `Self` - Configured healthy error boundary.
    #[must_use]
    pub fn with_limits<NameType>(
        name: NameType,
        max_consecutive_faults: u32,
        history_limit: usize,
    ) -> Self
    where
        NameType: Into<String>,
    {
        Self {
            name: name.into(),
            state: ErrorBoundaryState::Healthy,
            max_consecutive_faults: max_consecutive_faults.max(1),
            history_limit,
            total_faults: 0,
            consecutive_faults: 0,
            recoveries: 0,
            successful_invocations: 0,
            next_sequence: 1,
            history: VecDeque::with_capacity(history_limit.min(DEFAULT_FAULT_HISTORY_LIMIT)),
        }
    }

    /// Executes `operation` inside `catch_unwind`, updating fault telemetry and returning a structured `FaultRecord` on panic.
    ///
    /// # Arguments
    ///
    /// - `FaultOrigin` - Runtime site category for fault attribution.
    /// - `&str` - Component, effect, or task scope label.
    /// - `u64` - Monotonic timestamp in milliseconds.
    /// - `CallbackFn` - Protected closure to execute.
    ///
    /// # Returns
    ///
    /// - `Result<ReturnValue, FaultRecord>` - Operation return value or captured fault record.
    pub fn guard<CallbackFn, ReturnValue>(
        &mut self,
        origin: FaultOrigin,
        scope: &str,
        timestamp_ms: u64,
        operation: CallbackFn,
    ) -> Result<ReturnValue, FaultRecord>
    where
        CallbackFn: FnOnce() -> ReturnValue,
    {
        match run_isolated(operation) {
            Ok(value) => {
                self.record_success();
                Ok(value)
            }
            Err(message) => Err(self.record_fault(origin, scope, message, timestamp_ms)),
        }
    }

    /// Records a successful guarded execution, resetting consecutive faults when the boundary is not tripped.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable error boundary reference.
    pub fn record_success(&mut self) {
        let next_ok: u64 = self.get_successful_invocations().saturating_add(1);
        self.set_successful_invocations(next_ok);
        if self.get_state() != ErrorBoundaryState::Tripped {
            self.set_consecutive_faults(0);
            self.set_state(ErrorBoundaryState::Healthy);
        }
    }

    /// Records an intercepted panic message directly into fault telemetry and ring history.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable error boundary reference.
    /// - `FaultOrigin` - Runtime site category for fault attribution.
    /// - `&str` - Component, effect, or task scope label.
    /// - `String` - Extracted panic payload message.
    /// - `u64` - Monotonic timestamp in milliseconds.
    ///
    /// # Returns
    ///
    /// - `FaultRecord` - Newly appended structured fault record.
    pub fn record_fault(
        &mut self,
        origin: FaultOrigin,
        scope: &str,
        message: String,
        timestamp_ms: u64,
    ) -> FaultRecord {
        let sequence: u64 = self.get_next_sequence();
        self.set_next_sequence(sequence.saturating_add(1));
        let next_total: u64 = self.get_total_faults().saturating_add(1);
        self.set_total_faults(next_total);
        let next_consecutive: u32 = self.get_consecutive_faults().saturating_add(1);
        self.set_consecutive_faults(next_consecutive);
        let next_state: ErrorBoundaryState =
            if next_consecutive >= self.get_max_consecutive_faults() {
                ErrorBoundaryState::Tripped
            } else {
                ErrorBoundaryState::Degraded
            };
        self.set_state(next_state);
        let scope_label: String = if scope.is_empty() {
            self.get_name().clone()
        } else {
            scope.to_string()
        };
        let record: FaultRecord =
            FaultRecord::new(sequence, origin, scope_label, message, timestamp_ms);
        let limit: usize = self.get_history_limit();
        if limit > 0 {
            let history: &mut VecDeque<FaultRecord> = self.get_mut_history();
            while history.len() >= limit {
                let _: Option<FaultRecord> = history.pop_front();
            }
            history.push_back(record.clone());
        }
        record
    }

    /// Executes `operation` under panic isolation, invoking `fallback` with the captured `FaultRecord` if it panics.
    ///
    /// # Arguments
    ///
    /// - `FaultOrigin` - Runtime site category for fault attribution.
    /// - `&str` - Component, effect, or task scope label.
    /// - `u64` - Monotonic timestamp in milliseconds.
    /// - `CallbackFn` - Protected primary closure.
    /// - `FallbackFn` - Recovery closure invoked with `&FaultRecord` on panic.
    ///
    /// # Returns
    ///
    /// - `ReturnValue` - Primary result or fallback recovery result.
    pub fn guard_or<CallbackFn, FallbackFn, ReturnValue>(
        &mut self,
        origin: FaultOrigin,
        scope: &str,
        timestamp_ms: u64,
        operation: CallbackFn,
        fallback: FallbackFn,
    ) -> ReturnValue
    where
        CallbackFn: FnOnce() -> ReturnValue,
        FallbackFn: FnOnce(&FaultRecord) -> ReturnValue,
    {
        match self.guard(origin, scope, timestamp_ms, operation) {
            Ok(value) => value,
            Err(record) => fallback(&record),
        }
    }

    /// Resets a `Degraded` or `Tripped` boundary back to `Healthy`, clearing its consecutive fault counter.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when the boundary transitioned out of a faulted state.
    pub fn recover(&mut self) -> bool {
        if self.get_state() == ErrorBoundaryState::Healthy && self.get_consecutive_faults() == 0 {
            return false;
        }
        self.set_state(ErrorBoundaryState::Healthy);
        self.set_consecutive_faults(0);
        let next_recoveries: u64 = self.get_recoveries().saturating_add(1);
        self.set_recoveries(next_recoveries);
        true
    }

    /// Returns `true` when the boundary has reached its consecutive-fault trip threshold.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when `state == ErrorBoundaryState::Tripped`.
    #[must_use]
    pub fn is_tripped(&self) -> bool {
        self.get_state() == ErrorBoundaryState::Tripped
    }

    /// Returns the most recently intercepted fault record, if any.
    ///
    /// # Returns
    ///
    /// - `Option<&FaultRecord>` - Latest fault record in the history ring.
    #[must_use]
    pub fn last_fault(&self) -> Option<&FaultRecord> {
        self.get_history().back()
    }

    /// Returns an ordered snapshot of all retained recent fault records (oldest first).
    ///
    /// # Returns
    ///
    /// - `Vec<FaultRecord>` - Retained fault history snapshot.
    #[must_use]
    pub fn recent_faults(&self) -> Vec<FaultRecord> {
        self.get_history().iter().cloned().collect()
    }

    /// Captures a compact copyable telemetry snapshot of this error boundary.
    ///
    /// # Returns
    ///
    /// - `ErrorBoundaryTelemetry` - Current health state and fault counters.
    #[must_use]
    pub fn telemetry(&self) -> ErrorBoundaryTelemetry {
        ErrorBoundaryTelemetry::new(
            self.get_state(),
            self.get_total_faults(),
            self.get_consecutive_faults(),
            self.get_recoveries(),
            self.get_successful_invocations(),
            self.get_history().len(),
        )
    }
}

/// Default configuration for scene-tree error boundaries.
impl Default for SceneErrorBoundaryConfig {
    /// Creates a default `SceneErrorBoundaryConfig`.
    ///
    /// # Returns
    ///
    /// - `Self` - Default scene error boundary configuration.
    fn default() -> Self {
        Self {
            name: FAULT_DEFAULT_SCOPE.to_string(),
            max_consecutive_faults: DEFAULT_MAX_CONSECUTIVE_FAULTS,
            history_limit: DEFAULT_FAULT_HISTORY_LIMIT,
            style: None,
            reset_key_ext: None,
            on_error: None,
        }
    }
}

/// Fluent builder methods for `SceneErrorBoundaryConfig`.
impl SceneErrorBoundaryConfig {
    /// Creates a named `SceneErrorBoundaryConfig` with standard circuit-breaker and history defaults.
    ///
    /// # Arguments
    ///
    /// - `NameType` - Logical boundary identifier.
    ///
    /// # Returns
    ///
    /// - `Self` - Configured scene error boundary options.
    #[must_use]
    pub fn named<NameType>(name: NameType) -> Self
    where
        NameType: Into<String>,
    {
        let mut cfg: Self = Self::default();
        cfg.set_name(name.into());
        cfg
    }

    /// Sets the consecutive-fault threshold before the boundary trips its circuit breaker.
    ///
    /// # Arguments
    ///
    /// - `Self` - Configuration value.
    /// - `u32` - Maximum consecutive faults (`>= 1`).
    ///
    /// # Returns
    ///
    /// - `Self` - Updated configuration.
    #[must_use]
    pub fn with_max_consecutive_faults(mut self, max_faults: u32) -> Self {
        self.set_max_consecutive_faults(max_faults.max(1));
        self
    }

    /// Attaches an isolated notification callback invoked whenever a fault is intercepted.
    ///
    /// # Arguments
    ///
    /// - `Self` - Configuration value.
    /// - `ErrorBoundaryNoticeFn` - Fault notification callback.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated configuration.
    #[must_use]
    pub fn with_on_error(mut self, on_error: ErrorBoundaryNoticeFn) -> Self {
        let Self { on_error: slot, .. } = &mut self;
        *slot = Some(on_error);
        self
    }

    /// Stores an opaque reset-key extension value used by bridge layers such as `euv-binding`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable configuration reference.
    /// - `Option<Rc<dyn Any>>` - Optional opaque reset-key payload.
    ///
    /// # Returns
    ///
    /// - `&mut Self` - Mutable configuration reference for chaining.
    pub fn set_reset_key_ext(&mut self, value: Option<Rc<dyn Any>>) -> &mut Self {
        let Self { reset_key_ext, .. } = self;
        *reset_key_ext = value;
        self
    }

    /// Returns a cloned handle to the opaque reset-key extension payload, if set.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Configuration reference.
    ///
    /// # Returns
    ///
    /// - `Option<Rc<dyn Any>>` - Stored opaque reset-key payload.
    #[must_use]
    pub fn reset_key_ext(&self) -> Option<Rc<dyn Any>> {
        let Self { reset_key_ext, .. } = self;
        reset_key_ext.clone()
    }

    /// Returns a cloned handle to the configured fault notification callback, if any.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Configuration reference.
    ///
    /// # Returns
    ///
    /// - `Option<ErrorBoundaryNoticeFn>` - Configured notification callback.
    #[must_use]
    pub fn on_error_callback(&self) -> Option<ErrorBoundaryNoticeFn> {
        let Self { on_error, .. } = self;
        on_error.clone()
    }
}

/// Recovery and telemetry operations exposed to scene error boundary fallbacks.
impl ErrorBoundaryRetryHandle {
    /// Creates a new `ErrorBoundaryRetryHandle`.
    ///
    /// # Arguments
    ///
    /// - `Rc<RefCell<ErrorBoundary>>` - Shared boundary state machine.
    /// - `ErrorBoundaryRecoverFn` - Recovery callback receiving `false` for `retry` and `true` for `reset_all`.
    /// - `Rc<Cell<bool>>` - Shared host disposal flag.
    ///
    /// # Returns
    ///
    /// - `Self` - Recovery handle.
    #[must_use]
    pub fn new(
        boundary: Rc<RefCell<ErrorBoundary>>,
        on_recover: ErrorBoundaryRecoverFn,
        disposed: Rc<Cell<bool>>,
    ) -> Self {
        Self {
            boundary,
            on_recover,
            disposed,
        }
    }

    /// Attempts to recover from a `Degraded` fault and remount the protected subtree.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Recovery handle reference.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when recovery was triggered; `false` if the boundary is disposed or `Tripped`.
    pub fn retry(&self) -> bool {
        let Self {
            boundary,
            on_recover,
            disposed,
        } = self;
        if disposed.get() {
            return false;
        }
        let allowed: bool = boundary
            .try_borrow()
            .map(|guard: Ref<'_, ErrorBoundary>| !guard.is_tripped())
            .unwrap_or(false);
        if !allowed {
            return false;
        }
        on_recover(false);
        true
    }

    /// Resets even a `Tripped` circuit breaker back to `Healthy` and remounts the protected subtree.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Recovery handle reference.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when reset was executed; `false` if the boundary is already disposed.
    pub fn reset_all(&self) -> bool {
        let Self {
            boundary,
            on_recover,
            disposed,
        } = self;
        if disposed.get() {
            return false;
        }
        if let Ok(mut guard) = boundary.try_borrow_mut() {
            let _: bool = guard.recover();
        }
        on_recover(true);
        true
    }

    /// Returns whether the boundary circuit breaker is currently `Tripped`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Recovery handle reference.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when `ErrorBoundaryState::Tripped`.
    #[must_use]
    pub fn is_tripped(&self) -> bool {
        let Self { boundary, .. } = self;
        boundary
            .try_borrow()
            .map(|guard: Ref<'_, ErrorBoundary>| guard.is_tripped())
            .unwrap_or(false)
    }

    /// Returns the latest telemetry snapshot of the underlying `ErrorBoundary`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Recovery handle reference.
    ///
    /// # Returns
    ///
    /// - `ErrorBoundaryTelemetry` - Current fault and recovery counters.
    #[must_use]
    pub fn telemetry(&self) -> ErrorBoundaryTelemetry {
        let Self { boundary, .. } = self;
        boundary
            .try_borrow()
            .map(|guard: Ref<'_, ErrorBoundary>| guard.telemetry())
            .unwrap_or_default()
    }

    /// Returns a snapshot of recent fault records retained by the boundary.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Recovery handle reference.
    ///
    /// # Returns
    ///
    /// - `Vec<FaultRecord>` - Ordered recent fault history.
    #[must_use]
    pub fn recent_faults(&self) -> Vec<FaultRecord> {
        let Self { boundary, .. } = self;
        boundary
            .try_borrow()
            .map(|guard: Ref<'_, ErrorBoundary>| guard.recent_faults())
            .unwrap_or_default()
    }
}

/// Boundary tripper operations linking mounted error boundaries to fault isolation domains.
impl ErrorBoundaryTripper {
    /// Creates a new `ErrorBoundaryTripper`.
    ///
    /// # Arguments
    ///
    /// - `Rc<Cell<bool>>` - Shared host disposal flag.
    /// - `Rc<RefCell<ErrorBoundary>>` - Shared error boundary state machine.
    /// - `ErrorBoundaryTripFn` - Fault-reporting callback.
    ///
    /// # Returns
    ///
    /// - `Self` - Constructed tripper.
    #[must_use]
    pub fn new(
        disposed: Rc<Cell<bool>>,
        boundary: Rc<RefCell<ErrorBoundary>>,
        trip_fn: ErrorBoundaryTripFn,
    ) -> Self {
        Self {
            disposed,
            boundary,
            trip_fn,
        }
    }

    /// Marks this boundary tripper as disposed so stale effects or events become O(1) no-ops.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Tripper reference.
    #[inline(always)]
    pub fn mark_disposed(&self) {
        let Self { disposed, .. } = self;
        disposed.set(true);
    }

    /// Returns whether this boundary host has already been disposed.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Tripper reference.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when disposed.
    #[must_use]
    #[inline(always)]
    pub fn is_disposed(&self) -> bool {
        let Self { disposed, .. } = self;
        disposed.get()
    }

    /// Trips the owning error boundary with `origin` and `message` unless already disposed.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Tripper reference.
    /// - `FaultOrigin` - Runtime execution phase where the panic occurred.
    /// - `String` - Extracted panic payload message.
    pub fn trip(&self, origin: FaultOrigin, message: String) {
        let Self {
            disposed, trip_fn, ..
        } = self;
        if disposed.get() {
            return;
        }
        let _: Result<(), String> = run_isolated(|| {
            trip_fn(origin, message);
        });
    }
}

/// Panic-safe RAII scope guard helpers for `ACTIVE_ERROR_BOUNDARY_STACK`.
impl ErrorBoundaryScopeGuard {
    /// Pushes `tripper` onto the thread-local active error boundary stack and arms the guard.
    ///
    /// # Arguments
    ///
    /// - `Rc<ErrorBoundaryTripper>` - Enclosing boundary tripper.
    ///
    /// # Returns
    ///
    /// - `Self` - Armed unwind guard popping `tripper` on drop.
    #[must_use]
    pub(crate) fn enter(tripper: Rc<ErrorBoundaryTripper>) -> Self {
        let pushed: bool = ACTIVE_ERROR_BOUNDARY_STACK
            .try_with(|stack: &RefCell<Vec<Rc<ErrorBoundaryTripper>>>| {
                if let Ok(mut entries) = stack.try_borrow_mut() {
                    entries.push(tripper);
                    true
                } else {
                    false
                }
            })
            .unwrap_or(false);
        if pushed {
            let _: Result<(), _> = HAS_ACTIVE_ERROR_BOUNDARY.try_with(|flag: &Cell<bool>| {
                flag.set(true);
            });
        }
        Self { pushed }
    }
}

/// Automatic stack pop restoring the previous enclosing error boundary on normal exit or unwind.
impl Drop for ErrorBoundaryScopeGuard {
    /// Pops the boundary frame pushed by `ErrorBoundaryScopeGuard::enter` and updates the fast-path flag.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable guard being dropped.
    fn drop(&mut self) {
        let Self { pushed } = self;
        if !*pushed {
            return;
        }
        let still_non_empty: bool = ACTIVE_ERROR_BOUNDARY_STACK
            .try_with(|stack: &RefCell<Vec<Rc<ErrorBoundaryTripper>>>| {
                if let Ok(mut entries) = stack.try_borrow_mut() {
                    let _: Option<Rc<ErrorBoundaryTripper>> = entries.pop();
                    !entries.is_empty()
                } else {
                    false
                }
            })
            .unwrap_or(false);
        let _: Result<(), _> = HAS_ACTIVE_ERROR_BOUNDARY.try_with(|flag: &Cell<bool>| {
            flag.set(still_non_empty);
        });
    }
}
