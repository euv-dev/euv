/// Default column count for `EuvDescriptions` on medium and expanded viewports.
pub(crate) const DESCRIPTIONS_DEFAULT_COLS: u16 = 2;

/// Square size in logical pixels of the `EuvResult` vector status emblem.
pub(crate) const RESULT_ICON_SIZE: f32 = 56.0;

/// Square size in logical pixels of the `EuvEmptyState` vector illustration badge.
pub(crate) const EMPTY_STATE_ICON_SIZE: f32 = 64.0;

/// Overlay stack registration name for `EuvTour`.
pub(crate) const TOUR_OVERLAY_NAME: &str = "EuvTourOnboarding";

/// Maximum dialog card width for `EuvTour` in logical pixels.
pub(crate) const TOUR_MAX_WIDTH: f32 = 460.0;

/// Accessibility label for the copy-value button inside `EuvDescriptions`.
pub(crate) const DESC_COPY_A11Y_LABEL: &str = "Copy value to clipboard";

/// Default accessibility label for `EuvDescriptions`.
pub(crate) const DESC_DEFAULT_A11Y_LABEL: &str = "Structured key value descriptions";

/// Accessibility label for `EuvTour` Skip button.
pub(crate) const TOUR_BTN_SKIP: &str = "Skip";

/// Label for `EuvTour` Previous button.
pub(crate) const TOUR_BTN_PREV: &str = "Previous";

/// Label for `EuvTour` Next button.
pub(crate) const TOUR_BTN_NEXT: &str = "Next";

/// Label for `EuvTour` Finish button.
pub(crate) const TOUR_BTN_FINISH: &str = "Finish";

/// Fallback dialog title for `EuvTour` when no steps are configured.
pub(crate) const TOUR_EMPTY_TITLE: &str = "Guided Tour";

/// Default title for `EuvNotificationCenter`.
pub(crate) const NOTIF_CENTER_DEFAULT_TITLE: &str = "Notifications";

/// Filter button label showing all notifications.
pub(crate) const NOTIF_FILTER_ALL: &str = "All";

/// Filter button label showing unread notifications only.
pub(crate) const NOTIF_FILTER_UNREAD: &str = "Unread";

/// Action button label marking every notification entry read.
pub(crate) const NOTIF_MARK_ALL_READ: &str = "Mark all read";

/// Action button label marking a single notification entry read.
pub(crate) const NOTIF_ACTION_READ: &str = "Mark read";

/// Action button label marking a single notification entry unread.
pub(crate) const NOTIF_ACTION_UNREAD: &str = "Unread";

/// Action button label dismissing a single notification entry.
pub(crate) const NOTIF_ACTION_DISMISS: &str = "Dismiss";

/// Empty state heading when no notifications match the active filter.
pub(crate) const NOTIF_EMPTY_TITLE: &str = "All caught up";

/// Empty state description when no notifications match the active filter.
pub(crate) const NOTIF_EMPTY_DESC: &str = "There are no notifications matching the active filter.";
