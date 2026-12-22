pub(crate) const A11Y_PAGE_TITLE: &str = "Accessibility (A11y) Lab";
pub(crate) const A11Y_PAGE_SUBTITLE: &str =
    "Cross-platform screen reader tree, modal focus trap, live regions, and preference controls";
pub(crate) const A11Y_CARD_FOCUS_TITLE: &str = "Focus Order & Modal Focus Trap";
pub(crate) const A11Y_CARD_FOCUS_SUB: &str =
    "Tab skips disabled controls, traps focus inside open modals, and restores focus on close";
pub(crate) const A11Y_CARD_LIVE_TITLE: &str = "Live Regions & Screen Reader Announcements";
pub(crate) const A11Y_CARD_LIVE_SUB: &str =
    "Verify Polite vs Assertive ARIA, VoiceOver, TalkBack, UIA, and AT-SPI2 announcements";
pub(crate) const A11Y_CARD_WIDGETS_TITLE: &str = "Semantic Widget Matrix";
pub(crate) const A11Y_CARD_WIDGETS_SUB: &str =
    "Checked, selected, expanded, range, and decorative-hidden states synchronized in A11yTree";
pub(crate) const A11Y_CARD_PREFS_TITLE: &str = "OS Preferences & Live Tree Inspector";
pub(crate) const A11Y_CARD_PREFS_SUB: &str =
    "Toggle Reduced Motion and High Contrast while inspecting the compiled accessibility tree";
pub(crate) const A11Y_BTN_PRIMARY_FOCUS: &str = "Primary Action";
pub(crate) const A11Y_BTN_DISABLED_DEMO: &str = "Disabled (Skipped)";
pub(crate) const A11Y_BTN_OPEN_MODAL: &str = "Open Focus-Trapped Modal";
pub(crate) const A11Y_MODAL_TITLE: &str = "Accessible Modal Dialog";
pub(crate) const A11Y_MODAL_BODY: &str = "Press Tab or Shift+Tab to cycle focus strictly inside this dialog. Press Escape or Close to restore focus.";
pub(crate) const A11Y_MODAL_CONFIRM: &str = "Confirm";
pub(crate) const A11Y_MODAL_CLOSE: &str = "Close";
pub(crate) const A11Y_BTN_POLITE: &str = "Announce Polite";
pub(crate) const A11Y_BTN_ASSERTIVE: &str = "Announce Assertive";
pub(crate) const A11Y_INIT_LIVE_MSG: &str = "Screen reader live region ready.";
pub(crate) const A11Y_MSG_POLITE: &str = "Polite status update: settings saved cleanly.";
pub(crate) const A11Y_MSG_ASSERTIVE: &str = "Assertive alert: immediate attention required.";
pub(crate) const A11Y_SWITCH_NOTIF: &str = "Enable screen reader hints";
pub(crate) const A11Y_CHECKBOX_TERMS: &str = "Confirm accessible contrast compliance";
pub(crate) const A11Y_TAB_OVERVIEW: &str = "Overview";
pub(crate) const A11Y_TAB_KEYBOARD: &str = "Keyboard";
pub(crate) const A11Y_TAB_ARIA: &str = "Native Roles";
pub(crate) const A11Y_ACC_TITLE_1: &str = "How does cross-platform A11y mapping work?";
pub(crate) const A11Y_ACC_BODY_1: &str = "A11yTree maps 44 roles to NSAccessibility, UIAccessibility, Win32 UIA, AT-SPI2, Android TalkBack, HarmonyOS ArkUI, and Web ARIA.";
pub(crate) const A11Y_ACC_TITLE_2: &str = "How is zero-regression frame cost preserved?";
pub(crate) const A11Y_ACC_BODY_2: &str =
    "A11yTree::diff emits incremental deltas only on structural, focus, or live-region changes.";
pub(crate) const A11Y_INPUT_PLACEHOLDER: &str = "Enter secret passphrase...";
pub(crate) const A11Y_PREF_REDUCED_MOTION: &str = "Reduced Motion";
pub(crate) const A11Y_PREF_HIGH_CONTRAST: &str = "High Contrast";
pub(crate) const A11Y_BTN_REFRESH_INSPECTOR: &str = "Refresh Tree Snapshot";
pub(crate) const A11Y_FOCUSED_NONE: &str = "none";
