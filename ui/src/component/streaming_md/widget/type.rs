use super::*;

/// Callback invoked when a user activates an inline numeric `[n]` citation chip.
pub type StreamingCitationCallback = Rc<dyn Fn(usize, Option<&CitationSource>)>;

/// Shared runtime callbacks bundled for block rendering inside `EuvStreamingMarkdown`.
pub(crate) type StreamingRenderCallbacks = (
    Option<MarkdownStrCallback>,
    Option<StreamingCitationCallback>,
    Option<MarkdownStrCallback>,
);
