#[cfg(not(debug_assertions))]
pub(crate) const AI_SCHEMA_RELEASE_STRIPPED: &str = "stripped-in-release";
pub(crate) const AI_BRIDGE_STATUS_ACTIVE: &str = "dev-active";
pub(crate) const AI_BRIDGE_STATUS_OFF: &str = "0B-release";
pub(crate) const TOUCH_PAD_READY_TEXT: &str = "Pad Ready: touch inside (1-5 fingers, isolated)";
pub(crate) const TOUCH_PAD_CANVAS_HINT: &str = "Touch or drag with 1-5 fingers here";
pub(crate) const LAB_ITEM_VER: &str = "v0.45";
/// Native select refresh rate options on `/lab` (card-scoped demo).
pub(crate) const LAB_HZ_60: &str = "60 Hz Standard";
pub(crate) const LAB_HZ_120: &str = "120 Hz ProMotion";
pub(crate) const LAB_HZ_240: &str = "240 Hz Ultra";
pub(crate) const LAB_HZ_360: &str = "360 Hz+ Native";
