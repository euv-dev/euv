/// Default anchor year used by `EuvCalendarDate::default()`.
pub(crate) const DEFAULT_CALENDAR_YEAR: i32 = 2026;

/// Default anchor month (`1..=12`) used by `EuvCalendarDate::default()`.
pub(crate) const DEFAULT_CALENDAR_MONTH: u8 = 12;

/// Default anchor day (`1..=31`) used by `EuvCalendarDate::default()`.
pub(crate) const DEFAULT_CALENDAR_DAY: u8 = 5;

/// Short two-letter weekday headings starting on Sunday.
pub(crate) const DATE_RANGE_WEEKDAYS: [&str; 7] = ["Su", "Mo", "Tu", "We", "Th", "Fr", "Sa"];

/// Full English month names indexed `0..12`.
pub(crate) const CALENDAR_MONTH_NAMES: [&str; 12] = [
    "January",
    "February",
    "March",
    "April",
    "May",
    "June",
    "July",
    "August",
    "September",
    "October",
    "November",
    "December",
];

/// Overlay stack identifier registered while `EuvDateRangePicker` is open.
pub(crate) const DATE_RANGE_OVERLAY_NAME: &str = "DateRangePicker";

/// Default placeholder shown when `EuvDateRangePicker` has no selected range.
pub(crate) const DATE_RANGE_DEFAULT_PLACEHOLDER: &str = "Select date range";

/// Accessibility label for the `EuvDateRangePicker` trigger control.
pub(crate) const DATE_RANGE_TRIGGER_A11Y: &str = "Date range picker";

/// Accessibility label for the `EuvDateRangePicker` clear action button.
pub(crate) const DATE_RANGE_CLEAR_A11Y: &str = "Clear date range";

/// Accessibility label for navigating to the previous calendar month.
pub(crate) const DATE_RANGE_PREV_MONTH_A11Y: &str = "Previous month";

/// Accessibility label for navigating to the next calendar month.
pub(crate) const DATE_RANGE_NEXT_MONTH_A11Y: &str = "Next month";

/// Quick preset label for selecting today.
pub(crate) const DATE_PRESET_TODAY_LABEL: &str = "Today";

/// Quick preset label for selecting the trailing 7 days.
pub(crate) const DATE_PRESET_LAST_7_LABEL: &str = "Last 7 Days";

/// Quick preset label for selecting the trailing 30 days.
pub(crate) const DATE_PRESET_LAST_30_LABEL: &str = "Last 30 Days";

/// Quick preset label for selecting the active calendar month.
pub(crate) const DATE_PRESET_THIS_MONTH_LABEL: &str = "This Month";

/// Fallback quick preset label for `EuvDateRangePreset::Custom` when the caller leaves `label` empty.
pub(crate) const DATE_PRESET_CUSTOM_LABEL: &str = "Custom";

/// Glyph displayed on the previous-month navigation button.
pub(crate) const GLYPH_PREV_MONTH: &str = "<";

/// Glyph displayed on the next-month navigation button.
pub(crate) const GLYPH_NEXT_MONTH: &str = ">";

/// Glyph displayed on compact clear / remove buttons.
pub(crate) const GLYPH_CLEAR_MARK: &str = "x";

/// Separator displayed between start and end dates in the range summary.
pub(crate) const DATE_RANGE_SEPARATOR: &str = " -> ";

/// Height of each calendar day cell in logical pixels.
pub(crate) const DATE_CELL_HEIGHT: f32 = 30.0;

/// Maximum viewport-clamped height of the floating `EuvDateRangePicker` calendar portal.
pub(crate) const DATE_RANGE_POPOVER_MAX_HEIGHT: f32 = 420.0;

/// Range slider track height in logical pixels.
pub(crate) const RANGE_SLIDER_TRACK_HEIGHT: f32 = 6.0;

/// Range slider thumb radius in logical pixels.
pub(crate) const RANGE_SLIDER_THUMB_RADIUS: f32 = 9.0;

/// Range slider thumb border ring stroke width in logical pixels.
pub(crate) const RANGE_SLIDER_THUMB_RING_WIDTH: f32 = 2.0;

/// Extra outer halo radius around the active or stacked range slider thumb in logical pixels.
pub(crate) const RANGE_SLIDER_HALO_RADIUS_PAD: f32 = 2.5;

/// Background separation cutout radius padding around the foreground thumb when thumbs overlap.
pub(crate) const RANGE_SLIDER_OVERLAP_CUTOUT_PAD: f32 = 1.5;

/// Horizontal pixel delta below which two thumbs render as a unified stacked dual thumb.
pub(crate) const RANGE_SLIDER_COINCIDENT_PX_EPS: f32 = 0.5;

/// Minimum active fill bar width in logical pixels below which the bar collapses completely.
pub(crate) const RANGE_SLIDER_ACTIVE_BAR_MIN_PX: f32 = 0.5;

/// Pointer distance from a stacked thumb center inside which drag direction disambiguates the split.
pub(crate) const RANGE_SLIDER_SPLIT_CLICK_PX: f32 = 4.0;

/// Minimum signed pointer travel in logical pixels required to lock a stacked thumb drag direction.
pub(crate) const RANGE_SLIDER_DRAG_DISAMBIG_PX: f32 = 0.5;

/// Width of each vertical split-grip hairline rendered inside a stacked dual thumb.
pub(crate) const RANGE_SLIDER_STACKED_GRIP_W: f32 = 1.5;

/// Height of each vertical split-grip hairline rendered inside a stacked dual thumb.
pub(crate) const RANGE_SLIDER_STACKED_GRIP_H: f32 = 6.0;

/// Horizontal center offset of each twin vertical split-grip hairline inside a stacked dual thumb.
pub(crate) const RANGE_SLIDER_STACKED_GRIP_OFFSET_X: f32 = 2.0;

/// Epsilon threshold for clean full-track or empty-track range rendering.
pub(crate) const RANGE_SLIDER_PCT_EPS: f32 = 0.0005;

/// Accessibility label for `EuvRangeSlider`.
pub(crate) const RANGE_SLIDER_A11Y_LABEL: &str = "Range slider";

/// Opacity applied to disabled picker controls.
pub(crate) const PICKER_DISABLED_OPACITY: f32 = 0.55;

/// Default prompt shown inside `EuvFileUpload` dropzone when caller omits one.
pub(crate) const FILE_UPLOAD_DEFAULT_PROMPT: &str = "Drop files here or click to upload";

/// Accessibility label for the `EuvFileUpload` interactive dropzone.
pub(crate) const FILE_UPLOAD_DROPZONE_A11Y: &str = "Upload files dropzone";

/// Status badge text for pending file uploads.
pub(crate) const FILE_STATUS_PENDING: &str = "Pending";

/// Status badge text for active file uploads.
pub(crate) const FILE_STATUS_UPLOADING: &str = "Uploading";

/// Status badge text for completed file uploads.
pub(crate) const FILE_STATUS_DONE: &str = "Done";

/// Status badge text for failed file uploads.
pub(crate) const FILE_STATUS_ERROR: &str = "Error";

/// Button label for retrying a failed upload item.
pub(crate) const FILE_ACTION_RETRY: &str = "Retry";

/// Button label for removing an upload item from the queue.
pub(crate) const FILE_ACTION_REMOVE: &str = "Remove";

/// Metadata prefix listing accepted file extensions.
pub(crate) const FILE_META_ACCEPT_PREFIX: &str = "Accept: ";

/// Metadata prefix listing maximum allowed file size.
pub(crate) const FILE_META_MAX_SIZE_PREFIX: &str = "Max size: ";

/// Validation error returned when an upload file name is empty.
pub(crate) const ERR_UPLOAD_EMPTY_NAME: &str = "File name cannot be empty.";

/// Validation error returned when an upload exceeds `max_files`.
pub(crate) const ERR_UPLOAD_MAX_FILES: &str = "Maximum number of files reached.";

/// Validation error returned when an upload file extension is not in `accept`.
pub(crate) const ERR_UPLOAD_UNSUPPORTED_TYPE: &str = "File type is not accepted.";

/// Byte unit thresholds for human-readable file size formatting.
pub(crate) const FILE_SIZE_KB: u64 = 1024;

/// Megabyte threshold in bytes.
pub(crate) const FILE_SIZE_MB: u64 = 1024 * 1024;

/// Gigabyte threshold in bytes.
pub(crate) const FILE_SIZE_GB: u64 = 1024 * 1024 * 1024;
