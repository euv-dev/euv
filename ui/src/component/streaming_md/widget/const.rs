/// Default label shown on a live streaming reasoning block header.
pub(crate) const SMD_LABEL_THINKING: &str = "Thinking...";
/// Prefix shown on a completed reasoning block header before elapsed seconds.
pub(crate) const SMD_LABEL_THOUGHT_FOR: &str = "Thought for ";
/// Label shown on a completed reasoning block header when elapsed duration is zero.
pub(crate) const SMD_LABEL_THOUGHT_PROCESS: &str = "Thought process";
/// Toggle label shown when a reasoning card is collapsed.
pub(crate) const SMD_BTN_EXPAND: &str = "Show";
/// Toggle label shown when a reasoning card is expanded.
pub(crate) const SMD_BTN_COLLAPSE: &str = "Hide";
/// Label on the sticky auto-scroll jump pill button.
pub(crate) const SMD_BTN_JUMP_LATEST: &str = "Jump to latest";
/// Label on the citation source preview dismiss button.
pub(crate) const SMD_BTN_CLOSE: &str = "Close";
/// Label on the citation source preview open-link button.
pub(crate) const SMD_BTN_OPEN_SOURCE: &str = "Open source";
/// Fallback citation title when no external `CitationSource` entry matches the index.
pub(crate) const SMD_CITATION_FALLBACK_TITLE: &str = "Reference source";
/// Badge shown on an open streaming diagram code preview before closing fence upgrades it.
pub(crate) const SMD_BADGE_STREAMING_PREVIEW: &str = "Streaming preview...";
/// Accessible role label for the streaming Markdown container.
pub(crate) const SMD_A11Y_ROOT: &str = "Streaming Markdown content";
/// Accessible role label for the active blinking streaming caret indicator.
pub(crate) const SMD_A11Y_CARET: &str = "Streaming active indicator";
/// Accessible role label for a reasoning trace card.
pub(crate) const SMD_A11Y_THINKING: &str = "Reasoning trace";
/// Accessible role label for a citation source preview card.
pub(crate) const SMD_A11Y_CITATION_CARD: &str = "Citation source preview";
/// Accessible role label for a collapsible `<details>` disclosure card.
pub(crate) const SMD_A11Y_DETAILS: &str = "Collapsible details";
/// Accessible role label for an embedded live HTML preview block.
pub(crate) const SMD_A11Y_HTML_PREVIEW: &str = "Embedded HTML preview";
/// Width of stretched heading left accent bar in logical pixels.
pub(crate) const SMD_HEADING_BAR_WIDTH: f32 = 4.0;
/// Width of the blinking streaming caret indicator bar in logical pixels.
pub(crate) const SMD_CARET_WIDTH: f32 = 8.0;
/// Height of the blinking streaming caret indicator bar in logical pixels.
pub(crate) const SMD_CARET_HEIGHT: f32 = 16.0;
/// Default height for upgraded embedded ECharts diagrams in logical pixels.
pub(crate) const SMD_ECHART_HEIGHT: f32 = 300.0;
/// Upward scroll delta threshold that unpins sticky auto-scroll.
pub(crate) const SMD_SCROLL_UNPIN_THRESHOLD: f32 = -1.0;
