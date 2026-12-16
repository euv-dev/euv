use super::*;

/// Checks whether a line opens a fenced code block and returns `(fence_byte, fence_len, lang_lower)`.
///
/// # Arguments
///
/// - `&str` - Single Markdown source line without trailing newline.
///
/// # Returns
///
/// - `Option<(u8, usize, String)>` - Opening fence byte, length (`>= 3`), and lowercase language tag.
pub(crate) fn detect_fence_open(line: &str) -> Option<(u8, usize, String)> {
    let bytes: &[u8] = line.as_bytes();
    let mut idx: usize = 0;
    while idx < bytes.len() && idx < 3 && bytes[idx] == HEAL_BYTE_SPACE {
        idx += 1;
    }
    if idx >= bytes.len() {
        return None;
    }
    let marker: u8 = bytes[idx];
    if marker != HEAL_BYTE_BACKTICK && marker != HEAL_BYTE_TILDE {
        return None;
    }
    let start: usize = idx;
    while idx < bytes.len() && bytes[idx] == marker {
        idx += 1;
    }
    let count: usize = idx - start;
    if count < 3 {
        return None;
    }
    let info: &str = line[idx..].trim();
    if marker == HEAL_BYTE_BACKTICK && info.as_bytes().contains(&HEAL_BYTE_BACKTICK) {
        return None;
    }
    let lang: String = info
        .split_whitespace()
        .next()
        .unwrap_or("")
        .to_ascii_lowercase();
    Some((marker, count, lang))
}

/// Checks whether a line closes an active fenced code block matching `(marker, min_len)`.
///
/// # Arguments
///
/// - `&str` - Single Markdown source line without trailing newline.
/// - `u8` - Fence marker byte (backtick or tilde).
/// - `usize` - Minimum required marker repetition count.
///
/// # Returns
///
/// - `bool` - `true` when the line cleanly terminates the open fence.
pub(crate) fn is_fence_close(line: &str, marker: u8, min_len: usize) -> bool {
    let bytes: &[u8] = line.as_bytes();
    let mut idx: usize = 0;
    while idx < bytes.len() && idx < 3 && bytes[idx] == HEAL_BYTE_SPACE {
        idx += 1;
    }
    let start: usize = idx;
    while idx < bytes.len() && bytes[idx] == marker {
        idx += 1;
    }
    let count: usize = idx - start;
    if count < min_len {
        return false;
    }
    line[idx..].trim().is_empty()
}

/// Returns `true` when a lowercase fence language tag names a visual diagram or live HTML block (`mermaid`, `echart`, `echarts`, or `html`).
///
/// # Arguments
///
/// - `&str` - Lowercase language tag.
///
/// # Returns
///
/// - `bool` - `true` for rich visual languages held as live code while streaming.
#[must_use]
pub(crate) fn is_diagram_fence_lang(lang: &str) -> bool {
    lang == HEAL_LANG_MERMAID
        || lang == HEAL_LANG_ECHART
        || lang == HEAL_LANG_ECHARTS
        || lang == HEAL_LANG_HTML
}

/// Strips a dangling partial HTML or `<think>`/`<details>` tag prefix at the very end of `text` (without touching math comparisons like `a < b`).
///
/// # Arguments
///
/// - `&str` - Source tail string.
///
/// # Returns
///
/// - `&str` - Slice with any incomplete trailing tag prefix removed.
fn strip_partial_trailing_html_tag(text: &str) -> &str {
    let bytes: &[u8] = text.as_bytes();
    let max_lookback: usize = 32;
    let start_scan: usize = bytes.len().saturating_sub(max_lookback);
    let mut pos: usize = bytes.len();
    while pos > start_scan {
        pos -= 1;
        let b: u8 = bytes[pos];
        if b == HEAL_BYTE_GT || b == HEAL_BYTE_NEWLINE {
            break;
        }
        if b == HEAL_BYTE_LT {
            let after_lt: &[u8] = &bytes[pos + 1..];
            if after_lt.is_empty() {
                return text;
            }
            let first: u8 = after_lt[0];
            let looks_like_tag_start: bool = first == b'/' || first.is_ascii_alphabetic();
            if looks_like_tag_start {
                let rest_after_slash: &[u8] = if first == b'/' {
                    &after_lt[1..]
                } else {
                    after_lt
                };
                let valid_tag_prefix: bool =
                    rest_after_slash.is_empty() || rest_after_slash[0].is_ascii_alphabetic();
                if valid_tag_prefix {
                    return &text[..pos];
                }
            }
            break;
        }
    }
    text
}

/// Counts GFM pipe-separated table columns in one line, stripping outer framing pipes.
///
/// # Arguments
///
/// - `&str` - Candidate GFM table line.
///
/// # Returns
///
/// - `usize` - Number of non-trivial column slots parsed from the line.
fn count_pipe_columns(line: &str) -> usize {
    let trimmed: &str = line.trim();
    if !trimmed.as_bytes().contains(&HEAL_BYTE_PIPE) {
        return 0;
    }
    let stripped_start: &str = trimmed.strip_prefix('|').unwrap_or(trimmed);
    let inner: &str = stripped_start.strip_suffix('|').unwrap_or(stripped_start);
    if inner.trim().is_empty() {
        return 0;
    }
    let bytes: &[u8] = inner.as_bytes();
    let mut cols: usize = 1;
    let mut idx: usize = 0;
    while idx < bytes.len() {
        if bytes[idx] == HEAL_BYTE_BACKSLASH && idx + 1 < bytes.len() {
            idx += 2;
            continue;
        }
        if bytes[idx] == HEAL_BYTE_PIPE {
            cols += 1;
        }
        idx += 1;
    }
    cols
}

/// Checks whether a line looks like a complete or partially streamed GFM table alignment separator row.
///
/// # Arguments
///
/// - `&str` - Candidate separator line.
///
/// # Returns
///
/// - `bool` - `true` when the line contains only `|`, `-`, `:`, and whitespace with at least one `-` or `|`.
fn looks_like_partial_table_separator(line: &str) -> bool {
    let trimmed: &str = line.trim();
    if trimmed.is_empty() {
        return false;
    }
    let mut has_dash_or_pipe: bool = false;
    for byte in trimmed.bytes() {
        if byte == HEAL_BYTE_DASH || byte == HEAL_BYTE_PIPE {
            has_dash_or_pipe = true;
        } else if byte != HEAL_BYTE_COLON && !byte.is_ascii_whitespace() {
            return false;
        }
    }
    has_dash_or_pipe
}

/// Checks whether a line is already a valid complete GFM table separator for `expected_cols`.
///
/// # Arguments
///
/// - `&str` - Candidate separator line.
/// - `usize` - Header column count.
///
/// # Returns
///
/// - `bool` - `true` when every column cell contains at least one `-` and count matches.
fn is_complete_table_separator(line: &str, expected_cols: usize) -> bool {
    if expected_cols == 0 || !looks_like_partial_table_separator(line) {
        return false;
    }
    let trimmed: &str = line.trim();
    let inner: &str = trimmed
        .strip_prefix('|')
        .unwrap_or(trimmed)
        .strip_suffix('|')
        .unwrap_or(trimmed);
    let cells: Vec<&str> = inner.split('|').collect();
    if cells.len() != expected_cols {
        return false;
    }
    cells
        .iter()
        .all(|cell: &&str| cell.trim().as_bytes().contains(&HEAL_BYTE_DASH))
}

/// Builds a canonical GFM separator line with `cols` columns.
///
/// # Arguments
///
/// - `usize` - Number of columns.
///
/// # Returns
///
/// - `String` - Balanced separator row such as `| --- | --- |`.
fn build_table_separator_row(cols: usize) -> String {
    let mut out: String = String::with_capacity(cols * HEAL_TABLE_SEP_CELL.len() + 2);
    out.push('|');
    let mut col: usize = 0;
    while col < cols {
        out.push_str(HEAL_TABLE_SEP_CELL);
        col += 1;
    }
    out
}

/// Heals a partial trailing GFM table (incomplete separator or short trailing data row).
///
/// # Arguments
///
/// - `&str` - Active Markdown tail outside open code fences and display math.
///
/// # Returns
///
/// - `(String, bool)` - Potentially repaired tail and `true` if table healing ran.
fn heal_partial_gfm_table(text: &str) -> (String, bool) {
    if !text.as_bytes().contains(&HEAL_BYTE_PIPE) {
        return (text.to_string(), false);
    }
    let lines: Vec<&str> = text.split('\n').collect();
    if lines.len() < 2 {
        return (text.to_string(), false);
    }
    let mut block_start: usize = lines.len();
    while block_start > 0 {
        let candidate: &str = lines[block_start - 1].trim();
        if candidate.is_empty() {
            break;
        }
        block_start -= 1;
    }
    let slice: &[&str] = &lines[block_start..];
    if slice.len() < 2 {
        return (text.to_string(), false);
    }
    let header_cols: usize = count_pipe_columns(slice[0]);
    if header_cols < 2 {
        return (text.to_string(), false);
    }
    if slice.len() == 2 && looks_like_partial_table_separator(slice[1]) {
        if is_complete_table_separator(slice[1], header_cols) {
            return (text.to_string(), false);
        }
        let mut rebuilt: Vec<String> = lines
            .iter()
            .map(|line_item: &&str| (*line_item).to_string())
            .collect();
        let last_idx: usize = rebuilt.len() - 1;
        rebuilt[last_idx] = build_table_separator_row(header_cols);
        return (rebuilt.join("\n"), true);
    }
    if !is_complete_table_separator(slice[1], header_cols) {
        return (text.to_string(), false);
    }
    let last_line: &str = slice[slice.len() - 1];
    let last_trimmed: &str = last_line.trim();
    if last_trimmed.is_empty() || !last_trimmed.as_bytes().contains(&HEAL_BYTE_PIPE) {
        return (text.to_string(), false);
    }
    let existing_cols: usize = count_pipe_columns(last_trimmed);
    let ends_pipe: bool = last_trimmed.ends_with('|');
    if existing_cols >= header_cols && ends_pipe {
        return (text.to_string(), false);
    }
    let mut patched: String = last_trimmed.to_string();
    if !patched.starts_with('|') {
        patched.insert(0, '|');
    }
    if !patched.ends_with('|') {
        patched.push('|');
    }
    let cur_cols: usize = count_pipe_columns(patched.as_str());
    let mut missing: usize = header_cols.saturating_sub(cur_cols);
    while missing > 0 {
        patched.push_str(HEAL_TABLE_EMPTY_CELL);
        missing -= 1;
    }
    let mut rebuilt: Vec<String> = lines
        .iter()
        .map(|line_item: &&str| (*line_item).to_string())
        .collect();
    let last_idx: usize = rebuilt.len() - 1;
    rebuilt[last_idx] = patched;
    (rebuilt.join("\n"), true)
}

/// Repairs a dangling unclosed link `[label](url...` or image `![alt](url...` at the end of a line outside inline code.
///
/// # Arguments
///
/// - `&str` - Single trailing active Markdown line.
///
/// # Returns
///
/// - `(String, bool)` - Repaired line and whether a dangling link or image was healed.
fn heal_partial_inline_link_or_image(line: &str) -> (String, bool) {
    let bytes: &[u8] = line.as_bytes();
    if !bytes.contains(&HEAL_BYTE_LBRACKET) {
        return (line.to_string(), false);
    }
    let mut idx: usize = 0;
    let mut in_code_ticks: usize = 0;
    let mut last_open_bracket: Option<(usize, bool)> = None;
    let mut last_closed_bracket: Option<(usize, usize, bool)> = None;
    while idx < bytes.len() {
        let cur: u8 = bytes[idx];
        if cur == HEAL_BYTE_BACKSLASH && in_code_ticks == 0 && idx + 1 < bytes.len() {
            idx += 2;
            continue;
        }
        if cur == HEAL_BYTE_BACKTICK {
            let start: usize = idx;
            while idx < bytes.len() && bytes[idx] == HEAL_BYTE_BACKTICK {
                idx += 1;
            }
            let run: usize = idx - start;
            if in_code_ticks == 0 {
                in_code_ticks = run;
            } else if in_code_ticks == run {
                in_code_ticks = 0;
            }
            continue;
        }
        if in_code_ticks > 0 {
            idx += 1;
            continue;
        }
        if cur == HEAL_BYTE_BANG && idx + 1 < bytes.len() && bytes[idx + 1] == HEAL_BYTE_LBRACKET {
            last_open_bracket = Some((idx, true));
            idx += 2;
            continue;
        }
        if cur == HEAL_BYTE_LBRACKET {
            last_open_bracket = Some((idx, false));
            idx += 1;
            continue;
        }
        if cur == HEAL_BYTE_RBRACKET {
            if let Some((start_pos, is_img)) = last_open_bracket.take()
                && idx + 1 < bytes.len()
                && bytes[idx + 1] == HEAL_BYTE_LPAREN
            {
                last_closed_bracket = Some((start_pos, idx, is_img));
            }
            idx += 1;
            continue;
        }
        if cur == HEAL_BYTE_RPAREN {
            last_closed_bracket = None;
        }
        idx += 1;
    }
    if in_code_ticks > 0 {
        return (line.to_string(), false);
    }
    if let Some((start_pos, close_bracket_pos, is_img)) = last_closed_bracket {
        let label_start: usize = if is_img { start_pos + 2 } else { start_pos + 1 };
        let label: &str = &line[label_start..close_bracket_pos];
        let mut out: String = String::with_capacity(line.len());
        out.push_str(&line[..start_pos]);
        if is_img {
            let display_alt: &str = if label.trim().is_empty() {
                HEAL_IMAGE_FALLBACK_LABEL
            } else {
                label.trim()
            };
            out.push_str(HEAL_IMAGE_PLACEHOLDER_PREFIX);
            out.push_str(display_alt);
            out.push(']');
        } else {
            out.push_str(label);
        }
        return (out, true);
    }
    if let Some((start_pos, true)) = last_open_bracket {
        let label: &str = line[start_pos + 2..].trim();
        let display_alt: &str = if label.is_empty() {
            HEAL_IMAGE_FALLBACK_LABEL
        } else {
            label
        };
        let mut out: String = String::with_capacity(line.len() + 12);
        out.push_str(&line[..start_pos]);
        out.push_str(HEAL_IMAGE_PLACEHOLDER_PREFIX);
        out.push_str(display_alt);
        out.push(']');
        return (out, true);
    }
    (line.to_string(), false)
}

/// Balances unclosed inline code backticks, inline math `$`, and inline emphasis markers on a trailing line.
///
/// # Arguments
///
/// - `&str` - Active trailing Markdown line.
///
/// # Returns
///
/// - `(String, bool, bool)` - `(repaired_line, healed_inline_math, healed_inline_emphasis)`.
fn heal_inline_spans_on_line(line: &str) -> (String, bool, bool) {
    let bytes: &[u8] = line.as_bytes();
    let mut idx: usize = 0;
    let mut code_ticks: usize = 0;
    let mut inline_math_open: bool = false;
    let mut inline_math_start: usize = 0;
    let mut emph_stack: Vec<&'static str> = Vec::new();
    let mut non_space_seen: bool = false;
    while idx < bytes.len() {
        let cur: u8 = bytes[idx];
        if cur == HEAL_BYTE_BACKSLASH && code_ticks == 0 && idx + 1 < bytes.len() {
            non_space_seen = true;
            idx += 2;
            continue;
        }
        if cur == HEAL_BYTE_BACKTICK {
            let start: usize = idx;
            while idx < bytes.len() && bytes[idx] == HEAL_BYTE_BACKTICK {
                idx += 1;
            }
            let run: usize = idx - start;
            if code_ticks == 0 {
                code_ticks = run;
            } else if code_ticks == run {
                code_ticks = 0;
            }
            non_space_seen = true;
            continue;
        }
        if code_ticks > 0 {
            idx += 1;
            continue;
        }
        if cur == HEAL_BYTE_DOLLAR {
            if idx + 1 < bytes.len() && bytes[idx + 1] == HEAL_BYTE_DOLLAR {
                idx += 2;
                non_space_seen = true;
                continue;
            }
            if !inline_math_open {
                let next_is_space: bool =
                    idx + 1 >= bytes.len() || bytes[idx + 1] == HEAL_BYTE_SPACE;
                if !next_is_space {
                    inline_math_open = true;
                    inline_math_start = idx;
                }
            } else {
                inline_math_open = false;
            }
            non_space_seen = true;
            idx += 1;
            continue;
        }
        if inline_math_open {
            idx += 1;
            continue;
        }
        if cur == HEAL_BYTE_STAR && idx + 1 < bytes.len() && bytes[idx + 1] == HEAL_BYTE_STAR {
            if emph_stack.last().copied() == Some(HEAL_EMPH_BOLD) {
                let _: Option<&'static str> = emph_stack.pop();
            } else {
                emph_stack.push(HEAL_EMPH_BOLD);
            }
            non_space_seen = true;
            idx += 2;
            continue;
        }
        if cur == HEAL_BYTE_TILDE && idx + 1 < bytes.len() && bytes[idx + 1] == HEAL_BYTE_TILDE {
            if emph_stack.last().copied() == Some(HEAL_EMPH_STRIKE) {
                let _: Option<&'static str> = emph_stack.pop();
            } else {
                emph_stack.push(HEAL_EMPH_STRIKE);
            }
            non_space_seen = true;
            idx += 2;
            continue;
        }
        if cur == HEAL_BYTE_EQ && idx + 1 < bytes.len() && bytes[idx + 1] == HEAL_BYTE_EQ {
            if emph_stack.last().copied() == Some(HEAL_EMPH_HIGHLIGHT) {
                let _: Option<&'static str> = emph_stack.pop();
            } else {
                emph_stack.push(HEAL_EMPH_HIGHLIGHT);
            }
            non_space_seen = true;
            idx += 2;
            continue;
        }
        if cur == HEAL_BYTE_STAR {
            let prev_ws: bool = idx == 0 || bytes[idx - 1].is_ascii_whitespace();
            let next_ws: bool = idx + 1 >= bytes.len() || bytes[idx + 1].is_ascii_whitespace();
            let is_bullet: bool = !non_space_seen && next_ws;
            let is_isolated: bool = prev_ws && next_ws;
            if !is_bullet && !is_isolated {
                if emph_stack.last().copied() == Some(HEAL_EMPH_ITALIC) {
                    let _: Option<&'static str> = emph_stack.pop();
                } else {
                    emph_stack.push(HEAL_EMPH_ITALIC);
                }
            }
            non_space_seen = true;
            idx += 1;
            continue;
        }
        if !cur.is_ascii_whitespace() {
            non_space_seen = true;
        }
        idx += 1;
    }
    let mut out: String = line.to_string();
    let mut healed_math: bool = false;
    let mut healed_emph: bool = false;
    if code_ticks > 0 {
        let mut rem: usize = code_ticks;
        while rem > 0 {
            out.push('`');
            rem -= 1;
        }
        healed_emph = true;
    }
    if inline_math_open && inline_math_start + 1 < bytes.len() {
        let math_body: &str = &line[inline_math_start + 1..];
        let looks_like_currency: bool = math_body
            .chars()
            .all(|ch: char| ch.is_ascii_digit() || ch == '.' || ch == ',');
        if !looks_like_currency {
            out.push('$');
            healed_math = true;
        }
    }
    while let Some(delim) = emph_stack.pop() {
        out.push_str(delim);
        healed_emph = true;
    }
    (out, healed_math, healed_emph)
}

/// Scans `text` outside fenced code blocks to track open code fences, `<think>` blocks, `<details>` blocks, and `$$` display math.
///
/// # Arguments
///
/// - `&str` - Active Markdown tail to inspect.
///
/// # Returns
///
/// - `(Option<(u8, usize, String)>, bool, bool, bool)` - `(open_fence, open_think, open_details, open_display_math)`.
fn scan_block_open_states(text: &str) -> (Option<(u8, usize, String)>, bool, bool, bool) {
    let mut open_fence: Option<(u8, usize, String)> = None;
    let mut open_think: bool = false;
    let mut open_details: bool = false;
    let mut open_display_math: bool = false;
    for raw_line in text.split('\n') {
        let line: &str = raw_line.strip_suffix('\r').unwrap_or(raw_line);
        if let Some((marker, min_len, _)) = &open_fence {
            if is_fence_close(line, *marker, *min_len) {
                open_fence = None;
            }
            continue;
        }
        if let Some(fence_info) = detect_fence_open(line) {
            open_fence = Some(fence_info);
            continue;
        }
        if line.as_bytes().contains(&HEAL_BYTE_LT) {
            let lower: String = line.to_ascii_lowercase();
            let mut cursor: usize = 0;
            while cursor < lower.len() {
                if lower[cursor..].starts_with(HEAL_THINK_OPEN) {
                    open_think = true;
                    cursor += HEAL_THINK_OPEN.len();
                    continue;
                }
                if lower[cursor..].starts_with(HEAL_THINK_CLOSE) {
                    open_think = false;
                    cursor += HEAL_THINK_CLOSE.len();
                    continue;
                }
                if lower[cursor..].starts_with(HEAL_DETAILS_OPEN) {
                    open_details = true;
                    cursor += HEAL_DETAILS_OPEN.len();
                    continue;
                }
                if lower[cursor..].starts_with(HEAL_DETAILS_CLOSE) {
                    open_details = false;
                    cursor += HEAL_DETAILS_CLOSE.len();
                    continue;
                }
                cursor += lower[cursor..]
                    .chars()
                    .next()
                    .map(char::len_utf8)
                    .unwrap_or(1);
            }
        }
        let trimmed: &str = line.trim();
        if trimmed == HEAL_MATH_DISPLAY_DELIM {
            open_display_math = !open_display_math;
        } else if let Some(after) = trimmed.strip_prefix(HEAL_MATH_DISPLAY_DELIM) {
            if !after.contains(HEAL_MATH_DISPLAY_DELIM) {
                open_display_math = !open_display_math;
            }
        } else if trimmed.ends_with(HEAL_MATH_DISPLAY_DELIM) && open_display_math {
            open_display_math = false;
        }
    }
    (open_fence, open_think, open_details, open_display_math)
}

/// Deterministically heals an unfinalized streaming Markdown tail into syntactically closed Markdown without panicking on any UTF-8 or token boundary.
///
/// # Arguments
///
/// - `&str` - Unfinalized active Markdown tail buffer.
///
/// # Returns
///
/// - `HealedMarkdownTail` - Syntactically balanced Markdown tail and structured open-construct flags.
#[must_use]
pub(crate) fn heal_streaming_markdown(tail: &str) -> HealedMarkdownTail {
    if tail.is_empty() {
        return HealedMarkdownTail::default();
    }
    let clean_tail: &str = strip_partial_trailing_html_tag(tail);
    let (open_fence, open_think, open_details, open_display_math): (
        Option<(u8, usize, String)>,
        bool,
        bool,
        bool,
    ) = scan_block_open_states(clean_tail);
    if let Some((marker, count, lang)) = open_fence {
        let mut healed: String = clean_tail.to_string();
        if !healed.ends_with('\n') {
            healed.push('\n');
        }
        let fence_char: char = marker as char;
        let mut rem: usize = count;
        while rem > 0 {
            healed.push(fence_char);
            rem -= 1;
        }
        if open_details {
            healed.push_str(HEAL_DETAILS_CLOSE_LINE);
        }
        if open_think {
            healed.push_str(HEAL_THINK_CLOSE_LINE);
        }
        let is_diag: bool = is_diagram_fence_lang(lang.as_str());
        return HealedMarkdownTail {
            healed,
            is_open_code_fence: true,
            open_fence_lang: lang,
            is_open_diagram_fence: is_diag,
            is_open_display_math: false,
            is_open_inline_math: false,
            is_thinking_open: open_think,
            healed_table: false,
            healed_link_or_image: false,
            healed_inline_emphasis: false,
        };
    }
    if open_display_math {
        let mut healed: String = clean_tail.to_string();
        healed.push_str(HEAL_MATH_DISPLAY_CLOSE_LINE);
        if open_details {
            healed.push_str(HEAL_DETAILS_CLOSE_LINE);
        }
        if open_think {
            healed.push_str(HEAL_THINK_CLOSE_LINE);
        }
        return HealedMarkdownTail {
            healed,
            is_open_code_fence: false,
            open_fence_lang: String::new(),
            is_open_diagram_fence: false,
            is_open_display_math: true,
            is_open_inline_math: false,
            is_thinking_open: open_think,
            healed_table: false,
            healed_link_or_image: false,
            healed_inline_emphasis: false,
        };
    }
    let (table_repaired, healed_table): (String, bool) = heal_partial_gfm_table(clean_tail);
    let mut healed_link_or_image: bool = false;
    let mut healed_inline_math: bool = false;
    let mut healed_inline_emph: bool = false;
    let mut working: String = table_repaired;
    if !healed_table {
        let split_pos: Option<usize> = working
            .as_bytes()
            .iter()
            .rposition(|byte: &u8| *byte == HEAL_BYTE_NEWLINE);
        let (prefix, last_line): (&str, &str) = match split_pos {
            Some(pos) => (&working[..=pos], &working[pos + 1..]),
            None => ("", working.as_str()),
        };
        let (after_link, did_link): (String, bool) = heal_partial_inline_link_or_image(last_line);
        let (after_inline, did_math, did_emph): (String, bool, bool) =
            heal_inline_spans_on_line(after_link.as_str());
        healed_link_or_image = did_link;
        healed_inline_math = did_math;
        healed_inline_emph = did_emph;
        let did_link_or_math: bool = did_link || did_math;
        if did_link_or_math || did_emph {
            let mut combined: String = String::with_capacity(prefix.len() + after_inline.len());
            combined.push_str(prefix);
            combined.push_str(after_inline.as_str());
            working = combined;
        }
    }
    if open_details {
        working.push_str(HEAL_DETAILS_CLOSE_LINE);
    }
    if open_think {
        working.push_str(HEAL_THINK_CLOSE_LINE);
    }
    HealedMarkdownTail {
        healed: working,
        is_open_code_fence: false,
        open_fence_lang: String::new(),
        is_open_diagram_fence: false,
        is_open_display_math: false,
        is_open_inline_math: healed_inline_math,
        is_thinking_open: open_think,
        healed_table,
        healed_link_or_image,
        healed_inline_emphasis: healed_inline_emph,
    }
}
