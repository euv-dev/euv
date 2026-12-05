/// Formatting and history command emitted by `EuvRichTextToolbar`.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum RichFormatAction {
    /// Wrap or toggle bold emphasis (`**text**`).
    Bold,
    /// Wrap or toggle italic emphasis (`*text*`).
    Italic,
    /// Wrap or toggle strikethrough (`~~text~~`).
    Strike,
    /// Wrap or toggle inline code (`` `text` ``).
    Code,
    /// Prefix line with ATX heading (`## `).
    Heading,
    /// Prefix line with Markdown blockquote (`> `).
    Quote,
    /// Prefix line with unordered bullet marker (`- `).
    List,
    /// Wrap selection in a Markdown hyperlink (`[text](url)`).
    Link,
    /// Insert a balanced 2-column GFM pipe table template.
    Table,
    /// Trigger editor undo history step.
    Undo,
    /// Trigger editor redo history step.
    Redo,
}
