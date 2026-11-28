/// Route path for the virtualized order list view.
pub const ORDER_ROUTE_LIST: &str = "/orders";
/// Route path for the order quantity editor view.
pub const ORDER_ROUTE_EDIT: &str = "/orders/edit";
/// Stable `test_id` for the order list heading.
pub const ORDER_TEST_ID_HEADING: &str = "orders.heading";
/// Stable `test_id` for the virtualized order list container.
pub const ORDER_TEST_ID_LIST: &str = "orders.list";
/// Stable `test_id` for the first demo order row (`demo-001`).
pub const ORDER_TEST_ID_ROW_DEMO_001: &str = "orders.row.demo-001";
/// Stable `test_id` for the first demo order quantity label.
pub const ORDER_TEST_ID_ROW_DEMO_001_QTY: &str = "orders.row.demo-001.qty";
/// Stable `test_id` for the first demo order Edit button.
pub const ORDER_TEST_ID_ROW_DEMO_001_OPEN: &str = "orders.row.demo-001.open";
/// Stable `test_id` for the off-screen unmounted virtual row placeholder.
pub const ORDER_TEST_ID_ROW_UNMOUNTED: &str = "orders.row.demo-099";
/// Stable `test_id` for the sensitive API token password input used for redaction audits.
pub const ORDER_TEST_ID_API_TOKEN: &str = "orders.api_token";
/// Stable `test_id` for the editor heading.
pub const ORDER_TEST_ID_EDITOR_HEADING: &str = "orders.editor.heading";
/// Stable `test_id` for the quantity input in the order editor.
pub const ORDER_TEST_ID_EDITOR_QTY_INPUT: &str = "orders.editor.qty_input";
/// Default `test_id` for the Save button in the order editor.
pub const ORDER_TEST_ID_EDITOR_SAVE: &str = "orders.editor.save";
/// Stable `test_id` for the Back-to-Orders button in the order editor.
pub const ORDER_TEST_ID_EDITOR_BACK: &str = "orders.editor.back";
/// Stable `test_id` for the async save status indicator in the order editor.
pub const ORDER_TEST_ID_EDITOR_STATUS: &str = "orders.editor.status";
/// Stable `test_id` for the occlusion modal blocker overlay.
pub const ORDER_TEST_ID_MODAL_BLOCKER: &str = "orders.modal.blocker";
/// Canonical fixture name stored in `UiE2eFixtureMeta`.
pub const ORDER_FIXTURE_NAME: &str = "fake-account-and-orders";
/// Canonical happy-path flow identifier.
pub const ORDER_FLOW_ID_EDIT_QTY: &str = "orders-edit-quantity-closed-loop";
/// Canonical status label shown once an async save completes.
pub const ORDER_STATUS_SAVED: &str = "Saved";
/// Canonical status label shown while an async save is in flight.
pub const ORDER_STATUS_SAVING: &str = "Saving...";
/// Canonical status label shown before any save occurs.
pub const ORDER_STATUS_IDLE: &str = "Idle";
/// Canonical status label shown when the user enters an invalid quantity.
pub const ORDER_STATUS_INVALID: &str = "Invalid quantity";
/// Canonical heading text while the order list is still loading.
pub const ORDER_HEADING_LOADING: &str = "Loading Orders...";
/// Canonical heading text once the order list finishes loading.
pub const ORDER_HEADING_READY: &str = "Orders";

pub(crate) const ORDER_ENTRY_NAME: &str = "orders-workspace";
pub(crate) const ORDER_ADAPTER_HEADLESS: &str = "headless";
pub(crate) const ORDER_FIXTURE_RESET: &str = "before_each";
pub(crate) const ORDER_FIXTURE_CLEANUP: &str = "after_each";
pub(crate) const ORDER_SOURCE_LOC: &str = "automation/src/fixture/impl.rs";
pub(crate) const ORDER_COMPONENT_LIST: &str = "OrderList";
pub(crate) const ORDER_COMPONENT_ROW: &str = "OrderRow";
pub(crate) const ORDER_COMPONENT_EDIT_BTN: &str = "OrderEditButton";
pub(crate) const ORDER_COMPONENT_QTY_INPUT: &str = "OrderQtyInput";
pub(crate) const ORDER_COMPONENT_SAVE_BTN: &str = "OrderSaveButton";
pub(crate) const ORDER_COMPONENT_BACK_BTN: &str = "OrderBackButton";
pub(crate) const ORDER_COMPONENT_BLOCKER: &str = "OrderModalBlocker";
pub(crate) const ORDER_DEMO_KEY_001: &str = "demo-001";
pub(crate) const ORDER_DEMO_KEY_UNMOUNTED: &str = "demo-099";
pub(crate) const ORDER_A11Y_HEADING: &str = "Orders Heading";
pub(crate) const ORDER_A11Y_LIST: &str = "Orders Virtual List";
pub(crate) const ORDER_A11Y_API_TOKEN: &str = "Orders API Token";
pub(crate) const ORDER_A11Y_EDIT_BTN: &str = "Edit Order";
pub(crate) const ORDER_A11Y_QTY_INPUT: &str = "Order Quantity";
pub(crate) const ORDER_A11Y_SAVE_BTN: &str = "Save Order";
pub(crate) const ORDER_A11Y_BACK_BTN: &str = "Back to Orders";
pub(crate) const ORDER_A11Y_STATUS: &str = "Save Status";
pub(crate) const ORDER_A11Y_BLOCKER: &str = "Modal Blocker";
pub(crate) const ORDER_LABEL_EDIT: &str = "Edit";
pub(crate) const ORDER_LABEL_SAVE: &str = "Save Order";
pub(crate) const ORDER_LABEL_BACK: &str = "Back to Orders";
pub(crate) const ORDER_LABEL_BLOCKER: &str = "Overlay Blocking Action";
pub(crate) const ORDER_LABEL_UNMOUNTED: &str = "Unmounted Order Row";
pub(crate) const ORDER_PLACEHOLDER_QTY: &str = "Quantity";
pub(crate) const ORDER_PLACEHOLDER_TOKEN: &str = "API Secret Token";
pub(crate) const ORDER_SECRET_DEFAULT_VALUE: &str = "sk_live_order_secret_99";
pub(crate) const ORDER_STEP_LAUNCH: &str = "launch_orders";
pub(crate) const ORDER_STEP_WAIT_LIST: &str = "wait_orders_loaded";
pub(crate) const ORDER_STEP_OPEN_ROW: &str = "open_demo_001";
pub(crate) const ORDER_STEP_WAIT_EDITOR: &str = "wait_editor_qty";
pub(crate) const ORDER_STEP_CLEAR_QTY: &str = "clear_qty";
pub(crate) const ORDER_STEP_TYPE_QTY: &str = "type_qty_7";
pub(crate) const ORDER_STEP_SAVE: &str = "save_order";
pub(crate) const ORDER_STEP_WAIT_SAVED: &str = "wait_saved";
pub(crate) const ORDER_STEP_ASSERT_SAVED: &str = "assert_saved_status";
pub(crate) const ORDER_STEP_BACK: &str = "back_to_orders";
pub(crate) const ORDER_STEP_WAIT_ROW_BACK: &str = "wait_orders_return";
pub(crate) const ORDER_STEP_ASSERT_ROW_QTY: &str = "assert_demo_001_qty_7";
pub(crate) const ORDER_NEW_QTY_STR: &str = "7";
pub(crate) const ORDER_EXPECTED_ROW_QTY_STR: &str = "Qty: 7";
pub(crate) const ORDER_DEFAULT_VIRTUAL_ROWS: usize = 120;
pub(crate) const ORDER_ROW_HEIGHT_PX: f32 = 44.0;
pub(crate) const ORDER_VIEWPORT_WIDTH: u32 = 800;
pub(crate) const ORDER_VIEWPORT_HEIGHT: u32 = 640;
pub(crate) const ORDER_SEED_ROWS: [(&str, &str, u32); 6] = [
    ("demo-001", "Mechanical Keyboard Pro", 2),
    ("demo-002", "USB-C Studio Dock", 1),
    ("demo-003", "4K Reference Monitor", 3),
    ("demo-004", "Ergonomic Standing Desk", 1),
    ("demo-005", "Low-Latency Trackpad", 4),
    ("demo-006", "Acoustic Desk Mat", 5),
];
