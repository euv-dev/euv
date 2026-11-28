use super::*;

/// Schema anchor for built-in `view!` element `slot` — Surgically updatable component-level dynamic OTA/WASM slot.
#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
pub struct SlotElement;
