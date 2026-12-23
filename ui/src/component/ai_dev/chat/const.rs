/// Default author label for User role messages.
pub(crate) const CHAT_ROLE_USER_LABEL: &str = "You";
/// Default author label for Assistant role messages.
pub(crate) const CHAT_ROLE_ASSISTANT_LABEL: &str = "Assistant";
/// Default author label for System role messages.
pub(crate) const CHAT_ROLE_SYSTEM_LABEL: &str = "System";
/// Avatar initials for User role.
pub(crate) const CHAT_AVATAR_USER: &str = "ME";
/// Avatar initials for Assistant role.
pub(crate) const CHAT_AVATAR_ASSISTANT: &str = "AI";
/// Avatar initials for System role.
pub(crate) const CHAT_AVATAR_SYSTEM: &str = "SYS";
/// Action button label for copying message content.
#[cfg(test)]
pub(crate) const CHAT_BTN_COPY: &str = "Copy";
/// Action button label for regenerating an assistant response.
#[cfg(test)]
pub(crate) const CHAT_BTN_REGENERATE: &str = "Regenerate";
/// Action button label for positive message feedback.
#[cfg(test)]
pub(crate) const CHAT_BTN_GOOD: &str = "Helpful";
/// Action button label for negative message feedback.
#[cfg(test)]
pub(crate) const CHAT_BTN_BAD: &str = "Unhelpful";
/// Primary composer submit button label.
pub(crate) const CHAT_BTN_SEND: &str = "Send";
/// Destructive composer stop-streaming button label.
pub(crate) const CHAT_BTN_STOP: &str = "Stop";
/// Composer attachment trigger button label.
pub(crate) const CHAT_BTN_ATTACH: &str = "Attach";
/// Default composer placeholder hint.
pub(crate) const CHAT_DEFAULT_PLACEHOLDER: &str =
    "Ask anything... (Enter to send, Shift+Enter for newline)";
/// Default empty thread title.
pub(crate) const CHAT_DEFAULT_EMPTY_TITLE: &str = "Start a conversation";
/// Default empty thread subtitle.
pub(crate) const CHAT_DEFAULT_EMPTY_SUBTITLE: &str =
    "Send a message below to stream Markdown, code, math, and diagrams.";
/// Jump-to-latest pill button label for chat threads.
pub(crate) const CHAT_BTN_JUMP_LATEST: &str = "Jump to latest";
/// Tool status label for pending calls.
pub(crate) const CHAT_TOOL_PENDING: &str = "Pending";
/// Tool status label for running calls.
pub(crate) const CHAT_TOOL_RUNNING: &str = "Running";
/// Tool status label for completed calls.
pub(crate) const CHAT_TOOL_SUCCEEDED: &str = "Done";
/// Tool status label for failed calls.
pub(crate) const CHAT_TOOL_FAILED: &str = "Failed";
/// Accessible label for a chat thread container.
pub(crate) const CHAT_A11Y_THREAD: &str = "AI chat conversation thread";
/// Accessible label for a chat composer container.
pub(crate) const CHAT_A11Y_COMPOSER: &str = "AI chat message composer";
/// Avatar circle diameter in logical pixels.
pub(crate) const CHAT_AVATAR_SIZE: f32 = 26.0;
/// Horizontal author-column gutter (`header_pad 2px + avatar 26px + gap 8px = 36px`) aligning message bubbles and actions vertically with the author name.
pub(crate) const CHAT_AVATAR_GUTTER: f32 = 36.0;
/// Square edge dimension for compact chat message hover icon action buttons in logical pixels.
pub(crate) const CHAT_ACTION_BTN_SIZE: f32 = 24.0;
/// Minimum composer textarea height in logical pixels.
pub(crate) const CHAT_COMPOSER_MIN_HEIGHT: f32 = 52.0;
/// Maximum composer textarea height in logical pixels.
pub(crate) const CHAT_COMPOSER_MAX_HEIGHT: f32 = 180.0;
/// Circular send/stop icon button diameter in the chat composer footer.
pub(crate) const CHAT_COMPOSER_SEND_SIZE: f32 = 30.0;
/// Per-line height increment when auto-growing the composer textarea.
pub(crate) const CHAT_COMPOSER_LINE_HEIGHT: f32 = 22.0;
/// Heading accent bar width for empty state headers.
pub(crate) const CHAT_ACCENT_BAR_WIDTH: f32 = 4.0;
/// Upward scroll delta threshold that unpins sticky thread auto-scroll.
pub(crate) const CHAT_SCROLL_UNPIN_THRESHOLD: f32 = -1.0;
