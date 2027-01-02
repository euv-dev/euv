pub(crate) const KEY_NAME_ENTER: &str = "Enter";
pub(crate) const KEY_NAME_BACKSPACE: &str = "Backspace";
pub(crate) const KEY_NAME_DELETE: &str = "Delete";
pub(crate) const KEY_NAME_ESCAPE: &str = "Escape";
pub(crate) const KEY_NAME_BACK: &str = "Back";
pub(crate) const KEY_NAME_TAB: &str = "Tab";
pub(crate) const KEY_NAME_SPACE: &str = "Space";
pub(crate) const KEY_NAME_ARROW_LEFT: &str = "ArrowLeft";
pub(crate) const KEY_NAME_ARROW_RIGHT: &str = "ArrowRight";
pub(crate) const KEY_NAME_ARROW_UP: &str = "ArrowUp";
pub(crate) const KEY_NAME_ARROW_DOWN: &str = "ArrowDown";
pub(crate) const KEY_NAME_HOME: &str = "Home";
pub(crate) const KEY_NAME_END: &str = "End";
pub(crate) const KEY_NAME_PAGE_UP: &str = "PageUp";
pub(crate) const KEY_NAME_PAGE_DOWN: &str = "PageDown";
pub(crate) const HEADLESS_SETTLE_DT_SECS: f32 = 0.016;
pub(crate) const HEADLESS_SETTLE_MAX_FRAMES: usize = 240;
pub(crate) const HEADLESS_VIEWPORT_TOLERANCE_PX: f32 = 0.5;
pub(crate) const MOD_TOKEN_SHIFT: &str = "shift";
pub(crate) const MOD_TOKEN_CTRL: &str = "ctrl";
pub(crate) const MOD_TOKEN_CONTROL: &str = "control";
pub(crate) const MOD_TOKEN_OPTION: &str = "option";
pub(crate) const MOD_TOKEN_META: &str = "meta";
pub(crate) const MOD_TOKEN_COMMAND: &str = "command";
pub(crate) const MOD_TOKEN_SUPER: &str = "super";
pub(crate) const ERR_EMPTY_KEY_CHORD: &str = "Key chord must contain a non-empty key token";
pub(crate) const ERR_INVALID_DPR_TOL: &str =
    "Bounds tolerance must be a finite non-negative number";
pub(crate) const CLICK_AUDIT_DETAIL_OK: &str =
    "realistic click passed actionability, hold stability, and release checks";
pub(crate) const CLICK_AUDIT_DETAIL_NO_TARGET: &str =
    "no visible hit target found at realistic click coordinates";
pub(crate) const CLICK_AUDIT_DETAIL_HOLD_DRIFT: &str =
    "target drifted or became occluded during press-hold frames";
pub(crate) const CLICK_AUDIT_DETAIL_OCCLUDED: &str =
    "target occluded by an unrelated node before press";
