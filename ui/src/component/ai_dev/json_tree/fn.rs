use super::*;

/// Computes the virtualized row index window `(start_idx, end_idx, top_spacer_px, bottom_spacer_px)` for `EuvJsonTree`.
///
/// # Arguments
///
/// - `usize` - Total flattened visible row count.
/// - `f32` - Vertical scroll offset in logical pixels.
/// - `f32` - Active viewport height in logical pixels (`<= 0.0` falls back to `JSON_VIRTUAL_DEFAULT_VIEWPORT_HEIGHT`).
///
/// # Returns
///
/// - `(usize, usize, f32, f32)` - Inclusive start index, exclusive end index, top spacer height, and bottom spacer height.
#[must_use]
pub(crate) fn compute_json_virtual_window(
    total_rows: usize,
    scroll_y: f32,
    viewport_h: f32,
) -> (usize, usize, f32, f32) {
    if total_rows <= JSON_VIRTUAL_THRESHOLD {
        return (0, total_rows, 0.0, 0.0);
    }
    let eff_vh: f32 = if viewport_h.is_finite() && viewport_h > JSON_ROW_HEIGHT {
        viewport_h
    } else {
        JSON_VIRTUAL_DEFAULT_VIEWPORT_HEIGHT
    };
    let clamped_scroll: f32 = if scroll_y.is_finite() && scroll_y > 0.0 {
        scroll_y
    } else {
        0.0
    };
    let visible_rows: usize = (eff_vh / JSON_ROW_HEIGHT).ceil() as usize;
    let first_visible: usize = (clamped_scroll / JSON_ROW_HEIGHT).floor() as usize;
    let start_idx: usize = first_visible
        .saturating_sub(JSON_VIRTUAL_OVERSCAN_ROWS)
        .min(total_rows);
    let end_idx: usize = first_visible
        .saturating_add(visible_rows)
        .saturating_add(JSON_VIRTUAL_OVERSCAN_ROWS)
        .min(total_rows);
    let top_spacer: f32 = (start_idx as f32) * JSON_ROW_HEIGHT;
    let bottom_spacer: f32 = ((total_rows.saturating_sub(end_idx)) as f32) * JSON_ROW_HEIGHT;
    (start_idx, end_idx, top_spacer, bottom_spacer)
}

/// Skips RFC 8259 JSON whitespace bytes (` `, `\t`, `\r`, `\n`).
///
/// # Arguments
///
/// - `&[u8]` - UTF-8 JSON bytes.
/// - `&mut usize` - Mutable byte cursor.
fn skip_json_ws(bytes: &[u8], pos: &mut usize) {
    while *pos < bytes.len() {
        let cur: u8 = bytes[*pos];
        let is_space_or_tab: bool = cur == b' ' || cur == b'\t';
        let is_newline: bool = cur == b'\r' || cur == b'\n';
        if is_space_or_tab || is_newline {
            *pos += 1;
        } else {
            break;
        }
    }
}

/// Parses 4 hexadecimal digits into a `u16` code unit for `\uXXXX` escapes.
///
/// # Arguments
///
/// - `&[u8]` - UTF-8 JSON bytes.
/// - `usize` - Starting offset of 4 hex digits.
///
/// # Returns
///
/// - `Result<u16, String>` - Decoded 16-bit code unit or parse error.
fn parse_hex4(bytes: &[u8], start: usize) -> Result<u16, String> {
    if start + 4 > bytes.len() {
        return Err(JSON_ERR_INVALID_ESCAPE.to_string());
    }
    let mut val: u16 = 0;
    let mut idx: usize = 0;
    while idx < 4 {
        let digit: u16 = match bytes[start + idx] {
            b'0'..=b'9' => (bytes[start + idx] - b'0') as u16,
            b'a'..=b'f' => (bytes[start + idx] - b'a' + 10) as u16,
            b'A'..=b'F' => (bytes[start + idx] - b'A' + 10) as u16,
            _ => return Err(JSON_ERR_INVALID_ESCAPE.to_string()),
        };
        val = (val << 4) | digit;
        idx += 1;
    }
    Ok(val)
}

/// Parses an RFC 8259 JSON string literal starting at `"`.
///
/// # Arguments
///
/// - `&str` - Full JSON source string.
/// - `&mut usize` - Mutable byte cursor positioned at `"`.
///
/// # Returns
///
/// - `Result<String, String>` - Unescaped UTF-8 string or error.
fn parse_json_string(input: &str, pos: &mut usize) -> Result<String, String> {
    let bytes: &[u8] = input.as_bytes();
    if *pos >= bytes.len() || bytes[*pos] != b'"' {
        return Err(JSON_ERR_UNTERMINATED_STR.to_string());
    }
    *pos += 1;
    let mut out: String = String::new();
    while *pos < bytes.len() {
        let cur: u8 = bytes[*pos];
        if cur == b'"' {
            *pos += 1;
            return Ok(out);
        }
        if cur == b'\\' {
            *pos += 1;
            if *pos >= bytes.len() {
                return Err(JSON_ERR_UNTERMINATED_STR.to_string());
            }
            let esc: u8 = bytes[*pos];
            *pos += 1;
            match esc {
                b'"' => out.push('"'),
                b'\\' => out.push('\\'),
                b'/' => out.push('/'),
                b'b' => out.push('\u{0008}'),
                b'f' => out.push('\u{000C}'),
                b'n' => out.push('\n'),
                b'r' => out.push('\r'),
                b't' => out.push('\t'),
                b'u' => {
                    let code1: u16 = parse_hex4(bytes, *pos)?;
                    *pos += 4;
                    if (0xD800..=0xDBFF).contains(&code1) {
                        if *pos + 6 > bytes.len() || bytes[*pos] != b'\\' || bytes[*pos + 1] != b'u'
                        {
                            return Err(JSON_ERR_INVALID_ESCAPE.to_string());
                        }
                        *pos += 2;
                        let code2: u16 = parse_hex4(bytes, *pos)?;
                        *pos += 4;
                        if !(0xDC00..=0xDFFF).contains(&code2) {
                            return Err(JSON_ERR_INVALID_ESCAPE.to_string());
                        }
                        let scalar: u32 =
                            0x10000 + (((code1 as u32 - 0xD800) << 10) | (code2 as u32 - 0xDC00));
                        let Some(ch) = char::from_u32(scalar) else {
                            return Err(JSON_ERR_INVALID_ESCAPE.to_string());
                        };
                        out.push(ch);
                    } else {
                        let Some(ch) = char::from_u32(code1 as u32) else {
                            return Err(JSON_ERR_INVALID_ESCAPE.to_string());
                        };
                        out.push(ch);
                    }
                }
                _ => return Err(JSON_ERR_INVALID_ESCAPE.to_string()),
            }
            continue;
        }
        if cur < 0x20 {
            return Err(JSON_ERR_INVALID_ESCAPE.to_string());
        }
        let ch: char = input[*pos..].chars().next().unwrap_or(' ');
        out.push(ch);
        *pos += ch.len_utf8();
    }
    Err(JSON_ERR_UNTERMINATED_STR.to_string())
}

/// Parses an RFC 8259 JSON number literal without losing exact decimal representation.
///
/// # Arguments
///
/// - `&str` - Full JSON source string.
/// - `&mut usize` - Mutable byte cursor.
///
/// # Returns
///
/// - `Result<String, String>` - Exact validated number lexeme.
fn parse_json_number(input: &str, pos: &mut usize) -> Result<String, String> {
    let bytes: &[u8] = input.as_bytes();
    let start: usize = *pos;
    if *pos < bytes.len() && bytes[*pos] == b'-' {
        *pos += 1;
    }
    if *pos >= bytes.len() {
        return Err(JSON_ERR_INVALID_NUM.to_string());
    }
    if bytes[*pos] == b'0' {
        *pos += 1;
    } else if bytes[*pos].is_ascii_digit() {
        while *pos < bytes.len() && bytes[*pos].is_ascii_digit() {
            *pos += 1;
        }
    } else {
        return Err(JSON_ERR_INVALID_NUM.to_string());
    }
    if *pos < bytes.len() && bytes[*pos] == b'.' {
        *pos += 1;
        if *pos >= bytes.len() || !bytes[*pos].is_ascii_digit() {
            return Err(JSON_ERR_INVALID_NUM.to_string());
        }
        while *pos < bytes.len() && bytes[*pos].is_ascii_digit() {
            *pos += 1;
        }
    }
    if *pos < bytes.len() && (bytes[*pos] == b'e' || bytes[*pos] == b'E') {
        *pos += 1;
        if *pos < bytes.len() && (bytes[*pos] == b'+' || bytes[*pos] == b'-') {
            *pos += 1;
        }
        if *pos >= bytes.len() || !bytes[*pos].is_ascii_digit() {
            return Err(JSON_ERR_INVALID_NUM.to_string());
        }
        while *pos < bytes.len() && bytes[*pos].is_ascii_digit() {
            *pos += 1;
        }
    }
    Ok(input[start..*pos].to_string())
}

/// Recursively parses one JSON value starting at `*pos`.
///
/// # Arguments
///
/// - `&str` - Full JSON source string.
/// - `&mut usize` - Mutable byte cursor.
/// - `usize` - Current container nesting depth.
///
/// # Returns
///
/// - `Result<JsonNodeValue, String>` - Parsed value AST or syntax error message.
fn parse_json_recursive(
    input: &str,
    pos: &mut usize,
    depth: usize,
) -> Result<JsonNodeValue, String> {
    if depth > JSON_MAX_DEPTH {
        return Err(JSON_ERR_MAX_DEPTH.to_string());
    }
    let bytes: &[u8] = input.as_bytes();
    skip_json_ws(bytes, pos);
    if *pos >= bytes.len() {
        return Err(JSON_ERR_EOF.to_string());
    }
    let rest: &str = &input[*pos..];
    match bytes[*pos] {
        b'n' => {
            if rest.starts_with(JSON_LIT_NULL) {
                *pos += JSON_LIT_NULL.len();
                Ok(JsonNodeValue::Null)
            } else {
                Err(JSON_ERR_TOKEN.to_string())
            }
        }
        b't' => {
            if rest.starts_with(JSON_LIT_TRUE) {
                *pos += JSON_LIT_TRUE.len();
                Ok(JsonNodeValue::Bool(true))
            } else {
                Err(JSON_ERR_TOKEN.to_string())
            }
        }
        b'f' => {
            if rest.starts_with(JSON_LIT_FALSE) {
                *pos += JSON_LIT_FALSE.len();
                Ok(JsonNodeValue::Bool(false))
            } else {
                Err(JSON_ERR_TOKEN.to_string())
            }
        }
        b'"' => Ok(JsonNodeValue::String(parse_json_string(input, pos)?)),
        b'-' | b'0'..=b'9' => Ok(JsonNodeValue::Number(parse_json_number(input, pos)?)),
        b'[' => {
            *pos += 1;
            skip_json_ws(bytes, pos);
            let mut items: Vec<JsonNodeValue> = Vec::new();
            if *pos < bytes.len() && bytes[*pos] == b']' {
                *pos += 1;
                return Ok(JsonNodeValue::Array(items));
            }
            loop {
                let item: JsonNodeValue = parse_json_recursive(input, pos, depth + 1)?;
                items.push(item);
                skip_json_ws(bytes, pos);
                if *pos >= bytes.len() {
                    return Err(JSON_ERR_MALFORMED_ARR.to_string());
                }
                if bytes[*pos] == b',' {
                    *pos += 1;
                    continue;
                }
                if bytes[*pos] == b']' {
                    *pos += 1;
                    return Ok(JsonNodeValue::Array(items));
                }
                return Err(JSON_ERR_MALFORMED_ARR.to_string());
            }
        }
        b'{' => {
            *pos += 1;
            skip_json_ws(bytes, pos);
            let mut entries: Vec<(String, JsonNodeValue)> = Vec::new();
            if *pos < bytes.len() && bytes[*pos] == b'}' {
                *pos += 1;
                return Ok(JsonNodeValue::Object(entries));
            }
            loop {
                skip_json_ws(bytes, pos);
                let key: String = parse_json_string(input, pos)?;
                skip_json_ws(bytes, pos);
                if *pos >= bytes.len() || bytes[*pos] != b':' {
                    return Err(JSON_ERR_MALFORMED_OBJ.to_string());
                }
                *pos += 1;
                let val: JsonNodeValue = parse_json_recursive(input, pos, depth + 1)?;
                entries.push((key, val));
                skip_json_ws(bytes, pos);
                if *pos >= bytes.len() {
                    return Err(JSON_ERR_MALFORMED_OBJ.to_string());
                }
                if bytes[*pos] == b',' {
                    *pos += 1;
                    continue;
                }
                if bytes[*pos] == b'}' {
                    *pos += 1;
                    return Ok(JsonNodeValue::Object(entries));
                }
                return Err(JSON_ERR_MALFORMED_OBJ.to_string());
            }
        }
        _ => Err(JSON_ERR_TOKEN.to_string()),
    }
}

/// Parses a complete UTF-8 JSON document into a `JsonNodeValue` without external crate dependencies.
///
/// # Arguments
///
/// - `&str` - Raw JSON source text.
///
/// # Returns
///
/// - `Result<JsonNodeValue, String>` - Parsed root JSON value or human-readable syntax error.
pub(crate) fn parse_json_value(input: &str) -> Result<JsonNodeValue, String> {
    let mut pos: usize = 0;
    let val: JsonNodeValue = parse_json_recursive(input, &mut pos, 0)?;
    skip_json_ws(input.as_bytes(), &mut pos);
    if pos < input.len() {
        return Err(JSON_ERR_TRAILING.to_string());
    }
    Ok(val)
}

/// Formats a child JSONPath segment appended onto `parent`.
///
/// # Arguments
///
/// - `&str` - Parent JSONPath (e.g. `"$"` or `"$.items"`).
/// - `&str` - Child property key or decimal array index.
/// - `bool` - `true` when `key` is an array index.
///
/// # Returns
///
/// - `String` - Formatted JSONPath string (e.g. `"$.items[0]"` or `"$.user.name"`).
#[must_use]
pub(crate) fn format_json_path(parent: &str, key: &str, is_index: bool) -> String {
    if is_index {
        return format!("{parent}[{key}]");
    }
    let simple_ident: bool = !key.is_empty()
        && key
            .chars()
            .all(|ch: char| ch.is_ascii_alphanumeric() || ch == '_');
    if simple_ident {
        format!("{parent}.{key}")
    } else {
        format!("{parent}[\"{key}\"]")
    }
}

/// Serializes a `JsonNodeValue` into compact valid JSON text for copy-to-clipboard actions.
///
/// # Arguments
///
/// - `&JsonNodeValue` - Target JSON value.
///
/// # Returns
///
/// - `String` - Compact RFC 8259 JSON representation.
#[must_use]
pub(crate) fn serialize_json_compact(value: &JsonNodeValue) -> String {
    match value {
        JsonNodeValue::Null => JSON_LIT_NULL.to_string(),
        JsonNodeValue::Bool(flag) => {
            if *flag {
                JSON_LIT_TRUE.to_string()
            } else {
                JSON_LIT_FALSE.to_string()
            }
        }
        JsonNodeValue::Number(num) => num.clone(),
        JsonNodeValue::String(val) => {
            let mut out: String = String::with_capacity(val.len() + 2);
            out.push('"');
            for ch in val.chars() {
                match ch {
                    '"' => out.push_str("\\\""),
                    '\\' => out.push_str("\\\\"),
                    '\n' => out.push_str("\\n"),
                    '\r' => out.push_str("\\r"),
                    '\t' => out.push_str("\\t"),
                    other => out.push(other),
                }
            }
            out.push('"');
            out
        }
        JsonNodeValue::Array(items) => {
            let parts: Vec<String> = items.iter().map(serialize_json_compact).collect();
            format!("[{}]", parts.join(","))
        }
        JsonNodeValue::Object(entries) => {
            let parts: Vec<String> = entries
                .iter()
                .map(|(k, v): &(String, JsonNodeValue)| {
                    format!(
                        "{}:{}",
                        EuvJsonTree::serialize_json_compact(&JsonNodeValue::String(k.clone())),
                        EuvJsonTree::serialize_json_compact(v)
                    )
                })
                .collect();
            format!("{{{}}}", parts.join(","))
        }
    }
}

/// Returns `true` when this single node's path, key, or primitive scalar value matches the case-insensitive search `filter` in `O(1)` without descending into children.
///
/// # Arguments
///
/// - `&str` - Node JSONPath.
/// - `&str` - Node key label.
/// - `&JsonNodeValue` - Node value.
/// - `&str` - Non-empty search query string.
///
/// # Returns
///
/// - `bool` - `true` when this node directly matches `filter`.
#[must_use]
fn node_directly_matches_filter(
    path: &str,
    key: &str,
    value: &JsonNodeValue,
    filter: &str,
) -> bool {
    if contains_ascii_ignore_case(path, filter) || contains_ascii_ignore_case(key, filter) {
        return true;
    }
    match value {
        JsonNodeValue::Null => contains_ascii_ignore_case(JSON_LIT_NULL, filter),
        JsonNodeValue::Bool(flag) => {
            let lit: &str = if *flag { JSON_LIT_TRUE } else { JSON_LIT_FALSE };
            contains_ascii_ignore_case(lit, filter)
        }
        JsonNodeValue::Number(num) => contains_ascii_ignore_case(num.as_str(), filter),
        JsonNodeValue::String(val) => contains_ascii_ignore_case(val.as_str(), filter),
        JsonNodeValue::Array(_) | JsonNodeValue::Object(_) => false,
    }
}

/// Flattens `value` into visible `JsonFlatRow` items in a single `O(N)` post-order tree DP pass, pruning non-matching subtrees via `out.truncate(mark)`.
///
/// # Arguments
///
/// - `&str` - Current node JSONPath.
/// - `&str` - Display key label.
/// - `usize` - Current tree nesting depth.
/// - `&JsonNodeValue` - Current value node.
/// - `(&HashMap<String, bool>, &str, usize)` - `(collapsed_map, filter_query, default_expand_depth)`.
/// - `&mut Vec<JsonFlatRow>` - Destination row list.
///
/// # Returns
///
/// - `bool` - `true` when this node or at least one descendant survived filtering.
fn collect_flat_rows(
    path: &str,
    key_label: &str,
    depth: usize,
    value: &JsonNodeValue,
    opts: (&HashMap<String, bool>, &str, usize),
    out: &mut Vec<JsonFlatRow>,
) -> bool {
    let (collapsed_map, filter, default_depth): (&HashMap<String, bool>, &str, usize) = opts;
    let has_filter: bool = !filter.is_empty();
    let self_matches: bool =
        !has_filter || node_directly_matches_filter(path, key_label, value, filter);
    let is_container: bool = matches!(value, JsonNodeValue::Array(_) | JsonNodeValue::Object(_));
    if has_filter && !self_matches && !is_container {
        return false;
    }
    let (kind, summary, copy_value, child_count): (JsonValueKind, String, String, usize) =
        match value {
            JsonNodeValue::Null => (
                JsonValueKind::Null,
                JSON_LIT_NULL.to_string(),
                JSON_LIT_NULL.to_string(),
                0,
            ),
            JsonNodeValue::Bool(flag) => {
                let text: String = if *flag {
                    JSON_LIT_TRUE.to_string()
                } else {
                    JSON_LIT_FALSE.to_string()
                };
                (JsonValueKind::Bool, text.clone(), text, 0)
            }
            JsonNodeValue::Number(num) => (JsonValueKind::Number, num.clone(), num.clone(), 0),
            JsonNodeValue::String(val) => {
                (JsonValueKind::String, format!("\"{val}\""), val.clone(), 0)
            }
            JsonNodeValue::Array(items) => (
                JsonValueKind::Array,
                format!("[{}]", items.len()),
                String::new(),
                items.len(),
            ),
            JsonNodeValue::Object(entries) => (
                JsonValueKind::Object,
                format!("{{{}}}", entries.len()),
                String::new(),
                entries.len(),
            ),
        };
    let expandable: bool = child_count > 0;
    let default_collapsed: bool = expandable && depth >= default_depth;
    let is_collapsed: bool = if has_filter {
        false
    } else {
        collapsed_map
            .get(path)
            .copied()
            .unwrap_or(default_collapsed)
    };
    let mark: usize = out.len();
    out.push(JsonFlatRow {
        path: path.to_string(),
        depth,
        key_label: key_label.to_string(),
        kind,
        summary,
        copy_value,
        child_count,
        expandable,
        collapsed: is_collapsed,
    });
    let mut child_matched: bool = false;
    if expandable && !is_collapsed {
        match value {
            JsonNodeValue::Array(items) => {
                for (idx, item) in items.iter().enumerate() {
                    let idx_lbl: String = format!("[{idx}]");
                    let child_path: String = format_json_path(path, idx.to_string().as_str(), true);
                    if collect_flat_rows(
                        child_path.as_str(),
                        idx_lbl.as_str(),
                        depth + 1,
                        item,
                        opts,
                        out,
                    ) {
                        child_matched = true;
                    }
                }
            }
            JsonNodeValue::Object(entries) => {
                for (k, v) in entries.iter() {
                    let child_path: String = format_json_path(path, k.as_str(), false);
                    if collect_flat_rows(child_path.as_str(), k.as_str(), depth + 1, v, opts, out) {
                        child_matched = true;
                    }
                }
            }
            _ => {}
        }
    }
    if has_filter && !self_matches && !child_matched {
        out.truncate(mark);
        return false;
    }
    if is_container {
        out[mark].set_copy_value(EuvJsonTree::serialize_json_compact(value));
    }
    true
}

/// Flattens a parsed `JsonNodeValue` tree into visible interactive rows matching `filter` and `collapsed` state.
///
/// # Arguments
///
/// - `&JsonNodeValue` - Root JSON AST node.
/// - `&HashMap<String, bool>` - Explicit per-JSONPath collapsed overrides.
/// - `&str` - Case-insensitive search filter query.
/// - `usize` - Default expansion depth when no override exists (`0` defaults to `2`).
///
/// # Returns
///
/// - `Vec<JsonFlatRow>` - Ordered visible rows ready for rendering.
#[must_use]
pub(crate) fn flatten_json_tree(
    root: &JsonNodeValue,
    collapsed: &HashMap<String, bool>,
    filter: &str,
    default_expand_depth: usize,
) -> Vec<JsonFlatRow> {
    let eff_depth: usize = if default_expand_depth == 0 {
        2
    } else {
        default_expand_depth
    };
    let mut rows: Vec<JsonFlatRow> = Vec::new();
    let _: bool = collect_flat_rows(
        JSON_ROOT_PATH,
        JSON_ROOT_PATH,
        0,
        root,
        (collapsed, filter.trim(), eff_depth),
        &mut rows,
    );
    rows
}

/// Collects every expandable container JSONPath inside `value` for Expand-All and Collapse-All actions.
///
/// # Arguments
///
/// - `&str` - Current node JSONPath.
/// - `&JsonNodeValue` - Current value subtree.
/// - `&mut Vec<String>` - Output path accumulator.
pub(crate) fn collect_expandable_json_paths(
    path: &str,
    value: &JsonNodeValue,
    out: &mut Vec<String>,
) {
    match value {
        JsonNodeValue::Array(items) if !items.is_empty() => {
            out.push(path.to_string());
            for (idx, item) in items.iter().enumerate() {
                let child_path: String = format_json_path(path, idx.to_string().as_str(), true);
                collect_expandable_json_paths(child_path.as_str(), item, out);
            }
        }
        JsonNodeValue::Object(entries) if !entries.is_empty() => {
            out.push(path.to_string());
            for (k, v) in entries.iter() {
                let child_path: String = format_json_path(path, k.as_str(), false);
                collect_expandable_json_paths(child_path.as_str(), v, out);
            }
        }
        _ => {}
    }
}

/// Returns `(type_tag_label, semantic_tone)` for one `JsonValueKind`.
///
/// # Arguments
///
/// - `JsonValueKind` - JSON value classification.
///
/// # Returns
///
/// - `(&'static str, EuvTone)` - Badge text and contrast-safe tone.
#[must_use]
pub(crate) fn json_kind_badge_meta(kind: JsonValueKind) -> (&'static str, EuvTone) {
    match kind {
        JsonValueKind::Object => (JSON_TAG_OBJECT, EuvTone::Primary),
        JsonValueKind::Array => (JSON_TAG_ARRAY, EuvTone::Primary),
        JsonValueKind::String => (JSON_TAG_STRING, EuvTone::Success),
        JsonValueKind::Number => (JSON_TAG_NUMBER, EuvTone::Warning),
        JsonValueKind::Bool => (JSON_TAG_BOOL, EuvTone::Neutral),
        JsonValueKind::Null => (JSON_TAG_NULL, EuvTone::Destructive),
    }
}
