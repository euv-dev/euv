/// Maximum hoisted AST evaluation depth when compiling OpenUI-Lang into `AiDynamicSpec`.
pub const AI_OPENUI_MAX_DEPTH: usize = 32;

/// Default entry binding identifier resolved first in OpenUI-Lang programs.
pub(crate) const AI_OPENUI_ROOT_IDENT: &str = "root";

/// Triple-quote byte delimiter used for multiline OpenUI-Lang `Script("""...""")` literals.
pub(crate) const AI_OPENUI_TRIPLE_QUOTE: &[u8] = b"\"\"\"";

/// OpenUI-Lang keyword `state`.
pub(crate) const AI_OPENUI_KW_STATE: &str = "state";

/// OpenUI-Lang keyword `script`.
pub(crate) const AI_OPENUI_KW_SCRIPT: &str = "script";

/// OpenUI-Lang keyword `on_mount`.
pub(crate) const AI_OPENUI_KW_ON_MOUNT: &str = "on_mount";

/// OpenUI-Lang keyword `title`.
pub(crate) const AI_OPENUI_KW_TITLE: &str = "title";

/// OpenUI-Lang keyword `subtitle`.
pub(crate) const AI_OPENUI_KW_SUBTITLE: &str = "subtitle";

/// OpenUI-Lang boolean literal `true`.
pub(crate) const AI_OPENUI_KW_TRUE: &str = "true";

/// OpenUI-Lang boolean literal `false`.
pub(crate) const AI_OPENUI_KW_FALSE: &str = "false";

/// OpenUI-Lang null literal `null`.
pub(crate) const AI_OPENUI_KW_NULL: &str = "null";

/// Error returned on empty OpenUI-Lang program.
pub(crate) const AI_OPENUI_ERR_EMPTY: &str = "OpenUI-Lang program contains no root component";

/// Error returned on unterminated triple-quoted string.
pub(crate) const AI_OPENUI_ERR_TRIPLE_STR: &str = "unterminated OpenUI-Lang triple-quoted string";

/// Error returned on unterminated string literal.
pub(crate) const AI_OPENUI_ERR_STR: &str = "unterminated OpenUI-Lang string literal";

/// Error returned on missing `@Action` identifier.
pub(crate) const AI_OPENUI_ERR_ACTION: &str = "expected action identifier after `@`";

/// Error returned on invalid numeric literal.
pub(crate) const AI_OPENUI_ERR_NUM: &str = "invalid numeric literal in OpenUI-Lang";

/// Error returned on unexpected EOF inside expression.
pub(crate) const AI_OPENUI_ERR_EOF: &str = "unexpected end of OpenUI-Lang expression";

/// Error returned on invalid object syntax.
pub(crate) const AI_OPENUI_ERR_OBJ: &str = "expected `,` or `}` in OpenUI-Lang object";

/// Error returned on unclosed object brace.
pub(crate) const AI_OPENUI_ERR_OBJ_OPEN: &str = "unclosed `{` in OpenUI-Lang object";

/// OpenUI-Lang keyword `toggle`.
pub(crate) const AI_OPENUI_KW_TOGGLE: &str = "toggle";

/// OpenUI-Lang keyword `code`.
pub(crate) const AI_OPENUI_KW_CODE: &str = "code";

/// OpenUI-Lang option key `draw`.
pub(crate) const AI_OPENUI_OPT_DRAW: &str = "draw";

/// OpenUI-Lang option key `draw_script`.
pub(crate) const AI_OPENUI_OPT_DRAW_SCRIPT: &str = "draw_script";

/// OpenUI-Lang option key `fullscreen`.
pub(crate) const AI_OPENUI_OPT_FULLSCREEN: &str = "fullscreen";

/// OpenUI-Lang option key `allow_fullscreen`.
pub(crate) const AI_OPENUI_OPT_ALLOW_FULLSCREEN: &str = "allow_fullscreen";

/// OpenUI-Lang option key `fps`.
pub(crate) const AI_OPENUI_OPT_FPS: &str = "fps";

/// OpenUI-Lang option key `bg`.
pub(crate) const AI_OPENUI_OPT_BG: &str = "bg";

/// OpenUI-Lang component keyword `radiogroup`.
pub(crate) const AI_OPENUI_KW_RADIO_GROUP: &str = "radiogroup";

/// OpenUI-Lang component keyword `diffviewer`.
pub(crate) const AI_OPENUI_KW_DIFF_VIEWER: &str = "diffviewer";

/// OpenUI-Lang component keyword `jsontree`.
pub(crate) const AI_OPENUI_KW_JSON_TREE: &str = "jsontree";

/// OpenUI-Lang component keyword `scroll`.
pub(crate) const AI_OPENUI_KW_SCROLL: &str = "scroll";

/// OpenUI-Lang component keyword `scrollview`.
pub(crate) const AI_OPENUI_KW_SCROLL_VIEW: &str = "scrollview";

/// OpenUI-Lang component keyword `accordion`.
pub(crate) const AI_OPENUI_KW_ACCORDION: &str = "accordion";

/// OpenUI-Lang component keyword `timeline`.
pub(crate) const AI_OPENUI_KW_TIMELINE: &str = "timeline";

/// OpenUI-Lang component keyword `breadcrumb`.
pub(crate) const AI_OPENUI_KW_BREADCRUMB: &str = "breadcrumb";

/// OpenUI-Lang component keyword `streamingmarkdown`.
pub(crate) const AI_OPENUI_KW_STREAMING_MD: &str = "streamingmarkdown";

/// OpenUI-Lang object key `content` for accordion items.
pub(crate) const AI_OPENUI_KEY_CONTENT: &str = "content";

/// OpenUI-Lang object key `timestamp` for timeline items.
pub(crate) const AI_OPENUI_KEY_TIMESTAMP: &str = "timestamp";

/// OpenUI-Lang object key `detail` for timeline items.
pub(crate) const AI_OPENUI_KEY_DETAIL: &str = "detail";
