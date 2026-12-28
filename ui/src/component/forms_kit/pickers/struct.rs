use super::*;

/// Proleptic Gregorian calendar date `(year, month, day)` used by `EuvDateRangePicker`.
#[derive(Clone, Copy, Data, Debug, Eq, Hash, New, Ord, PartialEq, PartialOrd)]
pub struct EuvCalendarDate {
    /// Calendar year (e.g. `2026`).
    #[get(type(copy))]
    pub(crate) year: i32,
    /// Calendar month in `1..=12`.
    #[get(type(copy))]
    pub(crate) month: u8,
    /// Day of month in `1..=31`.
    #[get(type(copy))]
    pub(crate) day: u8,
}

/// Inclusive start-to-end date range value bound to `EuvDateRangePicker`.
#[derive(Clone, Copy, Data, Debug, Default, Eq, Hash, New, PartialEq)]
pub struct EuvDateRange {
    /// Inclusive start date, or `None` when empty.
    #[get(skip)]
    pub(crate) start: Option<EuvCalendarDate>,
    /// Inclusive end date, or `None` when only a start anchor has been picked.
    #[get(skip)]
    pub(crate) end: Option<EuvCalendarDate>,
}

/// Interactive dual-endpoint calendar range picker with month navigation, hover preview, presets, clear trigger, ESC close, and overlay stack binding.
#[component]
#[derive(Clone, Data, Debug, New, Props)]
pub struct EuvDateRangePicker {
    /// Reactive selected date range signal.
    #[get(type(copy))]
    pub(crate) range: Signal<EuvDateRange>,
    /// Reactive popover visibility flag.
    #[get(type(copy))]
    pub(crate) open: Signal<bool>,
    /// Reference "today" date powering quick presets and initial calendar view.
    #[new(skip)]
    #[get(type(copy))]
    #[prop(default = EuvCalendarDate::default())]
    pub(crate) anchor_today: EuvCalendarDate,
    /// Optional placeholder shown when no range is selected.
    #[new(skip)]
    pub(crate) placeholder: String,
    /// Disables trigger and popup interactions when `true`.
    #[new(skip)]
    #[get(type(copy))]
    pub(crate) disabled: bool,
    /// Active UI theme tokens.
    #[get(type(copy))]
    pub(crate) tokens: ThemeTokens,
    /// Optional style overrides merged onto the root wrapper (`style! { ... }`).
    #[new(skip)]
    #[get(type(copy))]
    pub(crate) style: Option<Style>,
    /// Optional per-sub-part style overrides merged onto internal child nodes (`EuvPartStyles`).
    #[new(skip)]
    pub(crate) parts: EuvPartStyles,
}

/// Dual-thumb interactive range slider bound to `Signal<(f32, f32)>` with step snapping, minimum separation guard, pointer + keyboard control, and live value badges.
#[component]
#[derive(Clone, Data, Debug, New, Props)]
pub struct EuvRangeSlider {
    /// Reactive `(low, high)` value pair clamped inside `[min, max]`.
    #[get(type(copy))]
    pub(crate) range: Signal<(f32, f32)>,
    /// Minimum allowed slider value.
    #[get(type(copy))]
    #[prop(default = 0.0)]
    pub(crate) min: f32,
    /// Maximum allowed slider value.
    #[get(type(copy))]
    #[prop(default = 100.0)]
    pub(crate) max: f32,
    /// Step snapping interval (`<= 0.0` disables snapping).
    #[new(skip)]
    #[get(type(copy))]
    #[prop(default = 1.0)]
    pub(crate) step: f32,
    /// Minimum separation enforced between `low` and `high` thumbs.
    #[new(skip)]
    #[get(type(copy))]
    #[prop(default = 0.0)]
    pub(crate) min_separation: f32,
    /// Disables pointer and keyboard interactions when `true`.
    #[new(skip)]
    #[get(type(copy))]
    pub(crate) disabled: bool,
    /// Active UI theme tokens.
    #[get(type(copy))]
    pub(crate) tokens: ThemeTokens,
    /// Optional style overrides merged onto the root container (`style! { ... }`).
    #[new(skip)]
    #[get(type(copy))]
    pub(crate) style: Option<Style>,
    /// Optional per-sub-part style overrides merged onto internal child nodes (`EuvPartStyles`).
    #[new(skip)]
    pub(crate) parts: EuvPartStyles,
}

/// File queue item rendered inside `EuvFileUpload` with formatted size, progress bar, status, and error detail.
#[derive(Clone, Data, Debug, Eq, New, PartialEq)]
pub struct EuvUploadFileItem {
    /// Stable unique identifier for retry and removal operations.
    pub(crate) id: String,
    /// Display file name (e.g. `"report.pdf"`).
    pub(crate) name: String,
    /// Raw file size in bytes.
    #[get(type(copy))]
    pub(crate) size_bytes: u64,
    /// Upload completion percentage clamped to `0..=100`.
    #[new(skip)]
    #[get(type(copy))]
    pub(crate) progress: u8,
    /// Current lifecycle transfer status.
    #[new(skip)]
    #[get(type(copy))]
    pub(crate) status: EuvUploadStatus,
    /// Optional failure caption displayed when `status == EuvUploadStatus::Error`.
    #[new(skip)]
    pub(crate) error_message: String,
}

/// Interactive drag-and-drop / click file upload dropzone paired with a live file queue supporting progress bars, validation, retry, and removal.
#[component]
#[derive(Clone, CustomDebug, Data, New, Props)]
pub struct EuvFileUpload {
    /// Reactive list of queued / active / completed upload file items.
    #[get(type(copy))]
    pub(crate) files: Signal<Vec<EuvUploadFileItem>>,
    /// Accepted file extensions or MIME suffixes (empty accepts all file types).
    #[new(skip)]
    pub(crate) accept: Vec<String>,
    /// Maximum allowed file size in bytes (`0` disables size validation).
    #[new(skip)]
    #[get(type(copy))]
    pub(crate) max_size_bytes: u64,
    /// Maximum allowed queued file count (`0` disables count limit).
    #[new(skip)]
    #[get(type(copy))]
    pub(crate) max_files: usize,
    /// Dropzone call-to-action prompt text.
    #[new(skip)]
    pub(crate) prompt: String,
    /// Disables dropzone activation and queue actions when `true`.
    #[new(skip)]
    #[get(type(copy))]
    pub(crate) disabled: bool,
    /// Optional callback triggered when the user activates the dropzone to pick files.
    #[new(skip)]
    #[debug(skip)]
    #[get(skip)]
    #[prop(custom)]
    pub(crate) on_pick: Option<EventHandler>,
    /// Optional callback triggered with the item `id` when Retry is activated.
    #[new(skip)]
    #[debug(skip)]
    #[get(skip)]
    #[prop(custom)]
    pub(crate) on_retry: Option<EuvFileItemCallback>,
    /// Optional callback triggered with the item `id` when Remove is activated.
    #[new(skip)]
    #[debug(skip)]
    #[get(skip)]
    #[prop(custom)]
    pub(crate) on_remove: Option<EuvFileItemCallback>,
    /// Active UI theme tokens.
    #[get(type(copy))]
    pub(crate) tokens: ThemeTokens,
    /// Optional style overrides merged onto the root container (`style! { ... }`).
    #[new(skip)]
    #[get(type(copy))]
    pub(crate) style: Option<Style>,
    /// Optional per-sub-part style overrides merged onto internal child nodes (`EuvPartStyles`).
    #[new(skip)]
    pub(crate) parts: EuvPartStyles,
}
