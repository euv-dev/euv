/// Marker text shown inside a checked checkbox box.
pub const CHECKBOX_MARK: &str = "x";

/// `EuvSwitch` pill track width in logical pixels.
pub const SWITCH_TRACK_WIDTH: f32 = 44.0;

/// `EuvSwitch` pill track height in logical pixels.
pub const SWITCH_TRACK_HEIGHT: f32 = 24.0;

/// Uniform inset between the `EuvSwitch` track edge and its thumb on all four sides.
pub const SWITCH_TRACK_INSET: f32 = 2.0;

/// `EuvSwitch` circular thumb diameter (`track height - 2 * inset`).
pub const SWITCH_THUMB_SIZE: f32 = SWITCH_TRACK_HEIGHT - SWITCH_TRACK_INSET * 2.0;

/// `EuvCheckbox` indicator box edge length in logical pixels.
pub const CHECKBOX_BOX_SIZE: f32 = 18.0;

/// Maximum `EuvCheckbox` corner radius so the rounded-square box never reads as a circular radio.
pub const CHECKBOX_MAX_RADIUS: f32 = 5.0;

/// Overlay stack identifier for the native input right-click context menu.
pub(crate) const INPUT_CTX_MENU_OVERLAY_NAME: &str = "EuvInputContextMenu";

/// Accessible label for the floating input context menu card.
pub(crate) const INPUT_CTX_MENU_A11Y: &str = "Input context menu";

/// Fixed width in logical pixels for the floating input context menu card.
pub(crate) const INPUT_CTX_MENU_WIDTH: f32 = 172.0;

/// Estimated height in logical pixels used to clamp the floating input context menu inside the viewport.
pub(crate) const INPUT_CTX_MENU_EST_HEIGHT: f32 = 148.0;

/// Uniform row height in logical pixels for input context menu items.
pub(crate) const INPUT_CTX_MENU_ITEM_HEIGHT: f32 = 32.0;

/// Minimum viewport edge margin in logical pixels for clamped input context menus.
pub(crate) const INPUT_CTX_MENU_MARGIN: f32 = 8.0;

/// Accessible and visible label for the Cut context menu action.
pub(crate) const INPUT_CTX_LABEL_CUT: &str = "Cut";

/// Accessible and visible label for the Copy context menu action.
pub(crate) const INPUT_CTX_LABEL_COPY: &str = "Copy";

/// Accessible and visible label for the Paste context menu action.
pub(crate) const INPUT_CTX_LABEL_PASTE: &str = "Paste";

/// Accessible and visible label for the Select All context menu action.
pub(crate) const INPUT_CTX_LABEL_SELECT_ALL: &str = "Select All";

/// Shortcut hint for Cut on macOS.
pub(crate) const INPUT_CTX_SHORTCUT_MAC_CUT: &str = "⌘X";

/// Shortcut hint for Cut on non-macOS platforms.
pub(crate) const INPUT_CTX_SHORTCUT_CUT: &str = "Ctrl+X";

/// Shortcut hint for Copy on macOS.
pub(crate) const INPUT_CTX_SHORTCUT_MAC_COPY: &str = "⌘C";

/// Shortcut hint for Copy on non-macOS platforms.
pub(crate) const INPUT_CTX_SHORTCUT_COPY: &str = "Ctrl+C";

/// Shortcut hint for Paste on macOS.
pub(crate) const INPUT_CTX_SHORTCUT_MAC_PASTE: &str = "⌘V";

/// Shortcut hint for Paste on non-macOS platforms.
pub(crate) const INPUT_CTX_SHORTCUT_PASTE: &str = "Ctrl+V";

/// Shortcut hint for Select All on macOS.
pub(crate) const INPUT_CTX_SHORTCUT_MAC_SELECT_ALL: &str = "⌘A";

/// Shortcut hint for Select All on non-macOS platforms.
pub(crate) const INPUT_CTX_SHORTCUT_SELECT_ALL: &str = "Ctrl+A";

/// Accessible label for the password visibility toggle when the field is currently masked.
pub(crate) const PASSWORD_TOGGLE_A11Y_SHOW: &str = "Show password";

/// Accessible label for the password visibility toggle when plaintext is currently visible.
pub(crate) const PASSWORD_TOGGLE_A11Y_HIDE: &str = "Hide password";

/// Vector icon canvas size in logical pixels for the password visibility toggle button.
pub(crate) const PASSWORD_TOGGLE_ICON_PX: f32 = 16.0;

/// Minimum clamped height in logical pixels for action nodes inside an input trailing slot.
pub(crate) const INPUT_TRAILING_MIN_BTN_HEIGHT: f32 = 24.0;
