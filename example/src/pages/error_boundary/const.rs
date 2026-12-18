pub(crate) const EB_PAGE_TITLE: &str = "Error Boundary & Fault Isolation";
pub(crate) const EB_PAGE_SUBTITLE: &str = "Zero-cost happy-path scene-tree panic boundaries isolating Mount, Reactive Effect, Event Handler, and Canvas Paint crashes with circuit-breaker recovery.";
pub(crate) const EB_SIBLING_TITLE: &str = "Sibling Health Probe (Outside All Boundaries)";
pub(crate) const EB_SIBLING_SUBTITLE: &str =
    "Crashing any card below never freezes, corrupts, or unmounts surrounding UI controls.";
pub(crate) const EB_BTN_PING_SIBLING: &str = "Ping Sibling (+1)";
pub(crate) const EB_BTN_RESET_ALL: &str = "Reset All Boundaries";
pub(crate) const EB_CARD_MOUNT_TITLE: &str = "1. Mount Panic Isolation";
pub(crate) const EB_CARD_MOUNT_SUB: &str =
    "Catches panics during subtree construction and cleans up partial scopes atomically.";
pub(crate) const EB_CARD_EFFECT_TITLE: &str = "2. Reactive Effect Panic Isolation";
pub(crate) const EB_CARD_EFFECT_SUB: &str =
    "Isolates reactive Signal/Effect failures without breaking outside subscriptions.";
pub(crate) const EB_CARD_EVENT_TITLE: &str = "3. Event Handler Panic Isolation";
pub(crate) const EB_CARD_EVENT_SUB: &str =
    "Catches pointer/click/key handler panics and replaces only the faulted widget.";
pub(crate) const EB_CARD_CANVAS_TITLE: &str = "4. Canvas Paint & DisplayList Rollback";
pub(crate) const EB_CARD_CANVAS_SUB: &str =
    "Rolls back mid-paint draw commands & clips atomically with zero blank frames.";
pub(crate) const EB_CARD_NESTED_TITLE: &str = "5. Nested Boundary Isolation & Circuit Breaker";
pub(crate) const EB_CARD_NESTED_SUB: &str =
    "Inner faults stay contained inside the inner boundary while outer controls remain live.";
pub(crate) const EB_CARD_LOG_TITLE: &str = "Live Fault Telemetry & Forensics Log";
pub(crate) const EB_CARD_LOG_SUB: &str = "Structured FaultRecord events reported by on_error hooks (cold-path panic forensics preserved).";
pub(crate) const EB_BTN_CRASH_MOUNT: &str = "Crash Mount";
pub(crate) const EB_BTN_DISARM_MOUNT: &str = "Disarm Mount Crash";
pub(crate) const EB_BTN_EFFECT_INC: &str = "Step Effect (+1)";
pub(crate) const EB_BTN_CRASH_EFFECT: &str = "Crash Effect";
pub(crate) const EB_BTN_EVENT_SAFE: &str = "Safe Click (+1)";
pub(crate) const EB_BTN_CRASH_EVENT: &str = "Crash Click";
pub(crate) const EB_BTN_CRASH_CANVAS: &str = "Crash Canvas Paint";
pub(crate) const EB_BTN_PING_OUTER: &str = "Ping Outer (+1)";
pub(crate) const EB_BTN_CRASH_OUTER: &str = "Crash Outer";
pub(crate) const EB_BTN_CRASH_INNER: &str = "Crash Inner Only";
pub(crate) const EB_SCOPE_MOUNT: &str = "showcase-mount-boundary";
pub(crate) const EB_SCOPE_EFFECT: &str = "showcase-effect-boundary";
pub(crate) const EB_SCOPE_EVENT: &str = "showcase-event-boundary";
pub(crate) const EB_SCOPE_CANVAS: &str = "showcase-canvas-boundary";
pub(crate) const EB_SCOPE_OUTER: &str = "showcase-outer-boundary";
pub(crate) const EB_SCOPE_INNER: &str = "showcase-inner-boundary";
pub(crate) const EB_PANIC_MOUNT_MSG: &str =
    "Simulated ComponentMount panic inside protected subtree";
pub(crate) const EB_PANIC_EFFECT_MSG: &str = "Simulated ReactiveEffect panic on threshold >= 3";
pub(crate) const EB_PANIC_EVENT_MSG: &str = "Simulated EventHandler click panic inside boundary";
pub(crate) const EB_PANIC_CANVAS_MSG: &str = "Simulated Canvas Paint panic mid-DisplayList clip";
pub(crate) const EB_PANIC_OUTER_MSG: &str = "Simulated Outer boundary panic";
pub(crate) const EB_PANIC_INNER_MSG: &str = "Simulated Inner nested boundary panic";
pub(crate) const EB_HEALTHY_BADGE: &str = "Healthy";
pub(crate) const EB_MODE_UNWIND_BADGE: &str = "Isolation: panic=unwind (Native)";
pub(crate) const EB_MODE_ABORT_BADGE: &str = "Isolation: Typed Fault Channel (panic=abort)";
pub(crate) const EB_INNER_HEALTHY_TEXT: &str =
    "Inner nested widget is healthy and isolated from the outer boundary.";
pub(crate) const EB_LOG_EMPTY: &str =
    "No faults intercepted yet. Trigger any crash card above to observe live isolation.";
pub(crate) const EB_CANVAS_HEIGHT: f32 = 84.0;
pub(crate) const EB_LOG_MAX_ENTRIES: usize = 8;
