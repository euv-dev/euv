use super::*;

/// Shared string callback type used for Markdown, Mermaid, and documentation navigation actions.
pub type MarkdownStrCallback = Rc<dyn Fn(&str)>;
