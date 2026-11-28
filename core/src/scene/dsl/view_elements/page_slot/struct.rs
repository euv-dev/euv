use super::*;

/// Schema anchor for built-in `view!` element `page_slot` — Surgically updatable page-level dynamic OTA/WASM route slot.
#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
pub struct PageSlotElement;
