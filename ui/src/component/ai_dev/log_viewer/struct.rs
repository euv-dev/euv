use super::*;

/// Single structured log record displayed inside `EuvLogViewer`.
#[derive(Clone, Data, Debug, Default, Eq, New, PartialEq)]
pub struct LogEntry {
    /// Monotonic entry identifier.
    #[get(type(copy))]
    pub(crate) id: u64,
    /// Formatted timestamp string (e.g. `"12:34:56.789"`).
    pub(crate) timestamp: String,
    /// Log severity level.
    #[get(type(copy))]
    pub(crate) level: LogLevel,
    /// Originating subsystem or target module name.
    pub(crate) source: String,
    /// Human-readable log message payload.
    pub(crate) message: String,
}

/// Windowed/virtualized streaming log console supporting level filter chips, substring search, pause/follow-tail, clear, copy, and smooth 10,000+ entry scrolling.
#[derive(Clone, CustomDebug, Data, New, Props)]
pub struct EuvLogViewer {
    /// Reactive stream of structured log entries.
    #[get(type(copy))]
    pub(crate) entries: Signal<Vec<LogEntry>>,
    /// Active theme tokens.
    #[get(type(copy))]
    pub(crate) tokens: ThemeTokens,
    /// Optional header title label.
    #[new(skip)]
    #[prop(custom)]
    pub(crate) title: String,
    /// Visible log viewport height in logical pixels (`<= 0.0` defaults to `320.0`).
    #[new(skip)]
    #[get(type(copy))]
    #[prop(custom)]
    pub(crate) viewport_height: f32,
    /// Fixed height of each virtualized log row in logical pixels (`<= 0.0` defaults to `26.0`).
    #[new(skip)]
    #[get(type(copy))]
    #[prop(custom)]
    pub(crate) row_height: f32,
    /// Whether follow-tail starts active (`true` by default).
    #[new(skip)]
    #[get(type(copy))]
    #[prop(custom, default = true)]
    pub(crate) follow_tail: bool,
    /// Optional style overrides merged onto the outer console card (`style! { ... }`).
    #[new(skip)]
    #[get(type(copy))]
    pub(crate) style: Option<Style>,
    /// Optional callback invoked when Clear is clicked.
    #[new(skip)]
    #[debug(skip)]
    #[get(skip)]
    #[prop(custom)]
    pub(crate) on_clear: Option<LogActionCallback>,
    /// Optional callback invoked with formatted filtered logs when Copy is clicked.
    #[new(skip)]
    #[debug(skip)]
    #[get(skip)]
    #[prop(custom)]
    pub(crate) on_copy: Option<MarkdownStrCallback>,
}
