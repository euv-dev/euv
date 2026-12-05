/// Short button glyph for Bold.
pub(crate) const RTB_LBL_BOLD: &str = "B";
/// Short button glyph for Italic.
pub(crate) const RTB_LBL_ITALIC: &str = "I";
/// Short button glyph for Strikethrough.
pub(crate) const RTB_LBL_STRIKE: &str = "S";
/// Short button glyph for Inline Code.
pub(crate) const RTB_LBL_CODE: &str = "</>";
/// Short button glyph for Heading.
pub(crate) const RTB_LBL_HEADING: &str = "H";
/// Short button glyph for Blockquote.
pub(crate) const RTB_LBL_QUOTE: &str = "Quote";
/// Short button glyph for Bullet List.
pub(crate) const RTB_LBL_LIST: &str = "List";
/// Short button glyph for Link insertion.
pub(crate) const RTB_LBL_LINK: &str = "Link";
/// Short button glyph for Table insertion.
pub(crate) const RTB_LBL_TABLE: &str = "Table";
/// Short button glyph for Undo.
pub(crate) const RTB_LBL_UNDO: &str = "Undo";
/// Short button glyph for Redo.
pub(crate) const RTB_LBL_REDO: &str = "Redo";
/// Accessible label for Bold button.
pub(crate) const RTB_A11Y_BOLD: &str = "Toggle bold formatting";
/// Accessible label for Italic button.
pub(crate) const RTB_A11Y_ITALIC: &str = "Toggle italic formatting";
/// Accessible label for Strike button.
pub(crate) const RTB_A11Y_STRIKE: &str = "Toggle strikethrough formatting";
/// Accessible label for Code button.
pub(crate) const RTB_A11Y_CODE: &str = "Toggle inline code formatting";
/// Accessible label for Heading button.
pub(crate) const RTB_A11Y_HEADING: &str = "Insert heading";
/// Accessible label for Quote button.
pub(crate) const RTB_A11Y_QUOTE: &str = "Insert blockquote";
/// Accessible label for List button.
pub(crate) const RTB_A11Y_LIST: &str = "Insert bullet list";
/// Accessible label for Link button.
pub(crate) const RTB_A11Y_LINK: &str = "Insert Markdown link";
/// Accessible label for Table button.
pub(crate) const RTB_A11Y_TABLE: &str = "Insert Markdown table";
/// Accessible label for Undo button.
pub(crate) const RTB_A11Y_UNDO: &str = "Undo last edit";
/// Accessible label for Redo button.
pub(crate) const RTB_A11Y_REDO: &str = "Redo last edit";
/// Accessible label for the formatting toolbar container.
pub(crate) const RTB_A11Y_ROOT: &str = "Markdown and rich text formatting toolbar";
/// Default placeholder text wrapped when formatting an empty selection.
pub(crate) const RTB_DEFAULT_PLACEHOLDER: &str = "text";
/// Markdown link template inserted by `apply_markdown_format`.
pub(crate) const RTB_LINK_URL_PLACEHOLDER: &str = "https://example.com";
/// Markdown table snippet inserted by `apply_markdown_format`.
pub(crate) const RTB_TABLE_TEMPLATE: &str =
    "| Column 1 | Column 2 |\n| --- | --- |\n| Value 1 | Value 2 |";
/// Height of hairline vertical separators inside the toolbar in logical pixels.
pub(crate) const RTB_DIVIDER_HEIGHT: f32 = 20.0;
