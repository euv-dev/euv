/// Opening tag for collapsible AI reasoning blocks.
pub(crate) const SMD_THINK_OPEN: &str = "<think>";
/// Closing tag for collapsible AI reasoning blocks.
pub(crate) const SMD_THINK_CLOSE: &str = "</think>";
/// Opening tag prefix for collapsible HTML `<details>` blocks.
pub(crate) const SMD_DETAILS_OPEN: &str = "<details";
/// Closing tag for collapsible HTML `<details>` blocks.
pub(crate) const SMD_DETAILS_CLOSE: &str = "</details>";
/// Display math delimiter token.
pub(crate) const SMD_MATH_DISPLAY_DELIM: &str = "$$";
/// GitHub Note alert marker.
pub(crate) const SMD_ALERT_NOTE: &str = "[!note]";
/// GitHub Tip alert marker.
pub(crate) const SMD_ALERT_TIP: &str = "[!tip]";
/// GitHub Important alert marker.
pub(crate) const SMD_ALERT_IMPORTANT: &str = "[!important]";
/// GitHub Warning alert marker.
pub(crate) const SMD_ALERT_WARNING: &str = "[!warning]";
/// GitHub Caution alert marker.
pub(crate) const SMD_ALERT_CAUTION: &str = "[!caution]";
/// Lowercase language tag identifying Mermaid diagram fences.
pub(crate) const SMD_LANG_MERMAID: &str = "mermaid";
/// Lowercase language tag identifying ECharts diagram fences.
pub(crate) const SMD_LANG_ECHART: &str = "echart";
/// Alternate plural language tag identifying ECharts diagram fences.
pub(crate) const SMD_LANG_ECHARTS: &str = "echarts";
/// Lowercase language tag identifying live native HTML preview fences.
pub(crate) const SMD_LANG_HTML: &str = "html";
/// Lowercase language tag identifying LaTeX display math fences.
pub(crate) const SMD_LANG_MATH: &str = "math";
/// Alternate language tag identifying LaTeX display math fences.
pub(crate) const SMD_LANG_LATEX: &str = "latex";
/// Checked task checkbox prefix (lowercase x).
pub(crate) const SMD_TASK_CHECKED_LOWER: &str = "[x] ";
/// Checked task checkbox prefix (uppercase X).
pub(crate) const SMD_TASK_CHECKED_UPPER: &str = "[X] ";
/// Unchecked task checkbox prefix.
pub(crate) const SMD_TASK_UNCHECKED: &str = "[ ] ";
/// Unchecked task checkbox exact token without trailing text.
pub(crate) const SMD_TASK_UNCHECKED_BARE: &str = "[ ]";
/// Checked task checkbox exact token (lowercase) without trailing text.
pub(crate) const SMD_TASK_CHECKED_BARE_LOWER: &str = "[x]";
/// Checked task checkbox exact token (uppercase) without trailing text.
pub(crate) const SMD_TASK_CHECKED_BARE_UPPER: &str = "[X]";
/// Opening `<summary>` tag prefix for collapsible HTML `<details>` blocks.
pub(crate) const SMD_SUMMARY_OPEN: &str = "<summary";
/// Closing `</summary>` tag for collapsible HTML `<details>` blocks.
pub(crate) const SMD_SUMMARY_CLOSE: &str = "</summary>";
/// Lowercase inline HTML tag identifying code spans.
pub(crate) const SMD_INLINE_TAG_CODE: &str = "code";
/// Lowercase inline HTML tag identifying highlighted spans.
pub(crate) const SMD_INLINE_TAG_MARK: &str = "mark";
/// Footnote definition opening prefix.
pub(crate) const SMD_FOOTNOTE_PREFIX: &str = "[^";
/// Footnote definition separator between identifier and content.
pub(crate) const SMD_FOOTNOTE_SEP: &str = "]:";
/// Initial monotonic block identifier assigned to the first committed block.
pub(crate) const SMD_FIRST_BLOCK_ID: u64 = 1;
/// Hard break trailing two-space suffix.
pub(crate) const SMD_HARD_BREAK_SPACES: &str = "  ";
/// ASCII backslash byte.
pub(crate) const SMD_BYTE_BACKSLASH: u8 = b'\\';
/// ASCII backtick byte.
pub(crate) const SMD_BYTE_BACKTICK: u8 = b'`';
/// ASCII dollar byte.
pub(crate) const SMD_BYTE_DOLLAR: u8 = b'$';
/// ASCII asterisk byte.
pub(crate) const SMD_BYTE_STAR: u8 = b'*';
/// ASCII tilde byte.
pub(crate) const SMD_BYTE_TILDE: u8 = b'~';
/// ASCII bang byte.
pub(crate) const SMD_BYTE_BANG: u8 = b'!';
/// ASCII left bracket byte.
pub(crate) const SMD_BYTE_LBRACKET: u8 = b'[';
/// ASCII right bracket byte.
pub(crate) const SMD_BYTE_RBRACKET: u8 = b']';
/// ASCII left paren byte.
pub(crate) const SMD_BYTE_LPAREN: u8 = b'(';
/// ASCII right paren byte.
pub(crate) const SMD_BYTE_RPAREN: u8 = b')';
/// ASCII caret byte.
pub(crate) const SMD_BYTE_CARET: u8 = b'^';
/// ASCII hash byte.
pub(crate) const SMD_BYTE_HASH: u8 = b'#';
/// ASCII pipe byte.
pub(crate) const SMD_BYTE_PIPE: u8 = b'|';
/// ASCII dash byte.
pub(crate) const SMD_BYTE_DASH: u8 = b'-';
/// ASCII underscore byte.
pub(crate) const SMD_BYTE_UNDERSCORE: u8 = b'_';
/// ASCII greater-than byte.
pub(crate) const SMD_BYTE_GT: u8 = b'>';
/// ASCII less-than byte.
pub(crate) const SMD_BYTE_LT: u8 = b'<';
/// ASCII equals byte.
pub(crate) const SMD_BYTE_EQ: u8 = b'=';
/// ASCII space byte.
pub(crate) const SMD_BYTE_SPACE: u8 = b' ';
/// ASCII newline byte.
pub(crate) const SMD_BYTE_NEWLINE: u8 = b'\n';
/// ASCII carriage return byte.
pub(crate) const SMD_BYTE_CR: u8 = b'\r';
pub(crate) const SMD_INLINE_TAG_STRONG: &str = "strong";
pub(crate) const SMD_BYTE_PLUS: u8 = b'+';
pub(crate) const SMD_BYTE_DOT: u8 = b'.';
