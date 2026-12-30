/// Maximum DOM element nesting depth allowed by the tolerant HTML preview parser.
pub(crate) const HTML_PREVIEW_MAX_DEPTH: usize = 64;

/// Maximum scene nodes emitted per HTML preview render to prevent pathological OOM or hangs.
pub(crate) const HTML_PREVIEW_MAX_NODES: usize = 4096;

/// Maximum parsed CSS style rules retained from `<style>` blocks in a single preview document.
pub(crate) const HTML_PREVIEW_MAX_STYLE_RULES: usize = 256;

/// Default body font size in logical pixels for rendered HTML preview text.
pub(crate) const HTML_PREVIEW_BODY_FONT_SIZE: f32 = 14.0;

/// Monospace font size in logical pixels for `<code>` and `<pre>` preview blocks.
pub(crate) const HTML_PREVIEW_CODE_FONT_SIZE: f32 = 13.0;

/// Default line-height multiplier for HTML preview text runs to prevent vertical line overlap.
pub(crate) const HTML_PREVIEW_LINE_HEIGHT: f32 = 1.55;

/// Heading line-height multiplier for `<h1>` through `<h6>`.
pub(crate) const HTML_PREVIEW_HEADING_LINE_HEIGHT: f32 = 1.3;

/// Vertical gap in logical pixels between wrapped inline span lines.
pub(crate) const HTML_PREVIEW_INLINE_ROW_GAP: f32 = 6.0;

/// Vertical gap in logical pixels between sibling block elements in HTML preview containers.
pub(crate) const HTML_PREVIEW_BLOCK_GAP: f32 = 10.0;

/// Font size scale in logical pixels for HTML headings `<h1>` through `<h6>`.
pub(crate) const HTML_PREVIEW_HEADING_SIZES: [f32; 6] = [24.0, 20.0, 17.5, 15.5, 14.0, 13.0];

/// Horizontal divider thickness in logical pixels for `<hr>` elements.
pub(crate) const HTML_PREVIEW_HR_HEIGHT: f32 = 1.0;

/// Left accent rail thickness in logical pixels for `<blockquote>` elements.
pub(crate) const HTML_PREVIEW_QUOTE_BAR_WIDTH: f32 = 3.0;

/// Minimum clamped CSS font size in logical pixels.
pub(crate) const HTML_PREVIEW_MIN_FONT_SIZE: f32 = 10.0;

/// Maximum clamped CSS font size in logical pixels.
pub(crate) const HTML_PREVIEW_MAX_FONT_SIZE: f32 = 40.0;

/// Maximum clamped CSS padding edge in logical pixels.
pub(crate) const HTML_PREVIEW_MAX_PADDING: f32 = 48.0;

/// Maximum clamped CSS corner radius in logical pixels.
pub(crate) const HTML_PREVIEW_MAX_RADIUS: f32 = 32.0;

/// Maximum clamped CSS flex gap in logical pixels.
pub(crate) const HTML_PREVIEW_MAX_GAP: f32 = 48.0;

/// Maximum clamped CSS margin edge in logical pixels.
pub(crate) const HTML_PREVIEW_MAX_MARGIN: f32 = 48.0;

/// Minimum clamped CSS line-height multiplier.
pub(crate) const HTML_PREVIEW_MIN_LINE_HEIGHT: f32 = 1.1;

/// Maximum clamped CSS line-height multiplier.
pub(crate) const HTML_PREVIEW_MAX_LINE_HEIGHT: f32 = 2.2;

/// Progress and meter bar height in logical pixels.
pub(crate) const HTML_PREVIEW_PROGRESS_HEIGHT: f32 = 8.0;

/// Lowercase HTML tag literal for `<html>`.
pub(crate) const HTML_TAG_HTML: &str = "html";

/// Lowercase HTML tag literal for `<head>`.
pub(crate) const HTML_TAG_HEAD: &str = "head";

/// Lowercase HTML tag literal for `<body>`.
pub(crate) const HTML_TAG_BODY: &str = "body";

/// Lowercase HTML tag literal for `<style>`.
pub(crate) const HTML_TAG_STYLE: &str = "style";

/// Lowercase HTML tag literal for `<blockquote>`.
pub(crate) const HTML_TAG_BLOCKQUOTE: &str = "blockquote";

/// Lowercase HTML tag literal for `<details>`.
pub(crate) const HTML_TAG_DETAILS: &str = "details";

/// Lowercase HTML tag literal for `<summary>`.
pub(crate) const HTML_TAG_SUMMARY: &str = "summary";

/// Lowercase HTML tag literal for `<figure>`.
pub(crate) const HTML_TAG_FIGURE: &str = "figure";

/// Lowercase HTML tag literal for `<figcaption>`.
pub(crate) const HTML_TAG_FIGCAPTION: &str = "figcaption";

/// Lowercase HTML tag literal for `<tbody>`.
pub(crate) const HTML_TAG_TBODY: &str = "tbody";

/// Lowercase HTML tag literal for `<tfoot>`.
pub(crate) const HTML_TAG_TFOOT: &str = "tfoot";

/// Lowercase HTML tag literal for `<button>`.
pub(crate) const HTML_TAG_BUTTON: &str = "button";

/// Lowercase HTML tag literal for `<input>`.
pub(crate) const HTML_TAG_INPUT: &str = "input";

/// Lowercase HTML tag literal for `<progress>`.
pub(crate) const HTML_TAG_PROGRESS: &str = "progress";

/// Lowercase HTML tag literal for `<meter>`.
pub(crate) const HTML_TAG_METER: &str = "meter";

/// Lowercase HTML boolean attribute literal for `checked`.
pub(crate) const HTML_ATTR_CHECKED: &str = "checked";
/// Lowercase HTML class attribute literal.
pub(crate) const HTML_ATTR_CLASS: &str = "class";
/// Lowercase HTML value attribute literal.
pub(crate) const HTML_ATTR_VALUE: &str = "value";
/// CSS normal font style keyword.
pub(crate) const HTML_CSS_NORMAL: &str = "normal";
/// CSS none decoration or display keyword.
pub(crate) const HTML_CSS_NONE: &str = "none";
/// CSS logical inline-start alignment keyword.
pub(crate) const HTML_CSS_START: &str = "start";
/// CSS flex-start alignment keyword.
pub(crate) const HTML_CSS_FLEX_START: &str = "flex-start";
/// ASCII ampersand byte starting an HTML entity.
pub(crate) const HTML_BYTE_AMPERSAND: u8 = b'&';
/// ASCII semicolon byte terminating an HTML entity.
pub(crate) const HTML_BYTE_SEMICOLON: u8 = b';';

/// Lowercase HTML boolean attribute literal for `open`.
pub(crate) const HTML_ATTR_OPEN: &str = "open";

/// Unicode bullet glyph used for unordered lists and `&bull;`.
pub(crate) const HTML_BULLET_CHAR: &str = "\u{2022}";

/// Unicode right-pointing triangle used for collapsed `<details>` headers.
pub(crate) const HTML_DISCLOSURE_CLOSED: &str = "\u{25B8}";

/// Unicode down-pointing triangle used for expanded `<details>` headers.
pub(crate) const HTML_DISCLOSURE_OPEN: &str = "\u{25BE}";
pub(crate) const HTML_BYTE_LT: u8 = b'<';
pub(crate) const HTML_BYTE_SLASH: u8 = b'/';
pub(crate) const HTML_BYTE_GT: u8 = b'>';
pub(crate) const HTML_BYTE_BANG: u8 = b'!';
pub(crate) const HTML_BYTE_QUESTION: u8 = b'?';
pub(crate) const HTML_BYTE_DASH: u8 = b'-';
pub(crate) const HTML_BYTE_UNDERSCORE: u8 = b'_';
pub(crate) const HTML_BYTE_COLON: u8 = b':';
pub(crate) const HTML_BYTE_EQUALS: u8 = b'=';
pub(crate) const HTML_BYTE_QUOTE: u8 = b'"';
pub(crate) const HTML_BYTE_APOSTROPHE: u8 = b'\'';
pub(crate) const HTML_BYTE_OPEN_BRACE: u8 = b'{';
pub(crate) const HTML_BYTE_CLOSE_BRACE: u8 = b'}';
pub(crate) const HTML_BYTE_STAR: u8 = b'*';
pub(crate) const HTML_COMMENT_PREFIX: &[u8; 4] = b"<!--";
pub(crate) const HTML_TAG_SUB: &str = "sub";
/// Maximum logical viewport height in pixels for scrollable HTML `<pre>` blocks.
pub(crate) const HTML_PREVIEW_PRE_MAX_HEIGHT: f32 = 360.0;
/// Maximum logical viewport height in pixels for scrollable HTML `<table>` containers.
pub(crate) const HTML_PREVIEW_TABLE_MAX_HEIGHT: f32 = 360.0;
/// Minimum readable column width in logical pixels for HTML `<table>` cells before horizontal scrolling activates.
pub(crate) const HTML_PREVIEW_TABLE_MIN_COL_W: f32 = 88.0;
/// Maximum auto-sized intrinsic column width in logical pixels for HTML `<table>` cells.
pub(crate) const HTML_PREVIEW_TABLE_MAX_COL_W: f32 = 240.0;
