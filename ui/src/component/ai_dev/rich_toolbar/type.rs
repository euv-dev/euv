use super::*;

/// Callback invoked when the user activates any button on `EuvRichTextToolbar`.
pub type RichFormatCallback = Rc<dyn Fn(RichFormatAction)>;
