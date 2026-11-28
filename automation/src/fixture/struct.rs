use super::*;

/// Single deterministic order record stored inside the Order List & Editor reference fixture.
#[derive(Clone, Data, Debug, Deserialize, Eq, New, PartialEq, Serialize)]
pub struct OrderRecord {
    /// Stable business key (e.g. `"demo-001"`).
    pub(crate) id: String,
    /// Human-readable product title.
    pub(crate) title: String,
    /// Authoritative integer order quantity.
    #[get(type(copy))]
    pub(crate) quantity: u32,
}

/// Fault-injection and timing configuration for `OrderWorkspaceFixture`.
#[derive(Clone, Data, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct OrderFixtureConfig {
    /// Stable `test_id` assigned to the Save button (override to simulate renamed-locator migrations).
    pub(crate) save_button_test_id: String,
    /// When `true`, clicking Save is a no-op so regression assertions catch broken persistence.
    #[get(type(copy))]
    pub(crate) break_save: bool,
    /// When `true`, mounts a high-z-index portal directly over the Save button to verify `OCCLUDED` detection.
    #[get(type(copy))]
    pub(crate) occlude_save_button: bool,
    /// Number of rendered frames before the initial `/orders` list transitions from loading to ready.
    #[get(type(copy))]
    pub(crate) load_delay_frames: u32,
    /// Number of rendered frames before clicking Save commits and reports `"Saved"`.
    #[get(type(copy))]
    pub(crate) save_delay_frames: u32,
    /// When `true`, duplicates `orders.row.demo-001.open` to exercise `AMBIGUOUS_LOCATOR`.
    #[get(type(copy))]
    pub(crate) duplicate_row_button: bool,
    /// Total logical virtual list row count exposed via virtual-scroll metadata.
    #[get(type(copy))]
    pub(crate) total_virtual_rows: usize,
    /// Secret value loaded into `orders.api_token` for snapshot and screenshot redaction verification.
    pub(crate) secret_api_token: String,
}

/// Internal pending asynchronous save operation ticked deterministically across frames.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct OrderPendingSave {
    /// Target order business key.
    pub(crate) order_id: String,
    /// Validated target quantity to persist once `remaining_frames` reaches zero.
    pub(crate) quantity: u32,
    /// Remaining rendered frames until save completion.
    pub(crate) remaining_frames: u32,
}

/// Internal authoritative host store backing the Order List & Editor fixture.
#[derive(Clone, Debug)]
pub(crate) struct OrderStoreState {
    /// Authoritative order records.
    pub(crate) records: Vec<OrderRecord>,
    /// Active route path (`"/orders"` or `"/orders/edit"`).
    pub(crate) active_route: String,
    /// Total number of committed save operations.
    pub(crate) save_count: u32,
    /// Remaining frames until initial `/orders` list load completes.
    pub(crate) load_remaining: u32,
    /// Optional in-flight asynchronous save countdown.
    pub(crate) pending_save: Option<OrderPendingSave>,
}

/// Shared host-side inspection handle for asserting authoritative business state alongside UI assertions.
#[derive(Clone, Debug)]
pub struct OrderStoreHandle {
    /// Authoritative mutable order store state shared with the mounted UI.
    pub(crate) inner: Rc<RefCell<OrderStoreState>>,
}

/// Frame-synchronized async ticker scene attached to `OrderWorkspaceFixture` so load/save delays advance on `step_frame()`.
#[derive(Clone, Debug)]
pub(crate) struct OrderAsyncTickerScene {
    /// Shared authoritative store state holding countdown timers.
    pub(crate) store: Rc<RefCell<OrderStoreState>>,
    /// Reactive loaded flag flipped once `load_remaining` hits zero.
    pub(crate) loaded_sig: Signal<bool>,
    /// Reactive save-status text updated once `pending_save` commits.
    pub(crate) status_sig: Signal<String>,
    /// Reactive store revision bumped after commits to refresh row quantities.
    pub(crate) revision_sig: Signal<u64>,
}

/// Grouped reactive UI signals shared across Order List and Editor route builders.
#[derive(Clone, Copy, Debug)]
pub(crate) struct OrderRouteSignals {
    /// Active route path signal (`"/orders"` or `"/orders/edit"`).
    pub(crate) route: Signal<String>,
    /// Currently selected order business key.
    pub(crate) selected_id: Signal<String>,
    /// Draft quantity input string inside the editor.
    pub(crate) draft_qty: Signal<String>,
    /// Save status label (`"Idle"`, `"Saving..."`, `"Saved"`, `"Invalid quantity"`).
    pub(crate) status: Signal<String>,
    /// Monotonic revision bumped whenever an order save commits.
    pub(crate) revision: Signal<u64>,
}

/// Deterministic Order List & Editor closed-loop E2E reference fixture and flow builder.
#[derive(Clone, Copy, Debug, Default)]
pub struct OrderWorkspaceFixture;
