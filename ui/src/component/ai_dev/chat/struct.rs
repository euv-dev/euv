use super::*;

/// Metadata pill representing one agent tool invocation attached to a chat message.
#[derive(Clone, Data, Debug, Default, Eq, New, PartialEq)]
pub struct ChatToolCall {
    /// Stable tool-call identifier.
    pub(crate) id: String,
    /// Tool display name (e.g. `"search_docs"`).
    pub(crate) name: String,
    /// Brief input/output summary shown alongside the status badge.
    pub(crate) summary: String,
    /// Current tool execution status.
    #[get(type(copy))]
    pub(crate) status: ChatToolStatus,
}

/// File or context attachment chip displayed on chat messages and composers.
#[derive(Clone, Data, Debug, Default, Eq, New, PartialEq)]
pub struct ChatAttachment {
    /// Visible filename or label.
    pub(crate) name: String,
    /// MIME type or category hint (e.g. `"text/rust"`, `"image/png"`).
    pub(crate) mime: String,
    /// Human-readable size badge (e.g. `"14 KB"`).
    pub(crate) size_label: String,
}

/// Complete serializable chat message record rendered by `EuvChatThread`.
#[derive(Clone, Data, Debug, Default, Eq, New, PartialEq)]
pub struct ChatMessageData {
    /// Stable unique message identifier.
    pub(crate) id: String,
    /// Message participant role.
    #[get(type(copy))]
    pub(crate) role: ChatRole,
    /// Optional author display name (falls back to role label when empty).
    pub(crate) author: String,
    /// Optional formatted timestamp (e.g. `"14:22"`).
    pub(crate) timestamp: String,
    /// Markdown body text.
    pub(crate) content: String,
    /// `true` while this message is actively streaming.
    #[new(skip)]
    #[get(type(copy))]
    pub(crate) is_streaming: bool,
    /// Optional citation source entries referenced by `[1]` chips in `content`.
    #[new(skip)]
    pub(crate) citations: Vec<CitationSource>,
    /// Optional attached files.
    #[new(skip)]
    pub(crate) attachments: Vec<ChatAttachment>,
    /// Optional tool invocation pills.
    #[new(skip)]
    pub(crate) tool_calls: Vec<ChatToolCall>,
    /// Optional compact token usage label displayed on message hover (e.g. `"↑310 ↓532 tok"`).
    #[new(skip)]
    pub(crate) token_usage: String,
}

/// Single AI chat message card with role avatar, timestamp, embedded `EuvStreamingMarkdown`, tool-call status pills, attachments, and copy/regenerate/feedback actions.
#[component]
#[derive(Clone, CustomDebug, Data, New, Props)]
pub struct EuvChatMessage {
    /// Participant role (`User`, `Assistant`, `System`).
    #[get(type(copy))]
    pub(crate) role: ChatRole,
    /// Reactive Markdown body content signal.
    #[get(type(copy))]
    pub(crate) content: Signal<String>,
    /// Reactive streaming flag forwarded to the embedded `EuvStreamingMarkdown`.
    #[get(type(copy))]
    pub(crate) is_streaming: Signal<bool>,
    /// Active theme tokens.
    #[get(type(copy))]
    pub(crate) tokens: ThemeTokens,
    /// Optional unique message identifier passed to callbacks.
    #[new(skip)]
    #[prop(custom)]
    pub(crate) message_id: String,
    /// Optional display author name (falls back to role label).
    #[new(skip)]
    #[prop(custom)]
    pub(crate) author: String,
    /// Optional timestamp text.
    #[new(skip)]
    #[prop(custom)]
    pub(crate) timestamp: String,
    /// Optional reactive citation list forwarded to `EuvStreamingMarkdown`.
    #[new(skip)]
    #[get(type(copy))]
    #[prop(custom)]
    pub(crate) citations: Option<Signal<Vec<CitationSource>>>,
    /// Attached files displayed as chips.
    #[new(skip)]
    #[prop(custom)]
    pub(crate) attachments: Vec<ChatAttachment>,
    /// Tool execution pills displayed above the response body.
    #[new(skip)]
    #[prop(custom)]
    pub(crate) tool_calls: Vec<ChatToolCall>,
    /// Optional compact token usage label shown inside the hover action bar beneath the message.
    #[new(skip)]
    #[prop(custom)]
    pub(crate) token_usage: String,
    /// When `true`, mounts fenced `EuvCodeBlock` blocks inside the message collapsed by default (`false` by default).
    #[new(skip)]
    #[get(type(copy))]
    #[prop(custom)]
    pub(crate) code_blocks_collapsed_by_default: bool,
    /// When `true`, stretches the message card bubble to `100%` of its container width so left and right outer margins stay strictly equal (`false` by default).
    #[new(skip)]
    #[get(type(copy))]
    #[prop(custom)]
    pub(crate) full_width_bubble: bool,
    /// When `true`, indents the message bubble and action row by the avatar column width (`36px`) so both left and right message boundaries align vertically with the author name (`false` by default).
    #[new(skip)]
    #[get(type(copy))]
    #[prop(custom)]
    pub(crate) align_with_author: bool,
    /// Optional interactive text selection mode applied to message prose and embedded code blocks while keeping chrome headers, avatars, timestamps, and buttons non-selectable.
    #[new(skip)]
    #[get(type(copy))]
    #[prop(custom)]
    pub(crate) text_select: Option<TextSelectMode>,
    /// Optional style overrides merged onto the outer message card (`style! { ... }`).
    #[new(skip)]
    #[get(type(copy))]
    pub(crate) style: Option<Style>,
    /// Optional copy callback invoked with raw message Markdown text.
    #[new(skip)]
    #[debug(skip)]
    #[get(skip)]
    #[prop(custom)]
    pub(crate) on_copy: Option<MarkdownStrCallback>,
    /// Optional regenerate callback invoked for assistant messages.
    #[new(skip)]
    #[debug(skip)]
    #[get(skip)]
    #[prop(custom)]
    pub(crate) on_regenerate: Option<ChatMessageIdCallback>,
    /// Optional feedback callback invoked when Helpful/Unhelpful is clicked.
    #[new(skip)]
    #[debug(skip)]
    #[get(skip)]
    #[prop(custom)]
    pub(crate) on_feedback: Option<ChatFeedbackCallback>,
    /// Optional link click callback forwarded to `EuvStreamingMarkdown`.
    #[new(skip)]
    #[debug(skip)]
    #[get(skip)]
    #[prop(custom)]
    pub(crate) on_link_click: Option<MarkdownStrCallback>,
    /// Optional citation click callback forwarded to `EuvStreamingMarkdown`.
    #[new(skip)]
    #[debug(skip)]
    #[get(skip)]
    #[prop(custom)]
    pub(crate) on_citation_click: Option<StreamingCitationCallback>,
    /// Optional per-sub-part style overrides merged onto internal child nodes (`EuvPartStyles`).
    #[new(skip)]
    pub(crate) parts: EuvPartStyles,
}

/// Scrollable reactive AI chat conversation thread with sticky auto-scroll, Jump-to-latest pill, and empty state.
#[component]
#[derive(Clone, CustomDebug, Data, New, Props)]
pub struct EuvChatThread {
    /// Reactive ordered list of conversation messages.
    #[get(type(copy))]
    pub(crate) messages: Signal<Vec<ChatMessageData>>,
    /// Active theme tokens.
    #[get(type(copy))]
    pub(crate) tokens: ThemeTokens,
    /// Optional maximum thread viewport height in logical pixels (`<= 0.0` defaults to `440.0`).
    #[new(skip)]
    #[get(type(copy))]
    #[prop(custom)]
    pub(crate) max_height: f32,
    /// When `true`, expands vertically to fit all messages without creating an internal vertical scroll container.
    #[new(skip)]
    #[get(type(copy))]
    #[prop(custom)]
    pub(crate) auto_height: bool,
    /// When `true`, mounts fenced `EuvCodeBlock` blocks inside every thread message collapsed by default (`false` by default).
    #[new(skip)]
    #[get(type(copy))]
    #[prop(custom)]
    pub(crate) code_blocks_collapsed_by_default: bool,
    /// Optional empty-state heading text.
    #[new(skip)]
    #[prop(custom)]
    pub(crate) empty_title: String,
    /// Optional empty-state description text.
    #[new(skip)]
    #[prop(custom)]
    pub(crate) empty_subtitle: String,
    /// Optional style overrides merged onto the thread container (`style! { ... }`).
    #[new(skip)]
    #[get(type(copy))]
    pub(crate) style: Option<Style>,
    /// Optional copy callback forwarded to every message.
    #[new(skip)]
    #[debug(skip)]
    #[get(skip)]
    #[prop(custom)]
    pub(crate) on_copy: Option<MarkdownStrCallback>,
    /// Optional regenerate callback forwarded to assistant messages.
    #[new(skip)]
    #[debug(skip)]
    #[get(skip)]
    #[prop(custom)]
    pub(crate) on_regenerate: Option<ChatMessageIdCallback>,
    /// Optional feedback callback forwarded to assistant messages.
    #[new(skip)]
    #[debug(skip)]
    #[get(skip)]
    #[prop(custom)]
    pub(crate) on_feedback: Option<ChatFeedbackCallback>,
    /// Optional link click callback forwarded to every message.
    #[new(skip)]
    #[debug(skip)]
    #[get(skip)]
    #[prop(custom)]
    pub(crate) on_link_click: Option<MarkdownStrCallback>,
    /// Optional citation click callback forwarded to every message.
    #[new(skip)]
    #[debug(skip)]
    #[get(skip)]
    #[prop(custom)]
    pub(crate) on_citation_click: Option<StreamingCitationCallback>,
    /// Optional per-sub-part style overrides merged onto internal child nodes (`EuvPartStyles`).
    #[new(skip)]
    pub(crate) parts: EuvPartStyles,
}

/// Multi-line auto-growing AI chat composer supporting Enter-to-send, Shift+Enter newlines, Send/Stop streaming toggle, model/mode selector slot, and attachment trigger.
#[component]
#[derive(Clone, CustomDebug, Data, New, Props)]
pub struct EuvChatComposer {
    /// Bound reactive draft input text signal.
    #[get(type(copy))]
    pub(crate) value: Signal<String>,
    /// Reactive streaming state switching the action button between Send and Stop.
    #[get(type(copy))]
    pub(crate) is_streaming: Signal<bool>,
    /// Active theme tokens.
    #[get(type(copy))]
    pub(crate) tokens: ThemeTokens,
    /// Optional placeholder hint string.
    #[new(skip)]
    #[prop(custom)]
    pub(crate) placeholder: String,
    /// Optional selectable model or mode labels cycled by the model selector slot.
    #[new(skip)]
    #[prop(custom)]
    pub(crate) models: Vec<String>,
    /// Optional reactive selected model index signal.
    #[new(skip)]
    #[get(type(copy))]
    #[prop(custom)]
    pub(crate) selected_model: Option<Signal<usize>>,
    /// Optional reactive compact telemetry text displayed directly to the left of the Send/Stop button (elapsed time, tokens, context %).
    #[new(skip)]
    #[get(type(copy))]
    #[prop(custom)]
    pub(crate) status_text: Option<Signal<String>>,
    /// Pending file attachments shown as preview chips above the input.
    #[new(skip)]
    #[prop(custom)]
    pub(crate) attachments: Vec<ChatAttachment>,
    /// Disables sending and input controls when `true`.
    #[new(skip)]
    #[get(type(copy))]
    #[prop(custom)]
    pub(crate) disabled: bool,
    /// Optional reactive flag allowing Send with empty text (for example when file attachments are pending).
    #[new(skip)]
    #[get(type(copy))]
    #[prop(custom)]
    pub(crate) allow_empty_send: Option<Signal<bool>>,
    /// Optional style overrides merged onto the composer container (`style! { ... }`).
    #[new(skip)]
    #[get(type(copy))]
    pub(crate) style: Option<Style>,
    /// Callback invoked with trimmed text on Send click or Enter keypress.
    #[new(skip)]
    #[debug(skip)]
    #[get(skip)]
    #[prop(custom)]
    pub(crate) on_send: Option<ChatSendCallback>,
    /// Callback invoked when Stop is clicked while streaming.
    #[new(skip)]
    #[debug(skip)]
    #[get(skip)]
    #[prop(custom)]
    pub(crate) on_stop: Option<ChatActionCallback>,
    /// Callback invoked when the Attach button is clicked.
    #[new(skip)]
    #[debug(skip)]
    #[get(skip)]
    #[prop(custom)]
    pub(crate) on_attach: Option<ChatActionCallback>,
    /// Optional per-sub-part style overrides merged onto internal child nodes (`EuvPartStyles`).
    #[new(skip)]
    pub(crate) parts: EuvPartStyles,
}
