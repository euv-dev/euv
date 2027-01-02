/// Severity classification for structured streaming log entries in `EuvLogViewer`.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum LogLevel {
    /// Fine-grained diagnostic trace event.
    Trace,
    /// Developer debugging message.
    Debug,
    /// Normal operational milestone.
    #[default]
    Info,
    /// Recoverable anomaly or deprecation notice.
    Warn,
    /// Unhandled or critical failure event.
    Error,
    /// Caller-defined log severity tag rendered with a custom label.
    Custom(&'static str),
}
