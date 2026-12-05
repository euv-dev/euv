/// Conversation participant role for `EuvChatMessage` and `ChatMessageData`.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
pub enum ChatRole {
    /// Human end-user message.
    User,
    /// AI assistant response (supports streaming Markdown, tool calls, and citations).
    #[default]
    Assistant,
    /// System prompt or contextual status notice.
    System,
}

/// Execution lifecycle status of a tool call pill inside `EuvChatMessage`.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
pub enum ChatToolStatus {
    /// Queued and awaiting execution.
    #[default]
    Pending,
    /// Actively executing.
    Running,
    /// Completed successfully.
    Succeeded,
    /// Terminated with an error.
    Failed,
}

/// User feedback sentiment attached to an assistant message.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum ChatFeedbackKind {
    /// Positive / helpful rating.
    ThumbsUp,
    /// Negative / unhelpful rating.
    ThumbsDown,
}
