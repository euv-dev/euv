use super::*;

/// Scans `source` into line spans `(start, content_end, next_start, has_newline)` with zero allocations for line strings.
///
/// # Arguments
///
/// - `&str` - Source Markdown slice.
///
/// # Returns
///
/// - `Vec<TailLineSpan>` - Ordered line descriptors covering `source`.
fn scan_tail_lines(source: &str) -> Vec<TailLineSpan> {
    let bytes: &[u8] = source.as_bytes();
    let mut out: Vec<TailLineSpan> = Vec::new();
    let mut start: usize = 0;
    let mut idx: usize = 0;
    while idx < bytes.len() {
        if bytes[idx] == SMD_BYTE_NEWLINE {
            let content_end: usize = if idx > start && bytes[idx - 1] == SMD_BYTE_CR {
                idx - 1
            } else {
                idx
            };
            out.push(TailLineSpan::new(start, content_end, idx + 1, true));
            start = idx + 1;
        }
        idx += 1;
    }
    if start < bytes.len() {
        let content_end: usize = if bytes[bytes.len() - 1] == SMD_BYTE_CR {
            bytes.len() - 1
        } else {
            bytes.len()
        };
        out.push(TailLineSpan::new(start, content_end, bytes.len(), false));
    }
    out
}

/// Extracts the string slice for a `TailLineSpan`.
///
/// # Arguments
///
/// - `&str` - Source Markdown slice.
/// - `TailLineSpan` - Line bounds descriptor.
///
/// # Returns
///
/// - `&str` - Borrowed line content without trailing CR/LF.
fn line_slice(source: &str, span: TailLineSpan) -> &str {
    &source[span.get_start()..span.get_content_end()]
}

/// Pushes text into `out`, coalescing with a trailing `StreamingMdInline::Text` when present.
///
/// # Arguments
///
/// - `&mut Vec<StreamingMdInline>` - Destination inline span vector.
/// - `&str` - Plain text slice to append.
fn push_inline_text(out: &mut Vec<StreamingMdInline>, segment: &str) {
    if segment.is_empty() {
        return;
    }
    if let Some(StreamingMdInline::Text(existing)) = out.last_mut() {
        existing.push_str(segment);
        return;
    }
    out.push(StreamingMdInline::Text(segment.to_string()));
}

/// Finds the matching closing backtick run of exact length `run_len` starting at `from`.
///
/// # Arguments
///
/// - `&[u8]` - UTF-8 bytes of inline source text.
/// - `usize` - Byte offset immediately after opening backticks.
/// - `usize` - Required backtick run length.
///
/// # Returns
///
/// - `Option<usize>` - Start byte offset of the matching closing backtick run.
fn find_closing_backticks(bytes: &[u8], from: usize, run_len: usize) -> Option<usize> {
    let mut idx: usize = from;
    while idx < bytes.len() {
        if bytes[idx] == SMD_BYTE_BACKTICK {
            let start: usize = idx;
            while idx < bytes.len() && bytes[idx] == SMD_BYTE_BACKTICK {
                idx += 1;
            }
            if idx - start == run_len {
                return Some(start);
            }
        } else {
            idx += 1;
        }
    }
    None
}

/// Finds the closing `$` for an inline math span starting at `from`.
///
/// # Arguments
///
/// - `&[u8]` - UTF-8 bytes of inline source text.
/// - `usize` - Byte offset immediately after opening `$`.
///
/// # Returns
///
/// - `Option<usize>` - Byte offset of the closing `$`.
fn find_closing_inline_math(bytes: &[u8], from: usize) -> Option<usize> {
    if from >= bytes.len() || bytes[from] == SMD_BYTE_SPACE || bytes[from] == SMD_BYTE_DOLLAR {
        return None;
    }
    let mut idx: usize = from;
    while idx < bytes.len() {
        if bytes[idx] == SMD_BYTE_BACKSLASH && idx + 1 < bytes.len() {
            idx += 2;
            continue;
        }
        if bytes[idx] == SMD_BYTE_DOLLAR {
            if idx > from && bytes[idx - 1] != SMD_BYTE_SPACE {
                return Some(idx);
            }
            return None;
        }
        idx += 1;
    }
    None
}

/// Finds a matching closing bracket `]` starting after `[` while balancing nested brackets.
///
/// # Arguments
///
/// - `&[u8]` - UTF-8 bytes of inline source text.
/// - `usize` - Byte offset immediately after `[`.
///
/// # Returns
///
/// - `Option<usize>` - Byte offset of the matching `]`.
fn find_matching_rbracket(bytes: &[u8], from: usize) -> Option<usize> {
    let mut depth: usize = 1;
    let mut idx: usize = from;
    while idx < bytes.len() {
        if bytes[idx] == SMD_BYTE_BACKSLASH && idx + 1 < bytes.len() {
            idx += 2;
            continue;
        }
        if bytes[idx] == SMD_BYTE_LBRACKET {
            depth += 1;
        } else if bytes[idx] == SMD_BYTE_RBRACKET {
            depth -= 1;
            if depth == 0 {
                return Some(idx);
            }
        }
        idx += 1;
    }
    None
}

/// Finds a matching closing parenthesis `)` starting after `(` while balancing nested parentheses.
///
/// # Arguments
///
/// - `&[u8]` - UTF-8 bytes of inline source text.
/// - `usize` - Byte offset immediately after `(`.
///
/// # Returns
///
/// - `Option<usize>` - Byte offset of the matching `)`.
fn find_matching_rparen(bytes: &[u8], from: usize) -> Option<usize> {
    let mut depth: usize = 1;
    let mut idx: usize = from;
    while idx < bytes.len() {
        if bytes[idx] == SMD_BYTE_BACKSLASH && idx + 1 < bytes.len() {
            idx += 2;
            continue;
        }
        if bytes[idx] == SMD_BYTE_LPAREN {
            depth += 1;
        } else if bytes[idx] == SMD_BYTE_RPAREN {
            depth -= 1;
            if depth == 0 {
                return Some(idx);
            }
        }
        idx += 1;
    }
    None
}

/// Finds the closing byte position for a repeated ASCII emphasis marker (`***`, `**`, `~~`, or `*`).
///
/// # Arguments
///
/// - `&[u8]` - UTF-8 bytes of inline source text.
/// - `usize` - Byte offset immediately after the opening marker.
/// - `u8` - Marker byte (`*` or `~`).
/// - `usize` - Repetition count (`1`, `2`, or `3`).
///
/// # Returns
///
/// - `Option<usize>` - Byte offset where the matching closing delimiter begins.
fn find_closing_emph(bytes: &[u8], from: usize, marker: u8, count: usize) -> Option<usize> {
    let mut idx: usize = from;
    while idx + count <= bytes.len() {
        if bytes[idx] == SMD_BYTE_BACKSLASH && idx + 1 < bytes.len() {
            idx += 2;
            continue;
        }
        if bytes[idx] == marker {
            let mut matched: bool = true;
            let mut step: usize = 0;
            while step < count {
                if bytes[idx + step] != marker {
                    matched = false;
                    break;
                }
                step += 1;
            }
            if matched && idx > from {
                return Some(idx);
            }
        }
        idx += 1;
    }
    None
}

/// Returns `true` when an ASCII byte can start an inline Markdown or HTML span.
///
/// # Arguments
///
/// - `u8` - ASCII byte to classify.
///
/// # Returns
///
/// - `bool` - Whether the byte starts an inline span.
#[inline]
fn is_inline_special_byte(b: u8) -> bool {
    matches!(
        b,
        SMD_BYTE_NEWLINE
            | SMD_BYTE_BACKSLASH
            | SMD_BYTE_BACKTICK
            | SMD_BYTE_DOLLAR
            | SMD_BYTE_BANG
            | SMD_BYTE_LBRACKET
            | SMD_BYTE_STAR
            | SMD_BYTE_TILDE
            | SMD_BYTE_EQ
            | SMD_BYTE_LT
    )
}

/// Attempts to parse an inline HTML tag (`<br>`, `<b>`, `<i>`, `<u>`, `<s>`, `<code>`, `<kbd>`, `<mark>`, `<sup>`, `<sub>`, `<a href>`).
///
/// # Arguments
///
/// - `&str` - Source Markdown text.
/// - `usize` - Byte offset of the candidate opening angle bracket.
///
/// # Returns
///
/// - `Option<(StreamingMdInline, usize)>` - Parsed inline node and ending byte offset, or `None`.
fn try_parse_inline_html(text: &str, start: usize) -> Option<(StreamingMdInline, usize)> {
    let rest: &str = &text[start..];
    let close_open: usize = rest.find('>')?;
    let tag_inner: &str = rest[1..close_open].trim();
    if tag_inner.is_empty() || tag_inner.starts_with('/') {
        return None;
    }
    let self_closing: bool = tag_inner.ends_with('/');
    let tag_core: &str = tag_inner.trim_end_matches('/').trim();
    let tag_name: &str = tag_core.split_whitespace().next()?;
    if tag_name.eq_ignore_ascii_case("br") {
        return Some((StreamingMdInline::HardBreak, start + close_open + 1));
    }
    if self_closing {
        return None;
    }
    let lower_tag: String = tag_name.to_ascii_lowercase();
    let is_supported: bool = matches!(
        lower_tag.as_str(),
        "b" | SMD_INLINE_TAG_STRONG
            | "i"
            | "em"
            | "u"
            | "ins"
            | "s"
            | "del"
            | SMD_INLINE_TAG_CODE
            | "kbd"
            | SMD_INLINE_TAG_MARK
            | "sup"
            | "sub"
            | "a"
    );
    if !is_supported {
        return None;
    }
    let close_needle: String = format!("</{lower_tag}>");
    let after_open_pos: usize = start + close_open + 1;
    let tail_lower: String = text[after_open_pos..].to_ascii_lowercase();
    let rel_close: usize = tail_lower.find(close_needle.as_str())?;
    let inner_text: &str = &text[after_open_pos..after_open_pos + rel_close];
    let next_pos: usize = after_open_pos + rel_close + close_needle.len();
    let span: StreamingMdInline = match lower_tag.as_str() {
        "b" | SMD_INLINE_TAG_STRONG => StreamingMdInline::Bold(inner_text.to_string()),
        "i" | "em" => StreamingMdInline::Italic(inner_text.to_string()),
        "u" | "ins" => StreamingMdInline::Underline(inner_text.to_string()),
        "s" | "del" => StreamingMdInline::Strike(inner_text.to_string()),
        SMD_INLINE_TAG_CODE => StreamingMdInline::Code(inner_text.to_string()),
        "kbd" => StreamingMdInline::Kbd(inner_text.to_string()),
        SMD_INLINE_TAG_MARK => StreamingMdInline::Highlight(inner_text.to_string()),
        "sup" => StreamingMdInline::Sup(inner_text.to_string()),
        "sub" => StreamingMdInline::Sub(inner_text.to_string()),
        "a" => {
            let lower_attrs: String = tag_core.to_ascii_lowercase();
            let url: String = if let Some(href_idx) = lower_attrs.find("href=") {
                let val_part: &str = tag_core[href_idx + 5..].trim_start();
                if let Some(stripped) = val_part.strip_prefix('"') {
                    stripped.split('"').next().unwrap_or("").to_string()
                } else if let Some(stripped) = val_part.strip_prefix('\'') {
                    stripped.split('\'').next().unwrap_or("").to_string()
                } else {
                    val_part.split_whitespace().next().unwrap_or("").to_string()
                }
            } else {
                String::new()
            };
            StreamingMdInline::Link {
                label: inner_text.to_string(),
                url,
            }
        }
        _ => return None,
    };
    Some((span, next_pos))
}

/// Parses inline Markdown spans including bold, italic, strike, highlight, inline HTML tags, code, inline math, links, images, `[1]` citations, and `[^id]` footnotes.
///
/// # Arguments
///
/// - `&str` - Inline Markdown text slice.
///
/// # Returns
///
/// - `Vec<StreamingMdInline>` - Ordered parsed inline AST nodes.
#[must_use]
pub(crate) fn parse_streaming_inlines(text: &str) -> Vec<StreamingMdInline> {
    let bytes: &[u8] = text.as_bytes();
    let mut out: Vec<StreamingMdInline> = Vec::new();
    let mut idx: usize = 0;
    while idx < bytes.len() {
        let cur: u8 = bytes[idx];
        if cur == SMD_BYTE_NEWLINE {
            out.push(StreamingMdInline::HardBreak);
            idx += 1;
            continue;
        }
        if cur == SMD_BYTE_BACKSLASH && idx + 1 < bytes.len() {
            let next_char: char = text[idx + 1..].chars().next().unwrap_or('\\');
            let mut buf: [u8; 4] = [0; 4];
            push_inline_text(&mut out, next_char.encode_utf8(&mut buf));
            idx += 1 + next_char.len_utf8();
            continue;
        }
        if cur == SMD_BYTE_BACKTICK {
            let start: usize = idx;
            while idx < bytes.len() && bytes[idx] == SMD_BYTE_BACKTICK {
                idx += 1;
            }
            let run: usize = idx - start;
            if let Some(close_pos) = find_closing_backticks(bytes, idx, run) {
                let raw_code: &str = &text[idx..close_pos];
                let clean: &str = if raw_code.len() >= 2
                    && raw_code.starts_with(' ')
                    && raw_code.ends_with(' ')
                    && raw_code.bytes().any(|b: u8| b != SMD_BYTE_SPACE)
                {
                    &raw_code[1..raw_code.len() - 1]
                } else {
                    raw_code
                };
                out.push(StreamingMdInline::Code(clean.to_string()));
                idx = close_pos + run;
                continue;
            }
            push_inline_text(&mut out, &text[start..idx]);
            continue;
        }
        if cur == SMD_BYTE_DOLLAR {
            if let Some(close_pos) = find_closing_inline_math(bytes, idx + 1) {
                let expr: &str = text[idx + 1..close_pos].trim();
                if !expr.is_empty() {
                    out.push(StreamingMdInline::InlineMath(expr.to_string()));
                    idx = close_pos + 1;
                    continue;
                }
            }
            push_inline_text(&mut out, "$");
            idx += 1;
            continue;
        }
        if cur == SMD_BYTE_BANG && idx + 1 < bytes.len() && bytes[idx + 1] == SMD_BYTE_LBRACKET {
            if let Some(close_b) = find_matching_rbracket(bytes, idx + 2)
                && close_b + 1 < bytes.len()
                && bytes[close_b + 1] == SMD_BYTE_LPAREN
                && let Some(close_p) = find_matching_rparen(bytes, close_b + 2)
            {
                let alt: String = text[idx + 2..close_b].to_string();
                let url: String = text[close_b + 2..close_p].trim().to_string();
                out.push(StreamingMdInline::Image { alt, url });
                idx = close_p + 1;
                continue;
            }
            push_inline_text(&mut out, "!");
            idx += 1;
            continue;
        }
        if cur == SMD_BYTE_LBRACKET {
            if let Some(close_b) = find_matching_rbracket(bytes, idx + 1) {
                let inner: &str = &text[idx + 1..close_b];
                if close_b + 1 < bytes.len()
                    && bytes[close_b + 1] == SMD_BYTE_LPAREN
                    && let Some(close_p) = find_matching_rparen(bytes, close_b + 2)
                {
                    let url: String = text[close_b + 2..close_p].trim().to_string();
                    out.push(StreamingMdInline::Link {
                        label: inner.to_string(),
                        url,
                    });
                    idx = close_p + 1;
                    continue;
                }
                if inner.len() >= 2
                    && inner.as_bytes()[0] == SMD_BYTE_CARET
                    && !inner[1..].contains(char::is_whitespace)
                {
                    out.push(StreamingMdInline::FootnoteRef(inner[1..].to_string()));
                    idx = close_b + 1;
                    continue;
                }
                if !inner.is_empty()
                    && inner.bytes().all(|b: u8| b.is_ascii_digit())
                    && let Ok(num) = inner.parse::<usize>()
                    && num > 0
                {
                    out.push(StreamingMdInline::Citation(num));
                    idx = close_b + 1;
                    continue;
                }
            }
            push_inline_text(&mut out, "[");
            idx += 1;
            continue;
        }
        if cur == SMD_BYTE_STAR {
            if idx + 2 < bytes.len()
                && bytes[idx + 1] == SMD_BYTE_STAR
                && bytes[idx + 2] == SMD_BYTE_STAR
                && let Some(close_pos) = find_closing_emph(bytes, idx + 3, SMD_BYTE_STAR, 3)
            {
                out.push(StreamingMdInline::BoldItalic(
                    text[idx + 3..close_pos].to_string(),
                ));
                idx = close_pos + 3;
                continue;
            }
            if idx + 1 < bytes.len()
                && bytes[idx + 1] == SMD_BYTE_STAR
                && let Some(close_pos) = find_closing_emph(bytes, idx + 2, SMD_BYTE_STAR, 2)
            {
                out.push(StreamingMdInline::Bold(
                    text[idx + 2..close_pos].to_string(),
                ));
                idx = close_pos + 2;
                continue;
            }
            if let Some(close_pos) = find_closing_emph(bytes, idx + 1, SMD_BYTE_STAR, 1) {
                let inner: &str = &text[idx + 1..close_pos];
                if !inner.starts_with(' ') && !inner.ends_with(' ') {
                    out.push(StreamingMdInline::Italic(inner.to_string()));
                    idx = close_pos + 1;
                    continue;
                }
            }
            push_inline_text(&mut out, "*");
            idx += 1;
            continue;
        }
        if cur == SMD_BYTE_TILDE
            && idx + 1 < bytes.len()
            && bytes[idx + 1] == SMD_BYTE_TILDE
            && let Some(close_pos) = find_closing_emph(bytes, idx + 2, SMD_BYTE_TILDE, 2)
        {
            out.push(StreamingMdInline::Strike(
                text[idx + 2..close_pos].to_string(),
            ));
            idx = close_pos + 2;
            continue;
        }
        if cur == SMD_BYTE_EQ
            && idx + 1 < bytes.len()
            && bytes[idx + 1] == SMD_BYTE_EQ
            && let Some(close_pos) = find_closing_emph(bytes, idx + 2, SMD_BYTE_EQ, 2)
        {
            out.push(StreamingMdInline::Highlight(
                text[idx + 2..close_pos].to_string(),
            ));
            idx = close_pos + 2;
            continue;
        }
        if cur == SMD_BYTE_LT
            && let Some((html_inline, next_pos)) = try_parse_inline_html(text, idx)
        {
            out.push(html_inline);
            idx = next_pos;
            continue;
        }
        if is_inline_special_byte(cur) {
            push_inline_text(&mut out, &text[idx..idx + 1]);
            idx += 1;
            continue;
        }
        let plain_start: usize = idx;
        idx += 1;
        while idx < bytes.len() && !is_inline_special_byte(bytes[idx]) {
            idx += 1;
        }
        push_inline_text(&mut out, &text[plain_start..idx]);
    }
    out
}

/// Checks whether a line is an ATX heading (`#`..`######` followed by space or end-of-line) and returns `(level, text)`.
///
/// # Arguments
///
/// - `&str` - Single source line.
///
/// # Returns
///
/// - `Option<(u8, String)>` - Heading level `1..=6` and trimmed heading text.
fn parse_atx_heading_line(line: &str) -> Option<(u8, String)> {
    let trimmed: &str = line.trim_start();
    let bytes: &[u8] = trimmed.as_bytes();
    let mut hashes: usize = 0;
    while hashes < bytes.len() && hashes < 6 && bytes[hashes] == SMD_BYTE_HASH {
        hashes += 1;
    }
    if hashes == 0 {
        return None;
    }
    if hashes < bytes.len() && bytes[hashes] != SMD_BYTE_SPACE {
        return None;
    }
    let rest: &str = trimmed[hashes..].trim();
    let clean: &str = rest.trim_end_matches('#').trim_end();
    Some((hashes as u8, clean.to_string()))
}

/// Checks whether a line is a Markdown horizontal rule (`---`, `***`, or `___`).
///
/// # Arguments
///
/// - `&str` - Single source line.
///
/// # Returns
///
/// - `bool` - `true` when the line forms a thematic break.
fn is_horizontal_rule_line(line: &str) -> bool {
    let trimmed: &str = line.trim();
    if trimmed.len() < 3 {
        return false;
    }
    let mut marker: Option<u8> = None;
    let mut count: usize = 0;
    for byte in trimmed.bytes() {
        if byte == SMD_BYTE_SPACE {
            continue;
        }
        if byte != SMD_BYTE_DASH && byte != SMD_BYTE_STAR && byte != SMD_BYTE_UNDERSCORE {
            return false;
        }
        match marker {
            None => {
                marker = Some(byte);
                count = 1;
            }
            Some(existing) if existing == byte => {
                count += 1;
            }
            Some(_) => return false,
        }
    }
    count >= 3
}

/// Checks whether a line defines a footnote (`[^id]: content`) and returns `(id, content)`.
///
/// # Arguments
///
/// - `&str` - Single source line.
///
/// # Returns
///
/// - `Option<(String, String)>` - Footnote identifier and initial content line.
fn parse_footnote_def_start(line: &str) -> Option<(String, String)> {
    let trimmed: &str = line.trim_start();
    if !trimmed.starts_with(SMD_FOOTNOTE_PREFIX) {
        return None;
    }
    let rest: &str = &trimmed[SMD_FOOTNOTE_PREFIX.len()..];
    let sep_pos: usize = rest.find(SMD_FOOTNOTE_SEP)?;
    let id: &str = rest[..sep_pos].trim();
    if id.is_empty() || id.contains(char::is_whitespace) {
        return None;
    }
    let content: String = rest[sep_pos + SMD_FOOTNOTE_SEP.len()..].trim().to_string();
    Some((id.to_string(), content))
}

/// Splits a GFM pipe table line into trimmed cell strings.
///
/// # Arguments
///
/// - `&str` - Single GFM table line.
///
/// # Returns
///
/// - `Vec<String>` - Trimmed cell values.
fn split_table_cells(line: &str) -> Vec<String> {
    let trimmed: &str = line.trim();
    let stripped: &str = trimmed.strip_prefix('|').unwrap_or(trimmed);
    let inner: &str = stripped.strip_suffix('|').unwrap_or(stripped);
    let mut cells: Vec<String> = Vec::new();
    let mut cur: String = String::new();
    let chars: Vec<char> = inner.chars().collect();
    let mut idx: usize = 0;
    while idx < chars.len() {
        if chars[idx] == '\\' && idx + 1 < chars.len() && chars[idx + 1] == '|' {
            cur.push('|');
            idx += 2;
            continue;
        }
        if chars[idx] == '|' {
            cells.push(cur.trim().to_string());
            cur.clear();
            idx += 1;
            continue;
        }
        cur.push(chars[idx]);
        idx += 1;
    }
    cells.push(cur.trim().to_string());
    cells
}

/// Parses a GFM table alignment separator line if valid and returns per-column alignments.
///
/// # Arguments
///
/// - `&str` - Candidate separator line.
///
/// # Returns
///
/// - `Option<Vec<EuvMarkdownAlign>>` - Parsed alignments when every cell is a valid `---` rule.
fn parse_table_separator(line: &str) -> Option<Vec<EuvMarkdownAlign>> {
    let trimmed: &str = line.trim();
    if !trimmed.as_bytes().contains(&SMD_BYTE_PIPE) && !trimmed.as_bytes().contains(&SMD_BYTE_DASH)
    {
        return None;
    }
    let cells: Vec<String> = split_table_cells(trimmed);
    if cells.is_empty() {
        return None;
    }
    let mut aligns: Vec<EuvMarkdownAlign> = Vec::with_capacity(cells.len());
    for cell in cells.iter() {
        let token: &str = cell.trim();
        if token.is_empty() {
            return None;
        }
        let left_colon: bool = token.starts_with(':');
        let right_colon: bool = token.ends_with(':');
        let core: &str = token.trim_matches(':');
        if core.is_empty() || !core.bytes().all(|b: u8| b == SMD_BYTE_DASH) {
            return None;
        }
        let align: EuvMarkdownAlign = match (left_colon, right_colon) {
            (true, true) => EuvMarkdownAlign::Center,
            (false, true) => EuvMarkdownAlign::Right,
            _ => EuvMarkdownAlign::Left,
        };
        aligns.push(align);
    }
    Some(aligns)
}

/// Parses one list marker at the start of a line, returning `(ordered, ordinal, depth, checked_opt, body_text)`.
///
/// # Arguments
///
/// - `&str` - Candidate list item line.
///
/// # Returns
///
/// - `Option<(bool, usize, usize, Option<bool>, String)>` - Parsed list item metadata and body.
fn parse_list_item_line(line: &str) -> Option<(bool, usize, usize, Option<bool>, String)> {
    let mut spaces: usize = 0;
    for byte in line.bytes() {
        if byte == SMD_BYTE_SPACE {
            spaces += 1;
        } else if byte == b'\t' {
            spaces += 2;
        } else {
            break;
        }
    }
    let depth: usize = spaces / 2;
    let trimmed: &str = line.trim_start();
    let bytes: &[u8] = trimmed.as_bytes();
    if bytes.len() >= 2
        && (bytes[0] == SMD_BYTE_DASH || bytes[0] == SMD_BYTE_STAR || bytes[0] == SMD_BYTE_PLUS)
        && bytes[1] == SMD_BYTE_SPACE
    {
        let body: &str = &trimmed[2..];
        let (checked, rest): (Option<bool>, &str) = parse_task_checkbox(body);
        return Some((false, 1, depth, checked, rest.to_string()));
    }
    let mut digits_end: usize = 0;
    while digits_end < bytes.len() && bytes[digits_end].is_ascii_digit() {
        digits_end += 1;
    }
    if digits_end > 0
        && digits_end + 1 < bytes.len()
        && (bytes[digits_end] == SMD_BYTE_DOT || bytes[digits_end] == SMD_BYTE_RPAREN)
        && bytes[digits_end + 1] == SMD_BYTE_SPACE
    {
        let start_num: usize = trimmed[..digits_end].parse::<usize>().unwrap_or(1);
        let body: &str = &trimmed[digits_end + 2..];
        let (checked, rest): (Option<bool>, &str) = parse_task_checkbox(body);
        return Some((true, start_num, depth, checked, rest.to_string()));
    }
    None
}

/// Extracts an optional GFM task list checkbox (`[ ] `, `[x] `, `[X] `) from the front of a list item body.
///
/// # Arguments
///
/// - `&str` - List item body after marker.
///
/// # Returns
///
/// - `(Option<bool>, &str)` - Optional checkbox state and remaining item text.
fn parse_task_checkbox(body: &str) -> (Option<bool>, &str) {
    if let Some(rest) = body.strip_prefix(SMD_TASK_CHECKED_LOWER) {
        (Some(true), rest)
    } else if let Some(rest) = body.strip_prefix(SMD_TASK_CHECKED_UPPER) {
        (Some(true), rest)
    } else if let Some(rest) = body.strip_prefix(SMD_TASK_UNCHECKED) {
        (Some(false), rest)
    } else if body == SMD_TASK_CHECKED_BARE_LOWER || body == SMD_TASK_CHECKED_BARE_UPPER {
        (Some(true), "")
    } else if body == SMD_TASK_UNCHECKED_BARE {
        (Some(false), "")
    } else {
        (None, body)
    }
}

/// Maps a GitHub Alert marker line (`[!NOTE]`..`[!CAUTION]`) to its `EuvMarkdownAlertKind`.
///
/// # Arguments
///
/// - `&str` - Trimmed first line inside a blockquote.
///
/// # Returns
///
/// - `Option<(EuvMarkdownAlertKind, Option<String>)>` - Alert variant and optional inline custom title.
fn parse_github_alert_header(line: &str) -> Option<(EuvMarkdownAlertKind, Option<String>)> {
    let trimmed: &str = line.trim();
    let lower: String = trimmed.to_ascii_lowercase();
    let pairs: [(&str, EuvMarkdownAlertKind); 5] = [
        (SMD_ALERT_NOTE, EuvMarkdownAlertKind::Note),
        (SMD_ALERT_TIP, EuvMarkdownAlertKind::Tip),
        (SMD_ALERT_IMPORTANT, EuvMarkdownAlertKind::Important),
        (SMD_ALERT_WARNING, EuvMarkdownAlertKind::Warning),
        (SMD_ALERT_CAUTION, EuvMarkdownAlertKind::Caution),
    ];
    for (marker, kind) in pairs.into_iter() {
        if lower.starts_with(marker) {
            let extra: &str = trimmed[marker.len()..].trim();
            let title: Option<String> = if extra.is_empty() {
                None
            } else {
                Some(extra.to_string())
            };
            return Some((kind, title));
        }
    }
    None
}

/// Checks whether a line starts a new non-paragraph block construct that terminates a preceding paragraph.
///
/// # Arguments
///
/// - `&str` - Candidate source line.
/// - `Option<&str>` - Optional next line for table lookahead.
///
/// # Returns
///
/// - `bool` - `true` when this line opens a distinct block construct.
fn starts_new_block_construct(line: &str, next_line: Option<&str>) -> bool {
    let trimmed: &str = line.trim();
    if trimmed.is_empty() {
        return true;
    }
    if trimmed.as_bytes().first().copied() == Some(SMD_BYTE_LT) {
        let lower: String = trimmed.to_ascii_lowercase();
        if lower.starts_with(SMD_THINK_OPEN) || lower.starts_with(SMD_DETAILS_OPEN) {
            return true;
        }
    }
    if detect_fence_open(line).is_some()
        || trimmed.starts_with(SMD_MATH_DISPLAY_DELIM)
        || parse_atx_heading_line(line).is_some()
        || is_horizontal_rule_line(line)
        || trimmed.as_bytes().first().copied() == Some(SMD_BYTE_GT)
        || parse_footnote_def_start(line).is_some()
        || parse_list_item_line(line).is_some()
    {
        return true;
    }
    if trimmed.as_bytes().contains(&SMD_BYTE_PIPE)
        && let Some(next_str) = next_line
        && parse_table_separator(next_str).is_some()
    {
        return true;
    }
    false
}

/// Attempts to parse exactly ONE finalized block from the start of `tail`.
///
/// Returns `None` when `is_eof == false` and the leading block in `tail` does not yet have a deterministic terminating boundary.
///
/// # Arguments
///
/// - `&str` - Active tail slice.
/// - `bool` - `true` when parsing at EOF (`finish()` or healed preview).
/// - `bool` - `true` when the healer closed an unclosed code fence (keeps streaming diagrams as live code preview).
/// - `u64` - Recorded thinking duration in milliseconds.
///
/// # Returns
///
/// - `Option<(StreamingMdBlockKind, usize, Option<StreamingFootnote>)>` - Parsed block, consumed byte length in `tail`, and optional extracted footnote.
pub(crate) fn try_parse_one_block(
    tail: &str,
    is_eof: bool,
    is_streaming_open_fence: bool,
    thinking_elapsed_ms: u64,
) -> Option<(StreamingMdBlockKind, usize, Option<StreamingFootnote>)> {
    let spans: Vec<TailLineSpan> = scan_tail_lines(tail);
    let mut first_idx: usize = 0;
    while first_idx < spans.len() && line_slice(tail, spans[first_idx]).trim().is_empty() {
        first_idx += 1;
    }
    if first_idx >= spans.len() {
        return None;
    }
    let line0: &str = line_slice(tail, spans[first_idx]);
    let trimmed0: &str = line0.trim();
    if trimmed0.as_bytes().first().copied() == Some(SMD_BYTE_LT) {
        let lower0: String = trimmed0.to_ascii_lowercase();
        if lower0.starts_with(SMD_THINK_OPEN) {
            let block_start: usize = spans[first_idx].get_start();
            let rem_lower: String = tail[block_start..].to_ascii_lowercase();
            if let Some(open_rel) = rem_lower.find(SMD_THINK_OPEN) {
                let content_start_rel: usize = open_rel + SMD_THINK_OPEN.len();
                if let Some(close_rel_after) = rem_lower[content_start_rel..].find(SMD_THINK_CLOSE)
                {
                    let close_rel: usize = content_start_rel + close_rel_after;
                    let close_end_abs: usize = block_start + close_rel + SMD_THINK_CLOSE.len();
                    let mut consumed: usize = close_end_abs;
                    let mut found_nl: bool = false;
                    let bytes: &[u8] = tail.as_bytes();
                    while consumed < bytes.len()
                        && (bytes[consumed] == SMD_BYTE_SPACE || bytes[consumed] == SMD_BYTE_CR)
                    {
                        consumed += 1;
                    }
                    if consumed < bytes.len() && bytes[consumed] == SMD_BYTE_NEWLINE {
                        consumed += 1;
                        found_nl = true;
                    } else if consumed < bytes.len() {
                        consumed = close_end_abs;
                        found_nl = true;
                    }
                    if !is_eof && !found_nl {
                        return None;
                    }
                    let content: String = tail
                        [block_start + content_start_rel..block_start + close_rel]
                        .trim()
                        .to_string();
                    return Some((
                        StreamingMdBlockKind::Thinking {
                            content,
                            is_open: false,
                            elapsed_ms: thinking_elapsed_ms,
                        },
                        consumed,
                        None,
                    ));
                }
                if !is_eof {
                    return None;
                }
                let content: String = tail[block_start + content_start_rel..].trim().to_string();
                return Some((
                    StreamingMdBlockKind::Thinking {
                        content,
                        is_open: false,
                        elapsed_ms: thinking_elapsed_ms,
                    },
                    tail.len(),
                    None,
                ));
            }
        }
        if lower0.starts_with(SMD_DETAILS_OPEN) {
            let block_start: usize = spans[first_idx].get_start();
            let rem_slice: &str = &tail[block_start..];
            let rem_lower: String = rem_slice.to_ascii_lowercase();
            if let Some(open_end_rel) = rem_slice.find('>') {
                let open_tag_lower: &str = &rem_lower[..open_end_rel];
                let initially_open: bool = open_tag_lower
                    .split_whitespace()
                    .skip(1)
                    .any(|attr: &str| attr == "open" || attr.starts_with("open="));
                let inner_start_rel: usize = open_end_rel + 1;
                let (inner_raw, consumed): (&str, usize) = if let Some(close_rel_after) =
                    rem_lower[inner_start_rel..].find(SMD_DETAILS_CLOSE)
                {
                    let close_rel: usize = inner_start_rel + close_rel_after;
                    let close_end_abs: usize = block_start + close_rel + SMD_DETAILS_CLOSE.len();
                    let mut end_pos: usize = close_end_abs;
                    let mut found_nl: bool = false;
                    let bytes: &[u8] = tail.as_bytes();
                    while end_pos < bytes.len()
                        && (bytes[end_pos] == SMD_BYTE_SPACE || bytes[end_pos] == SMD_BYTE_CR)
                    {
                        end_pos += 1;
                    }
                    if end_pos < bytes.len() && bytes[end_pos] == SMD_BYTE_NEWLINE {
                        end_pos += 1;
                        found_nl = true;
                    } else if end_pos < bytes.len() {
                        end_pos = close_end_abs;
                        found_nl = true;
                    }
                    if !is_eof && !found_nl {
                        return None;
                    }
                    (&rem_slice[inner_start_rel..close_rel], end_pos)
                } else {
                    if !is_eof {
                        return None;
                    }
                    (&rem_slice[inner_start_rel..], tail.len())
                };
                let inner_lower: String = inner_raw.to_ascii_lowercase();
                let (summary, body): (String, String) = if let Some(sum_open) =
                    inner_lower.find(SMD_SUMMARY_OPEN)
                    && let Some(sum_gt_rel) = inner_raw[sum_open..].find('>')
                    && let Some(sum_close_rel) =
                        inner_lower[sum_open + sum_gt_rel + 1..].find(SMD_SUMMARY_CLOSE)
                {
                    let sum_start: usize = sum_open + sum_gt_rel + 1;
                    let sum_end: usize = sum_start + sum_close_rel;
                    let sum_text: String = inner_raw[sum_start..sum_end].trim().to_string();
                    let after_sum: usize = sum_end + SMD_SUMMARY_CLOSE.len();
                    let mut body_text: String = String::new();
                    let before_sum: &str = inner_raw[..sum_open].trim();
                    if !before_sum.is_empty() {
                        body_text.push_str(before_sum);
                        body_text.push('\n');
                    }
                    body_text.push_str(inner_raw[after_sum..].trim());
                    (sum_text, body_text.trim().to_string())
                } else {
                    ("Details".to_string(), inner_raw.trim().to_string())
                };
                return Some((
                    StreamingMdBlockKind::Details {
                        summary,
                        body,
                        is_open: initially_open,
                    },
                    consumed,
                    None,
                ));
            }
        }
    }
    if let Some((marker, min_len, lang_lower)) = detect_fence_open(line0) {
        let mut close_idx: Option<usize> = None;
        let mut scan_idx: usize = first_idx + 1;
        while scan_idx < spans.len() {
            let candidate: &str = line_slice(tail, spans[scan_idx]);
            if is_fence_close(candidate, marker, min_len) {
                close_idx = Some(scan_idx);
                break;
            }
            scan_idx += 1;
        }
        let end_line_idx: usize = match close_idx {
            Some(ci) => {
                if !is_eof && !spans[ci].get_has_newline() {
                    return None;
                }
                ci
            }
            None => {
                if !is_eof {
                    return None;
                }
                spans.len()
            }
        };
        let info_str: &str = line0.trim_start().trim_start_matches(marker as char).trim();
        let (parsed_lang, title, highlight_lines): (String, Option<String>, Vec<usize>) =
            parse_code_fence_info(info_str);
        let code_lines: Vec<&str> = spans[first_idx + 1..end_line_idx]
            .iter()
            .map(|sp: &TailLineSpan| line_slice(tail, *sp))
            .collect();
        let code_body: String = code_lines.join("\n");
        let consumed: usize = if end_line_idx < spans.len() {
            spans[end_line_idx].get_next_start()
        } else {
            tail.len()
        };
        let kind: StreamingMdBlockKind =
            if is_streaming_open_fence && is_diagram_fence_lang(lang_lower.as_str()) {
                StreamingMdBlockKind::CodeFence {
                    language: lang_lower,
                    title,
                    highlight_lines,
                    code: code_body,
                    is_streaming_open: true,
                }
            } else if lang_lower == SMD_LANG_MERMAID {
                StreamingMdBlockKind::Mermaid { source: code_body }
            } else if lang_lower == SMD_LANG_ECHART || lang_lower == SMD_LANG_ECHARTS {
                StreamingMdBlockKind::EChart { source: code_body }
            } else if lang_lower == SMD_LANG_HTML {
                StreamingMdBlockKind::Html { source: code_body }
            } else if lang_lower == SMD_LANG_MATH || lang_lower == SMD_LANG_LATEX {
                StreamingMdBlockKind::DisplayMath {
                    expression: code_body,
                }
            } else {
                StreamingMdBlockKind::CodeFence {
                    language: parsed_lang,
                    title,
                    highlight_lines,
                    code: code_body,
                    is_streaming_open: is_streaming_open_fence,
                }
            };
        return Some((kind, consumed, None));
    }
    if trimmed0.starts_with(SMD_MATH_DISPLAY_DELIM) {
        if trimmed0.len() >= 4 && trimmed0.ends_with(SMD_MATH_DISPLAY_DELIM) {
            if !is_eof && !spans[first_idx].get_has_newline() {
                return None;
            }
            let inner: &str = trimmed0[2..trimmed0.len() - 2].trim();
            return Some((
                StreamingMdBlockKind::DisplayMath {
                    expression: inner.to_string(),
                },
                spans[first_idx].get_next_start(),
                None,
            ));
        }
        let mut close_idx: Option<usize> = None;
        let mut scan_idx: usize = first_idx + 1;
        while scan_idx < spans.len() {
            if line_slice(tail, spans[scan_idx])
                .trim()
                .ends_with(SMD_MATH_DISPLAY_DELIM)
            {
                close_idx = Some(scan_idx);
                break;
            }
            scan_idx += 1;
        }
        let end_line_idx: usize = match close_idx {
            Some(ci) => {
                if !is_eof && !spans[ci].get_has_newline() {
                    return None;
                }
                ci
            }
            None => {
                if !is_eof {
                    return None;
                }
                spans.len()
            }
        };
        let mut expr_lines: Vec<String> = Vec::new();
        let after_open: &str = trimmed0[2..].trim();
        if !after_open.is_empty() {
            expr_lines.push(after_open.to_string());
        }
        let mut li: usize = first_idx + 1;
        while li < end_line_idx {
            expr_lines.push(line_slice(tail, spans[li]).to_string());
            li += 1;
        }
        if end_line_idx < spans.len() {
            let last_trim: &str = line_slice(tail, spans[end_line_idx]).trim();
            let before_close: &str = last_trim
                .strip_suffix(SMD_MATH_DISPLAY_DELIM)
                .unwrap_or("")
                .trim();
            if !before_close.is_empty() {
                expr_lines.push(before_close.to_string());
            }
        }
        let consumed: usize = if end_line_idx < spans.len() {
            spans[end_line_idx].get_next_start()
        } else {
            tail.len()
        };
        return Some((
            StreamingMdBlockKind::DisplayMath {
                expression: expr_lines.join("\n").trim().to_string(),
            },
            consumed,
            None,
        ));
    }
    if let Some((level, heading_text)) = parse_atx_heading_line(line0) {
        if !is_eof && !spans[first_idx].get_has_newline() {
            return None;
        }
        let inlines: Vec<StreamingMdInline> = parse_streaming_inlines(heading_text.as_str());
        return Some((
            StreamingMdBlockKind::Heading {
                level,
                text: heading_text,
                inlines,
            },
            spans[first_idx].get_next_start(),
            None,
        ));
    }
    if is_horizontal_rule_line(line0) {
        if !is_eof && !spans[first_idx].get_has_newline() {
            return None;
        }
        return Some((
            StreamingMdBlockKind::HorizontalRule,
            spans[first_idx].get_next_start(),
            None,
        ));
    }
    if let Some((foot_id, first_content)) = parse_footnote_def_start(line0) {
        let mut content_parts: Vec<String> = Vec::new();
        if !first_content.is_empty() {
            content_parts.push(first_content);
        }
        let mut scan_idx: usize = first_idx + 1;
        let mut terminated: bool = is_eof;
        while scan_idx < spans.len() {
            let cur_line: &str = line_slice(tail, spans[scan_idx]);
            if cur_line.starts_with("  ") || cur_line.starts_with('\t') {
                content_parts.push(cur_line.trim().to_string());
                scan_idx += 1;
                continue;
            }
            if spans[scan_idx].get_has_newline() || is_eof {
                terminated = true;
            }
            break;
        }
        if !terminated {
            return None;
        }
        let consumed: usize = spans[scan_idx - 1].get_next_start();
        let joined: String = content_parts.join(" ");
        let foot: StreamingFootnote = StreamingFootnote::new(foot_id.clone(), joined.clone());
        return Some((
            StreamingMdBlockKind::FootnoteDef {
                id: foot_id,
                content: joined,
            },
            consumed,
            Some(foot),
        ));
    }
    if trimmed0.as_bytes().first().copied() == Some(SMD_BYTE_GT) {
        let mut quote_lines: Vec<String> = Vec::new();
        let mut scan_idx: usize = first_idx;
        let mut terminated: bool = is_eof;
        while scan_idx < spans.len() {
            let cur_trim: &str = line_slice(tail, spans[scan_idx]).trim_start();
            if let Some(after_gt) = cur_trim.strip_prefix('>') {
                let cleaned: &str = after_gt.strip_prefix(' ').unwrap_or(after_gt);
                quote_lines.push(cleaned.to_string());
                scan_idx += 1;
                continue;
            }
            if spans[scan_idx].get_has_newline() || is_eof {
                terminated = true;
            }
            break;
        }
        if !terminated {
            return None;
        }
        let consumed: usize = spans[scan_idx - 1].get_next_start();
        if let Some(first_q) = quote_lines.first()
            && let Some((alert_kind, title)) = parse_github_alert_header(first_q.as_str())
        {
            let body_lines: Vec<String> = quote_lines.into_iter().skip(1).collect();
            return Some((
                StreamingMdBlockKind::Alert {
                    kind: alert_kind,
                    title,
                    lines: body_lines,
                },
                consumed,
                None,
            ));
        }
        return Some((
            StreamingMdBlockKind::Blockquote { lines: quote_lines },
            consumed,
            None,
        ));
    }
    if trimmed0.as_bytes().contains(&SMD_BYTE_PIPE)
        && first_idx + 1 < spans.len()
        && let Some(alignments) = parse_table_separator(line_slice(tail, spans[first_idx + 1]))
    {
        if !is_eof && !spans[first_idx + 1].get_has_newline() {
            return None;
        }
        let headers: Vec<String> = split_table_cells(line0);
        let col_count: usize = headers.len().max(alignments.len());
        let mut norm_aligns: Vec<EuvMarkdownAlign> = alignments;
        while norm_aligns.len() < col_count {
            norm_aligns.push(EuvMarkdownAlign::Left);
        }
        let mut norm_headers: Vec<String> = headers;
        while norm_headers.len() < col_count {
            norm_headers.push(String::new());
        }
        let mut rows: Vec<Vec<String>> = Vec::new();
        let mut scan_idx: usize = first_idx + 2;
        let mut terminated: bool = is_eof;
        while scan_idx < spans.len() {
            let cur_line: &str = line_slice(tail, spans[scan_idx]);
            let cur_trim: &str = cur_line.trim();
            if cur_trim.is_empty() || !cur_trim.as_bytes().contains(&SMD_BYTE_PIPE) {
                if spans[scan_idx].get_has_newline() || is_eof {
                    terminated = true;
                }
                break;
            }
            let mut row_cells: Vec<String> = split_table_cells(cur_line);
            while row_cells.len() < col_count {
                row_cells.push(String::new());
            }
            row_cells.truncate(col_count);
            rows.push(row_cells);
            scan_idx += 1;
        }
        if !terminated {
            return None;
        }
        let consumed: usize = spans[scan_idx - 1].get_next_start();
        return Some((
            StreamingMdBlockKind::Table {
                headers: norm_headers,
                alignments: norm_aligns,
                rows,
            },
            consumed,
            None,
        ));
    }
    if let Some((first_ordered, first_start, _, _, _)) = parse_list_item_line(line0) {
        let mut items: Vec<StreamingMdListItem> = Vec::new();
        let mut scan_idx: usize = first_idx;
        let mut terminated: bool = is_eof;
        while scan_idx < spans.len() {
            let cur_line: &str = line_slice(tail, spans[scan_idx]);
            if let Some((item_ordered, _, depth, checked, body)) = parse_list_item_line(cur_line) {
                if depth == 0 && item_ordered != first_ordered {
                    if spans[scan_idx].get_has_newline() || is_eof {
                        terminated = true;
                    }
                    break;
                }
                let inlines: Vec<StreamingMdInline> = parse_streaming_inlines(body.as_str());
                items.push(StreamingMdListItem::new(body, inlines, depth, checked));
                scan_idx += 1;
                continue;
            }
            if spans[scan_idx].get_has_newline() || is_eof {
                terminated = true;
            }
            break;
        }
        if !terminated {
            return None;
        }
        let consumed: usize = spans[scan_idx - 1].get_next_start();
        return Some((
            StreamingMdBlockKind::List {
                ordered: first_ordered,
                start: first_start,
                items,
            },
            consumed,
            None,
        ));
    }
    if !is_eof && trimmed0.as_bytes().contains(&SMD_BYTE_PIPE) && first_idx + 1 >= spans.len() {
        return None;
    }
    let mut para_lines: Vec<&str> = Vec::new();
    let mut scan_idx: usize = first_idx;
    let mut terminated: bool = is_eof;
    while scan_idx < spans.len() {
        let cur_line: &str = line_slice(tail, spans[scan_idx]);
        let next_opt: Option<&str> = spans
            .get(scan_idx + 1)
            .map(|sp: &TailLineSpan| line_slice(tail, *sp));
        if scan_idx > first_idx && starts_new_block_construct(cur_line, next_opt) {
            if cur_line.trim().is_empty() {
                if spans[scan_idx].get_has_newline() || is_eof {
                    terminated = true;
                }
            } else if spans[scan_idx].get_has_newline() || is_eof {
                terminated = true;
            }
            break;
        }
        para_lines.push(cur_line);
        scan_idx += 1;
    }
    if !terminated || para_lines.is_empty() {
        return None;
    }
    let mut joined: String = String::new();
    for (p_idx, p_line) in para_lines.iter().enumerate() {
        if p_idx > 0 {
            let prev: &str = para_lines[p_idx - 1];
            if prev.ends_with(SMD_HARD_BREAK_SPACES) || prev.ends_with('\\') {
                joined.push('\n');
            } else {
                joined.push(' ');
            }
        }
        let cleaned: &str = p_line.strip_suffix('\\').unwrap_or(p_line).trim();
        joined.push_str(cleaned);
    }
    let consumed: usize = spans[scan_idx - 1].get_next_start();
    let inlines: Vec<StreamingMdInline> = parse_streaming_inlines(joined.as_str());
    Some((StreamingMdBlockKind::Paragraph(inlines), consumed, None))
}
