use super::*;

/// Exact VS Code `Eva Light Bold` editor background (`#EBEEF5`).
pub const EVA_LIGHT_BG: u32 = 0xEBEEF5;
/// Exact VS Code `Eva Light Bold` header / tab strip background (`#E1E4EB`).
pub const EVA_LIGHT_HEADER_BG: u32 = 0xE1E4EB;
/// Exact VS Code `Eva Light Bold` border color (`#CED1D7`).
pub const EVA_LIGHT_BORDER: u32 = 0xCED1D7;
/// Exact VS Code `Eva Light Bold` foreground text (`#5D5D5F`).
pub const EVA_LIGHT_FG: u32 = 0x5D5D5F;
/// Exact VS Code `Eva Light Bold` line number foreground (`#B3B3B4`).
pub const EVA_LIGHT_LINE_NUM: u32 = 0xB3B3B4;
/// Exact VS Code `Eva Light Bold` active line number foreground (`#5D5D5F`).
pub const EVA_LIGHT_LINE_NUM_ACTIVE: u32 = 0x5D5D5F;
/// Exact VS Code `Eva Light Bold` active / highlighted line background (`#E3E6ED`).
pub const EVA_LIGHT_LINE_HL: u32 = 0xE3E6ED;
/// Exact VS Code `Eva Light Bold` comment foreground (`#A9A9AA`, italic).
pub const EVA_LIGHT_COMMENT: u32 = 0xA9A9AA;
/// Exact VS Code `Eva Light Bold` storage / import keyword foreground (`#7C4DFF`, bold).
pub const EVA_LIGHT_KEYWORD: u32 = 0x7C4DFF;
/// Exact VS Code `Eva Light Bold` control-flow / logical / comparison keyword foreground (`#C838C6`, bold).
pub const EVA_LIGHT_CONTROL: u32 = 0xC838C6;
/// Exact VS Code `Eva Light Bold` `self` / `this` / `super` language variable foreground (`#FA278E`, bold).
pub const EVA_LIGHT_SELF: u32 = 0xFA278E;
/// Exact VS Code `Eva Light Bold` operator foreground (`#00BEC4`).
pub const EVA_LIGHT_OPERATOR: u32 = 0x00BEC4;
/// Exact VS Code `Eva Light Bold` string literal foreground (`#53A053`).
pub const EVA_LIGHT_STRING: u32 = 0x53A053;
/// Exact VS Code `Eva Light Bold` string escape character foreground (`#888888`).
pub const EVA_LIGHT_ESCAPE: u32 = 0x888888;
/// Exact VS Code `Eva Light Bold` numeric literal / constant variable foreground (`#FF6D12`).
pub const EVA_LIGHT_NUMBER: u32 = 0xFF6D12;
/// Exact VS Code `Eva Light Bold` language constant / boolean foreground (`#C838C6`, bold).
pub const EVA_LIGHT_CONSTANT: u32 = 0xC838C6;
/// Exact VS Code `Eva Light Bold` function / macro / attribute / lifetime foreground (`#437AED`, bold).
pub const EVA_LIGHT_FUNCTION: u32 = 0x437AED;
/// Exact VS Code `Eva Light Bold` user type / struct / trait foreground (`#00BEC4`).
pub const EVA_LIGHT_TYPE: u32 = 0x00BEC4;
/// Exact VS Code `Eva Light Bold` primitive / numeric type foreground (`#EF8ED8`).
pub const EVA_LIGHT_PRIMITIVE: u32 = 0xEF8ED8;
/// Exact VS Code `Eva Light Bold` parameter / bold markup foreground (`#F0AA0B`).
pub const EVA_LIGHT_PARAM: u32 = 0xF0AA0B;
/// Exact VS Code `Eva Light Bold` property / namespace / `Result` / heading foreground (`#CD6069`).
pub const EVA_LIGHT_PROPERTY: u32 = 0xCD6069;
/// Exact VS Code `Eva Light Bold` comma / delimiter punctuation foreground (`#A0A1A7F2`).
pub const EVA_LIGHT_PUNCT: u32 = 0xA0A1A7;
/// Exact VS Code `Eva Light Bold` comma punctuation alpha (`0xF2`).
pub const EVA_LIGHT_PUNCT_ALPHA: u8 = 0xF2;
/// Exact VS Code `Eva Light Bold` colon separator punctuation foreground (`#8E8E90`).
pub const EVA_LIGHT_PUNCT_COLON: u32 = 0x8E8E90;
/// Exact VS Code `Eva Light Bold` statement terminator (`;`) punctuation foreground (`#A9A9AA`).
pub const EVA_LIGHT_PUNCT_SEMI: u32 = 0xA9A9AA;
/// Exact VS Code `Eva Light Bold` accessor dot / assignment punctuation foreground (`#5D5D5FD8`).
pub const EVA_LIGHT_PUNCT_DOT: u32 = 0x5D5D5F;
/// Exact VS Code `Eva Light Bold` accessor dot / bracket level 1 alpha (`0xD8`).
pub const EVA_LIGHT_PUNCT_DOT_ALPHA: u8 = 0xD8;
/// Exact VS Code `Eva Light Bold` inline code background (`#E5E8EF`).
pub const EVA_LIGHT_INLINE_CODE_BG: u32 = 0xE5E8EF;
/// Exact VS Code `Eva Light Bold` inline code foreground (`#53A053`).
pub const EVA_LIGHT_INLINE_CODE_FG: u32 = 0x53A053;
/// Exact VS Code `Eva Light Bold` blockquote background (`#E0E3E9`).
pub const EVA_LIGHT_QUOTE_BG: u32 = 0xE0E3E9;
/// Exact VS Code `Eva Light Bold` blockquote border (`#598DEF`).
pub const EVA_LIGHT_QUOTE_BORDER: u32 = 0x598DEF;
/// Exact VS Code `Eva Light Bold` hyperlink foreground (`#437AED`).
pub const EVA_LIGHT_LINK: u32 = 0x437AED;
/// Exact VS Code `Eva Light Bold` diff inserted line / gutter foreground (`#44C145`).
pub const EVA_LIGHT_DIFF_ADD: u32 = 0x44C145;
/// Exact VS Code `Eva Light Bold` diff deleted line / gutter foreground (`#F14C4C`).
pub const EVA_LIGHT_DIFF_DEL: u32 = 0xF14C4C;
/// Exact VS Code `Eva Light Bold` diff hunk header / range foreground (`#9277E6`).
pub const EVA_LIGHT_DIFF_HEADER: u32 = 0x9277E6;
/// Exact VS Code `Eva Light Bold` `diffEditor.insertedLineBackground` alpha (`#44C14533`).
pub const EVA_LIGHT_DIFF_ADD_LINE_ALPHA: u8 = 0x33;
/// Exact VS Code `Eva Light Bold` `diffEditor.insertedTextBackground` alpha (`#44C14559`).
pub const EVA_LIGHT_DIFF_ADD_TEXT_ALPHA: u8 = 0x59;
/// Exact VS Code `Eva Light Bold` `diffEditor.removedLineBackground` alpha (`#F14C4C21`).
pub const EVA_LIGHT_DIFF_DEL_LINE_ALPHA: u8 = 0x21;
/// Exact VS Code `Eva Light Bold` `diffEditor.removedTextBackground` alpha (`#F14C4C33`).
pub const EVA_LIGHT_DIFF_DEL_TEXT_ALPHA: u8 = 0x33;
/// Exact VS Code `Eva Light Bold` `diffEditor.diagonalFill` color (`#C4C7CD`).
pub const EVA_LIGHT_DIFF_DIAGONAL: u32 = 0xC4C7CD;
/// Exact VS Code `Eva Light Bold` `diffEditor.unchangedRegionBackground` (`#E4E7EE`).
pub const EVA_LIGHT_DIFF_UNCHANGED_BG: u32 = 0xE4E7EE;
/// Exact VS Code `Eva Light Bold` `diffEditor.unchangedRegionForeground` (`#5D5D5F`).
pub const EVA_LIGHT_DIFF_UNCHANGED_FG: u32 = 0x5D5D5F;
/// Exact VS Code `Eva Light Bold` `editorBracketHighlight.foreground1..6` RGB values.
pub const EVA_LIGHT_BRACKETS_RGB: [u32; 6] =
    [0x5D5D5F, 0xC838C6, 0x7C4DFF, 0xF183DA, 0x00BEC4, 0x3EC141];
/// Exact VS Code `Eva Dark Bold` editor background (`#282C34`).
pub const EVA_DARK_BG: u32 = 0x282C34;
/// Exact VS Code `Eva Dark Bold` header / tab strip background (`#21252B`).
pub const EVA_DARK_HEADER_BG: u32 = 0x21252B;
/// Exact VS Code `Eva Dark Bold` `editorGroup.border` color (`#181A1F`).
pub const EVA_DARK_BORDER: u32 = 0x181A1F;
/// Exact VS Code `Eva Dark Bold` foreground text (`#B0B7C3`).
pub const EVA_DARK_FG: u32 = 0xB0B7C3;
/// Exact VS Code `Eva Dark Bold` line number foreground (`#535773`).
pub const EVA_DARK_LINE_NUM: u32 = 0x535773;
/// Exact VS Code `Eva Dark Bold` active line number foreground (`#9DA5B3`).
pub const EVA_DARK_LINE_NUM_ACTIVE: u32 = 0x9DA5B3;
/// Exact VS Code `Eva Dark Bold` active / highlighted line background (`#2F323C`).
pub const EVA_DARK_LINE_HL: u32 = 0x2F323C;
/// Exact VS Code `Eva Dark Bold` comment foreground (`#676E95`, italic).
pub const EVA_DARK_COMMENT: u32 = 0x676E95;
/// Exact VS Code `Eva Dark Bold` storage / import keyword foreground (`#A78CFA`, bold).
pub const EVA_DARK_KEYWORD: u32 = 0xA78CFA;
/// Exact VS Code `Eva Dark Bold` control-flow / logical / comparison keyword foreground (`#CF68E1`, bold).
pub const EVA_DARK_CONTROL: u32 = 0xCF68E1;
/// Exact VS Code `Eva Dark Bold` `self` / `this` / `super` language variable foreground (`#F02B77`, bold).
pub const EVA_DARK_SELF: u32 = 0xF02B77;
/// Exact VS Code `Eva Dark Bold` operator foreground (`#56B7C3`).
pub const EVA_DARK_OPERATOR: u32 = 0x56B7C3;
/// Exact VS Code `Eva Dark Bold` string literal foreground (`#98C379`).
pub const EVA_DARK_STRING: u32 = 0x98C379;
/// Exact VS Code `Eva Dark Bold` string escape character foreground (`#8A97C3`).
pub const EVA_DARK_ESCAPE: u32 = 0x8A97C3;
/// Exact VS Code `Eva Dark Bold` numeric literal / constant variable foreground (`#FF9070`).
pub const EVA_DARK_NUMBER: u32 = 0xFF9070;
/// Exact VS Code `Eva Dark Bold` language constant / boolean foreground (`#CF68E1`, bold).
pub const EVA_DARK_CONSTANT: u32 = 0xCF68E1;
/// Exact VS Code `Eva Dark Bold` function / macro / attribute / lifetime foreground (`#6495EE`, bold).
pub const EVA_DARK_FUNCTION: u32 = 0x6495EE;
/// Exact VS Code `Eva Dark Bold` user type / struct / trait foreground (`#56B7C3`).
pub const EVA_DARK_TYPE: u32 = 0x56B7C3;
/// Exact VS Code `Eva Dark Bold` primitive / numeric type foreground (`#FF6AB3`).
pub const EVA_DARK_PRIMITIVE: u32 = 0xFF6AB3;
/// Exact VS Code `Eva Dark Bold` parameter / bold markup foreground (`#E4BF7F`).
pub const EVA_DARK_PARAM: u32 = 0xE4BF7F;
/// Exact VS Code `Eva Dark Bold` property / namespace / `Result` / heading foreground (`#E06C75`).
pub const EVA_DARK_PROPERTY: u32 = 0xE06C75;
/// Exact VS Code `Eva Dark Bold` comma / delimiter punctuation foreground (`#79859D`).
pub const EVA_DARK_PUNCT: u32 = 0x79859D;
/// Exact VS Code `Eva Dark Bold` colon separator punctuation foreground (`#8E99B1`).
pub const EVA_DARK_PUNCT_COLON: u32 = 0x8E99B1;
/// Exact VS Code `Eva Dark Bold` statement terminator (`;`) punctuation foreground (`#676E95`).
pub const EVA_DARK_PUNCT_SEMI: u32 = 0x676E95;
/// Exact VS Code `Eva Dark Bold` accessor dot / assignment punctuation foreground (`#838FA7`).
pub const EVA_DARK_PUNCT_DOT: u32 = 0x838FA7;
/// Exact VS Code `Eva Dark Bold` inline code background (`#181A1F`).
pub const EVA_DARK_INLINE_CODE_BG: u32 = 0x181A1F;
/// Exact VS Code `Eva Dark Bold` inline code foreground (`#98C379`).
pub const EVA_DARK_INLINE_CODE_FG: u32 = 0x98C379;
/// Exact VS Code `Eva Dark Bold` blockquote background (`#31353C`).
pub const EVA_DARK_QUOTE_BG: u32 = 0x31353C;
/// Exact VS Code `Eva Dark Bold` blockquote border (`#4283F5`).
pub const EVA_DARK_QUOTE_BORDER: u32 = 0x4283F5;
/// Exact VS Code `Eva Dark Bold` hyperlink foreground (`#6495EE`).
pub const EVA_DARK_LINK: u32 = 0x6495EE;
/// Exact VS Code `Eva Dark Bold` diff inserted line foreground (`#4EC150`).
pub const EVA_DARK_DIFF_ADD: u32 = 0x4EC150;
/// Exact VS Code `Eva Dark Bold` `editorGutter.addedBackground` (`#40AD41`).
pub const EVA_DARK_DIFF_GUTTER_ADD: u32 = 0x40AD41;
/// Exact VS Code `Eva Dark Bold` diff deleted line / gutter foreground (`#F14C4C`).
pub const EVA_DARK_DIFF_DEL: u32 = 0xF14C4C;
/// Exact VS Code `Eva Dark Bold` diff hunk header / range foreground (`#A78CFA`).
pub const EVA_DARK_DIFF_HEADER: u32 = 0xA78CFA;
/// Exact VS Code `Eva Dark Bold` `diffEditor.insertedLineBackground` alpha (`#4EC15019`).
pub const EVA_DARK_DIFF_ADD_LINE_ALPHA: u8 = 0x19;
/// Exact VS Code `Eva Dark Bold` `diffEditor.insertedTextBackground` alpha (`#4EC15033`).
pub const EVA_DARK_DIFF_ADD_TEXT_ALPHA: u8 = 0x33;
/// Exact VS Code `Eva Dark Bold` `diffEditor.removedLineBackground` alpha (`#F14C4C33`).
pub const EVA_DARK_DIFF_DEL_LINE_ALPHA: u8 = 0x33;
/// Exact VS Code `Eva Dark Bold` `diffEditor.removedTextBackground` alpha (`#F14C4C4C`).
pub const EVA_DARK_DIFF_DEL_TEXT_ALPHA: u8 = 0x4C;
/// Exact VS Code `Eva Dark Bold` `diffEditor.diagonalFill` color (`#5F668B`).
pub const EVA_DARK_DIFF_DIAGONAL: u32 = 0x5F668B;
/// Exact VS Code `Eva Dark Bold` `diffEditor.unchangedRegionBackground` (`#252931`).
pub const EVA_DARK_DIFF_UNCHANGED_BG: u32 = 0x252931;
/// Exact VS Code `Eva Dark Bold` `diffEditor.unchangedRegionForeground` (`#B0B7C3`).
pub const EVA_DARK_DIFF_UNCHANGED_FG: u32 = 0xB0B7C3;
/// Exact VS Code `Eva Dark Bold` `editorBracketHighlight.foreground1..6` RGB values.
pub const EVA_DARK_BRACKETS_RGB: [u32; 6] =
    [0x838FA7, 0xCF68E1, 0xA78CFA, 0xFF6AB3, 0x56B7C3, 0x3EC141];

pub(crate) const CODE_DOT_RED: u32 = 0xFF5F56;
pub(crate) const CODE_DOT_YELLOW: u32 = 0xFFBD2E;
pub(crate) const CODE_DOT_GREEN: u32 = 0x27C93F;
pub(crate) const CODE_DEFAULT_LANG: &str = "text";
pub(crate) const CODE_LANG_RUST: &str = "rust";
pub(crate) const CODE_LANG_DIFF: &str = "diff";
pub(crate) const CODE_LANG_JSON: &str = "json";
pub(crate) const CODE_LANG_TOML: &str = "toml";
pub(crate) const CODE_LANG_YAML: &str = "yaml";
pub(crate) const CODE_LANG_HTTP: &str = "http";
pub(crate) const CODE_LANG_MERMAID: &str = "mermaid";
pub(crate) const CODE_LANG_ECHART: &str = "echart";
pub(crate) const CODE_LANG_ECHARTS: &str = "echarts";
pub(crate) const CODE_LANG_MATH: &str = "math";
pub(crate) const CODE_LANG_LATEX: &str = "latex";
pub(crate) const CODE_META_TITLE_PREFIX: &str = "title=";
pub(crate) const CODE_META_FILENAME_PREFIX: &str = "filename=";
pub(crate) const CODE_SCHEME_SEP: &str = "://";
pub(crate) const CODE_SCHEME_HTTP_WORD: &str = "http";
pub(crate) const CODE_SCHEME_HTTPS_WORD: &str = "https";
pub(crate) const MD_CALLOUT_DETAILS: &str = "details";
pub(crate) const MD_DETAILS_OPEN_ATTR: &str = "open";
pub(crate) const MD_ECHART_KEY_TYPE: &str = "type";
pub(crate) const MD_ECHART_KEY_TITLE: &str = "title";
pub(crate) const MD_ECHART_KEY_LABELS: &str = "labels";
pub(crate) const MD_ECHART_KEY_XAXIS: &str = "xaxis";
pub(crate) const MD_ECHART_KEY_DATA: &str = "data";
pub(crate) const MD_ECHART_KEY_SERIES: &str = "series";
pub(crate) const MD_ECHART_KEY_NAME: &str = "name";
pub(crate) const MD_ECHART_TYPE_LINE: &str = "line";
pub(crate) const MD_ECHART_TYPE_AREA: &str = "area";
pub(crate) const MD_ECHART_TYPE_PIE: &str = "pie";
pub(crate) const MD_ECHART_TYPE_DONUT: &str = "donut";
pub(crate) const MD_ECHART_DEFAULT_SERIES: &str = "Series";
pub(crate) const MD_ECHART_FALLBACK_ITEM: &str = "Item";
pub(crate) const MD_ECHART_HEIGHT: f32 = 300.0;
pub(crate) const MD_INDENT_CODE_SPACES: &str = "    ";
pub(crate) const CODE_HINT_FN: &str = "fn ";
pub(crate) const CODE_HINT_LET: &str = "let ";
pub(crate) const CODE_HINT_IMPL: &str = "impl ";
pub(crate) const CODE_HINT_PUB: &str = "pub ";
pub(crate) const CODE_HINT_GET: &str = "GET ";
pub(crate) const CODE_HINT_POST: &str = "POST ";
pub(crate) const CODE_BUTTON_COPY: &str = "Copy";
pub(crate) const CODE_BUTTON_COPIED: &str = "Copied";
pub(crate) const CODE_BUTTON_EXPAND: &str = "Expand";
pub(crate) const CODE_BUTTON_COLLAPSE: &str = "Collapse";
pub(crate) const CODE_BUTTON_PREVIEW: &str = "Preview";
pub(crate) const CODE_BUTTON_CODE: &str = "Code";
pub(crate) const CODE_BUTTON_FULLSCREEN: &str = "Fullscreen";
pub(crate) const CODE_BUTTON_CLOSE: &str = "Close";
pub(crate) const CODE_LINE_SINGULAR: &str = "line";
pub(crate) const CODE_LINE_PLURAL: &str = "lines";
pub(crate) const CODE_FULLSCREEN_OVERLAY_NAME: &str = "EuvCodeBlockFullscreen";
pub(crate) const CODE_THEME_LABEL_LIGHT: &str = "Eva Light Bold";
pub(crate) const CODE_THEME_LABEL_DARK: &str = "Eva Dark Bold";
pub(crate) const CODE_DEFAULT_MAX_HEIGHT: f32 = 360.0;
pub(crate) const CODE_FONT_SIZE: f32 = 12.5;
pub(crate) const CODE_MODAL_FONT_SIZE: f32 = 13.5;
pub(crate) const CODE_GUTTER_PAD_LEFT: f32 = 8.0;
pub(crate) const CODE_GUTTER_PAD_RIGHT: f32 = 10.0;
pub(crate) const CODE_GUTTER_MIN_WIDTH: f32 = 28.0;
pub(crate) const CODE_BODY_PAD_X: f32 = 10.0;
pub(crate) const CODE_BODY_PAD_Y: f32 = 8.0;
pub(crate) const CODE_LINE_GAP: f32 = 0.0;
pub(crate) const MD_ALERT_LABEL_NOTE: &str = "NOTE";
pub(crate) const MD_ALERT_LABEL_TIP: &str = "TIP";
pub(crate) const MD_ALERT_LABEL_IMPORTANT: &str = "IMPORTANT";
pub(crate) const MD_ALERT_LABEL_WARNING: &str = "WARNING";
pub(crate) const MD_ALERT_LABEL_CAUTION: &str = "CAUTION";
pub(crate) const MD_ALERT_TAG_NOTE: &str = "[!NOTE]";
pub(crate) const MD_ALERT_TAG_TIP: &str = "[!TIP]";
pub(crate) const MD_ALERT_TAG_IMPORTANT: &str = "[!IMPORTANT]";
pub(crate) const MD_ALERT_TAG_WARNING: &str = "[!WARNING]";
pub(crate) const MD_ALERT_TAG_CAUTION: &str = "[!CAUTION]";
pub(crate) const MD_CALLOUT_FENCE: &str = ":::";
pub(crate) const MD_CALLOUT_NOTE: &str = "note";
pub(crate) const MD_CALLOUT_INFO: &str = "info";
pub(crate) const MD_CALLOUT_TIP: &str = "tip";
pub(crate) const MD_CALLOUT_IMPORTANT: &str = "important";
pub(crate) const MD_CALLOUT_WARNING: &str = "warning";
pub(crate) const MD_CALLOUT_DANGER: &str = "danger";
pub(crate) const MD_CALLOUT_CAUTION: &str = "caution";
pub(crate) const MD_MAX_BLOCK_NEST_DEPTH: usize = 8;
pub(crate) const MD_CHECKBOX_ON: &str = "[x]";
pub(crate) const MD_CHECKBOX_OFF: &str = "[ ]";
pub(crate) const MD_DETAILS_OPEN_TAG: &str = "<details";
pub(crate) const MD_DETAILS_CLOSE_TAG: &str = "</details>";
pub(crate) const MD_SUMMARY_OPEN_TAG: &str = "<summary>";
pub(crate) const MD_SUMMARY_CLOSE_TAG: &str = "</summary>";
pub(crate) const MD_DETAILS_DEFAULT_SUMMARY: &str = "Details";
pub(crate) const MD_MATH_BADGE: &str = "MATH";
pub(crate) const MD_FOOTNOTES_TITLE: &str = "Footnotes";
pub(crate) const MD_KBD_OPEN: &str = "<kbd>";
pub(crate) const MD_KBD_CLOSE: &str = "</kbd>";
pub(crate) const MD_MARK_OPEN: &str = "<mark>";
pub(crate) const MD_MARK_CLOSE: &str = "</mark>";
pub(crate) const MD_SUP_OPEN: &str = "<sup>";
pub(crate) const MD_SUP_CLOSE: &str = "</sup>";
pub(crate) const MD_SUB_OPEN: &str = "<sub>";
pub(crate) const MD_SUB_CLOSE: &str = "</sub>";
pub(crate) const MD_SCHEME_HTTP: &str = "http://";
pub(crate) const MD_SCHEME_HTTPS: &str = "https://";
pub(crate) const MD_SCHEME_MAILTO: &str = "mailto:";
pub(crate) const MD_SCHEME_DATA: &str = "data:";
pub(crate) const MD_SCHEME_BLOB: &str = "blob:";
pub(crate) const MD_HTML_CODE_OPEN: &str = "<code>";
pub(crate) const MD_HTML_CODE_CLOSE: &str = "</code>";
pub(crate) const MD_HTML_STRONG_OPEN: &str = "<strong>";
pub(crate) const MD_HTML_STRONG_CLOSE: &str = "</strong>";
pub(crate) const MD_HTML_B_OPEN: &str = "<b>";
pub(crate) const MD_HTML_B_CLOSE: &str = "</b>";
pub(crate) const MD_HTML_EM_OPEN: &str = "<em>";
pub(crate) const MD_HTML_EM_CLOSE: &str = "</em>";
pub(crate) const MD_HTML_I_OPEN: &str = "<i>";
pub(crate) const MD_HTML_I_CLOSE: &str = "</i>";
pub(crate) const MD_HTML_DEL_OPEN: &str = "<del>";
pub(crate) const MD_HTML_DEL_CLOSE: &str = "</del>";
pub(crate) const MD_HTML_S_OPEN: &str = "<s>";
pub(crate) const MD_HTML_S_CLOSE: &str = "</s>";
pub(crate) const MD_HTML_BR_TAG: &str = "<br>";
pub(crate) const MD_HTML_BR_SELF: &str = "<br/>";
pub(crate) const MD_HTML_BR_SPACED: &str = "<br />";
pub(crate) const MD_HTML_IMG_PREFIX: &str = "<img";
pub(crate) const MD_HTML_ATTR_SRC: &str = "src";
pub(crate) const MD_HTML_ATTR_ALT: &str = "alt";
pub(crate) const MD_HTML_P_CLOSE: &str = "</p>";
pub(crate) const MD_HTML_DIV_CLOSE: &str = "</div>";
pub(crate) const MD_HTML_P_OPEN: &str = "<p";
pub(crate) const MD_HTML_DIV_OPEN: &str = "<div";
pub(crate) const MD_IMAGE_MAX_DISPLAY_WIDTH: f32 = 680.0;
pub(crate) const MD_IMAGE_MAX_DISPLAY_HEIGHT: f32 = 520.0;
pub(crate) const MD_IMAGE_INLINE_MAX_HEIGHT: f32 = 28.0;
pub(crate) const MD_BADGE_HEIGHT: f32 = 20.0;
pub(crate) const MD_BADGE_MIN_WIDTH: f32 = 44.0;
pub(crate) const MD_BADGE_MAX_WIDTH: f32 = 260.0;
pub(crate) const MD_BADGE_MAX_NATURAL_HEIGHT: u32 = 44;
pub(crate) const MD_BADGE_ROW_GAP: f32 = 6.0;
pub(crate) const MD_BADGE_HOST_PATTERNS: [&str; 8] = [
    "img.shields.io",
    "shields.io/badge",
    "badgen.net",
    "flat.badgen.net",
    "codecov.io",
    "badge.svg",
    "actions/workflows/",
    "crates.io/crates/",
];
pub(crate) const MD_IMAGE_LOADING_PLACEHOLDER_HEIGHT: f32 = 160.0;
pub(crate) const MD_IMAGE_LIGHTBOX_OVERLAY_NAME: &str = "EuvMarkdownImageLightbox";
pub(crate) const MD_LIGHTBOX_A11Y_PREVIEW: &str = "Image preview";
pub(crate) const MD_LIGHTBOX_A11Y_ZOOM_OUT: &str = "Zoom out";
pub(crate) const MD_LIGHTBOX_A11Y_ZOOM_IN: &str = "Zoom in";
pub(crate) const MD_LIGHTBOX_A11Y_RESET_ZOOM: &str = "Reset zoom";
pub(crate) const MD_LIGHTBOX_A11Y_CLOSE: &str = "Close";
pub(crate) const MD_LIGHTBOX_MIN_ZOOM: f32 = 0.5;
pub(crate) const MD_LIGHTBOX_MAX_ZOOM: f32 = 4.0;
pub(crate) const MD_LIGHTBOX_ZOOM_STEP: f32 = 0.25;
pub(crate) const MD_LIGHTBOX_DBLCLICK_ZOOM: f32 = 2.0;
pub(crate) const MD_LIGHTBOX_DBLCLICK_MS: u64 = 350;
pub(crate) const MD_LIGHTBOX_DBLCLICK_DIST_PX: f32 = 24.0;
pub(crate) const MD_LIGHTBOX_DRAG_THRESHOLD_PX: f32 = 4.0;
pub(crate) const MD_LIGHTBOX_FIT_WIDTH_RATIO: f32 = 0.90;
pub(crate) const MD_LIGHTBOX_FIT_HEIGHT_RATIO: f32 = 0.82;
pub(crate) const MD_LIGHTBOX_WHEEL_SENSITIVITY: f32 = 0.0065;
pub(crate) const MD_LIGHTBOX_WHEEL_MIN_FACTOR: f32 = 0.5;
pub(crate) const MD_LIGHTBOX_WHEEL_MAX_FACTOR: f32 = 2.0;
pub(crate) const MD_LIGHTBOX_BUTTON_SIZE: f32 = 32.0;
pub(crate) const MD_LIGHTBOX_ICON_SIZE: f32 = 14.0;
pub(crate) const MD_LIGHTBOX_SCRIM_ALPHA: u8 = 219;
pub(crate) const MD_LIGHTBOX_TOOLBAR_BG_ALPHA: u8 = 238;
pub(crate) const MD_LIGHTBOX_CAPTION_BG_ALPHA: u8 = 214;
pub(crate) const MD_LIGHTBOX_BORDER_ALPHA: u8 = 42;
pub(crate) const MD_LIGHTBOX_DIVIDER_ALPHA: u8 = 36;
pub(crate) const MD_LIGHTBOX_BUTTON_BACKGROUND: u32 = 0x27272A;
pub(crate) const MD_LIGHTBOX_SURFACE_RGB: u32 = 0x18181B;
pub(crate) const MD_LIGHTBOX_SCRIM_RGB: u32 = 0x09090B;
pub(crate) const MD_LIGHTBOX_FG_RGB: u32 = 0xFAFAFA;
pub(crate) const MD_LIGHTBOX_CAPTION_FG_RGB: u32 = 0xE4E4E7;
pub(crate) const MD_MAX_INLINE_NEST_DEPTH: u8 = 4;
pub(crate) const MD_LATEX_FRAC: &str = "frac";
pub(crate) const MD_LATEX_SQRT: &str = "sqrt";
pub(crate) const MD_LATEX_TEXT: &str = "text";
pub(crate) const MD_LATEX_MATHRM: &str = "mathrm";
pub(crate) const MD_LATEX_MATHBF: &str = "mathbf";
pub(crate) const MD_LATEX_MATHIT: &str = "mathit";
pub(crate) const MD_LATEX_LEFT: &str = "left";
pub(crate) const MD_LATEX_RIGHT: &str = "right";
pub(crate) const MD_TABLE_COL_MIN_WIDTH: f32 = 104.0;
pub(crate) const MD_TABLE_COL_MAX_WIDTH: f32 = 460.0;
pub(crate) const MD_TABLE_CELL_H_PAD_ALLOWANCE: f32 = 38.0;
pub(crate) const MD_TABLE_HEADER_FONT_SIZE: f32 = 12.5;
pub(crate) const MD_TABLE_BODY_FONT_SIZE: f32 = 13.0;
pub(crate) const MD_TABLE_HEADER_TITLE: &str = "Table";
pub(crate) const MD_TABLE_FULLSCREEN_OVERLAY_NAME: &str = "EuvMarkdownTableFullscreen";
pub(crate) const MD_HIGHLIGHT_LIGHT_BG: u32 = 0xFEF08A;
pub(crate) const MD_HIGHLIGHT_DARK_BG: u32 = 0x854D0E;
pub(crate) const MD_HIGHLIGHT_LIGHT_FG: u32 = 0x1E293B;
pub(crate) const MD_HIGHLIGHT_DARK_FG: u32 = 0xFEF9C3;

pub(crate) const MD_EMOJI_MAX_LEN: usize = 18;

pub(crate) const MD_EMOJI_TABLE: &[(&str, &str)] = &[
    ("+1", "👍"),
    ("100", "💯"),
    ("art", "🎨"),
    ("book", "📖"),
    ("bug", "🐛"),
    ("bulb", "💡"),
    ("chart", "📊"),
    ("check", "✅"),
    ("clock", "⏱️"),
    ("fire", "🔥"),
    ("gear", "⚙️"),
    ("globe", "🌐"),
    ("heart", "❤️"),
    ("info", "ℹ️"),
    ("information_source", "ℹ️"),
    ("link", "🔗"),
    ("lock", "🔒"),
    ("memo", "📝"),
    ("package", "📦"),
    ("rocket", "🚀"),
    ("shield", "🛡️"),
    ("sparkles", "✨"),
    ("star", "⭐"),
    ("tada", "🎉"),
    ("thumbsup", "👍"),
    ("warning", "⚠️"),
    ("white_check_mark", "✅"),
    ("wrench", "🔧"),
    ("x", "❌"),
    ("zap", "⚡"),
];

pub(crate) const MD_LATEX_SYMBOLS: &[(&str, &str)] = &[
    ("Delta", "Δ"),
    ("Gamma", "Γ"),
    ("Lambda", "Λ"),
    ("Leftarrow", "⇐"),
    ("Leftrightarrow", "⇔"),
    ("Omega", "Ω"),
    ("Phi", "Φ"),
    ("Pi", "Π"),
    ("Psi", "Ψ"),
    ("Rightarrow", "⇒"),
    ("Sigma", "Σ"),
    ("Theta", "Θ"),
    ("Xi", "Ξ"),
    ("alpha", "α"),
    ("angle", "∠"),
    ("approx", "≈"),
    ("beta", "β"),
    ("cap", "∩"),
    ("cdot", "·"),
    ("cdots", "⋯"),
    ("chi", "χ"),
    ("cup", "∪"),
    ("degree", "°"),
    ("delta", "δ"),
    ("div", "÷"),
    ("dots", "…"),
    ("emptyset", "∅"),
    ("epsilon", "ε"),
    ("equiv", "≡"),
    ("eta", "η"),
    ("exists", "∃"),
    ("forall", "∀"),
    ("gamma", "γ"),
    ("ge", "≥"),
    ("geq", "≥"),
    ("iff", "⇔"),
    ("iiint", "∭"),
    ("iint", "∬"),
    ("in", "∈"),
    ("infty", "∞"),
    ("int", "∫"),
    ("iota", "ι"),
    ("kappa", "κ"),
    ("lambda", "λ"),
    ("land", "∧"),
    ("ldots", "…"),
    ("le", "≤"),
    ("leftarrow", "←"),
    ("leftrightarrow", "↔"),
    ("leq", "≤"),
    ("lor", "∨"),
    ("mapsto", "↦"),
    ("mp", "∓"),
    ("mu", "μ"),
    ("nabla", "∇"),
    ("ne", "≠"),
    ("neg", "¬"),
    ("neq", "≠"),
    ("notin", "∉"),
    ("nu", "ν"),
    ("oint", "∮"),
    ("omega", "ω"),
    ("oplus", "⊕"),
    ("otimes", "⊗"),
    ("parallel", "∥"),
    ("partial", "∂"),
    ("perp", "⊥"),
    ("phi", "φ"),
    ("pi", "π"),
    ("pm", "±"),
    ("prod", "∏"),
    ("propto", "∝"),
    ("psi", "ψ"),
    ("qquad", "    "),
    ("quad", "  "),
    ("rho", "ρ"),
    ("rightarrow", "→"),
    ("sigma", "σ"),
    ("sim", "∼"),
    ("simeq", "≃"),
    ("subset", "⊂"),
    ("subseteq", "⊆"),
    ("sum", "∑"),
    ("supset", "⊃"),
    ("supseteq", "⊇"),
    ("tau", "τ"),
    ("theta", "θ"),
    ("times", "×"),
    ("to", "→"),
    ("upsilon", "υ"),
    ("varepsilon", "ε"),
    ("varnothing", "∅"),
    ("varphi", "ϕ"),
    ("xi", "ξ"),
    ("zeta", "ζ"),
];

pub(crate) const KW_FN: &str = "fn";
pub(crate) const KW_LET: &str = "let";
pub(crate) const KW_MUT: &str = "mut";
pub(crate) const KW_PUB: &str = "pub";
pub(crate) const KW_MOD: &str = "mod";
pub(crate) const KW_STRUCT: &str = "struct";
pub(crate) const KW_ENUM: &str = "enum";
pub(crate) const KW_TRAIT: &str = "trait";
pub(crate) const KW_IMPL: &str = "impl";
pub(crate) const KW_CONST: &str = "const";
pub(crate) const KW_STATIC: &str = "static";
pub(crate) const KW_TYPE: &str = "type";
pub(crate) const KW_REF: &str = "ref";
pub(crate) const KW_ASYNC: &str = "async";
pub(crate) const KW_FUNCTION: &str = "function";
pub(crate) const KW_CLASS: &str = "class";
pub(crate) const KW_INTERFACE: &str = "interface";
pub(crate) const KW_VAR: &str = "var";
pub(crate) const KW_DEF: &str = "def";
pub(crate) const KW_LAMBDA: &str = "lambda";
pub(crate) const KW_LOCAL: &str = "local";
pub(crate) const KW_TABLE: &str = "table";
pub(crate) const KW_CREATE: &str = "create";
pub(crate) const KW_CTRL_USE: &str = "use";
pub(crate) const KW_CTRL_FOR: &str = "for";
pub(crate) const KW_CTRL_IN: &str = "in";
pub(crate) const KW_CTRL_WHILE: &str = "while";
pub(crate) const KW_CTRL_LOOP: &str = "loop";
pub(crate) const KW_CTRL_IF: &str = "if";
pub(crate) const KW_CTRL_ELSE: &str = "else";
pub(crate) const KW_CTRL_MATCH: &str = "match";
pub(crate) const KW_CTRL_RETURN: &str = "return";
pub(crate) const KW_CTRL_BREAK: &str = "break";
pub(crate) const KW_CTRL_CONTINUE: &str = "continue";
pub(crate) const KW_CTRL_WHERE: &str = "where";
pub(crate) const KW_CTRL_AS: &str = "as";
pub(crate) const KW_CTRL_MOVE: &str = "move";
pub(crate) const KW_CTRL_AWAIT: &str = "await";
pub(crate) const KW_CTRL_UNSAFE: &str = "unsafe";
pub(crate) const KW_CTRL_EXTERN: &str = "extern";
pub(crate) const KW_CTRL_CRATE: &str = "crate";
pub(crate) const KW_CTRL_SUPER: &str = "super";
pub(crate) const KW_CTRL_SELF: &str = "self";
pub(crate) const KW_SELF_THIS: &str = "this";
pub(crate) const KW_CTRL_SELF_UPPER: &str = "Self";
pub(crate) const KW_CTRL_DYN: &str = "dyn";
pub(crate) const KW_CTRL_EXPORT: &str = "export";
pub(crate) const KW_CTRL_IMPORT: &str = "import";
pub(crate) const KW_CTRL_FROM: &str = "from";
pub(crate) const KW_CTRL_DEFAULT: &str = "default";
pub(crate) const KW_CTRL_NEW: &str = "new";
pub(crate) const KW_CTRL_TRY: &str = "try";
pub(crate) const KW_CTRL_CATCH: &str = "catch";
pub(crate) const KW_CTRL_THROW: &str = "throw";
pub(crate) const KW_CTRL_FINALLY: &str = "finally";
pub(crate) const KW_CTRL_SWITCH: &str = "switch";
pub(crate) const KW_CTRL_CASE: &str = "case";
pub(crate) const KW_CTRL_WITH: &str = "with";
pub(crate) const KW_CTRL_YIELD: &str = "yield";
pub(crate) const KW_CTRL_PASS: &str = "pass";
pub(crate) const KW_CTRL_ELIF: &str = "elif";
pub(crate) const KW_CTRL_AND: &str = "and";
pub(crate) const KW_CTRL_OR: &str = "or";
pub(crate) const KW_CTRL_NOT: &str = "not";
pub(crate) const KW_CTRL_SELECT: &str = "select";
pub(crate) const KW_CTRL_INSERT: &str = "insert";
pub(crate) const KW_CTRL_UPDATE: &str = "update";
pub(crate) const KW_CTRL_DELETE: &str = "delete";
pub(crate) const KW_CTRL_ECHO: &str = "echo";
pub(crate) const KW_CTRL_THEN: &str = "then";
pub(crate) const KW_CTRL_FI: &str = "fi";
pub(crate) const KW_CTRL_DONE: &str = "done";
pub(crate) const KW_CTRL_DO: &str = "do";
pub(crate) const KW_CONST_TRUE: &str = "true";
pub(crate) const KW_CONST_FALSE: &str = "false";
pub(crate) const KW_CONST_NONE: &str = "None";
pub(crate) const KW_CONST_SOME: &str = "Some";
pub(crate) const KW_CONST_OK: &str = "Ok";
pub(crate) const KW_CONST_ERR: &str = "Err";
pub(crate) const KW_CONST_NULL: &str = "null";
pub(crate) const KW_CONST_UNDEFINED: &str = "undefined";
pub(crate) const KW_CONST_NAN: &str = "NaN";
pub(crate) const KW_CONST_INFINITY: &str = "Infinity";
pub(crate) const KW_CONST_TRUE_PY: &str = "True";
pub(crate) const KW_CONST_FALSE_PY: &str = "False";
pub(crate) const KW_PRIM_BOOL: &str = "bool";
pub(crate) const KW_PRIM_CHAR: &str = "char";
pub(crate) const KW_PRIM_STR: &str = "str";
pub(crate) const KW_PRIM_U8: &str = "u8";
pub(crate) const KW_PRIM_U16: &str = "u16";
pub(crate) const KW_PRIM_U32: &str = "u32";
pub(crate) const KW_PRIM_U64: &str = "u64";
pub(crate) const KW_PRIM_U128: &str = "u128";
pub(crate) const KW_PRIM_USIZE: &str = "usize";
pub(crate) const KW_PRIM_I8: &str = "i8";
pub(crate) const KW_PRIM_I16: &str = "i16";
pub(crate) const KW_PRIM_I32: &str = "i32";
pub(crate) const KW_PRIM_I64: &str = "i64";
pub(crate) const KW_PRIM_I128: &str = "i128";
pub(crate) const KW_PRIM_ISIZE: &str = "isize";
pub(crate) const KW_PRIM_F32: &str = "f32";
pub(crate) const KW_PRIM_F64: &str = "f64";
pub(crate) const KW_PRIM_NUMBER: &str = "number";
pub(crate) const KW_PRIM_STRING: &str = "string";
pub(crate) const KW_PRIM_BOOLEAN: &str = "boolean";
pub(crate) const KW_PRIM_VOID: &str = "void";
pub(crate) const KW_PRIM_ANY: &str = "any";
pub(crate) const KW_RES_RESULT: &str = "Result";
pub(crate) const KW_RES_OPTION: &str = "Option";
pub(crate) const CODE_BYTE_SLASH: u8 = b'/';
pub(crate) const CODE_BYTE_DQUOTE: u8 = b'"';
pub(crate) const CODE_BYTE_SQUOTE: u8 = b'\'';
pub(crate) const CODE_BYTE_BACKTICK: u8 = b'`';
pub(crate) const CODE_BYTE_BACKSLASH: u8 = b'\\';
pub(crate) const CODE_BYTE_SPACE: u8 = b' ';
pub(crate) const CODE_BYTE_COLON: u8 = b':';
pub(crate) const CODE_BYTE_DOT: u8 = b'.';
pub(crate) const CODE_BYTE_UNDERSCORE: u8 = b'_';
pub(crate) const CODE_BYTE_BANG: u8 = b'!';
pub(crate) const CODE_BYTE_LPAREN: u8 = b'(';
pub(crate) const CODE_BYTE_HASH: u8 = b'#';
pub(crate) const CODE_BYTE_TILDE: u8 = b'~';
pub(crate) const MD_BYTE_PIPE: u8 = b'|';
pub(crate) const MD_BYTE_DASH: u8 = b'-';
pub(crate) const MD_BYTE_STAR: u8 = b'*';
pub(crate) const MD_BYTE_PLUS: u8 = b'+';
pub(crate) const MD_BYTE_NEWLINE: u8 = b'\n';
pub(crate) const MD_BYTE_DOLLAR: u8 = b'$';
pub(crate) const MD_BYTE_EQ: u8 = b'=';
pub(crate) const MD_BYTE_LT: u8 = b'<';
pub(crate) const MD_BYTE_CARET: u8 = b'^';
pub(crate) const MD_BYTE_LBRACKET: u8 = b'[';
/// ASCII closing square bracket byte (`]`) terminating Markdown link labels.
pub(crate) const MD_BYTE_RBRACKET: u8 = b']';
pub(crate) const MD_BYTE_AMP: u8 = b'&';
pub(crate) const CODE_BYTE_RPAREN: u8 = b')';
pub(crate) const CODE_BYTE_LBRACE: u8 = b'{';
pub(crate) const CODE_BYTE_RBRACE: u8 = b'}';
pub(crate) const CODE_BYTE_COMMA: u8 = b',';
pub(crate) const CODE_BYTE_SEMI: u8 = b';';
pub(crate) const CODE_BYTE_GT: u8 = b'>';
pub(crate) const CODE_BYTE_ZERO: u8 = b'0';
pub(crate) const CODE_DIFF_HEADER_HUNK: &str = "@@";
pub(crate) const CODE_DIFF_HEADER_OLD: &str = "---";
pub(crate) const CODE_DIFF_HEADER_NEW: &str = "+++";
pub(crate) const CODE_BLOCK_COMMENT_CLOSE: &str = "*/";
pub(crate) const CODE_LANG_AUTO_ID: &str = "";
pub(crate) const CODE_LANG_AUTO_DISPLAY: &str = "Auto";
pub(crate) const CODE_LANG_RS: &str = "rs";
pub(crate) const CODE_LANG_PATCH: &str = "patch";
pub(crate) const CODE_LANG_JSONC: &str = "jsonc";
pub(crate) const CODE_LANG_JSON5: &str = "json5";
pub(crate) const CODE_FILE_DOCKERFILE: &str = "dockerfile";
pub(crate) const CODE_FILE_MAKEFILE: &str = "makefile";
pub(crate) const CODE_FILE_CMAKELISTS: &str = "cmakelists.txt";
pub(crate) const CODE_FILE_JENKINSFILE: &str = "jenkinsfile";
pub(crate) const CODE_LANGUAGE_ENTRIES: &[(EuvCodeLanguage, &str, &str, &[&str])] = &[
    (
        EuvCodeLanguage::PlainText,
        "text",
        "Plain Text",
        &["txt", "plain", "plaintext"],
    ),
    (EuvCodeLanguage::Rust, "rust", "Rust", &["rs"]),
    (
        EuvCodeLanguage::TypeScript,
        "typescript",
        "TypeScript",
        &["ts", "mts", "cts"],
    ),
    (EuvCodeLanguage::Tsx, "tsx", "TSX", &["typescriptreact"]),
    (
        EuvCodeLanguage::JavaScript,
        "javascript",
        "JavaScript",
        &["js", "mjs", "cjs"],
    ),
    (EuvCodeLanguage::Jsx, "jsx", "JSX", &["javascriptreact"]),
    (
        EuvCodeLanguage::Python,
        "python",
        "Python",
        &["py", "py3", "pyi"],
    ),
    (EuvCodeLanguage::Go, "go", "Go", &["golang"]),
    (EuvCodeLanguage::Java, "java", "Java", &[]),
    (EuvCodeLanguage::Kotlin, "kotlin", "Kotlin", &["kt", "kts"]),
    (EuvCodeLanguage::Swift, "swift", "Swift", &[]),
    (
        EuvCodeLanguage::ObjectiveC,
        "objective-c",
        "Objective-C",
        &["objc", "obj-c", "m", "mm"],
    ),
    (EuvCodeLanguage::C, "c", "C", &["h"]),
    (
        EuvCodeLanguage::Cpp,
        "cpp",
        "C++",
        &["c++", "cc", "cxx", "hpp", "hh", "hxx"],
    ),
    (EuvCodeLanguage::CSharp, "csharp", "C#", &["cs", "c#"]),
    (EuvCodeLanguage::Zig, "zig", "Zig", &[]),
    (EuvCodeLanguage::Ruby, "ruby", "Ruby", &["rb"]),
    (EuvCodeLanguage::Php, "php", "PHP", &[]),
    (EuvCodeLanguage::Dart, "dart", "Dart", &[]),
    (EuvCodeLanguage::Scala, "scala", "Scala", &["sc"]),
    (EuvCodeLanguage::Elixir, "elixir", "Elixir", &["ex", "exs"]),
    (EuvCodeLanguage::Erlang, "erlang", "Erlang", &["erl", "hrl"]),
    (EuvCodeLanguage::Haskell, "haskell", "Haskell", &["hs"]),
    (EuvCodeLanguage::Lua, "lua", "Lua", &[]),
    (EuvCodeLanguage::Perl, "perl", "Perl", &["pl", "pm"]),
    (EuvCodeLanguage::R, "r", "R", &[]),
    (EuvCodeLanguage::Julia, "julia", "Julia", &["jl"]),
    (EuvCodeLanguage::OCaml, "ocaml", "OCaml", &["ml", "mli"]),
    (
        EuvCodeLanguage::FSharp,
        "fsharp",
        "F#",
        &["fs", "fsx", "f#"],
    ),
    (
        EuvCodeLanguage::Clojure,
        "clojure",
        "Clojure",
        &["clj", "cljs", "edn"],
    ),
    (EuvCodeLanguage::Groovy, "groovy", "Groovy", &[]),
    (EuvCodeLanguage::Elm, "elm", "Elm", &[]),
    (
        EuvCodeLanguage::Lisp,
        "lisp",
        "Lisp",
        &["commonlisp", "scheme", "racket"],
    ),
    (EuvCodeLanguage::Prolog, "prolog", "Prolog", &[]),
    (EuvCodeLanguage::V, "v", "V", &["vlang"]),
    (EuvCodeLanguage::Nim, "nim", "Nim", &[]),
    (EuvCodeLanguage::Odin, "odin", "Odin", &[]),
    (EuvCodeLanguage::D, "d", "D", &["dlang"]),
    (
        EuvCodeLanguage::Fortran,
        "fortran",
        "Fortran",
        &["f90", "f95"],
    ),
    (
        EuvCodeLanguage::CoffeeScript,
        "coffeescript",
        "CoffeeScript",
        &["coffee"],
    ),
    (
        EuvCodeLanguage::Shell,
        "shell",
        "Shell",
        &["sh", "shellscript"],
    ),
    (EuvCodeLanguage::Bash, "bash", "Bash", &[]),
    (EuvCodeLanguage::Zsh, "zsh", "Zsh", &[]),
    (EuvCodeLanguage::Fish, "fish", "Fish", &[]),
    (
        EuvCodeLanguage::PowerShell,
        "powershell",
        "PowerShell",
        &["ps1", "pwsh"],
    ),
    (EuvCodeLanguage::Batch, "batch", "Batch", &["bat", "cmd"]),
    (
        EuvCodeLanguage::Sql,
        "sql",
        "SQL",
        &["mysql", "postgres", "postgresql", "sqlite", "plsql"],
    ),
    (EuvCodeLanguage::GraphQl, "graphql", "GraphQL", &["gql"]),
    (EuvCodeLanguage::Prisma, "prisma", "Prisma", &[]),
    (EuvCodeLanguage::Html, "html", "HTML", &["htm"]),
    (EuvCodeLanguage::Xml, "xml", "XML", &["xhtml", "plist"]),
    (EuvCodeLanguage::Svg, "svg", "SVG", &[]),
    (EuvCodeLanguage::Css, "css", "CSS", &[]),
    (EuvCodeLanguage::Scss, "scss", "SCSS", &[]),
    (EuvCodeLanguage::Sass, "sass", "Sass", &[]),
    (EuvCodeLanguage::Less, "less", "Less", &[]),
    (EuvCodeLanguage::Stylus, "stylus", "Stylus", &["styl"]),
    (EuvCodeLanguage::Vue, "vue", "Vue", &[]),
    (EuvCodeLanguage::Svelte, "svelte", "Svelte", &[]),
    (EuvCodeLanguage::Astro, "astro", "Astro", &[]),
    (EuvCodeLanguage::Json, "json", "JSON", &[]),
    (EuvCodeLanguage::Jsonc, "jsonc", "JSONC", &[]),
    (EuvCodeLanguage::Json5, "json5", "JSON5", &[]),
    (EuvCodeLanguage::Yaml, "yaml", "YAML", &["yml"]),
    (EuvCodeLanguage::Toml, "toml", "TOML", &[]),
    (EuvCodeLanguage::Ini, "ini", "INI", &["cfg", "conf"]),
    (EuvCodeLanguage::Env, "env", "Env", &["dotenv"]),
    (EuvCodeLanguage::Properties, "properties", "Properties", &[]),
    (
        EuvCodeLanguage::Markdown,
        "markdown",
        "Markdown",
        &["md", "mdx"],
    ),
    (EuvCodeLanguage::Diff, "diff", "Diff", &["patch"]),
    (
        EuvCodeLanguage::Dockerfile,
        "dockerfile",
        "Dockerfile",
        &["docker"],
    ),
    (
        EuvCodeLanguage::Makefile,
        "makefile",
        "Makefile",
        &["make", "mk"],
    ),
    (EuvCodeLanguage::CMake, "cmake", "CMake", &[]),
    (EuvCodeLanguage::Nginx, "nginx", "Nginx", &[]),
    (EuvCodeLanguage::Apache, "apache", "Apache", &["htaccess"]),
    (
        EuvCodeLanguage::Protobuf,
        "protobuf",
        "Protobuf",
        &["proto"],
    ),
    (EuvCodeLanguage::Thrift, "thrift", "Thrift", &[]),
    (EuvCodeLanguage::CapnProto, "capnp", "Cap'n Proto", &[]),
    (EuvCodeLanguage::Solidity, "solidity", "Solidity", &["sol"]),
    (EuvCodeLanguage::Move, "move", "Move", &[]),
    (EuvCodeLanguage::Cairo, "cairo", "Cairo", &[]),
    (EuvCodeLanguage::Wgsl, "wgsl", "WGSL", &[]),
    (
        EuvCodeLanguage::Glsl,
        "glsl",
        "GLSL",
        &["vert", "frag", "comp"],
    ),
    (EuvCodeLanguage::Hlsl, "hlsl", "HLSL", &[]),
    (EuvCodeLanguage::Metal, "metal", "Metal", &["msl"]),
    (
        EuvCodeLanguage::Asm,
        "asm",
        "Assembly",
        &["assembly", "nasm", "s"],
    ),
    (EuvCodeLanguage::Wasm, "wasm", "WebAssembly", &[]),
    (EuvCodeLanguage::Wat, "wat", "WAT", &["wast"]),
    (EuvCodeLanguage::Latex, "latex", "LaTeX", &["tex"]),
    (EuvCodeLanguage::Regex, "regex", "Regex", &["regexp"]),
    (EuvCodeLanguage::Http, "http", "HTTP", &["rest"]),
    (EuvCodeLanguage::Csv, "csv", "CSV", &["tsv"]),
    (EuvCodeLanguage::Log, "log", "Log", &[]),
    (EuvCodeLanguage::Nix, "nix", "Nix", &[]),
    (
        EuvCodeLanguage::Terraform,
        "terraform",
        "Terraform",
        &["tf", "hcl"],
    ),
    (EuvCodeLanguage::Bicep, "bicep", "Bicep", &[]),
    (
        EuvCodeLanguage::Jenkinsfile,
        "jenkinsfile",
        "Jenkinsfile",
        &[],
    ),
    (EuvCodeLanguage::Mermaid, "mermaid", "Mermaid", &[]),
];
pub(crate) const CODE_PUNCT_BYTES: &[u8] = b"(){}[],;.:";
pub(crate) const CODE_OP_BYTES: &[u8] = b"=+-*/><!&|^%";
pub(crate) const MD_URL_TRAILING_PUNCT: &[u8] = b".,;:!?";
pub(crate) const MD_HTML_ENTITY_LT: &str = "lt";
pub(crate) const MD_HTML_ENTITY_GT: &str = "gt";
pub(crate) const MD_HTML_ENTITY_AMP: &str = "amp";
pub(crate) const MD_HTML_ENTITY_QUOT: &str = "quot";
pub(crate) const MD_HTML_ENTITY_APOS: &str = "apos";
pub(crate) const MD_HTML_ENTITY_NBSP: &str = "nbsp";
pub(crate) const MD_HTML_ENTITY_COPY: &str = "copy";
pub(crate) const MD_HTML_ENTITY_MDASH: &str = "mdash";
pub(crate) const MD_HTML_ENTITY_NDASH: &str = "ndash";
pub(crate) const MD_HTML_ENTITY_HELLIP: &str = "hellip";
/// Subtle hover background alpha applied uniformly across all segments of a hovered Markdown hyperlink.
pub(crate) const MD_LINK_HOVER_ALPHA: u8 = 28;
/// Maximum character count for rendering an inline highlight as a single cohesive pill before word-splitting across lines.
pub(crate) const MD_HIGHLIGHT_SINGLE_SPAN_MAX_CHARS: usize = 24;

pub(crate) const MD_INLINE_TRIGGER_LUT: [bool; 256] = {
    let mut lut: [bool; 256] = [false; 256];
    lut[CODE_BYTE_BACKSLASH as usize] = true;
    lut[MD_BYTE_NEWLINE as usize] = true;
    lut[CODE_BYTE_BACKTICK as usize] = true;
    lut[MD_BYTE_DOLLAR as usize] = true;
    lut[MD_BYTE_STAR as usize] = true;
    lut[CODE_BYTE_UNDERSCORE as usize] = true;
    lut[CODE_BYTE_TILDE as usize] = true;
    lut[MD_BYTE_EQ as usize] = true;
    lut[MD_BYTE_LT as usize] = true;
    lut[MD_BYTE_CARET as usize] = true;
    lut[CODE_BYTE_BANG as usize] = true;
    lut[MD_BYTE_LBRACKET as usize] = true;
    lut[CODE_BYTE_COLON as usize] = true;
    lut[MD_BYTE_AMP as usize] = true;
    lut
};

pub(crate) const MD_ESCAPABLE_BYTE_LUT: [bool; 256] = {
    let mut lut: [bool; 256] = [false; 256];
    lut[b'\\' as usize] = true;
    lut[b'`' as usize] = true;
    lut[b'*' as usize] = true;
    lut[b'_' as usize] = true;
    lut[b'{' as usize] = true;
    lut[b'}' as usize] = true;
    lut[b'[' as usize] = true;
    lut[b']' as usize] = true;
    lut[b'(' as usize] = true;
    lut[b')' as usize] = true;
    lut[b'#' as usize] = true;
    lut[b'+' as usize] = true;
    lut[b'-' as usize] = true;
    lut[b'.' as usize] = true;
    lut[b'!' as usize] = true;
    lut[b'~' as usize] = true;
    lut[b'^' as usize] = true;
    lut[b'=' as usize] = true;
    lut[b'$' as usize] = true;
    lut[b':' as usize] = true;
    lut[b'<' as usize] = true;
    lut[b'>' as usize] = true;
    lut
};
