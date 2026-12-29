use super::*;

/// Platform-portable opt-in frame phase timestamp marker (`Option<Instant>` natively, zero-sized on WASM).
#[cfg(not(target_arch = "wasm32"))]
pub(crate) type PhaseMark = Option<Instant>;

/// Platform-portable opt-in frame phase timestamp marker (`Option<f64>` `performance.now()` ms on WASM).
#[cfg(target_arch = "wasm32")]
pub(crate) type PhaseMark = Option<f64>;

/// Captured touch-selection handle drag anchor `(handle_kind, fixed_node, fixed_char, grab_offset_y)`.
pub(crate) type TouchSelectionHandleGrab = (TouchSelectionHandleKind, Option<NodeId>, usize, f32);

/// Touch-selection pointer-down hit-test outcome `(toolbar_action, handle_grab, consumed_inside, owner_node)`.
pub(crate) type TouchSelectionDownOutcome = (
    Option<TouchSelectionToolbarAction>,
    Option<TouchSelectionHandleGrab>,
    bool,
    NodeId,
);

/// Focused input escape/back dispatch outcome `(consumed, key_callback, blur_callbacks)`.
pub(crate) type InputEscapeOutcome = (
    bool,
    Option<(EventHandler, Event)>,
    Vec<(EventHandler, Event)>,
);

/// Key-down scene mutation outcome `(callbacks, next_caret_goal_x)`.
pub(crate) type KeyDownInputOutcome = (Vec<(EventHandler, Event)>, Option<Option<(NodeId, f32)>>);

/// Cached guest UTF-16 IME context `(text, sel_utf16_start, sel_utf16_len)`.
pub(crate) type GuestImeContext = (String, usize, usize);

/// Thread-safe pending guest IME context update slot (`Some(Some(ctx))` to sync, `Some(None)` to clear).
pub(crate) type PendingGuestImeContextSlot = Arc<RwLock<Option<Option<GuestImeContext>>>>;

/// Drained guest bridge batch `(window_commands, updater_commands, ime_context_update)`.
pub(crate) type GuestBridgeDrainBatch = (
    Vec<WindowCommand>,
    Vec<GuestUpdaterCommand>,
    Option<Option<GuestImeContext>>,
);

/// Thread-safe map of active guest HTTP request cancellation flags keyed by `request_id`.
pub(crate) type GuestHttpCancelMap = Arc<RwLock<HashMap<u64, Arc<AtomicBool>>>>;

/// Thread-safe queue of completed asynchronous guest host events.
pub(crate) type GuestHostEventQueue = Arc<RwLock<Vec<GuestHostEvent>>>;

/// Snapshot of guest HTTP bridge state `(cancel_map, event_queue, custom_handler)`.
pub(crate) type GuestHttpStartContext = (
    GuestHttpCancelMap,
    GuestHostEventQueue,
    Option<ReleaseHttpHandler>,
);

/// Callback capturing native application state into a `GuestSwapEnvelope` before transitioning to a Full-App WASM guest.
pub type NativeStateSnapshotHook = Rc<dyn Fn() -> GuestSwapEnvelope>;

/// Callback restoring a `GuestSwapEnvelope` back into the compiled-in native shell after guest rollback or unload.
pub type NativeStateRestoreHook = Rc<dyn Fn(GuestSwapEnvelope) -> Result<(), GuestAbiError>>;

/// Callback handling structured `GuestUpdaterCommand` actions sent from an active Full-App WASM guest to the host shell.
pub type GuestUpdaterCommandHook = Rc<dyn Fn(GuestUpdaterCommand)>;
