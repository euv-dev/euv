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
    let stripped: &str = trimmed.strip_prefix('|').unwrap_or(trimmed);
    let inner: &str = stripped.strip_suffix('|').unwrap_or(stripped);
    let mut cell_count: usize = 0;
    for cell in inner.split('|') {
        if !cell.trim().as_bytes().contains(&HEAL_BYTE_DASH) {
            return false;
        }
        cell_count += 1;
    }
    cell_count == expected_cols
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
/// - `(Cow<'_, str>, bool)` - Potentially repaired tail and `true` if table healing ran.
fn heal_partial_gfm_table(text: &str) -> (Cow<'_, str>, bool) {
    if !text.as_bytes().contains(&HEAL_BYTE_PIPE) {
        return (Cow::Borrowed(text), false);
    }
    let lines: Vec<&str> = text.split('\n').collect();
    if lines.len() < 2 {
        return (Cow::Borrowed(text), false);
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
        return (Cow::Borrowed(text), false);
    }
    let header_cols: usize = count_pipe_columns(slice[0]);
    if header_cols < 2 {
        return (Cow::Borrowed(text), false);
    }
    let last_nl: Option<usize> = text.rfind('\n');
    let prefix: &str = match last_nl {
        Some(pos) => &text[..=pos],
        None => "",
    };
    if slice.len() == 2 && looks_like_partial_table_separator(slice[1]) {
        if is_complete_table_separator(slice[1], header_cols) {
            return (Cow::Borrowed(text), false);
        }
        let sep: String = build_table_separator_row(header_cols);
        let mut rebuilt: String = String::with_capacity(prefix.len() + sep.len());
        rebuilt.push_str(prefix);
        rebuilt.push_str(sep.as_str());
        return (Cow::Owned(rebuilt), true);
    }
    if !is_complete_table_separator(slice[1], header_cols) {
        return (Cow::Borrowed(text), false);
    }
    let last_line: &str = slice[slice.len() - 1];
    let last_trimmed: &str = last_line.trim();
    if last_trimmed.is_empty() || !last_trimmed.as_bytes().contains(&HEAL_BYTE_PIPE) {
        return (Cow::Borrowed(text), false);
    }
    let existing_cols: usize = count_pipe_columns(last_trimmed);
    let ends_pipe: bool = last_trimmed.ends_with('|');
    if existing_cols >= header_cols && ends_pipe {
        return (Cow::Borrowed(text), false);
    }
    let mut patched: String = String::with_capacity(
        last_trimmed.len()
            + 2
            + header_cols.saturating_sub(existing_cols) * HEAL_TABLE_EMPTY_CELL.len(),
    );
    if !last_trimmed.starts_with('|') {
        patched.push('|');
    }
    patched.push_str(last_trimmed);
    if !patched.ends_with('|') {
        patched.push('|');
    }
    let cur_cols: usize = count_pipe_columns(patched.as_str());
    let mut missing: usize = header_cols.saturating_sub(cur_cols);
    while missing > 0 {
        patched.push_str(HEAL_TABLE_EMPTY_CELL);
        missing -= 1;
    }
    let mut rebuilt: String = String::with_capacity(prefix.len() + patched.len());
    rebuilt.push_str(prefix);
    rebuilt.push_str(patched.as_str());
    (Cow::Owned(rebuilt), true)
}

/// Repairs a dangling unclosed link `[label](url...` or image `![alt](url...` at the end of a line outside inline code.
///
/// # Arguments
///
/// - `&str` - Single trailing active Markdown line.
///
/// # Returns
///
/// - `(Cow<'_, str>, bool)` - Repaired line and whether a dangling link or image was healed.
fn heal_partial_inline_link_or_image(line: &str) -> (Cow<'_, str>, bool) {
    let bytes: &[u8] = line.as_bytes();
    if !bytes.contains(&HEAL_BYTE_LBRACKET) {
        return (Cow::Borrowed(line), false);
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
        return (Cow::Borrowed(line), false);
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
        return (Cow::Owned(out), true);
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
        return (Cow::Owned(out), true);
    }
    (Cow::Borrowed(line), false)
}

/// Balances unclosed inline code backticks, inline math `$`, and inline emphasis markers on a trailing line.
///
/// # Arguments
///
/// - `&str` - Active trailing Markdown line.
///
/// # Returns
///
/// - `(Cow<'_, str>, bool, bool)` - `(repaired_line, healed_inline_math, healed_inline_emphasis)`.
fn heal_inline_spans_on_line(line: &str) -> (Cow<'_, str>, bool, bool) {
    let bytes: &[u8] = line.as_bytes();
    let mut idx: usize = 0;
    let mut code_ticks: usize = 0;
    let mut inline_math_open: bool = false;
    let mut inline_math_start: usize = 0;
    let mut emph_stack: [&'static str; 16] = [""; 16];
    let mut emph_len: usize = 0;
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
            if emph_len > 0 && emph_stack[emph_len - 1] == HEAL_EMPH_BOLD {
                emph_len -= 1;
            } else if emph_len < emph_stack.len() {
                emph_stack[emph_len] = HEAL_EMPH_BOLD;
                emph_len += 1;
            }
            non_space_seen = true;
            idx += 2;
            continue;
        }
        if cur == HEAL_BYTE_TILDE && idx + 1 < bytes.len() && bytes[idx + 1] == HEAL_BYTE_TILDE {
            if emph_len > 0 && emph_stack[emph_len - 1] == HEAL_EMPH_STRIKE {
                emph_len -= 1;
            } else if emph_len < emph_stack.len() {
                emph_stack[emph_len] = HEAL_EMPH_STRIKE;
                emph_len += 1;
            }
            non_space_seen = true;
            idx += 2;
            continue;
        }
        if cur == HEAL_BYTE_EQ && idx + 1 < bytes.len() && bytes[idx + 1] == HEAL_BYTE_EQ {
            if emph_len > 0 && emph_stack[emph_len - 1] == HEAL_EMPH_HIGHLIGHT {
                emph_len -= 1;
            } else if emph_len < emph_stack.len() {
                emph_stack[emph_len] = HEAL_EMPH_HIGHLIGHT;
                emph_len += 1;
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
                if emph_len > 0 && emph_stack[emph_len - 1] == HEAL_EMPH_ITALIC {
                    emph_len -= 1;
                } else if emph_len < emph_stack.len() {
                    emph_stack[emph_len] = HEAL_EMPH_ITALIC;
                    emph_len += 1;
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
    let needs_math: bool = if inline_math_open && inline_math_start + 1 < bytes.len() {
        let math_body: &[u8] = &bytes[inline_math_start + 1..];
        let looks_like_currency: bool = math_body
            .iter()
            .all(|byte: &u8| byte.is_ascii_digit() || *byte == b'.' || *byte == b',');
        !looks_like_currency
    } else {
        false
    };
    if code_ticks == 0 && !needs_math && emph_len == 0 {
        return (Cow::Borrowed(line), false, false);
    }
    let mut out: String = String::with_capacity(line.len() + code_ticks + 1 + emph_len * 2);
    out.push_str(line);
    let mut healed_emph: bool = false;
    if code_ticks > 0 {
        let mut rem: usize = code_ticks;
        while rem > 0 {
            out.push('`');
            rem -= 1;
        }
        healed_emph = true;
    }
    if needs_math {
        out.push('$');
    }
    while emph_len > 0 {
        emph_len -= 1;
        out.push_str(emph_stack[emph_len]);
        healed_emph = true;
    }
    (Cow::Owned(out), needs_math, healed_emph)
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
        let line_bytes: &[u8] = line.as_bytes();
        if line_bytes.contains(&HEAL_BYTE_LT) {
            let mut cursor: usize = 0;
            while cursor < line_bytes.len() {
                if line_bytes[cursor] != HEAL_BYTE_LT {
                    cursor += 1;
                    continue;
                }
                let rem: &[u8] = &line_bytes[cursor..];
                if rem.len() >= HEAL_THINK_OPEN.len()
                    && rem[..HEAL_THINK_OPEN.len()].eq_ignore_ascii_case(HEAL_THINK_OPEN.as_bytes())
                {
                    open_think = true;
                    cursor += HEAL_THINK_OPEN.len();
                    continue;
                }
                if rem.len() >= HEAL_THINK_CLOSE.len()
                    && rem[..HEAL_THINK_CLOSE.len()]
                        .eq_ignore_ascii_case(HEAL_THINK_CLOSE.as_bytes())
                {
                    open_think = false;
                    cursor += HEAL_THINK_CLOSE.len();
                    continue;
                }
                if rem.len() >= HEAL_DETAILS_OPEN.len()
                    && rem[..HEAL_DETAILS_OPEN.len()]
                        .eq_ignore_ascii_case(HEAL_DETAILS_OPEN.as_bytes())
                {
                    open_details = true;
                    cursor += HEAL_DETAILS_OPEN.len();
                    continue;
                }
                if rem.len() >= HEAL_DETAILS_CLOSE.len()
                    && rem[..HEAL_DETAILS_CLOSE.len()]
                        .eq_ignore_ascii_case(HEAL_DETAILS_CLOSE.as_bytes())
                {
                    open_details = false;
                    cursor += HEAL_DETAILS_CLOSE.len();
                    continue;
                }
                cursor += 1;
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

/// Zero-allocation fast-path streaming Markdown healer returning a borrowed slice whenever the active tail needs no closing delimiters.
///
/// # Arguments
///
/// - `&str` - Unfinalized active Markdown tail buffer.
///
/// # Returns
///
/// - `(Cow<'_, str>, bool, bool)` - `(healed_tail, is_open_code_fence, is_thinking_open)`.
#[must_use]
pub(crate) fn heal_streaming_markdown_fast(tail: &str) -> (Cow<'_, str>, bool, bool) {
    if tail.is_empty() {
        return (Cow::Borrowed(""), false, false);
    }
    let clean_tail: &str = strip_partial_trailing_html_tag(tail);
    let (open_fence, open_think, open_details, open_display_math): (
        Option<(u8, usize, String)>,
        bool,
        bool,
        bool,
    ) = scan_block_open_states(clean_tail);
    if let Some((marker, count, _)) = open_fence {
        let extra: usize = 1
            + count
            + if open_details {
                HEAL_DETAILS_CLOSE_LINE.len()
            } else {
                0
            }
            + if open_think {
                HEAL_THINK_CLOSE_LINE.len()
            } else {
                0
            };
        let mut healed: String = String::with_capacity(clean_tail.len() + extra);
        healed.push_str(clean_tail);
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
        return (Cow::Owned(healed), true, open_think);
    }
    if open_display_math {
        let extra: usize = HEAL_MATH_DISPLAY_CLOSE_LINE.len()
            + if open_details {
                HEAL_DETAILS_CLOSE_LINE.len()
            } else {
                0
            }
            + if open_think {
                HEAL_THINK_CLOSE_LINE.len()
            } else {
                0
            };
        let mut healed: String = String::with_capacity(clean_tail.len() + extra);
        healed.push_str(clean_tail);
        healed.push_str(HEAL_MATH_DISPLAY_CLOSE_LINE);
        if open_details {
            healed.push_str(HEAL_DETAILS_CLOSE_LINE);
        }
        if open_think {
            healed.push_str(HEAL_THINK_CLOSE_LINE);
        }
        return (Cow::Owned(healed), false, open_think);
    }
    let (table_repaired, healed_table): (Cow<'_, str>, bool) = heal_partial_gfm_table(clean_tail);
    let mut working: Cow<'_, str> = table_repaired;
    if !healed_table {
        let working_str: &str = working.as_ref();
        let split_pos: Option<usize> = working_str
            .as_bytes()
            .iter()
            .rposition(|byte: &u8| *byte == HEAL_BYTE_NEWLINE);
        let (prefix, last_line): (&str, &str) = match split_pos {
            Some(pos) => (&working_str[..=pos], &working_str[pos + 1..]),
            None => ("", working_str),
        };
        let (after_link, did_link): (Cow<'_, str>, bool) =
            heal_partial_inline_link_or_image(last_line);
        let (after_inline, did_math, did_emph): (Cow<'_, str>, bool, bool) =
            heal_inline_spans_on_line(after_link.as_ref());
        let did_any: bool = (did_link || did_math) || did_emph;
        if did_any {
            let mut combined: String = String::with_capacity(prefix.len() + after_inline.len());
            combined.push_str(prefix);
            combined.push_str(after_inline.as_ref());
            working = Cow::Owned(combined);
        }
    }
    if open_details || open_think {
        let owned: &mut String = working.to_mut();
        if open_details {
            owned.push_str(HEAL_DETAILS_CLOSE_LINE);
        }
        if open_think {
            owned.push_str(HEAL_THINK_CLOSE_LINE);
        }
    }
    (working, false, open_think)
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
    let (table_repaired, healed_table): (Cow<'_, str>, bool) = heal_partial_gfm_table(clean_tail);
    let mut healed_link_or_image: bool = false;
    let mut healed_inline_math: bool = false;
    let mut healed_inline_emph: bool = false;
    let mut working: Cow<'_, str> = table_repaired;
    if !healed_table {
        let working_str: &str = working.as_ref();
        let split_pos: Option<usize> = working_str
            .as_bytes()
            .iter()
            .rposition(|byte: &u8| *byte == HEAL_BYTE_NEWLINE);
        let (prefix, last_line): (&str, &str) = match split_pos {
            Some(pos) => (&working_str[..=pos], &working_str[pos + 1..]),
            None => ("", working_str),
        };
        let (after_link, did_link): (Cow<'_, str>, bool) =
            heal_partial_inline_link_or_image(last_line);
        let (after_inline, did_math, did_emph): (Cow<'_, str>, bool, bool) =
            heal_inline_spans_on_line(after_link.as_ref());
        healed_link_or_image = did_link;
        healed_inline_math = did_math;
        healed_inline_emph = did_emph;
        let did_link_or_math: bool = did_link || did_math;
        if did_link_or_math || did_emph {
            let mut combined: String = String::with_capacity(prefix.len() + after_inline.len());
            combined.push_str(prefix);
            combined.push_str(after_inline.as_ref());
            working = Cow::Owned(combined);
        }
    }
    let mut healed_owned: String = working.into_owned();
    if open_details {
        healed_owned.push_str(HEAL_DETAILS_CLOSE_LINE);
    }
    if open_think {
        healed_owned.push_str(HEAL_THINK_CLOSE_LINE);
    }
    HealedMarkdownTail {
        healed: healed_owned,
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
