/// Built-in quick range selection presets offered by `EuvDateRangePicker`.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum EuvDateRangePreset {
    /// Selects `[anchor, anchor]`.
    #[default]
    Today,
    /// Selects the trailing 7 inclusive days `[anchor - 6, anchor]`.
    Last7Days,
    /// Selects the trailing 30 inclusive days `[anchor - 29, anchor]`.
    Last30Days,
    /// Selects the full calendar month containing `anchor`.
    ThisMonth,
    /// Caller-defined trailing preset selecting `[anchor - days_back, anchor]` with a custom chip label.
    Custom {
        /// Human-readable preset chip label.
        label: &'static str,
        /// Number of days prior to `anchor` included in the range.
        days_back: u16,
    },
}

/// Transfer lifecycle state of a single file in `EuvFileUpload`.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum EuvUploadStatus {
    /// Queued and awaiting upload start.
    #[default]
    Pending,
    /// Actively transferring with live progress percentage (`0..=100`).
    Uploading,
    /// Transfer completed successfully.
    Done,
    /// Transfer failed and may be retried or removed.
    Error,
}

/// Thumb selection outcome computed when a pointer presses on `EuvRangeSlider`.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum EuvRangeThumbPick {
    /// Immediately activates and drags the lower endpoint thumb.
    Low,
    /// Immediately activates and drags the upper endpoint thumb.
    High,
    /// Thumbs are stacked in the interior; wait for horizontal drag direction (`dx`) to split.
    PendingSplit,
}
