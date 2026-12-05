use super::*;

/// Callback invoked when a chat composer submits a trimmed non-empty message string.
pub type ChatSendCallback = Rc<dyn Fn(&str)>;

/// Zero-argument action callback for stop-streaming, attachment picker, or regenerate actions.
pub type ChatActionCallback = Rc<dyn Fn()>;

/// Callback invoked with `(message_id, feedback_kind)` when a user rates a chat message.
pub type ChatFeedbackCallback = Rc<dyn Fn(&str, ChatFeedbackKind)>;

/// Callback invoked with `message_id` for per-message actions inside `EuvChatThread`.
pub type ChatMessageIdCallback = Rc<dyn Fn(&str)>;
