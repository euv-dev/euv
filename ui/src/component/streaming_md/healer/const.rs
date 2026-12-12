/// Opening reasoning tag token.
pub(crate) const HEAL_THINK_OPEN: &str = "<think>";
/// Closing reasoning tag token.
pub(crate) const HEAL_THINK_CLOSE: &str = "</think>";
/// Newline plus closing reasoning tag appended when `<think>` is still streaming.
pub(crate) const HEAL_THINK_CLOSE_LINE: &str = "\n</think>";
/// Display math delimiter token.
pub(crate) const HEAL_MATH_DISPLAY_DELIM: &str = "$$";
/// Newline plus display math closing delimiter.
pub(crate) const HEAL_MATH_DISPLAY_CLOSE_LINE: &str = "\n$$";
/// Language tag for Mermaid diagrams held as live code while streaming.
pub(crate) const HEAL_LANG_MERMAID: &str = "mermaid";
/// Language tag for ECharts diagrams held as live code while streaming.
pub(crate) const HEAL_LANG_ECHART: &str = "echart";
/// Alternate plural language tag for ECharts diagrams held as live code while streaming.
pub(crate) const HEAL_LANG_ECHARTS: &str = "echarts";
/// Language tag for HTML preview blocks held as live code while streaming.
pub(crate) const HEAL_LANG_HTML: &str = "html";
/// Opening collapsible details tag token.
pub(crate) const HEAL_DETAILS_OPEN: &str = "<details";
/// Closing collapsible details tag token.
pub(crate) const HEAL_DETAILS_CLOSE: &str = "</details>";
/// Newline plus closing details tag appended while `<details>` is still streaming.
pub(crate) const HEAL_DETAILS_CLOSE_LINE: &str = "\n</details>";
/// Default table column separator cell inserted when healing incomplete GFM tables.
pub(crate) const HEAL_TABLE_SEP_CELL: &str = " --- |";
/// Empty table cell padded onto incomplete trailing GFM table rows.
pub(crate) const HEAL_TABLE_EMPTY_CELL: &str = " |";
/// Fallback label rendered when an unclosed streaming image has an empty alt caption.
pub(crate) const HEAL_IMAGE_FALLBACK_LABEL: &str = "Image";
/// Prefix rendered for a partially streamed image placeholder.
pub(crate) const HEAL_IMAGE_PLACEHOLDER_PREFIX: &str = "[Image: ";
/// Bold emphasis delimiter.
pub(crate) const HEAL_EMPH_BOLD: &str = "**";
/// Strikethrough emphasis delimiter.
pub(crate) const HEAL_EMPH_STRIKE: &str = "~~";
/// Highlight emphasis delimiter.
pub(crate) const HEAL_EMPH_HIGHLIGHT: &str = "==";
/// Italic emphasis delimiter.
pub(crate) const HEAL_EMPH_ITALIC: &str = "*";
/// ASCII byte for backtick fence or inline code.
pub(crate) const HEAL_BYTE_BACKTICK: u8 = b'`';
/// ASCII byte for tilde fence or strikethrough.
pub(crate) const HEAL_BYTE_TILDE: u8 = b'~';
/// ASCII byte for equals highlight delimiter.
pub(crate) const HEAL_BYTE_EQ: u8 = b'=';
/// ASCII byte for dollar math delimiter.
pub(crate) const HEAL_BYTE_DOLLAR: u8 = b'$';
/// ASCII byte for asterisk emphasis.
pub(crate) const HEAL_BYTE_STAR: u8 = b'*';
/// ASCII byte for backslash escape.
pub(crate) const HEAL_BYTE_BACKSLASH: u8 = b'\\';
/// ASCII byte for pipe table delimiter.
pub(crate) const HEAL_BYTE_PIPE: u8 = b'|';
/// ASCII byte for hyphen in table separator.
pub(crate) const HEAL_BYTE_DASH: u8 = b'-';
/// ASCII byte for colon in table alignment separator.
pub(crate) const HEAL_BYTE_COLON: u8 = b':';
/// ASCII byte for exclamation mark opening an image.
pub(crate) const HEAL_BYTE_BANG: u8 = b'!';
/// ASCII byte for opening square bracket.
pub(crate) const HEAL_BYTE_LBRACKET: u8 = b'[';
/// ASCII byte for closing square bracket.
pub(crate) const HEAL_BYTE_RBRACKET: u8 = b']';
/// ASCII byte for opening parenthesis.
pub(crate) const HEAL_BYTE_LPAREN: u8 = b'(';
/// ASCII byte for closing parenthesis.
pub(crate) const HEAL_BYTE_RPAREN: u8 = b')';
/// ASCII byte for less-than sign opening HTML/XML tag.
pub(crate) const HEAL_BYTE_LT: u8 = b'<';
/// ASCII byte for newline.
pub(crate) const HEAL_BYTE_NEWLINE: u8 = b'\n';
/// ASCII byte for space.
pub(crate) const HEAL_BYTE_SPACE: u8 = b' ';
pub(crate) const HEAL_BYTE_GT: u8 = b'>';
