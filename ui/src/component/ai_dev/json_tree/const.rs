/// Root JSONPath prefix.
pub(crate) const JSON_ROOT_PATH: &str = "$";
/// Default root header title for `EuvJsonTree`.
pub(crate) const JSON_DEFAULT_TITLE: &str = "JSON Inspector";
/// Search input placeholder text.
pub(crate) const JSON_SEARCH_PLACEHOLDER: &str = "Filter keys, values, or paths...";
/// Button label to expand all nested JSON containers.
pub(crate) const JSON_BTN_EXPAND_ALL: &str = "Expand all";
/// Button label to collapse all nested JSON containers.
pub(crate) const JSON_BTN_COLLAPSE_ALL: &str = "Collapse all";
/// Button label to copy a node's JSONPath.
pub(crate) const JSON_BTN_COPY_PATH: &str = "Path";
/// Button label to copy a node's serialized value.
pub(crate) const JSON_BTN_COPY_VAL: &str = "Copy";
/// Type badge label for JSON objects.
pub(crate) const JSON_TAG_OBJECT: &str = "OBJ";
/// Type badge label for JSON arrays.
pub(crate) const JSON_TAG_ARRAY: &str = "ARR";
/// Type badge label for JSON strings.
pub(crate) const JSON_TAG_STRING: &str = "STR";
/// Type badge label for JSON numbers.
pub(crate) const JSON_TAG_NUMBER: &str = "NUM";
/// Type badge label for JSON booleans.
pub(crate) const JSON_TAG_BOOL: &str = "BOOL";
/// Type badge label for JSON null literals.
pub(crate) const JSON_TAG_NULL: &str = "NULL";
/// JSON literal token for `null`.
pub(crate) const JSON_LIT_NULL: &str = "null";
/// JSON literal token for `true`.
pub(crate) const JSON_LIT_TRUE: &str = "true";
/// JSON literal token for `false`.
pub(crate) const JSON_LIT_FALSE: &str = "false";
/// Error message for unexpected end of JSON input.
pub(crate) const JSON_ERR_EOF: &str = "Unexpected end of JSON input";
/// Error message for trailing non-whitespace characters after root value.
pub(crate) const JSON_ERR_TRAILING: &str = "Unexpected trailing characters after JSON value";
/// Error message for invalid JSON value token.
pub(crate) const JSON_ERR_TOKEN: &str = "Invalid JSON token";
/// Error message for unterminated JSON string literal.
pub(crate) const JSON_ERR_UNTERMINATED_STR: &str = "Unterminated JSON string";
/// Error message for invalid JSON escape sequence.
pub(crate) const JSON_ERR_INVALID_ESCAPE: &str = "Invalid JSON escape sequence";
/// Error message for invalid JSON number literal.
pub(crate) const JSON_ERR_INVALID_NUM: &str = "Invalid JSON number";
/// Error message for malformed JSON object syntax.
pub(crate) const JSON_ERR_MALFORMED_OBJ: &str = "Malformed JSON object";
/// Error message for malformed JSON array syntax.
pub(crate) const JSON_ERR_MALFORMED_ARR: &str = "Malformed JSON array";
/// Error message when nesting depth exceeds safety bound.
pub(crate) const JSON_ERR_MAX_DEPTH: &str = "Maximum JSON nesting depth exceeded";
/// Empty search filter result notice.
pub(crate) const JSON_NO_MATCHES: &str = "No matching JSON entries";
/// Accessible label for the JSON tree container.
pub(crate) const JSON_A11Y_ROOT: &str = "Interactive JSON tree inspector";
/// Maximum recursive nesting depth guarded by the JSON parser.
pub(crate) const JSON_MAX_DEPTH: usize = 64;
/// Indentation width per tree depth level in logical pixels.
pub(crate) const JSON_INDENT_STEP: f32 = 16.0;
/// Uniform VS Code Explorer row height in logical pixels for `EuvJsonTree`.
pub(crate) const JSON_ROW_HEIGHT: f32 = 28.0;
/// Compact inline action pill height in logical pixels for row copy controls.
pub(crate) const JSON_ROW_BTN_HEIGHT: f32 = 22.0;
/// Compact inline type badge height in logical pixels.
pub(crate) const JSON_TAG_HEIGHT: f32 = 18.0;
/// Header language badge label displayed in the VS Code Eva title strip.
pub(crate) const JSON_LANG_BADGE: &str = "JSON";
/// Accessible label prefix for row expand/collapse disclosure chevron controls.
pub(crate) const JSON_A11Y_TOGGLE: &str = "Toggle node";
/// Minimum flattened row count above which `EuvJsonTree` activates window virtualization.
pub(crate) const JSON_VIRTUAL_THRESHOLD: usize = 64;
/// Default logical viewport height assumed by `EuvJsonTree` virtualization before layout measurement.
pub(crate) const JSON_VIRTUAL_DEFAULT_VIEWPORT_HEIGHT: f32 = 420.0;
/// Overscan row buffer mounted above and below the visible `EuvJsonTree` viewport window.
pub(crate) const JSON_VIRTUAL_OVERSCAN_ROWS: usize = 8;
