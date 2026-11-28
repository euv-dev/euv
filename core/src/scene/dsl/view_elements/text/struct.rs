use super::*;

/// Schema anchor for built-in `view!` element `text` — Static or reactive UTF-8 text node.
#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
pub struct TextElement;
