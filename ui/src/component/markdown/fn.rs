use super::*;

/// Returns the first non-ASCII-whitespace byte at or after `from`, if any.
///
/// # Arguments
///
/// - `&[u8]` - Source line UTF-8 bytes.
/// - `usize` - Starting byte offset.
///
/// # Returns
///
/// - `Option<u8>` - First non-whitespace byte after `from`.
#[inline(always)]
fn next_non_ws_byte(bytes: &[u8], from: usize) -> Option<u8> {
    let mut idx: usize = from;
    while idx < bytes.len() {
        let blue_val: u8 = bytes[idx];
        if !blue_val.is_ascii_whitespace() {
            return Some(blue_val);
        }
        idx += 1;
    }
    None
}

/// Returns the last non-ASCII-whitespace byte strictly before `before`, if any.
///
/// # Arguments
///
/// - `&[u8]` - Source line UTF-8 bytes.
/// - `usize` - Exclusive upper byte offset.
///
/// # Returns
///
/// - `Option<u8>` - Closest preceding non-whitespace byte.
#[inline(always)]
fn prev_non_ws_byte(bytes: &[u8], before: usize) -> Option<u8> {
    let mut idx: usize = before;
    while idx > 0 {
        idx -= 1;
        let blue_val: u8 = bytes[idx];
        if !blue_val.is_ascii_whitespace() {
            return Some(blue_val);
        }
    }
    None
}

/// Returns whether `word` is an ALL-CAPS constant identifier (`MAX_LEN`, `EVA_LIGHT_BG`).
///
/// # Arguments
///
/// - `&str` - Candidate identifier slice.
///
/// # Returns
///
/// - `bool` - `true` when `word` has length >= 2, contains an ASCII uppercase letter, and contains no lowercase letters.
#[inline(always)]
fn is_all_caps_constant(word: &str) -> bool {
    if word.len() < 2 {
        return false;
    }
    let mut has_upper: bool = false;
    for &b in word.as_bytes() {
        if b.is_ascii_lowercase() {
            return false;
        }
        if b.is_ascii_uppercase() {
            has_upper = true;
        }
    }
    has_upper
}

/// Returns whether the bytes immediately after `end` (skipping spaces) start with `::`.
///
/// # Arguments
///
/// - `&[u8]` - Full line UTF-8 bytes.
/// - `usize` - Exclusive identifier end offset.
///
/// # Returns
///
/// - `bool` - `true` when followed by `::`.
#[inline(always)]
fn followed_by_double_colon(bytes: &[u8], end: usize) -> bool {
    let mut idx: usize = end;
    while idx < bytes.len() && bytes[idx].is_ascii_whitespace() {
        idx += 1;
    }
    idx + 1 < bytes.len() && bytes[idx] == CODE_BYTE_COLON && bytes[idx + 1] == CODE_BYTE_COLON
}

/// Classifies a non-empty identifier slice into its exact Eva Bold `CodeTokenKind` in O(1) via jump-table matching.
///
/// # Arguments
///
/// - `&str` - Identifier token slice.
/// - `&[u8]` - Full line UTF-8 bytes for lazy neighbor punctuation lookup.
/// - `usize` - Identifier start byte offset in `bytes`.
/// - `usize` - Identifier exclusive end byte offset in `bytes`.
/// - `CodeLang` - Pre-resolved language hint.
/// - `bool` - Whether scanning inside a function parameter list `fn name(...)`.
///
/// # Returns
///
/// - `CodeTokenKind` - Exact syntax token classification.
#[inline(always)]
fn classify_code_ident(
    word: &str,
    bytes: &[u8],
    start: usize,
    end: usize,
    lang: CodeLang,
    in_param_list: bool,
) -> CodeTokenKind {
    let first_byte: u8 = bytes[start];
    if first_byte.is_ascii_uppercase() {
        return match word {
            KW_CTRL_SELF_UPPER => CodeTokenKind::Control,
            KW_CONST_NONE | KW_CONST_SOME | KW_CONST_OK => CodeTokenKind::Constant,
            KW_CONST_ERR | KW_CONST_NAN | KW_CONST_INFINITY => CodeTokenKind::Constant,
            KW_CONST_TRUE_PY | KW_CONST_FALSE_PY => CodeTokenKind::Constant,
            KW_RES_RESULT | KW_RES_OPTION => CodeTokenKind::Property,
            _ if is_all_caps_constant(word) => CodeTokenKind::Number,
            _ => CodeTokenKind::Type,
        };
    }
    let word_len: usize = word.len();
    if (2..=9).contains(&word_len) && first_byte != CODE_BYTE_UNDERSCORE {
        let matched: Option<CodeTokenKind> = match word {
            KW_CTRL_SELF | KW_SELF_THIS | KW_CTRL_SUPER => Some(CodeTokenKind::SelfKeyword),
            KW_FN | KW_LET | KW_MUT | KW_PUB | KW_MOD => Some(CodeTokenKind::Keyword),
            KW_STRUCT | KW_ENUM | KW_TRAIT | KW_IMPL => Some(CodeTokenKind::Keyword),
            KW_CONST | KW_STATIC | KW_TYPE | KW_REF => Some(CodeTokenKind::Keyword),
            KW_ASYNC | KW_FUNCTION | KW_CLASS => Some(CodeTokenKind::Keyword),
            KW_INTERFACE | KW_VAR | KW_DEF | KW_LAMBDA => Some(CodeTokenKind::Keyword),
            KW_LOCAL | KW_TABLE | KW_CREATE => Some(CodeTokenKind::Keyword),
            KW_CTRL_USE | KW_CTRL_IMPORT | KW_CTRL_FROM => Some(CodeTokenKind::Keyword),
            KW_CTRL_WHERE | KW_CTRL_AWAIT | KW_CTRL_CRATE => Some(CodeTokenKind::Keyword),
            KW_CTRL_EXTERN | KW_CTRL_DYN => Some(CodeTokenKind::Keyword),
            KW_CTRL_FOR | KW_CTRL_IN | KW_CTRL_WHILE => Some(CodeTokenKind::Control),
            KW_CTRL_LOOP | KW_CTRL_IF | KW_CTRL_ELSE => Some(CodeTokenKind::Control),
            KW_CTRL_MATCH | KW_CTRL_RETURN | KW_CTRL_BREAK => Some(CodeTokenKind::Control),
            KW_CTRL_CONTINUE | KW_CTRL_AS | KW_CTRL_MOVE => Some(CodeTokenKind::Control),
            KW_CTRL_UNSAFE | KW_CTRL_EXPORT => Some(CodeTokenKind::Control),
            KW_CTRL_DEFAULT | KW_CTRL_NEW | KW_CTRL_TRY => Some(CodeTokenKind::Control),
            KW_CTRL_CATCH | KW_CTRL_THROW => Some(CodeTokenKind::Control),
            KW_CTRL_FINALLY | KW_CTRL_SWITCH => Some(CodeTokenKind::Control),
            KW_CTRL_CASE | KW_CTRL_WITH | KW_CTRL_YIELD => Some(CodeTokenKind::Control),
            KW_CTRL_PASS | KW_CTRL_ELIF | KW_CTRL_AND => Some(CodeTokenKind::Control),
            KW_CTRL_OR | KW_CTRL_NOT | KW_CTRL_SELECT => Some(CodeTokenKind::Control),
            KW_CTRL_INSERT | KW_CTRL_UPDATE => Some(CodeTokenKind::Control),
            KW_CTRL_DELETE | KW_CTRL_ECHO | KW_CTRL_THEN => Some(CodeTokenKind::Control),
            KW_CTRL_FI | KW_CTRL_DONE | KW_CTRL_DO => Some(CodeTokenKind::Control),
            KW_CONST_TRUE | KW_CONST_FALSE => Some(CodeTokenKind::Constant),
            KW_CONST_NULL | KW_CONST_UNDEFINED => Some(CodeTokenKind::Constant),
            KW_PRIM_BOOL | KW_PRIM_CHAR | KW_PRIM_STR => Some(CodeTokenKind::PrimitiveType),
            KW_PRIM_U8 | KW_PRIM_U16 | KW_PRIM_U32 => Some(CodeTokenKind::PrimitiveType),
            KW_PRIM_U64 | KW_PRIM_U128 | KW_PRIM_USIZE => Some(CodeTokenKind::PrimitiveType),
            KW_PRIM_I8 | KW_PRIM_I16 | KW_PRIM_I32 => Some(CodeTokenKind::PrimitiveType),
            KW_PRIM_I64 | KW_PRIM_I128 | KW_PRIM_ISIZE => Some(CodeTokenKind::PrimitiveType),
            KW_PRIM_F32 | KW_PRIM_F64 | KW_PRIM_NUMBER => Some(CodeTokenKind::PrimitiveType),
            KW_PRIM_STRING | KW_PRIM_BOOLEAN => Some(CodeTokenKind::PrimitiveType),
            KW_PRIM_VOID | KW_PRIM_ANY => Some(CodeTokenKind::PrimitiveType),
            _ => None,
        };
        if let Some(kind) = matched {
            return kind;
        }
    }
    let next_non_ws: Option<u8> = next_non_ws_byte(bytes, end);
    if next_non_ws == Some(CODE_BYTE_LPAREN) {
        return CodeTokenKind::Function;
    }
    if followed_by_double_colon(bytes, end) {
        return CodeTokenKind::Property;
    }
    if in_param_list && next_non_ws == Some(CODE_BYTE_COLON) {
        return CodeTokenKind::Parameter;
    }
    if prev_non_ws_byte(bytes, start) == Some(CODE_BYTE_DOT)
        || (next_non_ws == Some(CODE_BYTE_COLON) && matches!(lang, CodeLang::Toml | CodeLang::Yaml))
    {
        return CodeTokenKind::Property;
    }
    CodeTokenKind::Plain
}

/// Extends or flushes a byte-range pending span to coalesce adjacent same-kind tokens with zero intermediate allocations.
///
/// # Arguments
///
/// - `&mut Vec<CodeSpan>` - Destination span buffer.
/// - `&mut Option<(usize, usize, CodeTokenKind)>` - Pending coalesced byte range.
/// - `&str` - Source line string.
/// - `usize` - Token start byte offset.
/// - `usize` - Token exclusive end byte offset.
/// - `CodeTokenKind` - Token syntax classification.
#[inline(always)]
fn push_merged_code_span(
    out: &mut Vec<CodeSpan>,
    pending: &mut Option<(usize, usize, CodeTokenKind)>,
    line: &str,
    start: usize,
    end: usize,
    kind: CodeTokenKind,
) {
    if let Some((p_start, p_end, p_kind)) = *pending {
        if p_kind == kind && p_end == start {
            *pending = Some((p_start, end, p_kind));
            return;
        }
        out.push(CodeSpan::new(line[p_start..p_end].to_string(), p_kind));
    }
    *pending = Some((start, end, kind));
}

/// Scans a non-empty source-code line into contiguous `(start, end, CodeTokenKind)` byte ranges with cross-line state for block comments and independent per-bracket-type colorization.
///
/// # Arguments
///
/// - `&str` - Non-empty source line to scan.
/// - `CodeLang` - Pre-resolved language hint.
/// - `&mut CodeTokenizerState` - Mutable cross-line block comment and bracket nesting state.
/// - `CallbackFn` - Visitor invoked with `(start, end, kind)` for each contiguous token range.
#[inline(always)]
pub(crate) fn scan_code_line_ranges_stateful<CallbackFn>(
    line: &str,
    lang: CodeLang,
    state: &mut CodeTokenizerState,
    mut emit: CallbackFn,
) where
    CallbackFn: FnMut(usize, usize, CodeTokenKind),
{
    let len: usize = line.len();
    if lang == CodeLang::Diff {
        if line.starts_with(CODE_DIFF_HEADER_HUNK)
            || line.starts_with(CODE_DIFF_HEADER_OLD)
            || line.starts_with(CODE_DIFF_HEADER_NEW)
        {
            emit(0, len, CodeTokenKind::DiffHeader);
            return;
        }
        if line.starts_with('+') {
            emit(0, len, CodeTokenKind::DiffAdd);
            return;
        }
        if line.starts_with('-') {
            emit(0, len, CodeTokenKind::DiffDel);
            return;
        }
    }
    let bytes: &[u8] = line.as_bytes();
    let mut item_index: usize = 0;
    if state.get_in_block_comment() {
        if let Some(close_rel) = line.find(CODE_BLOCK_COMMENT_CLOSE) {
            let close_end: usize = close_rel + 2;
            emit(0, close_end, CodeTokenKind::Comment);
            let _: &mut CodeTokenizerState = state.set_in_block_comment(false);
            item_index = close_end;
        } else {
            emit(0, len, CodeTokenKind::Comment);
            return;
        }
    }
    let trimmed: &str = line[item_index..].trim_start();
    if item_index == 0
        && (trimmed.starts_with("//")
            || trimmed.starts_with("--")
            || (trimmed.starts_with('#')
                && !trimmed.starts_with("#[")
                && !trimmed.starts_with("#![")))
    {
        emit(0, len, CodeTokenKind::Comment);
        return;
    }
    let mut saw_fn_decl: bool = false;
    let mut in_param_list: bool = false;
    let mut param_paren_depth: usize = 0;
    let mut in_rust_attr: bool = false;
    let mut rust_attr_bracket_depth: usize = 0;
    while item_index < len {
        let ch: u8 = bytes[item_index];
        if ch == CODE_BYTE_SLASH && item_index + 1 < len && bytes[item_index + 1] == CODE_BYTE_SLASH
        {
            emit(item_index, len, CodeTokenKind::Comment);
            break;
        }
        if ch == CODE_BYTE_SLASH && item_index + 1 < len && bytes[item_index + 1] == MD_BYTE_STAR {
            if let Some(close_rel) = line[item_index + 2..].find(CODE_BLOCK_COMMENT_CLOSE) {
                let close_end: usize = item_index + 2 + close_rel + 2;
                emit(item_index, close_end, CodeTokenKind::Comment);
                item_index = close_end;
                continue;
            }
            emit(item_index, len, CodeTokenKind::Comment);
            let _: &mut CodeTokenizerState = state.set_in_block_comment(true);
            break;
        }
        if ch == CODE_BYTE_HASH
            && ((item_index + 1 < len && bytes[item_index + 1] == MD_BYTE_LBRACKET)
                || (item_index + 2 < len
                    && bytes[item_index + 1] == CODE_BYTE_BANG
                    && bytes[item_index + 2] == MD_BYTE_LBRACKET))
        {
            let attr_prefix_end: usize = if bytes[item_index + 1] == CODE_BYTE_BANG {
                item_index + 2
            } else {
                item_index + 1
            };
            in_rust_attr = true;
            rust_attr_bracket_depth = 0;
            emit(item_index, attr_prefix_end, CodeTokenKind::Macro);
            item_index = attr_prefix_end;
            continue;
        }
        if ch == CODE_BYTE_SQUOTE
            && lang == CodeLang::Rust
            && item_index + 1 < len
            && (bytes[item_index + 1].is_ascii_alphabetic()
                || bytes[item_index + 1] == CODE_BYTE_UNDERSCORE)
            && (item_index + 2 >= len || bytes[item_index + 2] != CODE_BYTE_SQUOTE)
        {
            emit(item_index, item_index + 1, CodeTokenKind::LifetimePunct);
            let name_start: usize = item_index + 1;
            item_index += 2;
            while item_index < len
                && (bytes[item_index].is_ascii_alphanumeric()
                    || bytes[item_index] == CODE_BYTE_UNDERSCORE)
            {
                item_index += 1;
            }
            emit(name_start, item_index, CodeTokenKind::Macro);
            continue;
        }
        if ch == CODE_BYTE_DQUOTE || ch == CODE_BYTE_SQUOTE || ch == CODE_BYTE_BACKTICK {
            let quote: u8 = ch;
            let start: usize = item_index;
            let mut end_scan: usize = item_index + 1;
            let mut found_closing_quote: bool = false;
            while end_scan < len {
                if bytes[end_scan] == CODE_BYTE_BACKSLASH && end_scan + 1 < len {
                    let esc_len: usize = line[end_scan + 1..]
                        .chars()
                        .next()
                        .map(char::len_utf8)
                        .unwrap_or(1);
                    end_scan += 1 + esc_len;
                    continue;
                }
                if bytes[end_scan] == quote {
                    end_scan += 1;
                    found_closing_quote = true;
                    break;
                }
                let step: usize = line[end_scan..]
                    .chars()
                    .next()
                    .map(char::len_utf8)
                    .unwrap_or(1);
                end_scan += step;
            }
            let kind: CodeTokenKind = if lang == CodeLang::Json {
                let mut look: usize = end_scan;
                while look < len && bytes[look] == CODE_BYTE_SPACE {
                    look += 1;
                }
                if look < len && bytes[look] == CODE_BYTE_COLON {
                    CodeTokenKind::Property
                } else {
                    CodeTokenKind::String
                }
            } else {
                CodeTokenKind::String
            };
            if kind == CodeTokenKind::String {
                let mut seg_start: usize = start;
                let mut scan_i: usize = start + 1;
                let body_end: usize = if found_closing_quote
                    && end_scan > start + 1
                    && bytes[end_scan - 1] == quote
                {
                    end_scan - 1
                } else {
                    end_scan
                };
                while scan_i < body_end {
                    if bytes[scan_i] == CODE_BYTE_BACKSLASH && scan_i + 1 < body_end {
                        if scan_i > seg_start {
                            emit(seg_start, scan_i, CodeTokenKind::String);
                        }
                        let esc_len: usize = line[scan_i + 1..]
                            .chars()
                            .next()
                            .map(char::len_utf8)
                            .unwrap_or(1);
                        let esc_end: usize = (scan_i + 1 + esc_len).min(body_end);
                        emit(scan_i, esc_end, CodeTokenKind::Escape);
                        scan_i = esc_end;
                        seg_start = esc_end;
                        continue;
                    }
                    let step: usize = line[scan_i..]
                        .chars()
                        .next()
                        .map(char::len_utf8)
                        .unwrap_or(1);
                    scan_i += step;
                }
                if seg_start < end_scan {
                    emit(seg_start, end_scan, CodeTokenKind::String);
                }
            } else {
                emit(start, end_scan, kind);
            }
            item_index = end_scan;
            continue;
        }
        if ch.is_ascii_digit() {
            let start: usize = item_index;
            item_index += 1;
            while item_index < len
                && (bytes[item_index].is_ascii_alphanumeric()
                    || bytes[item_index] == CODE_BYTE_DOT
                    || bytes[item_index] == CODE_BYTE_UNDERSCORE)
            {
                item_index += 1;
            }
            emit(start, item_index, CodeTokenKind::Number);
            continue;
        }
        if ch.is_ascii_alphabetic() || ch == CODE_BYTE_UNDERSCORE {
            let start: usize = item_index;
            item_index += 1;
            while item_index < len
                && (bytes[item_index].is_ascii_alphanumeric()
                    || bytes[item_index] == CODE_BYTE_UNDERSCORE)
            {
                item_index += 1;
            }
            if item_index < len && bytes[item_index] == CODE_BYTE_BANG {
                item_index += 1;
                emit(start, item_index, CodeTokenKind::Macro);
                continue;
            }
            let word: &str = &line[start..item_index];
            if word == KW_FN || word == KW_FUNCTION || word == KW_DEF {
                saw_fn_decl = true;
            }
            let kind: CodeTokenKind = if in_rust_attr && rust_attr_bracket_depth > 0 {
                CodeTokenKind::Macro
            } else {
                classify_code_ident(word, bytes, start, item_index, lang, in_param_list)
            };
            emit(start, item_index, kind);
            continue;
        }
        if ch.is_ascii_whitespace() {
            let start: usize = item_index;
            item_index += 1;
            while item_index < len && bytes[item_index].is_ascii_whitespace() {
                item_index += 1;
            }
            emit(start, item_index, CodeTokenKind::Plain);
            continue;
        }
        let start: usize = item_index;
        if ch == CODE_BYTE_LPAREN {
            let slot: u8 = state.get_paren_depth() % 6;
            let _: &mut CodeTokenizerState =
                state.set_paren_depth(state.get_paren_depth().wrapping_add(1));
            if saw_fn_decl && !in_param_list {
                in_param_list = true;
                param_paren_depth = 1;
            } else if in_param_list {
                param_paren_depth = param_paren_depth.saturating_add(1);
            }
            item_index += 1;
            emit(start, item_index, CodeTokenKind::Bracket(slot));
            continue;
        }
        if ch == CODE_BYTE_RPAREN {
            let next_depth: u8 = state.get_paren_depth().saturating_sub(1);
            let _: &mut CodeTokenizerState = state.set_paren_depth(next_depth);
            if in_param_list {
                param_paren_depth = param_paren_depth.saturating_sub(1);
                if param_paren_depth == 0 {
                    in_param_list = false;
                    saw_fn_decl = false;
                }
            }
            item_index += 1;
            emit(start, item_index, CodeTokenKind::Bracket(next_depth % 6));
            continue;
        }
        if ch == MD_BYTE_LBRACKET {
            let slot: u8 = state.get_bracket_depth() % 6;
            let _: &mut CodeTokenizerState =
                state.set_bracket_depth(state.get_bracket_depth().wrapping_add(1));
            if in_rust_attr {
                rust_attr_bracket_depth = rust_attr_bracket_depth.saturating_add(1);
            }
            item_index += 1;
            emit(start, item_index, CodeTokenKind::Bracket(slot));
            continue;
        }
        if ch == MD_BYTE_RBRACKET {
            let next_depth: u8 = state.get_bracket_depth().saturating_sub(1);
            let _: &mut CodeTokenizerState = state.set_bracket_depth(next_depth);
            if in_rust_attr {
                rust_attr_bracket_depth = rust_attr_bracket_depth.saturating_sub(1);
                if rust_attr_bracket_depth == 0 {
                    in_rust_attr = false;
                }
            }
            item_index += 1;
            emit(start, item_index, CodeTokenKind::Bracket(next_depth % 6));
            continue;
        }
        if ch == CODE_BYTE_LBRACE {
            let slot: u8 = state.get_brace_depth() % 6;
            let _: &mut CodeTokenizerState =
                state.set_brace_depth(state.get_brace_depth().wrapping_add(1));
            saw_fn_decl = false;
            in_param_list = false;
            item_index += 1;
            emit(start, item_index, CodeTokenKind::Bracket(slot));
            continue;
        }
        if ch == CODE_BYTE_RBRACE {
            let next_depth: u8 = state.get_brace_depth().saturating_sub(1);
            let _: &mut CodeTokenizerState = state.set_brace_depth(next_depth);
            item_index += 1;
            emit(start, item_index, CodeTokenKind::Bracket(next_depth % 6));
            continue;
        }
        if ch == MD_BYTE_EQ && item_index + 1 < len && bytes[item_index + 1] == CODE_BYTE_GT {
            item_index += 2;
            emit(start, item_index, CodeTokenKind::Function);
            continue;
        }
        if ch == MD_BYTE_DASH && item_index + 1 < len && bytes[item_index + 1] == CODE_BYTE_GT {
            item_index += 2;
            emit(start, item_index, CodeTokenKind::Keyword);
            continue;
        }
        if (ch == MD_BYTE_EQ && item_index + 1 < len && bytes[item_index + 1] == MD_BYTE_EQ)
            || (ch == CODE_BYTE_BANG && item_index + 1 < len && bytes[item_index + 1] == MD_BYTE_EQ)
            || (ch == MD_BYTE_LT && item_index + 1 < len && bytes[item_index + 1] == MD_BYTE_EQ)
            || (ch == CODE_BYTE_GT && item_index + 1 < len && bytes[item_index + 1] == MD_BYTE_EQ)
            || (ch == MD_BYTE_AMP && item_index + 1 < len && bytes[item_index + 1] == MD_BYTE_AMP)
            || (ch == MD_BYTE_PIPE && item_index + 1 < len && bytes[item_index + 1] == MD_BYTE_PIPE)
        {
            item_index += 2;
            emit(start, item_index, CodeTokenKind::Control);
            continue;
        }
        if ch == CODE_BYTE_COLON && item_index + 1 < len && bytes[item_index + 1] == CODE_BYTE_COLON
        {
            item_index += 2;
            emit(start, item_index, CodeTokenKind::Operator);
            continue;
        }
        if ch == CODE_BYTE_DOT {
            item_index += 1;
            emit(start, item_index, CodeTokenKind::AccessorDot);
            continue;
        }
        if ch == CODE_BYTE_SEMI {
            item_index += 1;
            emit(start, item_index, CodeTokenKind::Terminator);
            continue;
        }
        if ch == CODE_BYTE_COLON {
            item_index += 1;
            emit(start, item_index, CodeTokenKind::Colon);
            continue;
        }
        if ch == CODE_BYTE_COMMA {
            item_index += 1;
            emit(start, item_index, CodeTokenKind::Punctuation);
            continue;
        }
        if ch == CODE_BYTE_BANG {
            item_index += 1;
            emit(start, item_index, CodeTokenKind::Control);
            continue;
        }
        if ch == MD_BYTE_EQ {
            item_index += 1;
            let assign_kind: CodeTokenKind = if lang == CodeLang::Rust {
                CodeTokenKind::Operator
            } else {
                CodeTokenKind::AssignOperator
            };
            emit(start, item_index, assign_kind);
            continue;
        }
        let kind: CodeTokenKind = if ch < 0x80 {
            item_index += 1;
            if CODE_PUNCT_BYTES.contains(&ch) {
                CodeTokenKind::Punctuation
            } else if CODE_OP_BYTES.contains(&ch) {
                CodeTokenKind::Operator
            } else {
                CodeTokenKind::Plain
            }
        } else {
            let ch_len: usize = line[item_index..]
                .chars()
                .next()
                .map(char::len_utf8)
                .unwrap_or(1);
            item_index += ch_len;
            CodeTokenKind::Plain
        };
        emit(start, item_index, kind);
    }
}

/// Tokenizes a single source-code line using caller-supplied cross-line `CodeTokenizerState` for multi-line block comments and independent per-bracket-type colorization.
///
/// # Arguments
///
/// - `&str` - Source line to tokenize.
/// - `CodeLang` - Pre-resolved language hint.
/// - `&mut CodeTokenizerState` - Mutable cross-line tokenizer state.
///
/// # Returns
///
/// - `Vec<CodeSpan>` - Contiguous coalesced syntax-classified spans covering the full line.
#[must_use]
pub(crate) fn tokenize_code_line_stateful(
    line: &str,
    lang: CodeLang,
    state: &mut CodeTokenizerState,
) -> Vec<CodeSpan> {
    if line.is_empty() {
        return vec![CodeSpan::new(" ".to_string(), CodeTokenKind::Plain)];
    }
    let mut out: Vec<CodeSpan> = Vec::with_capacity((line.len() / 8).clamp(2, 16));
    let mut pending: Option<(usize, usize, CodeTokenKind)> = None;
    scan_code_line_ranges_stateful(
        line,
        lang,
        state,
        |start: usize, end: usize, kind: CodeTokenKind| {
            push_merged_code_span(&mut out, &mut pending, line, start, end, kind);
        },
    );
    if let Some((p_start, p_end, p_kind)) = pending {
        out.push(CodeSpan::new(line[p_start..p_end].to_string(), p_kind));
    }
    out
}

/// Tokenizes a single source-code line into coalesced syntax-highlighted `CodeSpan` runs using a pre-resolved `CodeLang`.
///
/// # Arguments
///
/// - `&str` - Source line to tokenize.
/// - `CodeLang` - Pre-resolved language hint.
///
/// # Returns
///
/// - `Vec<CodeSpan>` - Contiguous coalesced syntax-classified spans covering the full line.
#[must_use]
pub(crate) fn tokenize_code_line_with_lang(line: &str, lang: CodeLang) -> Vec<CodeSpan> {
    let mut state: CodeTokenizerState = CodeTokenizerState::default();
    tokenize_code_line_stateful(line, lang, &mut state)
}

/// Tokenizes a single source-code line into syntax-highlighted `CodeSpan` runs for VS Code Eva theming.
///
/// # Arguments
///
/// - `&str` - Source line to tokenize.
/// - `&str` - Language hint (`"rust"`, `"ts"`, `"json"`, `"toml"`, `"bash"`, `"diff"`, etc.).
///
/// # Returns
///
/// - `Vec<CodeSpan>` - Contiguous syntax-classified spans covering the full line.
#[must_use]
pub(crate) fn tokenize_code_line(line: &str, language: &str) -> Vec<CodeSpan> {
    tokenize_code_line_with_lang(line, CodeLang::from_name(language))
}

/// Formats a positive decimal integer into a compact `String` via a stack buffer without `core::fmt` dispatch.
///
/// # Arguments
///
/// - `usize` - Unsigned integer to format.
///
/// # Returns
///
/// - `String` - Base-10 decimal string.
#[inline(always)]
fn format_usize_fast(mut item_count: usize) -> String {
    let mut buf: [u8; 20] = [0u8; 20];
    let mut pos: usize = buf.len();
    loop {
        pos -= 1;
        buf[pos] = CODE_BYTE_ZERO + ((item_count % 10) as u8);
        item_count /= 10;
        if item_count == 0 {
            break;
        }
    }
    let len: usize = buf.len() - pos;
    let mut out: String = String::with_capacity(len);
    for &blue_val in &buf[pos..] {
        out.push(blue_val as char);
    }
    out
}

/// Computes the tight VS Code-style left line-number gutter width from total line count and code font size.
///
/// # Arguments
///
/// - `usize` - Total number of lines in the code block.
/// - `f32` - Monospace code font size in logical pixels.
///
/// # Returns
///
/// - `f32` - Tight gutter column width in logical pixels.
#[must_use]
pub(crate) fn compute_code_gutter_width(line_count: usize, font_size: f32) -> f32 {
    let mut item_count: usize = line_count.max(1);
    let mut digits: usize = 0;
    while item_count > 0 {
        digits += 1;
        item_count /= 10;
    }
    let num_font: f32 = (font_size - 1.0).max(10.5);
    let char_w: f32 = num_font * 0.62;
    ((digits as f32) * char_w + CODE_GUTTER_PAD_LEFT + CODE_GUTTER_PAD_RIGHT)
        .ceil()
        .max(CODE_GUTTER_MIN_WIDTH)
}

/// Measures natural content width and builds parallel VS Code-style split line-number gutter nodes and horizontally scrollable syntax-highlighted code row nodes inside `tree`.
///
/// # Arguments
///
/// - `&mut SceneTree` - Mutable retained scene tree.
/// - `&str` - Raw source code string.
/// - `CodeLang` - Pre-resolved syntax highlighting language.
/// - `CodeThemePalette` - Resolved Eva Light/Dark Bold palette.
/// - `bool` - Whether to emit visible line-number gutter rows.
/// - `f32` - Monospace code font size in logical pixels.
///
/// # Returns
///
/// - `(f32, f32, usize, Vec<NodeId>, Vec<NodeId>)` - Tuple of `(natural_total_w, gutter_w, line_count, gutter_nodes, code_nodes)`.
pub(crate) fn build_code_split_nodes_in_tree(
    tree: &mut SceneTree,
    code: &str,
    code_lang: CodeLang,
    eva: CodeThemePalette,
    show_nums: bool,
    code_font_size: f32,
) -> (f32, f32, usize, Vec<NodeId>, Vec<NodeId>) {
    let mono_cell_w: f32 = code_font_size * MONOSPACE_ADVANCE_RATIO;
    let line_h: f32 = (code_font_size * 1.62).max(20.0);
    let mut base_span_style: Style = Style::default();
    base_span_style.get_mut_layout().set_flex_shrink(0.0);
    base_span_style
        .get_mut_text()
        .set_font_size(code_font_size)
        .set_line_height(1.62)
        .set_family(FontFamily::Monospace)
        .set_overflow(TextOverflow::Clip);
    let mut base_gutter_row_style: Style = style! {
        Text::SelectMode(TextSelectMode::None)
    };
    base_gutter_row_style
        .get_mut_layout()
        .set_flex_direction(FlexDirection::Row)
        .set_width(Length::Percent(100.0))
        .set_height(Length::Number(line_h))
        .set_flex_shrink(0.0)
        .set_padding(Edges::new(
            0.0,
            CODE_GUTTER_PAD_RIGHT,
            0.0,
            CODE_GUTTER_PAD_LEFT,
        ))
        .set_justify_content(JustifyContent::End)
        .set_align_items(AlignItems::Center);
    base_gutter_row_style
        .get_mut_paint()
        .set_background(Some(COLOR_TRANSPARENT));
    let mut base_gutter_text_style: Style = style! {
        Text::SelectMode(TextSelectMode::None)
    };
    base_gutter_text_style
        .get_mut_text()
        .set_font_size((code_font_size - 1.0).max(10.5))
        .set_family(FontFamily::Monospace)
        .set_color(eva.get_line_number())
        .set_overflow(TextOverflow::Clip);
    let mut base_code_row_style: Style = Style::default();
    base_code_row_style
        .get_mut_layout()
        .set_flex_direction(FlexDirection::Row)
        .set_min_width(Length::Percent(100.0))
        .set_height(Length::Number(line_h))
        .set_flex_shrink(0.0)
        .set_align_items(AlignItems::Center);
    base_code_row_style
        .get_mut_paint()
        .set_background(Some(COLOR_TRANSPARENT));
    let plain_fg: Color = eva.get_foreground();
    let est_lines: usize = (code.len() / 32).clamp(1, 256);
    let mut max_cols: usize = 0;
    let mut gutter_nodes: Vec<NodeId> = if show_nums {
        Vec::with_capacity(est_lines)
    } else {
        Vec::new()
    };
    let mut code_nodes: Vec<NodeId> = Vec::with_capacity(est_lines);
    let mut span_nodes: Vec<NodeId> = Vec::with_capacity(16);
    let mut tok_state: CodeTokenizerState = CodeTokenizerState::default();
    let mut line_no: usize = 0;
    for line_text in code.lines().chain(code.is_empty().then_some("")) {
        line_no += 1;
        let expanded_opt: Option<String> = if line_text.as_bytes().contains(&b'\t') {
            Some(line_text.replace('\t', "  "))
        } else {
            None
        };
        let expanded_line: &str = expanded_opt.as_deref().unwrap_or(line_text);
        let line_cols: usize = if expanded_line.is_ascii() {
            expanded_line.len()
        } else {
            expanded_line
                .chars()
                .map(|char_value: char| if char_value.is_ascii() { 1 } else { 2 })
                .sum()
        };
        if line_cols > max_cols {
            max_cols = line_cols;
        }
        let leading_spaces: usize = expanded_line
            .bytes()
            .take_while(|blue_val: &u8| *blue_val == CODE_BYTE_SPACE)
            .count();
        let trimmed_line: &str = &expanded_line[leading_spaces..];
        let indent_px: f32 = (leading_spaces as f32) * mono_cell_w;
        span_nodes.clear();
        if trimmed_line.is_empty() {
            let mut sp_style: Style = base_span_style;
            sp_style.get_mut_text().set_color(plain_fg);
            span_nodes.push(tree.create_node(NodeKind::Text(" ".to_string()), sp_style));
        } else if trimmed_line.len() > 2_048 {
            let mut sp_style: Style = base_span_style;
            sp_style.get_mut_text().set_color(plain_fg);
            span_nodes.push(tree.create_node(NodeKind::Text(trimmed_line.to_string()), sp_style));
        } else {
            let mut pending: Option<(usize, usize, Color, FontWeight, bool)> = None;
            scan_code_line_ranges_stateful(
                trimmed_line,
                code_lang,
                &mut tok_state,
                |start: usize, end: usize, kind: CodeTokenKind| {
                    let (fg, weight): (Color, FontWeight) = eva.token_style(kind);
                    let is_italic: bool = CodeThemePalette::token_is_italic(kind);
                    if let Some((p_start, p_end, p_fg, p_weight, p_italic)) = pending {
                        let is_plain_spaces: bool = kind == CodeTokenKind::Plain
                            && trimmed_line[start..end]
                                .bytes()
                                .all(|b: u8| b == CODE_BYTE_SPACE);
                        if p_end == start
                            && (is_plain_spaces
                                || (p_fg == fg && p_weight == weight && p_italic == is_italic))
                        {
                            pending = Some((p_start, end, p_fg, p_weight, p_italic));
                            return;
                        }
                        let mut sp_style: Style = base_span_style;
                        sp_style
                            .get_mut_text()
                            .set_weight(p_weight)
                            .set_italic(p_italic)
                            .set_color(p_fg);
                        span_nodes.push(tree.create_node(
                            NodeKind::Text(trimmed_line[p_start..p_end].to_string()),
                            sp_style,
                        ));
                    }
                    pending = Some((start, end, fg, weight, is_italic));
                },
            );
            if let Some((p_start, p_end, p_fg, p_weight, p_italic)) = pending {
                let mut sp_style: Style = base_span_style;
                sp_style
                    .get_mut_text()
                    .set_weight(p_weight)
                    .set_italic(p_italic)
                    .set_color(p_fg);
                span_nodes.push(tree.create_node(
                    NodeKind::Text(trimmed_line[p_start..p_end].to_string()),
                    sp_style,
                ));
            }
        }
        let mut code_row_style: Style = base_code_row_style;
        code_row_style.get_mut_layout().set_padding(Edges::new(
            0.0,
            CODE_BODY_PAD_X,
            0.0,
            CODE_BODY_PAD_X + indent_px,
        ));
        let code_row: NodeId = tree.create_node(NodeKind::View, code_row_style);
        tree.append_children(code_row, &span_nodes);
        code_nodes.push(code_row);
        if show_nums {
            let gutter_row: NodeId = tree.create_node(NodeKind::View, base_gutter_row_style);
            let gutter_text: NodeId = tree.create_node(
                NodeKind::Text(format_usize_fast(line_no)),
                base_gutter_text_style,
            );
            tree.append_child(gutter_row, gutter_text);
            gutter_nodes.push(gutter_row);
        }
    }
    let line_count: usize = code_nodes.len();
    let gutter_w: f32 = if show_nums {
        compute_code_gutter_width(line_count, code_font_size)
    } else {
        0.0
    };
    let natural_w: f32 = gutter_w
        + (if show_nums { 1.0 } else { 0.0 })
        + (max_cols as f32) * mono_cell_w
        + CODE_BODY_PAD_X * 2.0;
    (natural_w, gutter_w, line_count, gutter_nodes, code_nodes)
}

/// Attaches horizontal scroll forwarding handlers on code gutter and divider nodes targeting `code_h_scroll`.
///
/// # Arguments
///
/// - `&mut SceneTree` - Mutable retained scene tree.
/// - `WeakSceneHandle` - Weak handle referencing the owning scene tree.
/// - `&[NodeId]` - Gutter and divider node handles that forward horizontal wheel scroll.
/// - `NodeId` - Target horizontal code scroll container.
fn attach_code_gutter_h_scroll_forwarder(
    tree: &mut SceneTree,
    scene: WeakSceneHandle,
    targets: &[NodeId],
    code_h_scroll: NodeId,
) {
    let handler: EventHandler =
        Rc::new(RefCell::new(move |ev: &Event| {
            let EventKind::Scroll(delta) = ev.get_kind() else {
                return;
            };
            if delta.get_x().abs() <= 0.01 {
                return;
            }
            scene.with_write(
                |sc_tree: &mut SceneTree| {
                    let Some((cur_x, cur_y, max_x)) = sc_tree.get_node(code_h_scroll).map(
                        |node: &SceneNode| -> (f32, f32, f32) {
                            let lb: &LayoutBox = node.layout_box_ref();
                            let off: Point = lb.get_scroll_offset();
                            let max_w: f32 = (lb.get_content_size().get_width()
                                - lb.get_content_bounds().get_width())
                            .max(0.0);
                            (off.get_x(), off.get_y(), max_w)
                        },
                    ) else {
                        return;
                    };
                    let next_x: f32 = (cur_x + delta.get_x()).clamp(0.0, max_x);
                    if (next_x - cur_x).abs() > 0.01 {
                        sc_tree.set_scroll_offset(code_h_scroll, Point::new(next_x, cur_y));
                    }
                },
                (),
            );
        }));
    for target in targets {
        if let Some(node) = tree.get_node_mut(*target) {
            node.get_mut_handlers()
                .set_on_scroll(Some(Rc::clone(&handler)));
        }
    }
}

/// Mounts the VS Code-style split code body (fixed sticky left line-number gutter + 1px divider + horizontally scrollable right code pane) into `tree`.
///
/// # Arguments
///
/// - `&mut SceneTree` - Mutable retained scene tree.
/// - `WeakSceneHandle` - Weak handle referencing the owning scene tree for gutter scroll forwarding.
/// - `CodeThemePalette` - Resolved Eva palette.
/// - `(f32, bool, TextSelectMode, bool)` - Tuple of `(gutter_w, show_nums, select_mode, fill_height)`.
/// - `(Vec<NodeId>, Vec<NodeId>)` - Parallel `(gutter_nodes, code_nodes)` lists.
///
/// # Returns
///
/// - `(NodeId, NodeId, NodeId)` - Mounted `(body_row, code_h_scroll, code_col)` handles.
pub(crate) fn mount_code_split_body_in_tree(
    tree: &mut SceneTree,
    scene: WeakSceneHandle,
    eva: CodeThemePalette,
    opts: (f32, bool, TextSelectMode, bool),
    rows: (Vec<NodeId>, Vec<NodeId>),
) -> (NodeId, NodeId, NodeId) {
    let (gutter_w, show_nums, select_mode, fill_height): (f32, bool, TextSelectMode, bool) = opts;
    let (gutter_nodes, code_nodes): (Vec<NodeId>, Vec<NodeId>) = rows;
    let mut body_row_st: Style = Style::default();
    body_row_st
        .get_mut_layout()
        .set_flex_direction(FlexDirection::Row)
        .set_width(Length::Percent(100.0))
        .set_flex_shrink(0.0)
        .set_align_items(AlignItems::Stretch);
    if fill_height {
        body_row_st
            .get_mut_layout()
            .set_min_height(Length::Percent(100.0));
    }
    let body_row: NodeId = tree.create_view(body_row_st);
    let mut code_h_st: Style = style! {
        Text::SelectMode(select_mode)
    };
    code_h_st
        .get_mut_layout()
        .set_flex_direction(FlexDirection::Column)
        .set_flex_grow(1.0)
        .set_flex_shrink(1.0)
        .set_min_width(Length::Number(0.0))
        .set_align_items(AlignItems::Start)
        .set_padding(Edges::new(CODE_BODY_PAD_Y, 0.0, CODE_BODY_PAD_Y, 0.0));
    if fill_height {
        code_h_st
            .get_mut_layout()
            .set_min_height(Length::Percent(100.0));
    }
    let code_h_scroll: NodeId = tree.create_scroll_view(code_h_st);
    let mut code_col_st: Style = style! {
        Text::SelectMode(select_mode)
    };
    code_col_st
        .get_mut_layout()
        .set_flex_direction(FlexDirection::Column)
        .set_min_width(Length::Percent(100.0))
        .set_align_items(AlignItems::Stretch)
        .set_flex_shrink(0.0)
        .set_row_gap(CODE_LINE_GAP)
        .set_column_gap(0.0);
    if fill_height {
        code_col_st
            .get_mut_layout()
            .set_min_height(Length::Percent(100.0));
    }
    let code_col: NodeId = tree.create_view(code_col_st);
    if !code_nodes.is_empty() {
        tree.append_children(code_col, &code_nodes);
    }
    tree.append_child(code_h_scroll, code_col);
    if show_nums && !gutter_nodes.is_empty() {
        let mut gutter_col_st: Style = style! {
            Text::SelectMode(TextSelectMode::None)
        };
        gutter_col_st
            .get_mut_layout()
            .set_flex_direction(FlexDirection::Column)
            .set_width(Length::Number(gutter_w))
            .set_flex_shrink(0.0)
            .set_padding(Edges::new(CODE_BODY_PAD_Y, 0.0, CODE_BODY_PAD_Y, 0.0))
            .set_row_gap(CODE_LINE_GAP)
            .set_column_gap(0.0);
        let gutter_col: NodeId = tree.create_view(gutter_col_st);
        tree.append_children(gutter_col, &gutter_nodes);
        let mut div_st: Style = style! {
            Text::SelectMode(TextSelectMode::None)
        };
        div_st
            .get_mut_layout()
            .set_width(Length::Number(1.0))
            .set_flex_shrink(0.0);
        div_st
            .get_mut_paint()
            .set_background(Some(eva.get_border().with_alpha(140)));
        let gutter_div: NodeId = tree.create_view(div_st);
        attach_code_gutter_h_scroll_forwarder(
            tree,
            scene,
            &[gutter_col, gutter_div],
            code_h_scroll,
        );
        tree.append_children(body_row, &[gutter_col, gutter_div, code_h_scroll]);
    } else {
        tree.append_child(body_row, code_h_scroll);
    }
    (body_row, code_h_scroll, code_col)
}

/// Populates `span_nodes` for one expanded code line with syntax colors and optional VS Code find-match highlights.
///
/// # Arguments
///
/// - `&mut SceneTree` - Mutable retained scene tree.
/// - `(&str, usize, CodeLang)` - Tuple of `(expanded_line, leading_spaces, code_lang)`.
/// - `&mut CodeTokenizerState` - Mutable cross-line tokenizer state.
/// - `(CodeThemePalette, Style)` - Tuple of `(eva, base_span_style)`.
/// - `(&[(usize, usize, bool)], Option<CodeFindTheme>)` - Tuple of `(line_intervals, find_theme)`.
/// - `&mut Vec<NodeId>` - Reusable output vector receiving mounted span text nodes.
///
/// # Returns
///
/// - `usize` - Effective leading spaces kept as row left padding (`0` when a find match overlaps leading whitespace).
fn build_code_line_spans_in_tree(
    tree: &mut SceneTree,
    line_spec: (&str, usize, CodeLang),
    tok_state: &mut CodeTokenizerState,
    style_spec: (CodeThemePalette, Style),
    find_spec: (&[(usize, usize, bool)], Option<CodeFindTheme>),
    span_nodes: &mut Vec<NodeId>,
) -> usize {
    let (expanded_line, leading_spaces, code_lang): (&str, usize, CodeLang) = line_spec;
    let (eva, base_span_style): (CodeThemePalette, Style) = style_spec;
    let (line_intervals, find_theme): (&[(usize, usize, bool)], Option<CodeFindTheme>) = find_spec;
    let plain_fg: Color = eva.get_foreground();
    let effective_leading: usize = if line_intervals
        .first()
        .is_some_and(|&(m_start, _, _): &(usize, usize, bool)| m_start < leading_spaces)
    {
        0
    } else {
        leading_spaces
    };
    let trimmed_line: &str = &expanded_line[effective_leading..];
    span_nodes.clear();
    if trimmed_line.is_empty() {
        let mut sp_style: Style = base_span_style;
        sp_style.get_mut_text().set_color(plain_fg);
        span_nodes.push(tree.create_node(NodeKind::Text(" ".to_string()), sp_style));
        return effective_leading;
    }
    let active_find_theme: Option<CodeFindTheme> = if line_intervals.is_empty() {
        None
    } else {
        find_theme
    };
    if trimmed_line.len() > 2_048 {
        if let Some(ft) = active_find_theme {
            let pieces: Vec<(usize, usize, CodeFindMatchHighlight)> = split_span_by_find_intervals(
                effective_leading,
                effective_leading + trimmed_line.len(),
                line_intervals,
            );
            for (s_b, e_b, hl) in pieces {
                let mut sp_style: Style = base_span_style;
                match hl {
                    CodeFindMatchHighlight::None => {
                        sp_style.get_mut_text().set_color(plain_fg);
                    }
                    CodeFindMatchHighlight::Other => {
                        sp_style.get_mut_text().set_color(plain_fg);
                        let _: &mut PaintStyle = sp_style
                            .get_mut_paint()
                            .set_background(Some(ft.get_match_other_bg()))
                            .set_radius(CornerRadius::all(2.0));
                    }
                    CodeFindMatchHighlight::Current => {
                        sp_style.get_mut_text().set_color(ft.get_match_current_fg());
                        let _: &mut PaintStyle = sp_style
                            .get_mut_paint()
                            .set_background(Some(ft.get_match_current_bg()))
                            .set_radius(CornerRadius::all(2.0));
                    }
                    CodeFindMatchHighlight::Custom(bg_col) => {
                        sp_style.get_mut_text().set_color(plain_fg);
                        let _: &mut PaintStyle = sp_style
                            .get_mut_paint()
                            .set_background(Some(bg_col))
                            .set_radius(CornerRadius::all(2.0));
                    }
                }
                span_nodes.push(tree.create_node(
                    NodeKind::Text(expanded_line[s_b..e_b].to_string()),
                    sp_style,
                ));
            }
        } else {
            let mut sp_style: Style = base_span_style;
            sp_style.get_mut_text().set_color(plain_fg);
            span_nodes.push(tree.create_node(NodeKind::Text(trimmed_line.to_string()), sp_style));
        }
        return effective_leading;
    }
    if let Some(ft) = active_find_theme {
        scan_code_line_ranges_stateful(
            trimmed_line,
            code_lang,
            tok_state,
            |start: usize, end: usize, kind: CodeTokenKind| {
                let (fg, weight): (Color, FontWeight) = eva.token_style(kind);
                let is_italic: bool = CodeThemePalette::token_is_italic(kind);
                let abs_start: usize = effective_leading + start;
                let abs_end: usize = effective_leading + end;
                let pieces: Vec<(usize, usize, CodeFindMatchHighlight)> =
                    split_span_by_find_intervals(abs_start, abs_end, line_intervals);
                for (s_b, e_b, hl) in pieces {
                    let mut sp_style: Style = base_span_style;
                    sp_style
                        .get_mut_text()
                        .set_weight(weight)
                        .set_italic(is_italic);
                    match hl {
                        CodeFindMatchHighlight::None => {
                            sp_style.get_mut_text().set_color(fg);
                        }
                        CodeFindMatchHighlight::Other => {
                            sp_style.get_mut_text().set_color(fg);
                            let _: &mut PaintStyle = sp_style
                                .get_mut_paint()
                                .set_background(Some(ft.get_match_other_bg()))
                                .set_radius(CornerRadius::all(2.0));
                        }
                        CodeFindMatchHighlight::Current => {
                            sp_style.get_mut_text().set_color(ft.get_match_current_fg());
                            let _: &mut PaintStyle = sp_style
                                .get_mut_paint()
                                .set_background(Some(ft.get_match_current_bg()))
                                .set_radius(CornerRadius::all(2.0));
                        }
                        CodeFindMatchHighlight::Custom(bg_col) => {
                            sp_style.get_mut_text().set_color(fg);
                            let _: &mut PaintStyle = sp_style
                                .get_mut_paint()
                                .set_background(Some(bg_col))
                                .set_radius(CornerRadius::all(2.0));
                        }
                    }
                    span_nodes.push(tree.create_node(
                        NodeKind::Text(expanded_line[s_b..e_b].to_string()),
                        sp_style,
                    ));
                }
            },
        );
        return effective_leading;
    }
    let mut pending: Option<(usize, usize, Color, FontWeight, bool)> = None;
    scan_code_line_ranges_stateful(
        trimmed_line,
        code_lang,
        tok_state,
        |start: usize, end: usize, kind: CodeTokenKind| {
            let (fg, weight): (Color, FontWeight) = eva.token_style(kind);
            let is_italic: bool = CodeThemePalette::token_is_italic(kind);
            if let Some((p_start, p_end, p_fg, p_weight, p_italic)) = pending {
                let is_plain_spaces: bool = kind == CodeTokenKind::Plain
                    && trimmed_line[start..end]
                        .bytes()
                        .all(|b: u8| b == CODE_BYTE_SPACE);
                if p_end == start
                    && (is_plain_spaces
                        || (p_fg == fg && p_weight == weight && p_italic == is_italic))
                {
                    pending = Some((p_start, end, p_fg, p_weight, p_italic));
                    return;
                }
                let mut sp_style: Style = base_span_style;
                sp_style
                    .get_mut_text()
                    .set_weight(p_weight)
                    .set_italic(p_italic)
                    .set_color(p_fg);
                span_nodes.push(tree.create_node(
                    NodeKind::Text(trimmed_line[p_start..p_end].to_string()),
                    sp_style,
                ));
            }
            pending = Some((start, end, fg, weight, is_italic));
        },
    );
    if let Some((p_start, p_end, p_fg, p_weight, p_italic)) = pending {
        let mut sp_style: Style = base_span_style;
        sp_style
            .get_mut_text()
            .set_weight(p_weight)
            .set_italic(p_italic)
            .set_color(p_fg);
        span_nodes.push(tree.create_node(
            NodeKind::Text(trimmed_line[p_start..p_end].to_string()),
            sp_style,
        ));
    }
    effective_leading
}

/// Incrementally updates only the code lines in an eager `EuvCodeBlock` whose find-match highlight intervals changed.
///
/// # Arguments
///
/// - `&mut SceneTree` - Mutable retained scene tree.
/// - `NodeId` - Eager code rows column container (`code_col`).
/// - `(&str, CodeLang, f32)` - Tuple of `(code, code_lang, code_font_size)`.
/// - `(CodeThemePalette, CodeFindTheme)` - Tuple of `(eva, find_theme)`.
/// - `&CodeFindState` - Active find widget state.
/// - `&mut Vec<usize>` - Previously highlighted 0-based line indices (updated in place).
pub(crate) fn refresh_eager_code_find_highlights_in_tree(
    tree: &mut SceneTree,
    code_col: NodeId,
    code_spec: (&str, CodeLang, f32),
    palettes: (CodeThemePalette, CodeFindTheme),
    find_state: &CodeFindState,
    prev_highlighted_lines: &mut Vec<usize>,
) {
    let (code, code_lang, code_font_size): (&str, CodeLang, f32) = code_spec;
    let (eva, find_theme): (CodeThemePalette, CodeFindTheme) = palettes;
    let mut next_lines: Vec<usize> = Vec::new();
    if find_state.get_open() {
        for m in find_state.get_matches().iter() {
            let li: usize = m.get_line_index();
            if next_lines.last().copied() != Some(li) {
                next_lines.push(li);
            }
        }
    }
    if next_lines.is_empty() && prev_highlighted_lines.is_empty() {
        return;
    }
    let row_ids: Vec<NodeId> = tree.children_iter(code_col).collect();
    if row_ids.is_empty() {
        prev_highlighted_lines.clear();
        return;
    }
    let mono_cell_w: f32 = code_font_size * MONOSPACE_ADVANCE_RATIO;
    let mut base_span_style: Style = Style::default();
    base_span_style.get_mut_layout().set_flex_shrink(0.0);
    base_span_style
        .get_mut_text()
        .set_font_size(code_font_size)
        .set_line_height(1.62)
        .set_family(FontFamily::Monospace)
        .set_overflow(TextOverflow::Clip);
    let mut tok_state: CodeTokenizerState = CodeTokenizerState::default();
    let mut span_nodes: Vec<NodeId> = Vec::with_capacity(16);
    for (line_idx, line_text) in code
        .lines()
        .chain(code.is_empty().then_some(""))
        .enumerate()
    {
        if line_idx >= row_ids.len() {
            break;
        }
        let was_hl: bool = prev_highlighted_lines.binary_search(&line_idx).is_ok();
        let now_hl: bool = next_lines.binary_search(&line_idx).is_ok();
        let expanded_opt: Option<String> = if line_text.as_bytes().contains(&b'\t') {
            Some(line_text.replace('\t', "  "))
        } else {
            None
        };
        let expanded_line: &str = expanded_opt.as_deref().unwrap_or(line_text);
        let leading_spaces: usize = expanded_line
            .bytes()
            .take_while(|byte_val: &u8| *byte_val == CODE_BYTE_SPACE)
            .count();
        if !was_hl && !now_hl {
            let trimmed: &str = &expanded_line[leading_spaces..];
            if !trimmed.is_empty() && trimmed.len() <= 2_048 {
                scan_code_line_ranges_stateful(
                    trimmed,
                    code_lang,
                    &mut tok_state,
                    |_: usize, _: usize, _: CodeTokenKind| {},
                );
            }
            continue;
        }
        let intervals: Vec<(usize, usize, bool)> = if now_hl {
            collect_line_find_intervals(find_state, line_idx, 0, line_text, 2)
        } else {
            Vec::new()
        };
        let eff_leading: usize = build_code_line_spans_in_tree(
            tree,
            (expanded_line, leading_spaces, code_lang),
            &mut tok_state,
            (eva, base_span_style),
            (intervals.as_slice(), Some(find_theme)),
            &mut span_nodes,
        );
        let row_id: NodeId = row_ids[line_idx];
        let indent_px: f32 = (eff_leading as f32) * mono_cell_w;
        if let Some(row_n) = tree.get_node_mut(row_id) {
            let _: &mut LayoutStyle =
                row_n
                    .get_mut_style()
                    .get_mut_layout()
                    .set_padding(Edges::new(
                        0.0,
                        CODE_BODY_PAD_X,
                        0.0,
                        CODE_BODY_PAD_X + indent_px,
                    ));
        }
        let built_spans: Vec<NodeId> = take(&mut span_nodes);
        tree.replace_children(row_id, &built_spans);
        let dirty_layout: u16 = DIRTY_LAYOUT | DIRTY_SUBTREE_LAYOUT;
        tree.mark_dirty(row_id, dirty_layout | DIRTY_PAINT);
    }
    *prev_highlighted_lines = next_lines;
}

/// Scrolls a code block's vertical and horizontal scroll containers to center an active find match in view.
///
/// # Arguments
///
/// - `&SceneHandle` - Active scene handle.
/// - `NodeId` - Vertical scroll container handle.
/// - `NodeId` - Horizontal code scroll container handle.
/// - `&str` - Raw code buffer (used to measure target match column).
/// - `f32` - Monospace code font size in logical pixels.
/// - `CodeFindMatch` - Match to scroll into view.
pub(crate) fn scroll_code_match_into_view(
    scene: &SceneHandle,
    v_scroll_node: NodeId,
    h_scroll_node: NodeId,
    code: &str,
    code_font_size: f32,
    target: CodeFindMatch,
) {
    let line_h: f32 = (code_font_size * 1.62).max(20.0);
    let row_stride: f32 = line_h + CODE_LINE_GAP;
    let mono_cell_w: f32 = code_font_size * MONOSPACE_ADVANCE_RATIO;
    let match_col: usize = code
        .lines()
        .nth(target.get_line_index())
        .map(|raw_ln: &str| {
            let exp_start: usize = map_raw_byte_to_expanded(raw_ln, 2, target.get_start_byte());
            raw_ln
                .get(..target.get_start_byte().min(raw_ln.len()))
                .map(|prefix: &str| {
                    prefix
                        .chars()
                        .map(|c: char| {
                            if c == '\t' {
                                2
                            } else if c.is_ascii() {
                                1
                            } else {
                                2
                            }
                        })
                        .sum()
                })
                .unwrap_or(exp_start)
        })
        .unwrap_or(0);
    let on_scroll_cb: Option<EventHandler> = scene.with_write(
        |tree: &mut SceneTree| {
            let vp_h: f32 = tree
                .get_node(v_scroll_node)
                .map(|sn: &SceneNode| sn.get_layout_box().get_bounds().get_height())
                .unwrap_or(CODE_DEFAULT_MAX_HEIGHT);
            let target_y: f32 =
                ((target.get_line_index() as f32) * row_stride - vp_h * 0.35).max(0.0);
            if let Some(sn) = tree.get_node(v_scroll_node)
                && matches!(sn.get_kind(), NodeKind::ScrollView)
            {
                let cur_x: f32 = sn.get_layout_box().get_scroll_offset().get_x();
                tree.set_scroll_offset(v_scroll_node, Point::new(cur_x, target_y));
            }
            let h_vp_w: f32 = tree
                .get_node(h_scroll_node)
                .map(|sn: &SceneNode| sn.get_layout_box().get_bounds().get_width())
                .unwrap_or(320.0);
            let match_x: f32 = CODE_BODY_PAD_X + (match_col as f32) * mono_cell_w;
            if let Some(hn) = tree.get_node(h_scroll_node)
                && matches!(hn.get_kind(), NodeKind::ScrollView)
            {
                let cur_off: Point = hn.get_layout_box().get_scroll_offset();
                let next_x: f32 = if match_x < cur_off.get_x() + 24.0
                    || match_x > cur_off.get_x() + (h_vp_w - 48.0).max(40.0)
                {
                    (match_x - h_vp_w * 0.25).max(0.0)
                } else {
                    cur_off.get_x()
                };
                tree.set_scroll_offset(h_scroll_node, Point::new(next_x, cur_off.get_y()));
            }
            tree.get_node(v_scroll_node).and_then(|sn: &SceneNode| {
                sn.get_handlers()
                    .handler_for(&EventKind::Scroll(Point::default()))
            })
        },
        None,
    );
    if let Some(handler) = on_scroll_cb
        && let Ok(mut guard) = handler.try_borrow_mut()
    {
        let ev: Event = Event::new(v_scroll_node, EventKind::Scroll(Point::default()));
        (guard)(&ev);
    }
    Context::notify_frame_needed();
}

/// Inserts `child` directly before `before_node` inside `parent` without detaching or disposing existing sibling subtrees.
///
/// # Arguments
///
/// - `&mut SceneTree` - Mutable retained scene tree.
/// - `NodeId` - Parent container node handle.
/// - `NodeId` - Existing child handle before which `child` should appear.
/// - `NodeId` - Newly created child handle to insert.
fn insert_child_before_in_tree(
    tree: &mut SceneTree,
    parent: NodeId,
    before_node: NodeId,
    child: NodeId,
) {
    let mut kids: Vec<NodeId> = tree.children_vec(parent);
    if kids.contains(&child) {
        return;
    }
    if let Some(pos) = kids.iter().position(|cid: &NodeId| *cid == before_node) {
        kids.insert(pos, child);
    } else {
        kids.push(child);
    }
    let _: bool = tree.set_children_detached(parent, kids.as_slice());
    let dirty_layout: u16 = DIRTY_LAYOUT | DIRTY_SUBTREE_LAYOUT;
    tree.mark_dirty(parent, dirty_layout | DIRTY_PAINT);
}

/// Lazily mounts the code find bar into `scope_node` before `insert_before_node` on first activation and caches its handles.
///
/// # Arguments
///
/// - `&mut SceneTree` - Mutable retained scene tree.
/// - `&Cell<Option<CodeFindWidgetHandles>>` - Shared cache cell holding mounted handles once created.
/// - `(NodeId, NodeId)` - Tuple of `(scope_node, insert_before_node)`.
/// - `(SceneHandle, ThemeTokens)` - Shared scene handle and base theme tokens.
/// - `Signal<CodeFindState>` - Reactive find state signal.
/// - `(&CodeFindSearchCallback, &CodeFindRevealCallback)` - Borrowed search and reveal callbacks.
///
/// # Returns
///
/// - `CodeFindWidgetHandles` - Existing or newly mounted find widget handles.
fn ensure_code_find_bar_mounted_in_tree(
    sc_tree: &mut SceneTree,
    mounted_handles: &Cell<Option<CodeFindWidgetHandles>>,
    scope_nodes: (NodeId, NodeId),
    env: (SceneHandle, ThemeTokens),
    find_sig: Signal<CodeFindState>,
    callbacks: (&CodeFindSearchCallback, &CodeFindRevealCallback),
) -> CodeFindWidgetHandles {
    if let Some(existing) = mounted_handles.get() {
        return existing;
    }
    let (scope_node, insert_before_node): (NodeId, NodeId) = scope_nodes;
    let (scene, base_tokens): (SceneHandle, ThemeTokens) = env;
    let (run_search, on_reveal_match): (&CodeFindSearchCallback, &CodeFindRevealCallback) =
        callbacks;
    let built: CodeFindWidgetHandles = mount_code_find_bar_in_tree(
        sc_tree,
        scene,
        base_tokens,
        find_sig,
        Rc::clone(run_search),
        Rc::clone(on_reveal_match),
    );
    insert_child_before_in_tree(
        sc_tree,
        scope_node,
        insert_before_node,
        built.get_strip_node(),
    );
    mounted_handles.set(Some(built));
    built
}

/// Attaches the VS Code `Ctrl+F` / `Cmd+F` / `F3` / `Escape` keyboard shortcut scope to an inline code block, fullscreen modal, or diff viewer, lazily mounting the find bar on first activation for zero idle overhead.
///
/// # Arguments
///
/// - `&mut SceneTree` - Mutable retained scene tree.
/// - `(NodeId, NodeId, NodeId)` - Tuple of `(scope_node, code_col, insert_before_node)`.
/// - `(SceneHandle, ThemeTokens)` - Shared scene handle and base theme tokens.
/// - `Signal<CodeFindState>` - Reactive find state signal.
/// - `CodeFindSearchCallback` - Search evaluator callback.
/// - `CodeFindRevealCallback` - Match reveal/scroll callback.
/// - `CodeFindHostSignals` - Optional `(expand_signals, fullscreen_open_sig)`.
pub(crate) fn attach_code_find_shortcut_in_tree(
    tree: &mut SceneTree,
    nodes: (NodeId, NodeId, NodeId),
    env: (SceneHandle, ThemeTokens),
    find_sig: Signal<CodeFindState>,
    run_search: CodeFindSearchCallback,
    on_reveal_match: CodeFindRevealCallback,
    host_signals: CodeFindHostSignals,
) {
    let (scope_node, code_col, insert_before_node): (NodeId, NodeId, NodeId) = nodes;
    let (scene, base_tokens): (SceneHandle, ThemeTokens) = env;
    let (expand_signals, fullscreen_open_sig): CodeFindHostSignals = host_signals;
    let mounted_handles: Rc<Cell<Option<CodeFindWidgetHandles>>> = Rc::new(Cell::new(None));
    let on_find_shortcut: EventHandler = Rc::new(RefCell::new(move |ev: &Event| {
        let EventKind::KeyDown(code, mods) = *ev.get_kind() else {
            return;
        };
        let cmd_or_ctrl: bool = mods.get_ctrl() || mods.get_meta();
        if cmd_or_ctrl && matches!(code, KeyCode::Character('f' | 'F')) {
            if let Some((col_sig, prev_sig)) = expand_signals {
                let _: bool = col_sig.set_if_changed(false);
                let _: bool = prev_sig.set_if_changed(false);
            }
            let seeded: Option<String> =
                seed_query_from_selection(scene.get_selected_text_within(code_col));
            let mut st: CodeFindState = find_sig.get_untracked();
            let _: &mut CodeFindState = st.set_open(true);
            let next_val_opt: Option<String> = if let Some(seed_str) = seeded {
                let _: &mut CodeFindState = st.set_query(seed_str.clone()).set_active_index(0);
                Some(seed_str)
            } else {
                None
            };
            let res: CodeFindResult = run_search(st.get_query().as_str(), st.get_options());
            st.apply_search(res);
            let active_opt: Option<CodeFindMatch> = st.active_match();
            let st_snap: CodeFindState = st.clone();
            let _: bool = find_sig.set_if_changed(st);
            let live_theme: CodeFindTheme =
                CodeFindTheme::resolve(live_tokens_untracked(base_tokens));
            let cur_i18n: UiI18nStrings = UiI18nStrings::current();
            scene.with_write(
                |sc_tree: &mut SceneTree| {
                    let handles: CodeFindWidgetHandles = ensure_code_find_bar_mounted_in_tree(
                        sc_tree,
                        mounted_handles.as_ref(),
                        (scope_node, insert_before_node),
                        (scene.clone(), base_tokens),
                        find_sig,
                        (&run_search, &on_reveal_match),
                    );
                    sync_code_find_bar_in_tree(sc_tree, handles, &st_snap, live_theme, &cur_i18n);
                    focus_code_find_input_in_tree(
                        sc_tree,
                        handles.get_input_node(),
                        next_val_opt.as_deref(),
                    );
                },
                (),
            );
            if let Some(m) = active_opt {
                on_reveal_match(m);
            }
            return;
        }
        if code == KeyCode::F3 {
            let mut st: CodeFindState = find_sig.get_untracked();
            if !st.get_open() {
                let _: &mut CodeFindState = st.set_open(true);
                if st.get_query().is_empty() {
                    let st_snap: CodeFindState = st.clone();
                    let _: bool = find_sig.set_if_changed(st);
                    let live_theme: CodeFindTheme =
                        CodeFindTheme::resolve(live_tokens_untracked(base_tokens));
                    let cur_i18n: UiI18nStrings = UiI18nStrings::current();
                    scene.with_write(
                        |sc_tree: &mut SceneTree| {
                            let handles: CodeFindWidgetHandles =
                                ensure_code_find_bar_mounted_in_tree(
                                    sc_tree,
                                    mounted_handles.as_ref(),
                                    (scope_node, insert_before_node),
                                    (scene.clone(), base_tokens),
                                    find_sig,
                                    (&run_search, &on_reveal_match),
                                );
                            sync_code_find_bar_in_tree(
                                sc_tree, handles, &st_snap, live_theme, &cur_i18n,
                            );
                            focus_code_find_input_in_tree(sc_tree, handles.get_input_node(), None);
                        },
                        (),
                    );
                    return;
                }
                let res: CodeFindResult = run_search(st.get_query().as_str(), st.get_options());
                st.apply_search(res);
            } else {
                let _: Option<CodeFindMatch> = if mods.get_shift() {
                    st.step_prev()
                } else {
                    st.step_next()
                };
            }
            let active_opt: Option<CodeFindMatch> = st.active_match();
            let st_snap: CodeFindState = st.clone();
            let _: bool = find_sig.set_if_changed(st);
            let live_theme: CodeFindTheme =
                CodeFindTheme::resolve(live_tokens_untracked(base_tokens));
            let cur_i18n: UiI18nStrings = UiI18nStrings::current();
            scene.with_write(
                |sc_tree: &mut SceneTree| {
                    let handles: CodeFindWidgetHandles = ensure_code_find_bar_mounted_in_tree(
                        sc_tree,
                        mounted_handles.as_ref(),
                        (scope_node, insert_before_node),
                        (scene.clone(), base_tokens),
                        find_sig,
                        (&run_search, &on_reveal_match),
                    );
                    sync_code_find_bar_in_tree(sc_tree, handles, &st_snap, live_theme, &cur_i18n);
                },
                (),
            );
            if let Some(m) = active_opt {
                on_reveal_match(m);
            }
            return;
        }
        if code == KeyCode::Escape {
            let mut st: CodeFindState = find_sig.get_untracked();
            if st.get_open() {
                let _: &mut CodeFindState = st.set_open(false);
                let _: bool = find_sig.set_if_changed(st);
                scene.with_write(
                    |sc_tree: &mut SceneTree| {
                        let _: Vec<(EventHandler, Event)> = sc_tree.update_focus(None);
                    },
                    (),
                );
            } else if let Some(fs_sig) = fullscreen_open_sig {
                let _: bool = fs_sig.set_if_changed(false);
            }
        }
    }));
    if let Some(sn) = tree.get_node_mut(scope_node) {
        sn.get_mut_interaction().set_find_scope(true);
        sn.get_mut_handlers()
            .set_on_key_down(Some(on_find_shortcut));
    }
}

/// Builds a single `CanvasCaching::RetainedStatic` syntax-highlighted code row when text selection and find highlights are inactive, avoiding per-token `SceneNode` and `String` overhead.
///
/// # Arguments
///
/// - `&mut SceneTree` - Mutable retained scene tree.
/// - `&Rc<CodeBlockVirtualIndex>` - Shared virtual code index.
/// - `(usize, CodeTokenizerState, CodeThemePalette)` - Tuple of `(line_idx, start_state, eva_palette)`.
/// - `(f32, f32, f32, f32)` - Tuple of `(code_font_size, line_h, mono_cell_w, row_width)`.
///
/// # Returns
///
/// - `NodeId` - Mounted single-node retained canvas code row handle.
fn create_code_virtual_canvas_row_in_tree(
    tree: &mut SceneTree,
    index: &Rc<CodeBlockVirtualIndex>,
    line_meta: (usize, CodeTokenizerState, CodeThemePalette),
    metrics: (f32, f32, f32, f32),
) -> NodeId {
    let (line_idx, start_state, eva): (usize, CodeTokenizerState, CodeThemePalette) = line_meta;
    let (code_font_size, line_h, mono_cell_w, row_width): (f32, f32, f32, f32) = metrics;
    let mut row_st: Style = style! {
        Text::SelectMode(TextSelectMode::None)
    };
    let _: &mut LayoutStyle = row_st
        .get_mut_layout()
        .set_width(Length::Number(row_width))
        .set_min_width(Length::Percent(100.0))
        .set_height(Length::Number(line_h))
        .set_flex_shrink(0.0);
    let idx_ref: Rc<CodeBlockVirtualIndex> = Rc::clone(index);
    let painter: CanvasDrawCallback = Rc::new(RefCell::new(
        move |bounds: Rect, display_list: &mut DisplayList| {
            let raw_line: &str = idx_ref.line_text(line_idx);
            let expanded_opt: Option<String> = if raw_line.as_bytes().contains(&b'\t') {
                Some(raw_line.replace('\t', "  "))
            } else {
                None
            };
            let expanded_line: &str = expanded_opt.as_deref().unwrap_or(raw_line);
            let leading_spaces: usize = expanded_line
                .bytes()
                .take_while(|byte_val: &u8| *byte_val == CODE_BYTE_SPACE)
                .count();
            let trimmed_line: &str = &expanded_line[leading_spaces..];
            if trimmed_line.is_empty() {
                return;
            }
            let mut base_text_style: TextStyle = TextStyle::default();
            let _: &mut TextStyle = base_text_style
                .set_font_size(code_font_size)
                .set_line_height(1.62)
                .set_family(FontFamily::Monospace)
                .set_overflow(TextOverflow::Clip);
            let mut cursor_x: f32 =
                bounds.get_x() + CODE_BODY_PAD_X + (leading_spaces as f32) * mono_cell_w;
            let row_y: f32 = bounds.get_y();
            let row_h: f32 = bounds.get_height().max(line_h);
            if trimmed_line.len() > 2_048 {
                let mut sp_style: TextStyle = base_text_style;
                let _: &mut TextStyle = sp_style.set_color(eva.get_foreground());
                let seg_w: f32 = if trimmed_line.is_ascii() {
                    (trimmed_line.len() as f32) * mono_cell_w
                } else {
                    DeterministicTextMeasurer
                        .measure_size(trimmed_line, sp_style, None)
                        .get_width()
                };
                display_list.push(DrawCommand::TextRun {
                    rect: Rect::new(cursor_x, row_y, seg_w.ceil() + 2.0, row_h),
                    text: trimmed_line.to_string(),
                    style: sp_style,
                });
                return;
            }
            let mut tok_state: CodeTokenizerState = start_state;
            let mut pending: Option<(usize, usize, Color, FontWeight, bool)> = None;
            let code_lang: CodeLang = idx_ref.lang;
            scan_code_line_ranges_stateful(
                trimmed_line,
                code_lang,
                &mut tok_state,
                |start: usize, end: usize, kind: CodeTokenKind| {
                    let (fg, weight): (Color, FontWeight) = eva.token_style(kind);
                    let is_italic: bool = CodeThemePalette::token_is_italic(kind);
                    if let Some((p_start, p_end, p_fg, p_weight, p_italic)) = pending {
                        let is_plain_spaces: bool = kind == CodeTokenKind::Plain
                            && trimmed_line[start..end]
                                .bytes()
                                .all(|b: u8| b == CODE_BYTE_SPACE);
                        if p_end == start
                            && (is_plain_spaces
                                || (p_fg == fg && p_weight == weight && p_italic == is_italic))
                        {
                            pending = Some((p_start, end, p_fg, p_weight, p_italic));
                            return;
                        }
                        let seg: &str = &trimmed_line[p_start..p_end];
                        let mut sp_style: TextStyle = base_text_style;
                        let _: &mut TextStyle = sp_style
                            .set_weight(p_weight)
                            .set_italic(p_italic)
                            .set_color(p_fg);
                        let seg_w: f32 = if seg.is_ascii() {
                            (seg.len() as f32) * mono_cell_w
                        } else {
                            DeterministicTextMeasurer
                                .measure_size(seg, sp_style, None)
                                .get_width()
                        };
                        display_list.push(DrawCommand::TextRun {
                            rect: Rect::new(cursor_x, row_y, seg_w.ceil() + 2.0, row_h),
                            text: seg.to_string(),
                            style: sp_style,
                        });
                        cursor_x += seg_w;
                    }
                    pending = Some((start, end, fg, weight, is_italic));
                },
            );
            if let Some((p_start, p_end, p_fg, p_weight, p_italic)) = pending {
                let seg: &str = &trimmed_line[p_start..p_end];
                let mut sp_style: TextStyle = base_text_style;
                let _: &mut TextStyle = sp_style
                    .set_weight(p_weight)
                    .set_italic(p_italic)
                    .set_color(p_fg);
                let seg_w: f32 = if seg.is_ascii() {
                    (seg.len() as f32) * mono_cell_w
                } else {
                    DeterministicTextMeasurer
                        .measure_size(seg, sp_style, None)
                        .get_width()
                };
                display_list.push(DrawCommand::TextRun {
                    rect: Rect::new(cursor_x, row_y, seg_w.ceil() + 2.0, row_h),
                    text: seg.to_string(),
                    style: sp_style,
                });
            }
        },
    ));
    tree.create_canvas_with_caching(row_st, CanvasCaching::RetainedStatic, painter)
}

/// Materializes syntax-highlighted code rows and optional line-number gutter rows for `[start_line..end_line)` using `index`'s 64-line tokenizer checkpoints.
///
/// # Arguments
///
/// - `&mut SceneTree` - Mutable retained scene tree.
/// - `&CodeBlockVirtualIndex` - Indexed source code and lazy tokenizer checkpoint table.
/// - `CodeThemePalette` - Resolved Eva Light/Dark Bold palette.
/// - `(bool, f32, usize, usize)` - Tuple of `(show_nums, code_font_size, start_line, end_line)`.
///
/// # Returns
///
/// - `(Vec<NodeId>, Vec<NodeId>)` - Parallel `(gutter_nodes, code_nodes)` for the requested visible slice.
#[cfg(test)]
pub(crate) fn build_code_virtual_window_in_tree(
    tree: &mut SceneTree,
    index: &CodeBlockVirtualIndex,
    eva: CodeThemePalette,
    opts: (bool, f32, usize, usize),
) -> (Vec<NodeId>, Vec<NodeId>) {
    build_code_virtual_window_with_find_in_tree(tree, index, eva, opts, None)
}

/// Materializes syntax-highlighted code rows and optional line-number gutter rows for `[start_line..end_line)` using retained static canvas rows when text selection and find highlights are inactive.
///
/// # Arguments
///
/// - `&mut SceneTree` - Mutable retained scene tree.
/// - `&Rc<CodeBlockVirtualIndex>` - Shared indexed source code and lazy tokenizer checkpoint table.
/// - `CodeThemePalette` - Resolved Eva Light/Dark Bold palette.
/// - `(bool, f32, usize, usize, TextSelectMode)` - Tuple of `(show_nums, code_font_size, start_line, end_line, select_mode)`.
/// - `Option<(&CodeFindState, CodeFindTheme)>` - Optional active find state and theme for match span highlighting.
///
/// # Returns
///
/// - `(Vec<NodeId>, Vec<NodeId>)` - Parallel `(gutter_nodes, code_nodes)` for the requested visible slice.
fn build_code_virtual_window_optimized_in_tree(
    tree: &mut SceneTree,
    index: &Rc<CodeBlockVirtualIndex>,
    eva: CodeThemePalette,
    opts: (bool, f32, usize, usize, TextSelectMode),
    find_highlight: Option<(&CodeFindState, CodeFindTheme)>,
) -> (Vec<NodeId>, Vec<NodeId>) {
    let (show_nums, code_font_size, start_line, raw_end, select_mode): (
        bool,
        f32,
        usize,
        usize,
        TextSelectMode,
    ) = opts;
    if select_mode != TextSelectMode::None {
        return build_code_virtual_window_with_find_in_tree(
            tree,
            index.as_ref(),
            eva,
            (show_nums, code_font_size, start_line, raw_end),
            find_highlight,
        );
    }
    let total_lines: usize = index.line_count();
    let end_line: usize = raw_end.min(total_lines);
    if start_line >= end_line {
        return (Vec::new(), Vec::new());
    }
    let mono_cell_w: f32 = code_font_size * MONOSPACE_ADVANCE_RATIO;
    let line_h: f32 = (code_font_size * 1.62).max(20.0);
    let mut base_span_style: Style = Style::default();
    base_span_style.get_mut_layout().set_flex_shrink(0.0);
    base_span_style
        .get_mut_text()
        .set_font_size(code_font_size)
        .set_line_height(1.62)
        .set_family(FontFamily::Monospace)
        .set_overflow(TextOverflow::Clip);
    let mut base_gutter_text_style: Style = style! {
        Text::SelectMode(TextSelectMode::None)
    };
    base_gutter_text_style
        .get_mut_layout()
        .set_width(Length::Percent(100.0))
        .set_height(Length::Number(line_h))
        .set_flex_shrink(0.0)
        .set_padding(Edges::new(
            0.0,
            CODE_GUTTER_PAD_RIGHT,
            0.0,
            CODE_GUTTER_PAD_LEFT,
        ));
    base_gutter_text_style
        .get_mut_text()
        .set_font_size((code_font_size - 1.0).max(10.5))
        .set_line_height(1.62)
        .set_family(FontFamily::Monospace)
        .set_align(TextAlign::Right)
        .set_color(eva.get_line_number())
        .set_overflow(TextOverflow::Clip);
    let mut base_code_row_style: Style = Style::default();
    base_code_row_style
        .get_mut_layout()
        .set_flex_direction(FlexDirection::Row)
        .set_min_width(Length::Percent(100.0))
        .set_height(Length::Number(line_h))
        .set_flex_shrink(0.0)
        .set_align_items(AlignItems::Center);
    base_code_row_style
        .get_mut_paint()
        .set_background(Some(COLOR_TRANSPARENT));
    let count: usize = end_line - start_line;
    let mut gutter_nodes: Vec<NodeId> = if show_nums {
        Vec::with_capacity(count)
    } else {
        Vec::new()
    };
    let mut code_nodes: Vec<NodeId> = Vec::with_capacity(count);
    let mut span_nodes: Vec<NodeId> = Vec::with_capacity(16);
    let mut tok_state: CodeTokenizerState = index.state_at_line(start_line);
    let code_lang: CodeLang = index.lang;
    for line_idx in start_line..end_line {
        let line_no: usize = line_idx + 1;
        let line_text: &str = index.line_text(line_idx);
        let intervals: Vec<(usize, usize, bool)> = find_highlight
            .map(|(st, _): (&CodeFindState, CodeFindTheme)| {
                collect_line_find_intervals(st, line_idx, 0, line_text, 2)
            })
            .unwrap_or_default();
        if intervals.is_empty() {
            let line_start_state: CodeTokenizerState = tok_state;
            let mut cols: usize = 0;
            for ch in line_text.chars() {
                cols += if ch == '\t' || !ch.is_ascii() { 2 } else { 1 };
            }
            let row_w: f32 = CODE_BODY_PAD_X * 2.0 + (cols as f32) * mono_cell_w;
            let trimmed: &str = line_text.trim_start_matches([' ', '\t']);
            if !trimmed.is_empty() && trimmed.len() <= 2_048 {
                scan_code_line_ranges_stateful(
                    trimmed,
                    code_lang,
                    &mut tok_state,
                    |_: usize, _: usize, _: CodeTokenKind| {},
                );
            }
            let code_row: NodeId = create_code_virtual_canvas_row_in_tree(
                tree,
                index,
                (line_idx, line_start_state, eva),
                (code_font_size, line_h, mono_cell_w, row_w),
            );
            code_nodes.push(code_row);
        } else {
            let expanded_opt: Option<String> = if line_text.as_bytes().contains(&b'\t') {
                Some(line_text.replace('\t', "  "))
            } else {
                None
            };
            let expanded_line: &str = expanded_opt.as_deref().unwrap_or(line_text);
            let leading_spaces: usize = expanded_line
                .bytes()
                .take_while(|byte_val: &u8| *byte_val == CODE_BYTE_SPACE)
                .count();
            let eff_leading: usize = build_code_line_spans_in_tree(
                tree,
                (expanded_line, leading_spaces, code_lang),
                &mut tok_state,
                (eva, base_span_style),
                (
                    intervals.as_slice(),
                    find_highlight.map(|(_, ft): (&CodeFindState, CodeFindTheme)| ft),
                ),
                &mut span_nodes,
            );
            let indent_px: f32 = (eff_leading as f32) * mono_cell_w;
            let mut code_row_style: Style = base_code_row_style;
            code_row_style.get_mut_layout().set_padding(Edges::new(
                0.0,
                CODE_BODY_PAD_X,
                0.0,
                CODE_BODY_PAD_X + indent_px,
            ));
            let code_row: NodeId = tree.create_node(NodeKind::View, code_row_style);
            tree.append_children(code_row, &span_nodes);
            code_nodes.push(code_row);
        }
        if show_nums {
            let gutter_text: NodeId = tree.create_node(
                NodeKind::Text(format_usize_fast(line_no)),
                base_gutter_text_style,
            );
            gutter_nodes.push(gutter_text);
        }
    }
    (gutter_nodes, code_nodes)
}

/// Materializes syntax-highlighted code rows and optional line-number gutter rows for `[start_line..end_line)` with optional live VS Code find-match highlights.
///
/// # Arguments
///
/// - `&mut SceneTree` - Mutable retained scene tree.
/// - `&CodeBlockVirtualIndex` - Indexed source code and lazy tokenizer checkpoint table.
/// - `CodeThemePalette` - Resolved Eva Light/Dark Bold palette.
/// - `(bool, f32, usize, usize)` - Tuple of `(show_nums, code_font_size, start_line, end_line)`.
/// - `Option<(&CodeFindState, CodeFindTheme)>` - Optional active find state and theme for match span highlighting.
///
/// # Returns
///
/// - `(Vec<NodeId>, Vec<NodeId>)` - Parallel `(gutter_nodes, code_nodes)` for the requested visible slice.
pub(crate) fn build_code_virtual_window_with_find_in_tree(
    tree: &mut SceneTree,
    index: &CodeBlockVirtualIndex,
    eva: CodeThemePalette,
    opts: (bool, f32, usize, usize),
    find_highlight: Option<(&CodeFindState, CodeFindTheme)>,
) -> (Vec<NodeId>, Vec<NodeId>) {
    let (show_nums, code_font_size, start_line, raw_end): (bool, f32, usize, usize) = opts;
    let total_lines: usize = index.line_count();
    let end_line: usize = raw_end.min(total_lines);
    if start_line >= end_line {
        return (Vec::new(), Vec::new());
    }
    let mono_cell_w: f32 = code_font_size * MONOSPACE_ADVANCE_RATIO;
    let line_h: f32 = (code_font_size * 1.62).max(20.0);
    let mut base_span_style: Style = Style::default();
    base_span_style.get_mut_layout().set_flex_shrink(0.0);
    base_span_style
        .get_mut_text()
        .set_font_size(code_font_size)
        .set_line_height(1.62)
        .set_family(FontFamily::Monospace)
        .set_overflow(TextOverflow::Clip);
    let mut base_gutter_row_style: Style = style! {
        Text::SelectMode(TextSelectMode::None)
    };
    base_gutter_row_style
        .get_mut_layout()
        .set_flex_direction(FlexDirection::Row)
        .set_width(Length::Percent(100.0))
        .set_height(Length::Number(line_h))
        .set_flex_shrink(0.0)
        .set_padding(Edges::new(
            0.0,
            CODE_GUTTER_PAD_RIGHT,
            0.0,
            CODE_GUTTER_PAD_LEFT,
        ))
        .set_justify_content(JustifyContent::End)
        .set_align_items(AlignItems::Center);
    base_gutter_row_style
        .get_mut_paint()
        .set_background(Some(COLOR_TRANSPARENT));
    let mut base_gutter_text_style: Style = style! {
        Text::SelectMode(TextSelectMode::None)
    };
    base_gutter_text_style
        .get_mut_text()
        .set_font_size((code_font_size - 1.0).max(10.5))
        .set_family(FontFamily::Monospace)
        .set_color(eva.get_line_number())
        .set_overflow(TextOverflow::Clip);
    let mut base_code_row_style: Style = Style::default();
    base_code_row_style
        .get_mut_layout()
        .set_flex_direction(FlexDirection::Row)
        .set_min_width(Length::Percent(100.0))
        .set_height(Length::Number(line_h))
        .set_flex_shrink(0.0)
        .set_align_items(AlignItems::Center);
    base_code_row_style
        .get_mut_paint()
        .set_background(Some(COLOR_TRANSPARENT));
    let count: usize = end_line - start_line;
    let mut gutter_nodes: Vec<NodeId> = if show_nums {
        Vec::with_capacity(count)
    } else {
        Vec::new()
    };
    let mut code_nodes: Vec<NodeId> = Vec::with_capacity(count);
    let mut span_nodes: Vec<NodeId> = Vec::with_capacity(16);
    let mut tok_state: CodeTokenizerState = index.state_at_line(start_line);
    let code_lang: CodeLang = index.lang;
    for line_idx in start_line..end_line {
        let line_no: usize = line_idx + 1;
        let line_text: &str = index.line_text(line_idx);
        let expanded_opt: Option<String> = if line_text.as_bytes().contains(&b'\t') {
            Some(line_text.replace('\t', "  "))
        } else {
            None
        };
        let expanded_line: &str = expanded_opt.as_deref().unwrap_or(line_text);
        let leading_spaces: usize = expanded_line
            .bytes()
            .take_while(|byte_val: &u8| *byte_val == CODE_BYTE_SPACE)
            .count();
        let intervals: Vec<(usize, usize, bool)> = find_highlight
            .map(|(st, _): (&CodeFindState, CodeFindTheme)| {
                collect_line_find_intervals(st, line_idx, 0, line_text, 2)
            })
            .unwrap_or_default();
        let eff_leading: usize = build_code_line_spans_in_tree(
            tree,
            (expanded_line, leading_spaces, code_lang),
            &mut tok_state,
            (eva, base_span_style),
            (
                intervals.as_slice(),
                find_highlight.map(|(_, ft): (&CodeFindState, CodeFindTheme)| ft),
            ),
            &mut span_nodes,
        );
        let indent_px: f32 = (eff_leading as f32) * mono_cell_w;
        let mut code_row_style: Style = base_code_row_style;
        code_row_style.get_mut_layout().set_padding(Edges::new(
            0.0,
            CODE_BODY_PAD_X,
            0.0,
            CODE_BODY_PAD_X + indent_px,
        ));
        let code_row: NodeId = tree.create_node(NodeKind::View, code_row_style);
        tree.append_children(code_row, &span_nodes);
        code_nodes.push(code_row);
        if show_nums {
            let gutter_row: NodeId = tree.create_node(NodeKind::View, base_gutter_row_style);
            let gutter_text: NodeId = tree.create_node(
                NodeKind::Text(format_usize_fast(line_no)),
                base_gutter_text_style,
            );
            tree.append_child(gutter_row, gutter_text);
            gutter_nodes.push(gutter_row);
        }
    }
    (gutter_nodes, code_nodes)
}

/// Returns whether the materialized virtual code window `[cur_start, cur_end)` must shift for the given scroll position and viewport height.
///
/// # Arguments
///
/// - `(usize, usize)` - Currently materialized half-open `[cur_start, cur_end)` line window.
/// - `f32` - Current vertical scroll offset in logical pixels.
/// - `f32` - Measured scroll viewport height in logical pixels.
/// - `f32` - Uniform row stride (`line_height + row_gap`) in logical pixels.
/// - `usize` - Total logical line count in the code block.
///
/// # Returns
///
/// - `bool` - `true` when the visible viewport approaches or exits the buffered window edges.
#[must_use]
pub(crate) fn code_virtual_window_needs_update(
    cur_range: (usize, usize),
    scroll_y: f32,
    viewport_h: f32,
    row_stride: f32,
    total_lines: usize,
) -> bool {
    let (cur_start, cur_end): (usize, usize) = cur_range;
    if total_lines == 0 {
        return false;
    }
    if cur_start >= cur_end {
        return true;
    }
    let safe_stride: f32 = row_stride.max(1.0);
    let first_vis: usize = (scroll_y.max(0.0) / safe_stride).floor() as usize;
    let vis_count: usize = if viewport_h > 1.0 {
        (viewport_h / safe_stride).ceil() as usize
    } else {
        CODE_VIRTUAL_DEFAULT_VISIBLE_LINES
    };
    let vis_end: usize = (first_vis + vis_count).min(total_lines);
    let needs_top: bool =
        cur_start > 0 && first_vis < cur_start.saturating_add(CODE_VIRTUAL_HYSTERESIS_MARGIN_LINES);
    let needs_bot: bool = cur_end < total_lines
        && vis_end.saturating_add(CODE_VIRTUAL_HYSTERESIS_MARGIN_LINES) > cur_end;
    needs_top || needs_bot
}

/// Mounts a virtualized VS Code-style split code body backed by `CodeBlockVirtualIndex` with live VS Code find-match highlighting.
///
/// # Arguments
///
/// - `&mut SceneTree` - Mutable retained scene tree.
/// - `&Context` - Active UI context for scroll-event scene updates.
/// - `NodeId` - Enclosing vertical `ScrollView` handle receiving scroll events.
/// - `Rc<CodeBlockVirtualIndex>` - Shared virtual line index and 64-line tokenizer checkpoints.
/// - `CodeThemePalette` - Resolved Eva palette.
/// - `(f32, bool, TextSelectMode, bool, f32, f32)` - Tuple of `(gutter_w, show_nums, select_mode, fill_height, code_font_size, viewport_h)`.
/// - `Option<(Signal<CodeFindState>, ThemeTokens)>` - Optional live find state signal and base theme tokens.
///
/// # Returns
///
/// - `(NodeId, NodeId, NodeId)` - Mounted `(body_row, code_h_scroll, code_col)` handles.
pub(crate) fn mount_code_virtual_body_with_find_in_tree(
    tree: &mut SceneTree,
    ctx: &Context,
    scroll_node: NodeId,
    index: Rc<CodeBlockVirtualIndex>,
    eva: CodeThemePalette,
    opts: (f32, bool, TextSelectMode, bool, f32, f32),
    find_hook: Option<(Signal<CodeFindState>, ThemeTokens)>,
) -> (NodeId, NodeId, NodeId) {
    let (gutter_w, show_nums, select_mode, fill_height, code_font_size, viewport_h): (
        f32,
        bool,
        TextSelectMode,
        bool,
        f32,
        f32,
    ) = opts;
    let line_h: f32 = (code_font_size * 1.62).max(20.0);
    let row_stride: f32 = line_h + CODE_LINE_GAP;
    let total_lines: usize = index.line_count();
    let (init_start, init_end): (usize, usize) = index.visible_range(0.0, viewport_h, row_stride);
    let (init_gutter_nodes, init_code_nodes): (Vec<NodeId>, Vec<NodeId>) =
        build_code_virtual_window_optimized_in_tree(
            tree,
            &index,
            eva,
            (show_nums, code_font_size, init_start, init_end, select_mode),
            None,
        );
    let top_h: f32 = (init_start as f32) * row_stride;
    let bot_h: f32 = (total_lines.saturating_sub(init_end) as f32) * row_stride;
    let make_spacer: fn(&mut SceneTree, f32) -> NodeId =
        |tree_ref: &mut SceneTree, height_px: f32| -> NodeId {
            let mut st: Style = Style::default();
            st.get_mut_layout()
                .set_width(Length::Percent(100.0))
                .set_height(Length::Number(height_px))
                .set_flex_shrink(0.0);
            tree_ref.create_view(st)
        };
    let mut body_row_st: Style = Style::default();
    body_row_st
        .get_mut_layout()
        .set_flex_direction(FlexDirection::Row)
        .set_width(Length::Percent(100.0))
        .set_flex_shrink(0.0)
        .set_align_items(AlignItems::Stretch);
    if fill_height {
        body_row_st
            .get_mut_layout()
            .set_min_height(Length::Percent(100.0));
    }
    let body_row: NodeId = tree.create_view(body_row_st);
    let mut code_h_st: Style = style! {
        Text::SelectMode(select_mode)
    };
    code_h_st
        .get_mut_layout()
        .set_flex_direction(FlexDirection::Column)
        .set_flex_grow(1.0)
        .set_flex_shrink(1.0)
        .set_min_width(Length::Number(0.0))
        .set_align_items(AlignItems::Start)
        .set_padding(Edges::new(CODE_BODY_PAD_Y, 0.0, CODE_BODY_PAD_Y, 0.0));
    if fill_height {
        code_h_st
            .get_mut_layout()
            .set_min_height(Length::Percent(100.0));
    }
    let code_h_scroll: NodeId = tree.create_scroll_view(code_h_st);
    let mut code_col_st: Style = style! {
        Text::SelectMode(select_mode)
    };
    code_col_st
        .get_mut_layout()
        .set_flex_direction(FlexDirection::Column)
        .set_min_width(Length::Percent(100.0))
        .set_align_items(AlignItems::Stretch)
        .set_flex_shrink(0.0)
        .set_row_gap(0.0)
        .set_column_gap(0.0);
    let code_col: NodeId = tree.create_view(code_col_st);
    let code_top_spacer: NodeId = make_spacer(tree, top_h);
    let mut code_win_st: Style = style! {
        Text::SelectMode(select_mode)
    };
    code_win_st
        .get_mut_layout()
        .set_flex_direction(FlexDirection::Column)
        .set_min_width(Length::Percent(100.0))
        .set_align_items(AlignItems::Stretch)
        .set_flex_shrink(0.0)
        .set_row_gap(CODE_LINE_GAP)
        .set_column_gap(0.0);
    let code_win_host: NodeId = tree.create_view(code_win_st);
    if !init_code_nodes.is_empty() {
        tree.append_children(code_win_host, &init_code_nodes);
    }
    let code_bot_spacer: NodeId = make_spacer(tree, bot_h);
    tree.append_children(code_col, &[code_top_spacer, code_win_host, code_bot_spacer]);
    tree.append_child(code_h_scroll, code_col);
    let gutter_slots: Option<(NodeId, NodeId, NodeId)> = if show_nums {
        let mut gutter_col_st: Style = style! {
            Text::SelectMode(TextSelectMode::None)
        };
        gutter_col_st
            .get_mut_layout()
            .set_flex_direction(FlexDirection::Column)
            .set_width(Length::Number(gutter_w))
            .set_flex_shrink(0.0)
            .set_padding(Edges::new(CODE_BODY_PAD_Y, 0.0, CODE_BODY_PAD_Y, 0.0))
            .set_row_gap(0.0)
            .set_column_gap(0.0);
        let gutter_col: NodeId = tree.create_view(gutter_col_st);
        let gutter_top_spacer: NodeId = make_spacer(tree, top_h);
        let mut gutter_win_st: Style = style! {
            Text::SelectMode(TextSelectMode::None)
        };
        gutter_win_st
            .get_mut_layout()
            .set_flex_direction(FlexDirection::Column)
            .set_width(Length::Percent(100.0))
            .set_flex_shrink(0.0)
            .set_row_gap(CODE_LINE_GAP)
            .set_column_gap(0.0);
        let gutter_win_host: NodeId = tree.create_view(gutter_win_st);
        if !init_gutter_nodes.is_empty() {
            tree.append_children(gutter_win_host, &init_gutter_nodes);
        }
        let gutter_bot_spacer: NodeId = make_spacer(tree, bot_h);
        tree.append_children(
            gutter_col,
            &[gutter_top_spacer, gutter_win_host, gutter_bot_spacer],
        );
        let mut div_st: Style = style! {
            Text::SelectMode(TextSelectMode::None)
        };
        div_st
            .get_mut_layout()
            .set_width(Length::Number(1.0))
            .set_flex_shrink(0.0);
        div_st
            .get_mut_paint()
            .set_background(Some(eva.get_border().with_alpha(140)));
        let gutter_div: NodeId = tree.create_view(div_st);
        attach_code_gutter_h_scroll_forwarder(
            tree,
            ctx.get_scene().downgrade(),
            &[gutter_col, gutter_div],
            code_h_scroll,
        );
        tree.append_children(body_row, &[gutter_col, gutter_div, code_h_scroll]);
        Some((gutter_top_spacer, gutter_win_host, gutter_bot_spacer))
    } else {
        tree.append_child(body_row, code_h_scroll);
        None
    };
    let active_range: Rc<Cell<(usize, usize)>> = Rc::new(Cell::new((init_start, init_end)));
    let mounted_code_rows: Rc<RefCell<Vec<NodeId>>> = Rc::new(RefCell::new(init_code_nodes));
    let mounted_gutter_rows: Rc<RefCell<Vec<NodeId>>> = Rc::new(RefCell::new(init_gutter_nodes));
    let prev_spacers: Rc<Cell<(f32, f32)>> = Rc::new(Cell::new((top_h, bot_h)));
    let scroll_scene: SceneHandle = ctx.get_scene().clone();
    let scroll_index: Rc<CodeBlockVirtualIndex> = Rc::clone(&index);
    let active_range_scroll: Rc<Cell<(usize, usize)>> = Rc::clone(&active_range);
    let mounted_code_scroll: Rc<RefCell<Vec<NodeId>>> = Rc::clone(&mounted_code_rows);
    let mounted_gutter_scroll: Rc<RefCell<Vec<NodeId>>> = Rc::clone(&mounted_gutter_rows);
    let on_virtual_scroll: EventHandler = Rc::new(RefCell::new(move |_ev: &Event| {
        let (scroll_y, measured_h): (f32, f32) = scroll_scene.with_read(
            |scene_tree: &SceneTree| {
                scene_tree
                    .get_node(scroll_node)
                    .map(|sn: &SceneNode| {
                        let lb: &LayoutBox = sn.layout_box_ref();
                        let h: f32 = lb.get_bounds().get_height();
                        (
                            lb.get_scroll_offset().get_y().max(0.0),
                            if h > 1.0 { h } else { viewport_h },
                        )
                    })
                    .unwrap_or((0.0, viewport_h))
            },
            (0.0, viewport_h),
        );
        let (cur_start, cur_end): (usize, usize) = active_range_scroll.get();
        let line_total: usize = scroll_index.line_count();
        if !code_virtual_window_needs_update(
            (cur_start, cur_end),
            scroll_y,
            measured_h,
            row_stride,
            line_total,
        ) {
            return;
        }
        let (next_start, next_end): (usize, usize) =
            scroll_index.visible_range(scroll_y, measured_h, row_stride);
        if next_start == cur_start && next_end == cur_end {
            return;
        }
        let find_snap: Option<(CodeFindState, CodeFindTheme)> =
            find_hook.and_then(|(f_sig, f_tok): (Signal<CodeFindState>, ThemeTokens)| {
                let has_active_matches: bool = f_sig
                    .with_ref(|st: &CodeFindState| st.get_open() && !st.get_matches().is_empty());
                if !has_active_matches {
                    return None;
                }
                f_sig.try_get_untracked().map(|st: CodeFindState| {
                    (st, CodeFindTheme::resolve(live_tokens_untracked(f_tok)))
                })
            });
        let find_ref: Option<(&CodeFindState, CodeFindTheme)> = find_snap
            .as_ref()
            .map(|(st, ft): &(CodeFindState, CodeFindTheme)| (st, *ft));
        let cur_eva: CodeThemePalette = find_hook
            .map(|(_, f_tok): (Signal<CodeFindState>, ThemeTokens)| {
                CodeThemePalette::resolve(live_tokens_untracked(f_tok).get_mode())
            })
            .unwrap_or(eva);
        scroll_scene.with_write(
            |scene_tree: &mut SceneTree| {
                let overlap_start: usize = cur_start.max(next_start);
                let overlap_end: usize = cur_end.min(next_end);
                let next_count: usize = next_end.saturating_sub(next_start);
                let mut next_codes: Vec<NodeId> = Vec::with_capacity(next_count);
                let mut next_gutters: Vec<NodeId> = if show_nums {
                    Vec::with_capacity(next_count)
                } else {
                    Vec::new()
                };
                if overlap_start < overlap_end {
                    if next_start < overlap_start {
                        let (pre_g, pre_c): (Vec<NodeId>, Vec<NodeId>) =
                            build_code_virtual_window_optimized_in_tree(
                                scene_tree,
                                &scroll_index,
                                cur_eva,
                                (
                                    show_nums,
                                    code_font_size,
                                    next_start,
                                    overlap_start,
                                    select_mode,
                                ),
                                find_ref,
                            );
                        next_codes.extend(pre_c);
                        if show_nums {
                            next_gutters.extend(pre_g);
                        }
                    }
                    let slice_lo: usize = overlap_start - cur_start;
                    let slice_hi: usize = overlap_end - cur_start;
                    if let Ok(prev_codes) = mounted_code_scroll.try_borrow()
                        && slice_hi <= prev_codes.len()
                    {
                        next_codes.extend_from_slice(&prev_codes[slice_lo..slice_hi]);
                    }
                    if show_nums
                        && let Ok(prev_gutters) = mounted_gutter_scroll.try_borrow()
                        && slice_hi <= prev_gutters.len()
                    {
                        next_gutters.extend_from_slice(&prev_gutters[slice_lo..slice_hi]);
                    }
                    if overlap_end < next_end {
                        let (suf_g, suf_c): (Vec<NodeId>, Vec<NodeId>) =
                            build_code_virtual_window_optimized_in_tree(
                                scene_tree,
                                &scroll_index,
                                cur_eva,
                                (
                                    show_nums,
                                    code_font_size,
                                    overlap_end,
                                    next_end,
                                    select_mode,
                                ),
                                find_ref,
                            );
                        next_codes.extend(suf_c);
                        if show_nums {
                            next_gutters.extend(suf_g);
                        }
                    }
                } else {
                    let (all_g, all_c): (Vec<NodeId>, Vec<NodeId>) =
                        build_code_virtual_window_optimized_in_tree(
                            scene_tree,
                            &scroll_index,
                            cur_eva,
                            (show_nums, code_font_size, next_start, next_end, select_mode),
                            find_ref,
                        );
                    next_codes = all_c;
                    next_gutters = all_g;
                }
                active_range_scroll.set((next_start, next_end));
                let next_top_h: f32 = (next_start as f32) * row_stride;
                let next_bot_h: f32 = (line_total.saturating_sub(next_end) as f32) * row_stride;
                let (prev_top_h, prev_bot_h): (f32, f32) = prev_spacers.get();
                let top_changed: bool = (next_top_h - prev_top_h).abs() > 0.5;
                let bot_changed: bool = (next_bot_h - prev_bot_h).abs() > 0.5;
                prev_spacers.set((next_top_h, next_bot_h));
                if top_changed && let Some(sp) = scene_tree.get_node_mut(code_top_spacer) {
                    let _: &mut LayoutStyle = sp
                        .get_mut_style()
                        .get_mut_layout()
                        .set_height(Length::Number(next_top_h));
                    scene_tree.mark_dirty(code_top_spacer, DIRTY_LAYOUT);
                }
                if bot_changed && let Some(sp) = scene_tree.get_node_mut(code_bot_spacer) {
                    let _: &mut LayoutStyle = sp
                        .get_mut_style()
                        .get_mut_layout()
                        .set_height(Length::Number(next_bot_h));
                    scene_tree.mark_dirty(code_bot_spacer, DIRTY_LAYOUT);
                }
                scene_tree.replace_children(code_win_host, &next_codes);
                if let Ok(mut guard) = mounted_code_scroll.try_borrow_mut() {
                    *guard = next_codes;
                }
                if let Some((g_top, g_host, g_bot)) = gutter_slots {
                    if top_changed && let Some(sp) = scene_tree.get_node_mut(g_top) {
                        let _: &mut LayoutStyle = sp
                            .get_mut_style()
                            .get_mut_layout()
                            .set_height(Length::Number(next_top_h));
                        scene_tree.mark_dirty(g_top, DIRTY_LAYOUT);
                    }
                    if bot_changed && let Some(sp) = scene_tree.get_node_mut(g_bot) {
                        let _: &mut LayoutStyle = sp
                            .get_mut_style()
                            .get_mut_layout()
                            .set_height(Length::Number(next_bot_h));
                        scene_tree.mark_dirty(g_bot, DIRTY_LAYOUT);
                    }
                    scene_tree.replace_children(g_host, &next_gutters);
                    if let Ok(mut guard) = mounted_gutter_scroll.try_borrow_mut() {
                        *guard = next_gutters;
                    }
                }
            },
            (),
        );
    }));
    if let Some(sn) = tree.get_node_mut(scroll_node) {
        sn.get_mut_handlers().set_on_scroll(Some(on_virtual_scroll));
    }
    if let Some((f_sig, f_tok)) = find_hook {
        let find_scene: SceneHandle = ctx.get_scene().clone();
        let find_index: Rc<CodeBlockVirtualIndex> = index;
        let first_run: Cell<bool> = Cell::new(true);
        let (v_find_scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
            Effect::new(move || {
                let st: CodeFindState = f_sig.get();
                let live_tok: ThemeTokens = use_live_tokens(f_tok);
                if first_run.replace(false) && !st.get_open() {
                    return;
                }
                let live_eva: CodeThemePalette = CodeThemePalette::resolve(live_tok.get_mode());
                let find_theme: CodeFindTheme = CodeFindTheme::resolve(live_tok);
                let find_arg: Option<(&CodeFindState, CodeFindTheme)> =
                    if st.get_open() && !st.get_matches().is_empty() {
                        Some((&st, find_theme))
                    } else {
                        None
                    };
                find_scene.with_write(
                    |scene_tree: &mut SceneTree| {
                        let (cur_start, cur_end): (usize, usize) = active_range.get();
                        let (next_g, next_c): (Vec<NodeId>, Vec<NodeId>) =
                            build_code_virtual_window_optimized_in_tree(
                                scene_tree,
                                &find_index,
                                live_eva,
                                (show_nums, code_font_size, cur_start, cur_end, select_mode),
                                find_arg,
                            );
                        scene_tree.replace_children(code_win_host, &next_c);
                        if let Ok(mut guard) = mounted_code_rows.try_borrow_mut() {
                            *guard = next_c;
                        }
                        if let Some((_, g_host, _)) = gutter_slots {
                            scene_tree.replace_children(g_host, &next_g);
                            if let Ok(mut guard) = mounted_gutter_rows.try_borrow_mut() {
                                *guard = next_g;
                            }
                        }
                    },
                    (),
                );
            })
        });
        tree.attach_scope(body_row, v_find_scope);
    }
    (body_row, code_h_scroll, code_col)
}

/// Builds and mounts a complete VS Code-style split code body (sticky left gutter + horizontally scrollable right code pane) inside the current ambient `Context`.
///
/// # Arguments
///
/// - `&str` - Raw source code string.
/// - `CodeLang` - Pre-resolved syntax highlighting language.
/// - `CodeThemePalette` - Resolved Eva Light/Dark Bold palette.
/// - `(bool, f32, TextSelectMode)` - Tuple of `(show_nums, code_font_size, text_select)`.
///
/// # Returns
///
/// - `(NodeId, NodeId)` - Mounted `(body_row, code_col)` handles.
pub(crate) fn mount_code_split_body(
    code: &str,
    code_lang: CodeLang,
    eva: CodeThemePalette,
    opts: (bool, f32, TextSelectMode),
) -> (NodeId, NodeId) {
    let (show_nums, code_font_size, text_select): (bool, f32, TextSelectMode) = opts;
    let ctx: Context = Context::current();
    ctx.get_scene().with_write(
        |tree: &mut SceneTree| {
            let (_, gutter_w, _, gutter_nodes, code_nodes): (
                f32,
                f32,
                usize,
                Vec<NodeId>,
                Vec<NodeId>,
            ) = build_code_split_nodes_in_tree(
                tree,
                code,
                code_lang,
                eva,
                show_nums,
                code_font_size,
            );
            let (body_row, _, code_col): (NodeId, NodeId, NodeId) = mount_code_split_body_in_tree(
                tree,
                ctx.get_scene().downgrade(),
                eva,
                (gutter_w, show_nums, text_select, true),
                (gutter_nodes, code_nodes),
            );
            (body_row, code_col)
        },
        (NodeId::default(), NodeId::default()),
    )
}

/// Compares an ASCII-lowercase table key against a candidate slice case-insensitively without heap allocation.
///
/// # Arguments
///
/// - `&str` - ASCII-lowercase lookup table key.
/// - `&str` - Candidate input slice.
///
/// # Returns
///
/// - `Ordering` - Lexicographical ASCII case-insensitive ordering.
#[inline(always)]
fn cmp_lower_with_ascii_ignore_case(lower_key: &str, candidate: &str) -> Ordering {
    let kb: &[u8] = lower_key.as_bytes();
    let callback_fn: &[u8] = candidate.as_bytes();
    let min_len: usize = kb.len().min(callback_fn.len());
    let mut item_index: usize = 0;
    while item_index < min_len {
        let char_item: u8 = callback_fn[item_index].to_ascii_lowercase();
        if kb[item_index] != char_item {
            return kb[item_index].cmp(&char_item);
        }
        item_index += 1;
    }
    kb.len().cmp(&callback_fn.len())
}

/// Resolves an emoji shortcode (without surrounding `:`) into its Unicode emoji glyph.
///
/// # Arguments
///
/// - `&str` - Shortcode identifier (e.g. `"rocket"`, `"sparkles"`).
///
/// # Returns
///
/// - `Option<&'static str>` - Matching emoji glyph when recognized.
#[must_use]
pub(crate) fn resolve_emoji_shortcode(code: &str) -> Option<&'static str> {
    if code.is_empty() || code.len() > MD_EMOJI_MAX_LEN {
        return None;
    }
    MD_EMOJI_TABLE
        .binary_search_by(|&(key, _): &(&str, &str)| cmp_lower_with_ascii_ignore_case(key, code))
        .ok()
        .map(|idx: usize| MD_EMOJI_TABLE[idx].1)
}

/// Replaces recognized `:shortcode:` tokens inside `raw` with their Unicode emoji glyphs.
///
/// # Arguments
///
/// - `&str` - Source heading or plain text line.
///
/// # Returns
///
/// - `String` - Text with known emoji shortcodes expanded.
#[must_use]
pub(crate) fn expand_emoji_shortcodes(raw: &str) -> String {
    let bytes: &[u8] = raw.as_bytes();
    let len: usize = bytes.len();
    let mut out: String = String::with_capacity(len);
    let mut item_index: usize = 0;
    while item_index < len {
        if bytes[item_index] == CODE_BYTE_COLON {
            let rest: &str = &raw[item_index + 1..];
            if let Some(close_rel) = rest.find(':') {
                let code: &str = &rest[..close_rel];
                if let Some(emoji) = resolve_emoji_shortcode(code) {
                    out.push_str(emoji);
                    item_index += 1 + close_rel + 1;
                    continue;
                }
            }
        }
        if let Some(ch) = raw[item_index..].chars().next() {
            out.push(ch);
            item_index += ch.len_utf8();
        } else {
            break;
        }
    }
    out
}

/// Maps a single ASCII character to its Unicode superscript equivalent when available.
///
/// # Arguments
///
/// - `char` - Base character.
///
/// # Returns
///
/// - `Option<char>` - Unicode superscript glyph.
fn to_unicode_sup(ch: char) -> Option<char> {
    match ch {
        '0' => Some('⁰'),
        '1' => Some('¹'),
        '2' => Some('²'),
        '3' => Some('³'),
        '4' => Some('⁴'),
        '5' => Some('⁵'),
        '6' => Some('⁶'),
        '7' => Some('⁷'),
        '8' => Some('⁸'),
        '9' => Some('⁹'),
        '+' => Some('⁺'),
        '-' => Some('⁻'),
        '=' => Some('⁼'),
        '(' => Some('⁽'),
        ')' => Some('⁾'),
        'n' => Some('ⁿ'),
        'i' => Some('ⁱ'),
        _ => None,
    }
}

/// Maps a single ASCII character to its Unicode subscript equivalent when available.
///
/// # Arguments
///
/// - `char` - Base character.
///
/// # Returns
///
/// - `Option<char>` - Unicode subscript glyph.
fn to_unicode_sub(ch: char) -> Option<char> {
    match ch {
        '0' => Some('₀'),
        '1' => Some('₁'),
        '2' => Some('₂'),
        '3' => Some('₃'),
        '4' => Some('₄'),
        '5' => Some('₅'),
        '6' => Some('₆'),
        '7' => Some('₇'),
        '8' => Some('₈'),
        '9' => Some('₉'),
        '+' => Some('₊'),
        '-' => Some('₋'),
        '=' => Some('₌'),
        '(' => Some('₍'),
        ')' => Some('₎'),
        'a' => Some('ₐ'),
        'e' => Some('ₑ'),
        'o' => Some('ₒ'),
        'x' => Some('ₓ'),
        'i' => Some('ᵢ'),
        'n' => Some('ₙ'),
        'k' => Some('ₖ'),
        _ => None,
    }
}

/// Reads a brace-delimited LaTeX argument `{...}` (supporting nested braces) or single token from `rest` without heap allocation.
///
/// # Arguments
///
/// - `&str` - Remaining LaTeX source slice.
///
/// # Returns
///
/// - `(&str, &str)` - Borrowed argument body slice and remaining source slice.
#[inline(always)]
fn read_latex_arg(rest: &str) -> (&str, &str) {
    let trimmed: &str = rest.trim_start();
    if let Some(after_open) = trimmed.strip_prefix('{') {
        let mut depth: usize = 1;
        let mut end_idx: usize = after_open.len();
        for (item_index, ch) in after_open.char_indices() {
            if ch == '{' {
                depth += 1;
            } else if ch == '}' {
                depth -= 1;
                if depth == 0 {
                    end_idx = item_index;
                    break;
                }
            }
        }
        let body: &str = &after_open[..end_idx];
        let next_start: usize = (end_idx + 1).min(after_open.len());
        return (body, &after_open[next_start..]);
    }
    if let Some(ch) = trimmed.chars().next() {
        let ch_len: usize = ch.len_utf8();
        return (&trimmed[..ch_len], &trimmed[ch_len..]);
    }
    ("", trimmed)
}

/// Formats a LaTeX math expression into rich Unicode mathematical typography.
///
/// # Arguments
///
/// - `&str` - Raw LaTeX expression (without surrounding `$` or `$$`).
///
/// # Returns
///
/// - `String` - Formatted Unicode mathematical string.
#[must_use]
pub(crate) fn format_latex_math(raw: &str) -> String {
    let mut out: String = String::with_capacity(raw.len());
    let mut rest: &str = raw.trim();
    while !rest.is_empty() {
        if let Some(after_bs) = rest.strip_prefix('\\') {
            let cmd_len: usize = after_bs
                .bytes()
                .take_while(|blue_val: &u8| blue_val.is_ascii_alphabetic())
                .count();
            if cmd_len == 0 {
                if let Some(ch) = after_bs.chars().next() {
                    if ch == ',' || ch == ';' || ch == ' ' {
                        out.push(' ');
                    } else if ch != '!' {
                        out.push(ch);
                    }
                    rest = &after_bs[ch.len_utf8()..];
                } else {
                    break;
                }
                continue;
            }
            let cmd: &str = &after_bs[..cmd_len];
            rest = &after_bs[cmd_len..];
            if cmd == MD_LATEX_FRAC {
                let (num_raw, r1): (&str, &str) = read_latex_arg(rest);
                let (den_raw, r2): (&str, &str) = read_latex_arg(r1);
                let num: String = format_latex_math(num_raw);
                let den: String = format_latex_math(den_raw);
                if num.chars().count() <= 2 && den.chars().count() <= 2 {
                    out.push_str(&num);
                    out.push('/');
                    out.push_str(&den);
                } else {
                    out.push('(');
                    out.push_str(&num);
                    out.push_str(") / (");
                    out.push_str(&den);
                    out.push(')');
                }
                rest = r2;
                continue;
            }
            if cmd == MD_LATEX_SQRT {
                let (arg_raw, r1): (&str, &str) = read_latex_arg(rest);
                let inner: String = format_latex_math(arg_raw);
                if inner.chars().count() <= 1 {
                    out.push('√');
                    out.push_str(&inner);
                } else {
                    out.push_str("√(");
                    out.push_str(&inner);
                    out.push(')');
                }
                rest = r1;
                continue;
            }
            if cmd == MD_LATEX_TEXT
                || cmd == MD_LATEX_MATHRM
                || cmd == MD_LATEX_MATHBF
                || cmd == MD_LATEX_MATHIT
            {
                let (arg_raw, r1): (&str, &str) = read_latex_arg(rest);
                out.push_str(arg_raw);
                rest = r1;
                continue;
            }
            if cmd == MD_LATEX_LEFT || cmd == MD_LATEX_RIGHT {
                continue;
            }
            if let Ok(sym_idx) =
                MD_LATEX_SYMBOLS.binary_search_by_key(&cmd, |&(sym_k, _): &(&str, &str)| sym_k)
            {
                out.push_str(MD_LATEX_SYMBOLS[sym_idx].1);
            } else {
                out.push_str(cmd);
            }
            continue;
        }
        if let Some(after_caret) = rest.strip_prefix('^') {
            let (arg_raw, r1): (&str, &str) = read_latex_arg(after_caret);
            let inner: String = format_latex_math(arg_raw);
            if inner
                .chars()
                .all(|char_value: char| to_unicode_sup(char_value).is_some())
            {
                for char_item in inner.chars() {
                    if let Some(sup_ch) = to_unicode_sup(char_item) {
                        out.push(sup_ch);
                    }
                }
            } else {
                out.push_str("^(");
                out.push_str(&inner);
                out.push(')');
            }
            rest = r1;
            continue;
        }
        if let Some(after_sub) = rest.strip_prefix('_') {
            let (arg_raw, r1): (&str, &str) = read_latex_arg(after_sub);
            let inner: String = format_latex_math(arg_raw);
            if inner
                .chars()
                .all(|codepoint_ch: char| to_unicode_sub(codepoint_ch).is_some())
            {
                for color_item in inner.chars() {
                    if let Some(sub_ch) = to_unicode_sub(color_item) {
                        out.push(sub_ch);
                    }
                }
            } else {
                out.push_str("_(");
                out.push_str(&inner);
                out.push(')');
            }
            rest = r1;
            continue;
        }
        if let Some(ch) = rest.chars().next() {
            if ch != '{' && ch != '}' {
                out.push(ch);
            }
            rest = &rest[ch.len_utf8()..];
        } else {
            break;
        }
    }
    out
}

/// Finds the byte index of the next Markdown inline trigger delimiter at or after `from`.
///
/// # Arguments
///
/// - `&[u8]` - Source UTF-8 bytes.
/// - `usize` - Starting byte offset.
///
/// # Returns
///
/// - `usize` - Byte index of the next trigger delimiter, or `bytes.len()` when none remains.
#[inline(always)]
fn next_inline_trigger(bytes: &[u8], from: usize) -> usize {
    let mut idx: usize = from;
    while idx < bytes.len() {
        if MD_INLINE_TRIGGER_LUT[bytes[idx] as usize] {
            return idx;
        }
        idx += 1;
    }
    bytes.len()
}

/// Checks in O(N) byte-LUT scan whether `text` contains any Markdown inline formatting delimiter.
///
/// # Arguments
///
/// - `&str` - Candidate text slice.
///
/// # Returns
///
/// - `bool` - `true` when at least one Markdown inline trigger byte is present.
#[inline(always)]
#[must_use]
pub(crate) fn has_inline_markdown_trigger(text: &str) -> bool {
    let bytes: &[u8] = text.as_bytes();
    next_inline_trigger(bytes, 0) < bytes.len()
}

/// Returns whether an ASCII byte can be backslash-escaped in inline Markdown text.
///
/// # Arguments
///
/// - `u8` - Candidate byte immediately following `\`.
///
/// # Returns
///
/// - `bool` - `true` when the byte is an escapable Markdown punctuation character.
#[inline(always)]
fn is_md_escapable_byte(blue_val: u8) -> bool {
    MD_ESCAPABLE_BYTE_LUT[blue_val as usize]
}

/// Parses a CommonMark backtick inline code span (`1..=8` backticks) from the start of `rest`.
///
/// # Arguments
///
/// - `&str` - Inline Markdown slice starting at `` ` ``.
///
/// # Returns
///
/// - `Option<(String, usize)>` - Normalized code content and total consumed byte length when matched.
#[must_use]
fn parse_backtick_code_span(rest: &str) -> Option<(String, usize)> {
    let bytes: &[u8] = rest.as_bytes();
    let ticks: usize = bytes
        .iter()
        .take_while(|blue_val: &&u8| **blue_val == CODE_BYTE_BACKTICK)
        .count();
    if ticks == 0 || ticks > 8 {
        return None;
    }
    let mut scan: usize = ticks;
    let len: usize = bytes.len();
    while scan < len {
        if bytes[scan] == CODE_BYTE_BACKTICK {
            let run_start: usize = scan;
            while scan < len && bytes[scan] == CODE_BYTE_BACKTICK {
                scan += 1;
            }
            if scan - run_start == ticks {
                let raw: &str = &rest[ticks..run_start];
                let content: &str = if raw.len() >= 2
                    && raw.starts_with(' ')
                    && raw.ends_with(' ')
                    && !raw.bytes().all(|byte_val: u8| byte_val == CODE_BYTE_SPACE)
                {
                    &raw[1..raw.len() - 1]
                } else {
                    raw
                };
                return Some((content.to_string(), scan));
            }
        } else {
            scan += 1;
        }
    }
    None
}

/// Searches for the first occurrence of ASCII delimiter `delim` in `haystack` outside backtick inline code spans and backslash escapes.
///
/// # Arguments
///
/// - `&str` - Search slice after an opening Markdown delimiter.
/// - `&str` - Closing ASCII delimiter (for example `"**"`, `"*"`, `"~~"`, `"=="`).
///
/// # Returns
///
/// - `Option<usize>` - Byte offset of the matching closing delimiter inside `haystack`.
#[must_use]
fn find_delim_outside_code(haystack: &str, delim: &str) -> Option<usize> {
    let bytes: &[u8] = haystack.as_bytes();
    let db: &[u8] = delim.as_bytes();
    let dlen: usize = db.len();
    if dlen == 0 || bytes.len() < dlen {
        return None;
    }
    let len: usize = bytes.len();
    let mut idx: usize = 0;
    while idx + dlen <= len {
        let blue_val: u8 = bytes[idx];
        if blue_val == CODE_BYTE_BACKSLASH && idx + 1 < len {
            let esc_len: usize = haystack[idx + 1..]
                .chars()
                .next()
                .map(char::len_utf8)
                .unwrap_or(1);
            idx += 1 + esc_len;
            continue;
        }
        if blue_val == CODE_BYTE_BACKTICK {
            if let Some((_, consumed)) = parse_backtick_code_span(&haystack[idx..]) {
                idx += consumed;
                continue;
            }
            idx += 1;
            continue;
        }
        if &bytes[idx..idx + dlen] == db {
            return Some(idx);
        }
        let step: usize = haystack[idx..]
            .chars()
            .next()
            .map(char::len_utf8)
            .unwrap_or(1);
        idx += step;
    }
    None
}

/// Finds the matching closing `]` offset in `after_lb` while balancing nested `[...]` and skipping inline backtick code spans.
///
/// # Arguments
///
/// - `&str` - Slice immediately following an opening `[`.
///
/// # Returns
///
/// - `Option<usize>` - Byte offset of the balanced closing `]` inside `after_lb`.
#[must_use]
fn find_balanced_bracket_end(after_lb: &str) -> Option<usize> {
    let bytes: &[u8] = after_lb.as_bytes();
    let len: usize = bytes.len();
    let mut depth: usize = 0;
    let mut idx: usize = 0;
    while idx < len {
        let blue_val: u8 = bytes[idx];
        if blue_val == CODE_BYTE_BACKSLASH && idx + 1 < len {
            let esc_len: usize = after_lb[idx + 1..]
                .chars()
                .next()
                .map(char::len_utf8)
                .unwrap_or(1);
            idx += 1 + esc_len;
            continue;
        }
        if blue_val == CODE_BYTE_BACKTICK {
            if let Some((_, consumed)) = parse_backtick_code_span(&after_lb[idx..]) {
                idx += consumed;
                continue;
            }
            idx += 1;
            continue;
        }
        if blue_val == MD_BYTE_LBRACKET {
            depth += 1;
            idx += 1;
            continue;
        }
        if blue_val == MD_BYTE_RBRACKET {
            if depth == 0 {
                return Some(idx);
            }
            depth -= 1;
            idx += 1;
            continue;
        }
        let step: usize = after_lb[idx..]
            .chars()
            .next()
            .map(char::len_utf8)
            .unwrap_or(1);
        idx += step;
    }
    None
}

/// Finds the matching closing `)` offset in `after_lp` while balancing nested parentheses inside URLs.
///
/// # Arguments
///
/// - `&str` - Slice immediately following `(`.
///
/// # Returns
///
/// - `Option<usize>` - Byte offset of the matching closing `)` inside `after_lp`.
#[must_use]
fn find_balanced_paren_end(after_lp: &str) -> Option<usize> {
    let bytes: &[u8] = after_lp.as_bytes();
    let len: usize = bytes.len();
    let mut depth: usize = 0;
    let mut idx: usize = 0;
    while idx < len {
        let blue_val: u8 = bytes[idx];
        if blue_val == CODE_BYTE_BACKSLASH && idx + 1 < len {
            let esc_len: usize = after_lp[idx + 1..]
                .chars()
                .next()
                .map(char::len_utf8)
                .unwrap_or(1);
            idx += 1 + esc_len;
            continue;
        }
        if blue_val == CODE_BYTE_LPAREN {
            depth += 1;
            idx += 1;
            continue;
        }
        if blue_val == CODE_BYTE_RPAREN {
            if depth == 0 {
                return Some(idx);
            }
            depth -= 1;
            idx += 1;
            continue;
        }
        let step: usize = after_lp[idx..]
            .chars()
            .next()
            .map(char::len_utf8)
            .unwrap_or(1);
        idx += step;
    }
    None
}

/// Extracts an HTML attribute value (quoted with `"` or `'`) from the interior of an HTML start tag.
///
/// # Arguments
///
/// - `&str` - Inner HTML tag slice between `<tag` and `>`.
/// - `&str` - Lowercase ASCII attribute name (`"src"` or `"alt"`).
///
/// # Returns
///
/// - `Option<String>` - Extracted attribute value when present.
#[must_use]
fn extract_html_attr(tag_inner: &str, attr_name: &str) -> Option<String> {
    let lower: String = tag_inner.to_ascii_lowercase();
    let needle_len: usize = attr_name.len();
    let mut search_from: usize = 0;
    while let Some(rel) = lower[search_from..].find(attr_name) {
        let pos: usize = search_from + rel;
        let before_ok: bool = pos == 0
            || lower.as_bytes()[pos - 1].is_ascii_whitespace()
            || lower.as_bytes()[pos - 1] == MD_BYTE_LT;
        let after_name: &str = tag_inner[pos + needle_len..].trim_start();
        if before_ok && let Some(after_eq) = after_name.strip_prefix('=') {
            let val_start: &str = after_eq.trim_start();
            if let Some(after_q) = val_start.strip_prefix('"') {
                let end: usize = after_q.find('"')?;
                return Some(after_q[..end].to_string());
            }
            if let Some(after_q) = val_start.strip_prefix('\'') {
                let end: usize = after_q.find('\'')?;
                return Some(after_q[..end].to_string());
            }
            let bare: &str = val_start
                .split(|char_value: char| {
                    char_value.is_whitespace() || char_value == '>' || char_value == '/'
                })
                .next()
                .unwrap_or("");
            if !bare.is_empty() {
                return Some(bare.to_string());
            }
        }
        search_from = pos + needle_len;
    }
    None
}

/// Parses an HTML `<img ...>` tag at the start of `rest` into `(alt, src, consumed_bytes)`.
///
/// # Arguments
///
/// - `&str` - Input slice starting at `<`.
///
/// # Returns
///
/// - `Option<(String, String, usize)>` - `(alt, src, consumed_bytes)` when `rest` begins with a valid `<img>` tag.
#[must_use]
fn parse_html_img_tag(rest: &str) -> Option<(String, String, usize)> {
    let prefix_len: usize = MD_HTML_IMG_PREFIX.len();
    if rest.len() <= prefix_len
        || !rest.as_bytes()[..prefix_len].eq_ignore_ascii_case(MD_HTML_IMG_PREFIX.as_bytes())
    {
        return None;
    }
    let next_b: u8 = rest.as_bytes()[prefix_len];
    if !next_b.is_ascii_whitespace() && next_b != CODE_BYTE_SLASH {
        return None;
    }
    let gt: usize = rest.find('>')?;
    let inner: &str = &rest[prefix_len..gt];
    let src: String = extract_html_attr(inner, MD_HTML_ATTR_SRC)?;
    if src.trim().is_empty() {
        return None;
    }
    let alt: String = extract_html_attr(inner, MD_HTML_ATTR_ALT).unwrap_or_default();
    Some((alt, src, gt + 1))
}

/// Parses a standalone Markdown or HTML image line (`![alt](url)`, `<img ...>`, or `<p ...><img ...></p>`).
///
/// # Arguments
///
/// - `&str` - Trimmed input line.
///
/// # Returns
///
/// - `Option<(String, String)>` - `(alt, url)` when the line represents a standalone image block.
#[must_use]
fn parse_standalone_image_line(trimmed: &str) -> Option<(String, String)> {
    if let Some(after_bang) = trimmed.strip_prefix("![")
        && let Some(rb) = find_balanced_bracket_end(after_bang)
        && let Some(after_lp) = after_bang[rb + 1..].strip_prefix('(')
        && let Some(rp) = find_balanced_paren_end(after_lp)
        && after_lp[rp + 1..].trim().is_empty()
    {
        return Some((
            after_bang[..rb].to_string(),
            after_lp[..rp].trim().to_string(),
        ));
    }
    if let Some((alt, url, consumed)) = parse_html_img_tag(trimmed)
        && trimmed[consumed..].trim().is_empty()
    {
        return Some((alt, url));
    }
    let lower: String = trimmed.to_ascii_lowercase();
    if (lower.starts_with(MD_HTML_P_OPEN) || lower.starts_with(MD_HTML_DIV_OPEN))
        && let Some(open_end) = trimmed.find('>')
    {
        let inner: &str = trimmed[open_end + 1..].trim();
        let stripped: &str =
            if lower.ends_with(MD_HTML_P_CLOSE) && inner.len() >= MD_HTML_P_CLOSE.len() {
                inner[..inner.len() - MD_HTML_P_CLOSE.len()].trim()
            } else if lower.ends_with(MD_HTML_DIV_CLOSE) && inner.len() >= MD_HTML_DIV_CLOSE.len() {
                inner[..inner.len() - MD_HTML_DIV_CLOSE.len()].trim()
            } else {
                inner
            };
        if let Some((alt, url, consumed)) = parse_html_img_tag(stripped)
            && stripped[consumed..].trim().is_empty()
        {
            return Some((alt, url));
        }
    }
    None
}

/// Returns whether a trimmed line is a harmless alignment wrapper tag (`<p align="center">`, `</p>`, `<div ...>`, `</div>`).
///
/// # Arguments
///
/// - `&str` - Trimmed input line.
///
/// # Returns
///
/// - `bool` - `true` when the line only opens or closes an HTML layout wrapper with no text payload.
#[must_use]
fn is_html_wrapper_only_line(trimmed: &str) -> bool {
    let lower: String = trimmed.to_ascii_lowercase();
    if lower == MD_HTML_P_CLOSE || lower == MD_HTML_DIV_CLOSE {
        return true;
    }
    if (lower.starts_with(MD_HTML_P_OPEN) || lower.starts_with(MD_HTML_DIV_OPEN))
        && let Some(gt) = trimmed.find('>')
        && gt + 1 == trimmed.len()
    {
        let prefix_len: usize = if lower.starts_with(MD_HTML_DIV_OPEN) {
            MD_HTML_DIV_OPEN.len()
        } else {
            MD_HTML_P_OPEN.len()
        };
        let next_b: u8 = trimmed.as_bytes()[prefix_len];
        return next_b == CODE_BYTE_GT || next_b.is_ascii_whitespace();
    }
    false
}

/// Returns whether `ch` is CJK or fullwidth punctuation that terminates an unbracketed autolink cleanly.
///
/// # Arguments
///
/// - `char` - Candidate character inside a scanned URL.
///
/// # Returns
///
/// - `bool` - `true` when scanning should stop before `ch`.
#[inline(always)]
fn is_cjk_url_terminator(ch: char) -> bool {
    matches!(
        ch,
        '，' | '。'
            | '；'
            | '：'
            | '！'
            | '？'
            | '（'
            | '）'
            | '【'
            | '】'
            | '《'
            | '》'
            | '「'
            | '」'
            | '『'
            | '』'
            | '、'
    )
}

/// Recursively parses `inner` (up to `MD_MAX_INLINE_NEST_DEPTH`) and emits styled inline spans into `out`.
///
/// # Arguments
///
/// - `&str` - Raw Markdown text inside an emphasis wrapper (`**...**`, `*...*`, `~~...~~`, `==...==`).
/// - `InlineWrapStyle` - Outer emphasis style applied to nested plain text spans.
/// - `Option<&HashMap<String, String>>` - Optional reference link table.
/// - `u8` - Current recursion depth.
/// - `&mut Vec<EuvMarkdownInline>` - Destination inline span vector.
fn push_wrapped_inlines(
    inner: &str,
    style: InlineWrapStyle,
    refs: Option<&HashMap<String, String>>,
    depth: u8,
    out: &mut Vec<EuvMarkdownInline>,
) {
    if depth >= MD_MAX_INLINE_NEST_DEPTH || !has_inline_markdown_trigger(inner) {
        let wrapped: EuvMarkdownInline = match style {
            InlineWrapStyle::Bold => EuvMarkdownInline::Bold(inner.to_string()),
            InlineWrapStyle::Italic => EuvMarkdownInline::Italic(inner.to_string()),
            InlineWrapStyle::BoldItalic => EuvMarkdownInline::BoldItalic(inner.to_string()),
            InlineWrapStyle::Strike => EuvMarkdownInline::Strike(inner.to_string()),
            InlineWrapStyle::Highlight => EuvMarkdownInline::Highlight(inner.to_string()),
        };
        out.push(wrapped);
        return;
    }
    let nested: Vec<EuvMarkdownInline> = parse_markdown_inlines_depth(inner, refs, depth + 1);
    for seg in nested.into_iter() {
        let lifted: EuvMarkdownInline = match (style, seg) {
            (InlineWrapStyle::Bold, EuvMarkdownInline::Text(source_val)) => {
                EuvMarkdownInline::Bold(source_val)
            }
            (InlineWrapStyle::Bold, EuvMarkdownInline::Italic(scale_val)) => {
                EuvMarkdownInline::BoldItalic(scale_val)
            }
            (InlineWrapStyle::Italic, EuvMarkdownInline::Text(series_item)) => {
                EuvMarkdownInline::Italic(series_item)
            }
            (InlineWrapStyle::Italic, EuvMarkdownInline::Bold(text_slice)) => {
                EuvMarkdownInline::BoldItalic(text_slice)
            }
            (InlineWrapStyle::BoldItalic, EuvMarkdownInline::Text(source_val_primary))
            | (InlineWrapStyle::BoldItalic, EuvMarkdownInline::Bold(source_val_primary))
            | (InlineWrapStyle::BoldItalic, EuvMarkdownInline::Italic(source_val_primary)) => {
                EuvMarkdownInline::BoldItalic(source_val_primary)
            }
            (InlineWrapStyle::Strike, EuvMarkdownInline::Text(source_val_secondary)) => {
                EuvMarkdownInline::Strike(source_val_secondary)
            }
            (InlineWrapStyle::Highlight, EuvMarkdownInline::Text(source_val_next)) => {
                EuvMarkdownInline::Highlight(source_val_next)
            }
            (_, other) => other,
        };
        out.push(lifted);
    }
}

/// Resolves a Markdown image or static asset URL against `asset_base` while leaving absolute remote/data/blob URLs untouched.
///
/// # Arguments
///
/// - `&str` - Raw Markdown image or asset URI (for example `"/img/wechatpay.webp"`, `"markdown-images/image.png"`, or `"https://..."`).
/// - `&str` - Optional site root relative prefix (`"./"` for root locale, `"../"` for `/en/`, `""` for unchanged).
///
/// # Returns
///
/// - `String` - Resolved fetchable asset URL working under both root (`/`) and subpath (`/pages/docs/`) deployments.
#[must_use]
pub(crate) fn resolve_markdown_asset_url(raw_url: &str, asset_base: &str) -> String {
    let trimmed: &str = raw_url.trim();
    if trimmed.is_empty() {
        return String::new();
    }
    let lower: String = trimmed.to_ascii_lowercase();
    if lower.starts_with(MD_SCHEME_HTTPS)
        || lower.starts_with(MD_SCHEME_HTTP)
        || lower.starts_with(MD_SCHEME_DATA)
        || lower.starts_with(MD_SCHEME_BLOB)
        || lower.starts_with("//")
    {
        return trimmed.to_string();
    }
    let base_trimmed: &str = asset_base.trim();
    if base_trimmed.is_empty() {
        return trimmed.to_string();
    }
    let rel: &str = trimmed
        .trim_start_matches('/')
        .strip_prefix("./")
        .unwrap_or_else(|| trimmed.trim_start_matches('/'));
    if base_trimmed.ends_with('/') {
        format!("{base_trimmed}{rel}")
    } else {
        format!("{base_trimmed}/{rel}")
    }
}

/// Parses rich inline Markdown formatting using an optional pre-scanned reference link table.
///
/// # Arguments
///
/// - `&str` - Raw single-line or paragraph Markdown string.
/// - `Option<&HashMap<String, String>>` - Optional lowercase link-reference URL map.
///
/// # Returns
///
/// - `Vec<EuvMarkdownInline>` - Ordered inline spans.
#[must_use]
pub(crate) fn parse_markdown_inlines_with_refs(
    text: &str,
    refs: Option<&HashMap<String, String>>,
) -> Vec<EuvMarkdownInline> {
    parse_markdown_inlines_depth(text, refs, 0)
}

/// Bounded-depth recursive implementation of inline Markdown parsing supporting nested backticks, linked images, HTML inline tags, and UTF-8 safe autolinks.
///
/// # Arguments
///
/// - `&str` - Raw inline Markdown text.
/// - `Option<&HashMap<String, String>>` - Optional reference link table.
/// - `u8` - Current recursion depth.
///
/// # Returns
///
/// - `Vec<EuvMarkdownInline>` - Ordered inline spans.
#[must_use]
fn parse_markdown_inlines_depth(
    text: &str,
    refs: Option<&HashMap<String, String>>,
    depth: u8,
) -> Vec<EuvMarkdownInline> {
    if text.is_empty() {
        return Vec::new();
    }
    let bytes: &[u8] = text.as_bytes();
    let len: usize = bytes.len();
    let first_trigger: usize = next_inline_trigger(bytes, 0);
    if first_trigger == len {
        return vec![EuvMarkdownInline::Text(text.to_string())];
    }
    let mut out: Vec<EuvMarkdownInline> = Vec::with_capacity(4);
    let mut plain_buf: String = String::new();
    let mut pos: usize = first_trigger;
    if first_trigger > 0 {
        plain_buf.push_str(&text[..first_trigger]);
    }
    while pos < len {
        let rest: &str = &text[pos..];
        let ch_byte: u8 = bytes[pos];
        let mut advanced: usize = 0;
        match ch_byte {
            CODE_BYTE_BACKSLASH => {
                if pos + 1 < len && is_md_escapable_byte(bytes[pos + 1]) {
                    plain_buf.push(bytes[pos + 1] as char);
                    advanced = 2;
                }
            }
            MD_BYTE_NEWLINE => {
                flush_plain(&mut plain_buf, &mut out);
                out.push(EuvMarkdownInline::HardBreak);
                advanced = 1;
            }
            CODE_BYTE_BACKTICK => {
                if let Some((code_content, consumed)) = parse_backtick_code_span(rest) {
                    flush_plain(&mut plain_buf, &mut out);
                    out.push(EuvMarkdownInline::Code(code_content));
                    advanced = consumed;
                }
            }
            MD_BYTE_DOLLAR => {
                let after: &str = &rest[1..];
                if !after.starts_with('$')
                    && !after.starts_with(' ')
                    && let Some(end) = after.find('$')
                    && end > 0
                    && !after[..end].ends_with(' ')
                {
                    flush_plain(&mut plain_buf, &mut out);
                    out.push(EuvMarkdownInline::Math(format_latex_math(&after[..end])));
                    advanced = 2 + end;
                }
            }
            MD_BYTE_STAR => {
                if let Some(after) = rest.strip_prefix("***")
                    && let Some(end) = find_delim_outside_code(after, "***")
                    && end > 0
                {
                    flush_plain(&mut plain_buf, &mut out);
                    push_wrapped_inlines(
                        &after[..end],
                        InlineWrapStyle::BoldItalic,
                        refs,
                        depth,
                        &mut out,
                    );
                    advanced = 6 + end;
                } else if let Some(after) = rest.strip_prefix("**")
                    && let Some(end) = find_delim_outside_code(after, "**")
                    && end > 0
                {
                    flush_plain(&mut plain_buf, &mut out);
                    push_wrapped_inlines(
                        &after[..end],
                        InlineWrapStyle::Bold,
                        refs,
                        depth,
                        &mut out,
                    );
                    advanced = 4 + end;
                } else {
                    let after: &str = &rest[1..];
                    if !after.starts_with('*')
                        && !after.starts_with(' ')
                        && let Some(end) = find_delim_outside_code(after, "*")
                        && end > 0
                        && !after[..end].ends_with(' ')
                    {
                        flush_plain(&mut plain_buf, &mut out);
                        push_wrapped_inlines(
                            &after[..end],
                            InlineWrapStyle::Italic,
                            refs,
                            depth,
                            &mut out,
                        );
                        advanced = 2 + end;
                    }
                }
            }
            CODE_BYTE_UNDERSCORE => {
                if let Some(after) = rest.strip_prefix("__")
                    && let Some(end) = find_delim_outside_code(after, "__")
                    && end > 0
                {
                    flush_plain(&mut plain_buf, &mut out);
                    push_wrapped_inlines(
                        &after[..end],
                        InlineWrapStyle::Bold,
                        refs,
                        depth,
                        &mut out,
                    );
                    advanced = 4 + end;
                } else {
                    let after: &str = &rest[1..];
                    if !after.starts_with('_')
                        && !after.starts_with(' ')
                        && plain_buf
                            .chars()
                            .last()
                            .map(|char_value: char| !char_value.is_alphanumeric())
                            .unwrap_or(true)
                        && let Some(end) = find_delim_outside_code(after, "_")
                        && end > 0
                        && after[end + 1..]
                            .chars()
                            .next()
                            .map(|codepoint_ch: char| !codepoint_ch.is_alphanumeric())
                            .unwrap_or(true)
                    {
                        flush_plain(&mut plain_buf, &mut out);
                        push_wrapped_inlines(
                            &after[..end],
                            InlineWrapStyle::Italic,
                            refs,
                            depth,
                            &mut out,
                        );
                        advanced = 2 + end;
                    }
                }
            }
            CODE_BYTE_TILDE => {
                if let Some(after) = rest.strip_prefix("~~")
                    && let Some(end) = find_delim_outside_code(after, "~~")
                    && end > 0
                {
                    flush_plain(&mut plain_buf, &mut out);
                    push_wrapped_inlines(
                        &after[..end],
                        InlineWrapStyle::Strike,
                        refs,
                        depth,
                        &mut out,
                    );
                    advanced = 4 + end;
                } else {
                    let after: &str = &rest[1..];
                    if !after.starts_with('~')
                        && !after.starts_with(' ')
                        && let Some(end) = after.find('~')
                        && end > 0
                        && !after[..end].contains(' ')
                    {
                        flush_plain(&mut plain_buf, &mut out);
                        out.push(EuvMarkdownInline::Subscript(after[..end].to_string()));
                        advanced = 2 + end;
                    }
                }
            }
            MD_BYTE_EQ => {
                if let Some(after) = rest.strip_prefix("==")
                    && let Some(end) = find_delim_outside_code(after, "==")
                    && end > 0
                {
                    flush_plain(&mut plain_buf, &mut out);
                    push_wrapped_inlines(
                        &after[..end],
                        InlineWrapStyle::Highlight,
                        refs,
                        depth,
                        &mut out,
                    );
                    advanced = 4 + end;
                }
            }
            MD_BYTE_LT => {
                if let Some(after) = rest.strip_prefix(MD_MARK_OPEN)
                    && let Some(end) = after.find(MD_MARK_CLOSE)
                {
                    flush_plain(&mut plain_buf, &mut out);
                    push_wrapped_inlines(
                        &after[..end],
                        InlineWrapStyle::Highlight,
                        refs,
                        depth,
                        &mut out,
                    );
                    advanced = MD_MARK_OPEN.len() + end + MD_MARK_CLOSE.len();
                } else if let Some(after) = rest.strip_prefix(MD_KBD_OPEN)
                    && let Some(end) = after.find(MD_KBD_CLOSE)
                {
                    flush_plain(&mut plain_buf, &mut out);
                    out.push(EuvMarkdownInline::Kbd(after[..end].to_string()));
                    advanced = MD_KBD_OPEN.len() + end + MD_KBD_CLOSE.len();
                } else if let Some(after) = rest.strip_prefix(MD_SUP_OPEN)
                    && let Some(end) = after.find(MD_SUP_CLOSE)
                {
                    flush_plain(&mut plain_buf, &mut out);
                    out.push(EuvMarkdownInline::Superscript(after[..end].to_string()));
                    advanced = MD_SUP_OPEN.len() + end + MD_SUP_CLOSE.len();
                } else if let Some(after) = rest.strip_prefix(MD_SUB_OPEN)
                    && let Some(end) = after.find(MD_SUB_CLOSE)
                {
                    flush_plain(&mut plain_buf, &mut out);
                    out.push(EuvMarkdownInline::Subscript(after[..end].to_string()));
                    advanced = MD_SUB_OPEN.len() + end + MD_SUB_CLOSE.len();
                } else if let Some(after) = rest.strip_prefix(MD_HTML_CODE_OPEN)
                    && let Some(end) = after.find(MD_HTML_CODE_CLOSE)
                {
                    flush_plain(&mut plain_buf, &mut out);
                    out.push(EuvMarkdownInline::Code(after[..end].to_string()));
                    advanced = MD_HTML_CODE_OPEN.len() + end + MD_HTML_CODE_CLOSE.len();
                } else if let Some(after) = rest.strip_prefix(MD_HTML_STRONG_OPEN)
                    && let Some(end) = after.find(MD_HTML_STRONG_CLOSE)
                {
                    flush_plain(&mut plain_buf, &mut out);
                    push_wrapped_inlines(
                        &after[..end],
                        InlineWrapStyle::Bold,
                        refs,
                        depth,
                        &mut out,
                    );
                    advanced = MD_HTML_STRONG_OPEN.len() + end + MD_HTML_STRONG_CLOSE.len();
                } else if let Some(after) = rest.strip_prefix(MD_HTML_B_OPEN)
                    && let Some(end) = after.find(MD_HTML_B_CLOSE)
                {
                    flush_plain(&mut plain_buf, &mut out);
                    push_wrapped_inlines(
                        &after[..end],
                        InlineWrapStyle::Bold,
                        refs,
                        depth,
                        &mut out,
                    );
                    advanced = MD_HTML_B_OPEN.len() + end + MD_HTML_B_CLOSE.len();
                } else if let Some(after) = rest.strip_prefix(MD_HTML_EM_OPEN)
                    && let Some(end) = after.find(MD_HTML_EM_CLOSE)
                {
                    flush_plain(&mut plain_buf, &mut out);
                    push_wrapped_inlines(
                        &after[..end],
                        InlineWrapStyle::Italic,
                        refs,
                        depth,
                        &mut out,
                    );
                    advanced = MD_HTML_EM_OPEN.len() + end + MD_HTML_EM_CLOSE.len();
                } else if let Some(after) = rest.strip_prefix(MD_HTML_I_OPEN)
                    && let Some(end) = after.find(MD_HTML_I_CLOSE)
                {
                    flush_plain(&mut plain_buf, &mut out);
                    push_wrapped_inlines(
                        &after[..end],
                        InlineWrapStyle::Italic,
                        refs,
                        depth,
                        &mut out,
                    );
                    advanced = MD_HTML_I_OPEN.len() + end + MD_HTML_I_CLOSE.len();
                } else if let Some(after) = rest.strip_prefix(MD_HTML_DEL_OPEN)
                    && let Some(end) = after.find(MD_HTML_DEL_CLOSE)
                {
                    flush_plain(&mut plain_buf, &mut out);
                    push_wrapped_inlines(
                        &after[..end],
                        InlineWrapStyle::Strike,
                        refs,
                        depth,
                        &mut out,
                    );
                    advanced = MD_HTML_DEL_OPEN.len() + end + MD_HTML_DEL_CLOSE.len();
                } else if let Some(after) = rest.strip_prefix(MD_HTML_S_OPEN)
                    && let Some(end) = after.find(MD_HTML_S_CLOSE)
                {
                    flush_plain(&mut plain_buf, &mut out);
                    push_wrapped_inlines(
                        &after[..end],
                        InlineWrapStyle::Strike,
                        refs,
                        depth,
                        &mut out,
                    );
                    advanced = MD_HTML_S_OPEN.len() + end + MD_HTML_S_CLOSE.len();
                } else if rest.len() >= MD_HTML_BR_SPACED.len()
                    && rest.as_bytes()[..MD_HTML_BR_SPACED.len()]
                        .eq_ignore_ascii_case(MD_HTML_BR_SPACED.as_bytes())
                {
                    flush_plain(&mut plain_buf, &mut out);
                    out.push(EuvMarkdownInline::HardBreak);
                    advanced = MD_HTML_BR_SPACED.len();
                } else if rest.len() >= MD_HTML_BR_SELF.len()
                    && rest.as_bytes()[..MD_HTML_BR_SELF.len()]
                        .eq_ignore_ascii_case(MD_HTML_BR_SELF.as_bytes())
                {
                    flush_plain(&mut plain_buf, &mut out);
                    out.push(EuvMarkdownInline::HardBreak);
                    advanced = MD_HTML_BR_SELF.len();
                } else if rest.len() >= MD_HTML_BR_TAG.len()
                    && rest.as_bytes()[..MD_HTML_BR_TAG.len()]
                        .eq_ignore_ascii_case(MD_HTML_BR_TAG.as_bytes())
                {
                    flush_plain(&mut plain_buf, &mut out);
                    out.push(EuvMarkdownInline::HardBreak);
                    advanced = MD_HTML_BR_TAG.len();
                } else if let Some((alt, url, consumed)) = parse_html_img_tag(rest) {
                    flush_plain(&mut plain_buf, &mut out);
                    out.push(EuvMarkdownInline::Image { alt, url });
                    advanced = consumed;
                } else {
                    let after_lt: &str = &rest[1..];
                    if let Some(gt) = after_lt.find('>') {
                        let inner: &str = &after_lt[..gt];
                        if inner.starts_with(MD_SCHEME_HTTPS)
                            || inner.starts_with(MD_SCHEME_HTTP)
                            || inner.starts_with(MD_SCHEME_MAILTO)
                        {
                            flush_plain(&mut plain_buf, &mut out);
                            let label: String = inner
                                .strip_prefix(MD_SCHEME_MAILTO)
                                .unwrap_or(inner)
                                .to_string();
                            out.push(EuvMarkdownInline::Link {
                                label,
                                url: inner.to_string(),
                            });
                            advanced = 2 + gt;
                        }
                    }
                }
            }
            MD_BYTE_CARET => {
                let after: &str = &rest[1..];
                if !after.starts_with(' ')
                    && let Some(end) = after.find('^')
                    && end > 0
                    && !after[..end].contains(' ')
                {
                    flush_plain(&mut plain_buf, &mut out);
                    out.push(EuvMarkdownInline::Superscript(after[..end].to_string()));
                    advanced = 2 + end;
                }
            }
            CODE_BYTE_BANG => {
                if let Some(after_bang) = rest.strip_prefix("![")
                    && let Some(rb) = find_balanced_bracket_end(after_bang)
                    && let Some(after_lp) = after_bang[rb + 1..].strip_prefix('(')
                    && let Some(rp) = find_balanced_paren_end(after_lp)
                {
                    flush_plain(&mut plain_buf, &mut out);
                    out.push(EuvMarkdownInline::Image {
                        alt: after_bang[..rb].to_string(),
                        url: after_lp[..rp].trim().to_string(),
                    });
                    advanced = 2 + rb + 2 + rp + 1;
                }
            }
            MD_BYTE_LBRACKET => {
                if let Some(after_fn) = rest.strip_prefix("[^")
                    && let Some(rb) = after_fn.find(']')
                    && rb > 0
                    && !after_fn[..rb].contains(' ')
                {
                    flush_plain(&mut plain_buf, &mut out);
                    out.push(EuvMarkdownInline::FootnoteRef(after_fn[..rb].to_string()));
                    advanced = 2 + rb + 1;
                } else {
                    let after_lb: &str = &rest[1..];
                    if let Some(rb) = find_balanced_bracket_end(after_lb) {
                        let inner_label: &str = &after_lb[..rb];
                        let tail: &str = &after_lb[rb + 1..];
                        if let Some(after_lp) = tail.strip_prefix('(')
                            && let Some(rp) = find_balanced_paren_end(after_lp)
                        {
                            flush_plain(&mut plain_buf, &mut out);
                            let link_url: String = after_lp[..rp].trim().to_string();
                            if let Some((img_alt, img_url)) =
                                parse_standalone_image_line(inner_label.trim())
                            {
                                out.push(EuvMarkdownInline::LinkedImage {
                                    alt: img_alt,
                                    image_url: img_url,
                                    link_url,
                                });
                            } else {
                                out.push(EuvMarkdownInline::Link {
                                    label: inner_label.to_string(),
                                    url: link_url,
                                });
                            }
                            advanced = 1 + rb + 2 + rp + 1;
                        } else if let Some(ref_map) = refs
                            && !ref_map.is_empty()
                            && let Some(after_ref_lb) = tail.strip_prefix('[')
                            && let Some(rb2) = after_ref_lb.find(']')
                        {
                            let raw_key: &str = &after_ref_lb[..rb2];
                            let lookup: String = if raw_key.is_empty() {
                                inner_label.to_ascii_lowercase()
                            } else {
                                raw_key.to_ascii_lowercase()
                            };
                            if let Some(url) = ref_map.get(&lookup) {
                                flush_plain(&mut plain_buf, &mut out);
                                if let Some((img_alt, img_url)) =
                                    parse_standalone_image_line(inner_label.trim())
                                {
                                    out.push(EuvMarkdownInline::LinkedImage {
                                        alt: img_alt,
                                        image_url: img_url,
                                        link_url: url.clone(),
                                    });
                                } else {
                                    out.push(EuvMarkdownInline::Link {
                                        label: inner_label.to_string(),
                                        url: url.clone(),
                                    });
                                }
                                advanced = 1 + rb + 2 + rb2 + 1;
                            }
                        }
                    }
                }
            }
            CODE_BYTE_COLON => {
                if rest.starts_with(CODE_SCHEME_SEP) {
                    let pb: &[u8] = plain_buf.as_bytes();
                    let matched_scheme: Option<&str> = if pb.len() >= CODE_SCHEME_HTTPS_WORD.len()
                        && pb[pb.len() - CODE_SCHEME_HTTPS_WORD.len()..]
                            .eq_ignore_ascii_case(CODE_SCHEME_HTTPS_WORD.as_bytes())
                    {
                        let prev_ok: bool = pb.len() == CODE_SCHEME_HTTPS_WORD.len()
                            || !pb[pb.len() - CODE_SCHEME_HTTPS_WORD.len() - 1]
                                .is_ascii_alphanumeric();
                        if prev_ok {
                            Some(CODE_SCHEME_HTTPS_WORD)
                        } else {
                            None
                        }
                    } else if pb.len() >= CODE_SCHEME_HTTP_WORD.len()
                        && pb[pb.len() - CODE_SCHEME_HTTP_WORD.len()..]
                            .eq_ignore_ascii_case(CODE_SCHEME_HTTP_WORD.as_bytes())
                    {
                        let prev_ok: bool = pb.len() == CODE_SCHEME_HTTP_WORD.len()
                            || !pb[pb.len() - CODE_SCHEME_HTTP_WORD.len() - 1]
                                .is_ascii_alphanumeric();
                        if prev_ok {
                            Some(CODE_SCHEME_HTTP_WORD)
                        } else {
                            None
                        }
                    } else {
                        None
                    };
                    if let Some(scheme_word) = matched_scheme {
                        let mut url_end: usize = CODE_SCHEME_SEP.len();
                        let rb: &[u8] = rest.as_bytes();
                        while url_end < rb.len() {
                            let ub: u8 = rb[url_end];
                            if ub < 0x80 {
                                if ub.is_ascii_whitespace()
                                    || ub == MD_BYTE_LT
                                    || ub == CODE_BYTE_GT
                                    || ub == CODE_BYTE_DQUOTE
                                    || ub == CODE_BYTE_SQUOTE
                                    || ub == CODE_BYTE_BACKTICK
                                {
                                    break;
                                }
                                url_end += 1;
                            } else if let Some(ch) = rest[url_end..].chars().next() {
                                if ch.is_whitespace() || is_cjk_url_terminator(ch) {
                                    break;
                                }
                                url_end += ch.len_utf8();
                            } else {
                                break;
                            }
                        }
                        while url_end > CODE_SCHEME_SEP.len() {
                            let last_b: u8 = rb[url_end - 1];
                            let is_trail: bool = last_b < 0x80
                                && (MD_URL_TRAILING_PUNCT.contains(&last_b)
                                    || (last_b == CODE_BYTE_RPAREN
                                        && !rest[CODE_SCHEME_SEP.len()..url_end].contains('(')));
                            if is_trail {
                                url_end -= 1;
                            } else {
                                break;
                            }
                        }
                        if url_end > CODE_SCHEME_SEP.len() && rest.is_char_boundary(url_end) {
                            let keep_len: usize = plain_buf.len() - scheme_word.len();
                            if plain_buf.is_char_boundary(keep_len) {
                                let prefix_orig: String = plain_buf.split_off(keep_len);
                                let mut raw_url: String =
                                    String::with_capacity(prefix_orig.len() + url_end);
                                raw_url.push_str(&prefix_orig);
                                raw_url.push_str(&rest[..url_end]);
                                let decoded_url: String = decode_html_entities_str(&raw_url);
                                if decoded_url.contains('<') || decoded_url.contains('>') {
                                    plain_buf.push_str(&decoded_url);
                                } else {
                                    flush_plain(&mut plain_buf, &mut out);
                                    out.push(EuvMarkdownInline::Link {
                                        label: decoded_url.clone(),
                                        url: decoded_url,
                                    });
                                }
                                advanced = url_end;
                            }
                        }
                    }
                }
                if advanced == 0 {
                    let after_col: &str = &rest[1..];
                    if let Some(end) = after_col.find(':')
                        && end > 0
                        && end <= MD_EMOJI_MAX_LEN
                        && after_col[..end].bytes().all(|blue_val: u8| {
                            blue_val.is_ascii_alphanumeric()
                                || blue_val == CODE_BYTE_UNDERSCORE
                                || blue_val == MD_BYTE_PLUS
                                || blue_val == MD_BYTE_DASH
                        })
                        && let Some(glyph) = resolve_emoji_shortcode(&after_col[..end])
                    {
                        plain_buf.push_str(glyph);
                        advanced = 2 + end;
                    }
                }
            }
            MD_BYTE_AMP => {
                if let Some((decoded_ch, consumed)) = decode_html_entity_at(rest) {
                    plain_buf.push(decoded_ch);
                    advanced = consumed;
                }
            }
            _ => {}
        }
        if advanced > 0 {
            pos += advanced;
        } else if let Some(ch) = rest.chars().next() {
            plain_buf.push(ch);
            pos += ch.len_utf8();
        } else {
            break;
        }
        let next_pos: usize = next_inline_trigger(bytes, pos);
        if next_pos > pos {
            plain_buf.push_str(&text[pos..next_pos]);
            pos = next_pos;
        }
    }
    flush_plain(&mut plain_buf, &mut out);
    out
}

/// Parses rich inline Markdown formatting (`**bold**`, `*italic*`, `***bold italic***`, `~~strike~~`, `==highlight==`, `^sup^`, `~sub~`, `` `code` ``, `$math$`, `[^fn]`, `[links](url)`, `<url>`, `![img](url)`, `<kbd>Key</kbd>`, and `:emoji:` shortcodes).
///
/// # Arguments
///
/// - `&str` - Raw single-line or paragraph Markdown string.
///
/// # Returns
///
/// - `Vec<EuvMarkdownInline>` - Ordered inline spans.
#[must_use]
pub(crate) fn parse_markdown_inlines(text: &str) -> Vec<EuvMarkdownInline> {
    parse_markdown_inlines_with_refs(text, None)
}

/// Constructs a text-bearing `EuvMarkdownInline` variant from a compact numeric style tag.
///
/// # Arguments
///
/// - `u8` - Variant tag (`0` = `Text`, `1` = `Bold`, `2` = `Italic`, `3` = `BoldItalic`, `4` = `Strike`).
/// - `String` - Token text payload.
///
/// # Returns
///
/// - `EuvMarkdownInline` - Constructed inline span.
#[inline(always)]
#[must_use]
fn make_inline_text_variant(tag: u8, text_value: String) -> EuvMarkdownInline {
    match tag {
        1 => EuvMarkdownInline::Bold(text_value),
        2 => EuvMarkdownInline::Italic(text_value),
        3 => EuvMarkdownInline::BoldItalic(text_value),
        4 => EuvMarkdownInline::Strike(text_value),
        _ => EuvMarkdownInline::Text(text_value),
    }
}

/// Splits a styled text span into word and CJK cluster tokens for flex-wrap inline flow.
/// Returns whether an extended grapheme cluster should break individually inside wrapped inline rows (CJK, wide symbols, or emoji clusters).
///
/// # Arguments
///
/// - `&str` - Single extended grapheme cluster slice.
///
/// # Returns
///
/// - `bool` - `true` when the cluster is a CJK/fullwidth/emoji/wide typographic symbol break unit.
#[must_use]
fn is_breakable_wide_cluster(cluster: &str) -> bool {
    if GlyphKey::is_emoji_presentation_cluster(cluster) {
        return true;
    }
    let Some(first_ch) = cluster.chars().next() else {
        return false;
    };
    let cp: u32 = first_ch as u32;
    SystemFontInfo::is_wide_unicode(first_ch)
        || cp >= 0x2E80
        || matches!(
            first_ch,
            '—' | '–'
                | '…'
                | '“'
                | '”'
                | '‘'
                | '’'
                | '→'
                | '←'
                | '↔'
                | '⇒'
                | '⇐'
                | '•'
                | '·'
        )
}

/// Returns whether a single-scalar cluster is closing CJK/typographic punctuation that should remain attached to the preceding cluster.
///
/// # Arguments
///
/// - `&str` - Candidate trailing grapheme cluster.
///
/// # Returns
///
/// - `bool` - `true` when the cluster should stay glued to the preceding wide unit.
#[must_use]
fn is_closing_inline_punct(cluster: &str) -> bool {
    matches!(
        cluster,
        "，" | "。"
            | "；"
            | "："
            | "！"
            | "？"
            | "）"
            | "】"
            | "》"
            | "」"
            | "』"
            | "、"
            | "”"
            | "’"
    )
}

/// Pushes an ASCII space slice in chunks that stay within the `TextOverflow::Clip` inline limit so trailing spaces are never trimmed.
///
/// # Arguments
///
/// - `&str` - Contiguous ASCII space slice.
/// - `u8` - Variant tag passed to `make_inline_text_variant`.
/// - `&mut Vec<EuvMarkdownInline>` - Output inline token vector.
fn push_inline_space_runs(spaces: &str, tag: u8, out: &mut Vec<EuvMarkdownInline>) {
    let mut offset: usize = 0;
    while offset < spaces.len() {
        let end: usize = (offset + 10).min(spaces.len());
        out.push(make_inline_text_variant(
            tag,
            spaces[offset..end].to_string(),
        ));
        offset = end;
    }
}

/// Splits a text slice into grapheme-safe word/CJK/emoji segments while preserving spaces and preventing mid-cluster splits.
///
/// # Arguments
///
/// - `&str` - Source text slice.
/// - `u8` - Variant tag passed to `make_inline_text_variant`.
/// - `&mut Vec<EuvMarkdownInline>` - Output inline token vector.
fn push_word_split_inline(text_value: &str, tag: u8, out: &mut Vec<EuvMarkdownInline>) {
    if text_value.is_empty() {
        return;
    }
    let bytes: &[u8] = text_value.as_bytes();
    let len: usize = bytes.len();
    let mut pos: usize = 0;
    while pos < len && bytes[pos] == CODE_BYTE_SPACE {
        pos += 1;
    }
    if pos > 0 {
        push_inline_space_runs(&text_value[..pos], tag, out);
    }
    if text_value.is_ascii() {
        while pos < len {
            let start: usize = pos;
            while pos < len && bytes[pos] != CODE_BYTE_SPACE {
                pos += 1;
            }
            let body_end: usize = pos;
            while pos < len && bytes[pos] == CODE_BYTE_SPACE {
                pos += 1;
            }
            if pos > body_end && (pos - start) > 10 {
                out.push(make_inline_text_variant(
                    tag,
                    text_value[start..body_end].to_string(),
                ));
                push_inline_space_runs(&text_value[body_end..pos], tag, out);
            } else {
                out.push(make_inline_text_variant(
                    tag,
                    text_value[start..pos].to_string(),
                ));
            }
        }
        return;
    }
    while pos < len {
        let start: usize = pos;
        if bytes[pos] < 0x80 {
            while pos < len && bytes[pos] < 0x80 && bytes[pos] != CODE_BYTE_SPACE {
                pos += 1;
            }
            while pos < len && bytes[pos] >= 0x80 {
                let next_min_end: usize = text_value[pos..]
                    .chars()
                    .next()
                    .map_or(len, |ch: char| pos + ch.len_utf8());
                let next_end: usize = GlyphKey::next_grapheme_boundary(text_value, pos)
                    .max(next_min_end)
                    .min(len);
                let next_cluster: &str = &text_value[pos..next_end];
                if is_breakable_wide_cluster(next_cluster) {
                    break;
                }
                pos = next_end;
                while pos < len && bytes[pos] < 0x80 && bytes[pos] != CODE_BYTE_SPACE {
                    pos += 1;
                }
            }
        } else {
            let first_min_end: usize = text_value[pos..]
                .chars()
                .next()
                .map_or(len, |ch: char| pos + ch.len_utf8());
            let first_end: usize = GlyphKey::next_grapheme_boundary(text_value, pos)
                .max(first_min_end)
                .min(len);
            let first_cluster: &str = &text_value[pos..first_end];
            pos = first_end;
            if is_breakable_wide_cluster(first_cluster) {
                while pos < len {
                    let next_min_end: usize = text_value[pos..]
                        .chars()
                        .next()
                        .map_or(len, |ch: char| pos + ch.len_utf8());
                    let next_end: usize = GlyphKey::next_grapheme_boundary(text_value, pos)
                        .max(next_min_end)
                        .min(len);
                    let next_cluster: &str = &text_value[pos..next_end];
                    if is_closing_inline_punct(next_cluster) {
                        pos = next_end;
                    } else {
                        break;
                    }
                }
            } else {
                while pos < len {
                    if bytes[pos] < 0x80 {
                        if bytes[pos] == CODE_BYTE_SPACE {
                            break;
                        }
                        pos += 1;
                        continue;
                    }
                    let next_min_end: usize = text_value[pos..]
                        .chars()
                        .next()
                        .map_or(len, |ch: char| pos + ch.len_utf8());
                    let next_end: usize = GlyphKey::next_grapheme_boundary(text_value, pos)
                        .max(next_min_end)
                        .min(len);
                    let next_cluster: &str = &text_value[pos..next_end];
                    if is_breakable_wide_cluster(next_cluster) {
                        break;
                    }
                    pos = next_end;
                }
            }
        }
        let body_end: usize = pos;
        while pos < len && bytes[pos] == CODE_BYTE_SPACE {
            pos += 1;
        }
        let combined: &str = &text_value[start..pos];
        if pos > body_end && inline_word_overflow(combined) == TextOverflow::Wrap {
            out.push(make_inline_text_variant(
                tag,
                text_value[start..body_end].to_string(),
            ));
            push_inline_space_runs(&text_value[body_end..pos], tag, out);
        } else {
            out.push(make_inline_text_variant(tag, combined.to_string()));
        }
    }
}

/// Splits plain inline text into word-granularity / CJK wrap-friendly string segments preserving exact inter-word spaces.
///
/// # Arguments
///
/// - `&str` - Source inline text slice.
///
/// # Returns
///
/// - `Vec<String>` - Wrap-friendly piece strings whose concatenation equals `text_value`.
#[must_use]
pub(crate) fn split_inline_wrap_pieces(text_value: &str) -> Vec<String> {
    if text_value.is_empty() {
        return Vec::new();
    }
    if text_value.is_ascii() {
        let bytes: &[u8] = text_value.as_bytes();
        let len: usize = bytes.len();
        let mut out: Vec<String> = Vec::with_capacity((len / 6).max(2));
        let mut pos: usize = 0;
        while pos < len && bytes[pos] == CODE_BYTE_SPACE {
            pos += 1;
        }
        if pos > 0 {
            let mut rem_s: &str = &text_value[..pos];
            while rem_s.len() > 10 {
                out.push(rem_s[..10].to_string());
                rem_s = &rem_s[10..];
            }
            if !rem_s.is_empty() {
                out.push(rem_s.to_string());
            }
        }
        while pos < len {
            let start: usize = pos;
            while pos < len && bytes[pos] != CODE_BYTE_SPACE {
                pos += 1;
            }
            let body_end: usize = pos;
            while pos < len && bytes[pos] == CODE_BYTE_SPACE {
                pos += 1;
            }
            if pos > body_end && (pos - start) > 10 {
                out.push(text_value[start..body_end].to_string());
                let mut rem_s: &str = &text_value[body_end..pos];
                while rem_s.len() > 10 {
                    out.push(rem_s[..10].to_string());
                    rem_s = &rem_s[10..];
                }
                if !rem_s.is_empty() {
                    out.push(rem_s.to_string());
                }
            } else {
                out.push(text_value[start..pos].to_string());
            }
        }
        return out;
    }
    let mut raw: Vec<EuvMarkdownInline> = Vec::new();
    push_word_split_inline(text_value, 0, &mut raw);
    raw.into_iter()
        .filter_map(|seg: EuvMarkdownInline| match seg {
            EuvMarkdownInline::Text(piece) => Some(piece),
            _ => None,
        })
        .collect()
}

/// Expands multi-word inline text spans into word-granularity spans so `FlexWrap::Wrap` rows wrap cleanly at word boundaries while preserving whole-link identity.
///
/// # Arguments
///
/// - `&[EuvMarkdownInline]` - Parsed inline spans.
///
/// # Returns
///
/// - `Vec<EuvMarkdownInline>` - Word-granularity inline spans preserving spaces, whole links, and non-breakable chips.
#[must_use]
pub(crate) fn expand_inline_words_for_wrap(
    inlines: &[EuvMarkdownInline],
) -> Vec<EuvMarkdownInline> {
    let mut out: Vec<EuvMarkdownInline> = Vec::with_capacity(inlines.len() * 2);
    let total: usize = inlines.len();
    for (idx, seg) in inlines.iter().enumerate() {
        let prev_is_chip: bool = idx > 0
            && matches!(
                inlines[idx - 1],
                EuvMarkdownInline::Code(_) | EuvMarkdownInline::Math(_)
            );
        let next_is_chip: bool = idx + 1 < total
            && matches!(
                inlines[idx + 1],
                EuvMarkdownInline::Code(_) | EuvMarkdownInline::Math(_)
            );
        match seg {
            EuvMarkdownInline::Text(source_val) => {
                let mut slice: &str = source_val.as_str();
                if prev_is_chip {
                    slice = slice.strip_prefix(' ').unwrap_or(slice);
                }
                if next_is_chip {
                    slice = slice.strip_suffix(' ').unwrap_or(slice);
                }
                if !slice.is_empty() {
                    push_word_split_inline(slice, 0, &mut out);
                }
            }
            EuvMarkdownInline::Bold(scale_val) => {
                push_word_split_inline(scale_val.as_str(), 1, &mut out)
            }
            EuvMarkdownInline::Italic(series_item) => {
                push_word_split_inline(series_item.as_str(), 2, &mut out)
            }
            EuvMarkdownInline::BoldItalic(text_slice) => {
                push_word_split_inline(text_slice.as_str(), 3, &mut out)
            }
            EuvMarkdownInline::Strike(source_val_primary) => {
                push_word_split_inline(source_val_primary.as_str(), 4, &mut out)
            }
            other => out.push(other.clone()),
        }
    }
    out
}

/// Selects `TextOverflow::Clip` for short ASCII inline spans (`<= 10` characters) so space advances stay exact while falling back to `TextOverflow::Wrap` otherwise.
///
/// # Arguments
///
/// - `&str` - Inline word token slice.
///
/// # Returns
///
/// - `TextOverflow` - Resolved overflow behavior for the inline span.
#[inline(always)]
#[must_use]
pub(crate) fn inline_word_overflow(text_value: &str) -> TextOverflow {
    if text_value.len() <= 10 && text_value.is_ascii() {
        TextOverflow::Clip
    } else {
        TextOverflow::Wrap
    }
}

/// Flushes accumulated plain text into `out` if non-empty.
///
/// # Arguments
///
/// - `&mut String` - Pending plain text buffer.
/// - `&mut Vec<EuvMarkdownInline>` - Destination inline span vector.
fn flush_plain(buf: &mut String, out: &mut Vec<EuvMarkdownInline>) {
    if !buf.is_empty() {
        out.push(EuvMarkdownInline::Text(take(buf)));
    }
}

/// Infers a sensible syntax-highlighting language tag when a code block omits an explicit `.language(...)`.
///
/// # Arguments
///
/// - `&str` - Source code text.
///
/// # Returns
///
/// - `&'static str` - Inferred language hint (`"rust"`, `"json"`, `"http"`, or `"text"`).
#[must_use]
pub(crate) fn infer_code_language(code: &str) -> &'static str {
    let trimmed: &str = code.trim_start();
    if trimmed.starts_with('{') || trimmed.starts_with('[') {
        CODE_LANG_JSON
    } else if trimmed.starts_with(CODE_HINT_GET) || trimmed.starts_with(CODE_HINT_POST) {
        CODE_LANG_HTTP
    } else if code.contains(CODE_HINT_FN)
        || code.contains(CODE_HINT_LET)
        || code.contains(CODE_HINT_IMPL)
        || code.contains(CODE_HINT_PUB)
    {
        CODE_LANG_RUST
    } else {
        CODE_DEFAULT_LANG
    }
}

/// Parses a link reference definition line (`[key]: https://...`).
///
/// # Arguments
///
/// - `&str` - Trimmed input line.
///
/// # Returns
///
/// - `Option<(String, String)>` - Lowercase reference key and resolved URL.
fn parse_link_ref_def(trimmed: &str) -> Option<(String, String)> {
    let after: &str = trimmed.strip_prefix('[')?;
    if after.starts_with('^') {
        return None;
    }
    let split: usize = after.find("]:")?;
    let key: &str = after[..split].trim();
    if key.is_empty() || key.contains(']') {
        return None;
    }
    let val_raw: &str = after[split + 2..].trim();
    if val_raw.is_empty() {
        return None;
    }
    let url_tok: &str = val_raw.split_whitespace().next()?;
    let clean_url: &str = url_tok
        .strip_prefix('<')
        .and_then(|text_value: &str| text_value.strip_suffix('>'))
        .unwrap_or(url_tok);
    Some((key.to_ascii_lowercase(), clean_url.to_string()))
}

/// Parses a footnote definition header line (`[^id]: text`).
///
/// # Arguments
///
/// - `&str` - Trimmed input line.
///
/// # Returns
///
/// - `Option<(String, String)>` - Footnote identifier and initial content line.
fn parse_footnote_def(trimmed: &str) -> Option<(String, String)> {
    let after: &str = trimmed.strip_prefix("[^")?;
    let split: usize = after.find("]:")?;
    let id: &str = after[..split].trim();
    if id.is_empty() || id.contains(' ') {
        return None;
    }
    let body: &str = after[split + 2..].trim();
    Some((id.to_string(), body.to_string()))
}

/// Checks whether a trimmed line opens a fenced code block (`` ``` `` or `~~~`) without heap allocation.
///
/// # Arguments
///
/// - `&str` - Trimmed input line.
///
/// # Returns
///
/// - `Option<(u8, usize, &str)>` - `(fence_byte, fence_len, borrowed_full_info_string)`.
#[inline(always)]
fn parse_code_fence_open(trimmed: &str) -> Option<(u8, usize, &str)> {
    let first: u8 = *trimmed.as_bytes().first()?;
    if first != CODE_BYTE_BACKTICK && first != CODE_BYTE_TILDE {
        return None;
    }
    let count: usize = trimmed
        .bytes()
        .take_while(|blue_val: &u8| *blue_val == first)
        .count();
    if count < 3 {
        return None;
    }
    let info: &str = trimmed[count..].trim();
    if first == CODE_BYTE_BACKTICK && info.as_bytes().contains(&CODE_BYTE_BACKTICK) {
        return None;
    }
    Some((first, count, info))
}

/// Parses a fenced code info string into language, optional title/filename, and sorted 1-based highlighted line numbers.
///
/// # Arguments
///
/// - `&str` - Trimmed code fence info string (e.g. `rust title="src/main.rs" {1,3-5}`).
///
/// # Returns
///
/// - `(String, Option<String>, Vec<usize>)` - Resolved language tag, optional title/filename, and sorted highlight lines.
#[must_use]
pub(crate) fn parse_code_fence_info(info: &str) -> (String, Option<String>, Vec<usize>) {
    let trimmed: &str = info.trim();
    if trimmed.is_empty() {
        return (CODE_DEFAULT_LANG.to_string(), None, Vec::new());
    }
    let lang_end: usize = trimmed
        .find(|char_value: char| char_value.is_whitespace() || char_value == '{')
        .unwrap_or(trimmed.len());
    let lang_raw: &str = trimmed[..lang_end].trim();
    let language: String = if lang_raw.is_empty() {
        CODE_DEFAULT_LANG.to_string()
    } else {
        lang_raw.to_string()
    };
    let rest: &str = trimmed[lang_end..].trim();
    let mut title: Option<String> = None;
    let mut highlight_lines: Vec<usize> = Vec::new();
    let lower_rest: String = rest.to_ascii_lowercase();
    for prefix in [CODE_META_TITLE_PREFIX, CODE_META_FILENAME_PREFIX] {
        if let Some(pos) = lower_rest.find(prefix) {
            let val_part: &str = rest[pos + prefix.len()..].trim_start();
            let extracted: &str = if let Some(after_q) = val_part.strip_prefix('"') {
                after_q
                    .find('"')
                    .map(|end: usize| &after_q[..end])
                    .unwrap_or(after_q)
            } else if let Some(after_q) = val_part.strip_prefix('\'') {
                after_q
                    .find('\'')
                    .map(|end: usize| &after_q[..end])
                    .unwrap_or(after_q)
            } else {
                val_part.split_whitespace().next().unwrap_or("")
            };
            if !extracted.is_empty() {
                title = Some(extracted.to_string());
                break;
            }
        }
    }
    if let Some(lb) = rest.find('{')
        && let Some(rb_rel) = rest[lb + 1..].find('}')
    {
        let spec: &str = &rest[lb + 1..lb + 1 + rb_rel];
        for seg in spec.split(',') {
            let item: &str = seg.trim();
            if item.is_empty() {
                continue;
            }
            if let Some((start_s, end_s)) = item.split_once('-') {
                let start_n: usize = start_s.trim().parse::<usize>().unwrap_or(0);
                let end_n: usize = end_s.trim().parse::<usize>().unwrap_or(0);
                if start_n > 0 && end_n >= start_n {
                    let capped_end: usize = end_n.min(start_n.saturating_add(256));
                    for ln in start_n..=capped_end {
                        highlight_lines.push(ln);
                    }
                }
            } else if let Ok(ln) = item.parse::<usize>()
                && ln > 0
            {
                highlight_lines.push(ln);
            }
        }
        highlight_lines.sort_unstable();
        highlight_lines.dedup();
    }
    (language, title, highlight_lines)
}

/// Converts a Markdown heading title into a lowercase Unicode-safe URL anchor slug.
///
/// # Arguments
///
/// - `&str` - Heading title text.
///
/// # Returns
///
/// - `String` - Hyphenated URL anchor slug.
#[must_use]
pub(crate) fn markdown_heading_slug(text: &str) -> String {
    let mut out: String = String::with_capacity(text.len());
    let mut prev_dash: bool = false;
    for ch in text.chars() {
        if ch.is_ascii_alphanumeric() {
            out.push(ch.to_ascii_lowercase());
            prev_dash = false;
        } else if ch.is_alphanumeric() {
            for lower in ch.to_lowercase() {
                out.push(lower);
            }
            prev_dash = false;
        } else if !prev_dash && !out.is_empty() {
            out.push('-');
            prev_dash = true;
        }
    }
    while out.ends_with('-') {
        let _: Option<char> = out.pop();
    }
    out
}

/// Returns the substring of `src` immediately following a case-insensitive quoted JSON `key`.
///
/// # Arguments
///
/// - `&'a str` - Raw JSON-like chart spec slice.
/// - `&str` - Lowercase key name to locate.
///
/// # Returns
///
/// - `Option<&'a str>` - Remaining slice immediately after the closing quote of `key`.
fn find_json_key_tail<'a>(src: &'a str, key: &str) -> Option<&'a str> {
    let lower: String = src.to_ascii_lowercase();
    let needle: String = format!("\"{key}\"");
    let pos: usize = lower.find(&needle)?;
    Some(&src[pos + needle.len()..])
}

/// Returns the raw inner slice between `[` and `]` for the first array following a JSON `key`.
///
/// # Arguments
///
/// - `&'a str` - Raw JSON-like chart spec slice.
/// - `&str` - Lowercase key name preceding the array.
///
/// # Returns
///
/// - `Option<&'a str>` - Inner bracketed array text without surrounding brackets.
fn find_json_array_body<'a>(src: &'a str, key: &str) -> Option<&'a str> {
    let rest: &str = find_json_key_tail(src, key)?;
    let lb: usize = rest.find('[')?;
    let rb: usize = rest[lb + 1..].find(']')?;
    Some(&rest[lb + 1..lb + 1 + rb])
}

/// Extracts a quoted or bare scalar value immediately following a JSON key in `src`.
///
/// # Arguments
///
/// - `&str` - Raw JSON-like chart spec slice.
/// - `&str` - Lowercase key name to locate.
///
/// # Returns
///
/// - `Option<String>` - Extracted trimmed scalar string value when present.
fn extract_json_string_field(src: &str, key: &str) -> Option<String> {
    let after_key: &str = find_json_key_tail(src, key)?.trim_start();
    let after_colon: &str = after_key.strip_prefix(':')?.trim_start();
    if let Some(after_q) = after_colon.strip_prefix('"') {
        let end: usize = after_q.find('"')?;
        return Some(after_q[..end].to_string());
    }
    if let Some(after_q) = after_colon.strip_prefix('\'') {
        let end: usize = after_q.find('\'')?;
        return Some(after_q[..end].to_string());
    }
    None
}

/// Extracts a bracketed string array (`["a", "b"]`) following a JSON key in `src`.
///
/// # Arguments
///
/// - `&str` - Raw JSON-like chart spec slice.
/// - `&str` - Lowercase key name preceding the array.
///
/// # Returns
///
/// - `Vec<String>` - Parsed array string elements.
fn extract_json_string_array(src: &str, key: &str) -> Vec<String> {
    let Some(body) = find_json_array_body(src, key) else {
        return Vec::new();
    };
    body.split(',')
        .map(|text_value: &str| {
            text_value
                .trim()
                .trim_matches('"')
                .trim_matches('\'')
                .to_string()
        })
        .filter(|label_str: &String| !label_str.is_empty())
        .collect()
}

/// Extracts a bracketed numeric array (`[10, 20.5, 30]`) following a JSON key in `src`.
///
/// # Arguments
///
/// - `&str` - Raw JSON-like chart spec slice.
/// - `&str` - Lowercase key name preceding the numeric array.
///
/// # Returns
///
/// - `Vec<f32>` - Parsed numeric series values.
fn extract_json_number_array(src: &str, key: &str) -> Vec<f32> {
    let Some(body) = find_json_array_body(src, key) else {
        return Vec::new();
    };
    body.split(',')
        .filter_map(|text_value: &str| text_value.trim().parse::<f32>().ok())
        .collect()
}

/// Parses an embedded Markdown `` ```echart `` / `` ```echarts `` JSON or key-value spec into an `EuvChartOption`.
///
/// # Arguments
///
/// - `&str` - Raw Markdown chart fence source text.
///
/// # Returns
///
/// - `EuvChartOption` - Ready-to-render native vector chart option.
#[must_use]
pub(crate) fn parse_markdown_echart_option(source: &str) -> EuvChartOption {
    let trimmed: &str = source.trim();
    let mut chart_type: String = String::new();
    let mut title_text: String = String::new();
    let mut labels: Vec<String> = Vec::new();
    let mut series_list: Vec<(String, Vec<f32>)> = Vec::new();
    if trimmed.starts_with('{') {
        if let Some(ty) = extract_json_string_field(trimmed, MD_ECHART_KEY_TYPE) {
            chart_type = ty.to_ascii_lowercase();
        }
        if let Some(blend_factor) = extract_json_string_field(trimmed, MD_ECHART_KEY_TITLE) {
            title_text = blend_factor;
        }
        labels = extract_json_string_array(trimmed, MD_ECHART_KEY_LABELS);
        if labels.is_empty() {
            let lower: String = trimmed.to_ascii_lowercase();
            let xa_needle: String = format!("\"{MD_ECHART_KEY_XAXIS}\"");
            if let Some(xa_pos) = lower.find(&xa_needle) {
                labels = extract_json_string_array(&trimmed[xa_pos..], MD_ECHART_KEY_DATA);
            }
        }
        let lower: String = trimmed.to_ascii_lowercase();
        let ser_needle: String = format!("\"{MD_ECHART_KEY_SERIES}\"");
        if let Some(ser_pos) = lower.find(&ser_needle) {
            let ser_slice: &str = &trimmed[ser_pos..];
            let mut cursor: usize = 0;
            while let Some(obj_start_rel) = ser_slice[cursor..].find('{') {
                let obj_start: usize = cursor + obj_start_rel;
                let Some(obj_end_rel) = ser_slice[obj_start..].find('}') else {
                    break;
                };
                let obj_end: usize = obj_start + obj_end_rel + 1;
                let obj: &str = &ser_slice[obj_start..obj_end];
                if chart_type.is_empty()
                    && let Some(ty) = extract_json_string_field(obj, MD_ECHART_KEY_TYPE)
                {
                    chart_type = ty.to_ascii_lowercase();
                }
                let s_name: String = extract_json_string_field(obj, MD_ECHART_KEY_NAME)
                    .unwrap_or_else(|| {
                        format!("{MD_ECHART_DEFAULT_SERIES} {}", series_list.len() + 1)
                    });
                let nums: Vec<f32> = extract_json_number_array(obj, MD_ECHART_KEY_DATA);
                if !nums.is_empty() {
                    series_list.push((s_name, nums));
                }
                cursor = obj_end;
            }
        }
        if series_list.is_empty() {
            let nums: Vec<f32> = extract_json_number_array(trimmed, MD_ECHART_KEY_DATA);
            if !nums.is_empty() {
                series_list.push((MD_ECHART_DEFAULT_SERIES.to_string(), nums));
            }
        }
    } else {
        for raw_line in trimmed.lines() {
            let line: &str = raw_line.trim();
            if line.is_empty() || line.starts_with('#') || line.starts_with("//") {
                continue;
            }
            let Some((key_raw, val_raw)) = line.split_once(':') else {
                continue;
            };
            let key: String = key_raw.trim().to_ascii_lowercase();
            let val: &str = val_raw.trim();
            if key == MD_ECHART_KEY_TYPE {
                chart_type = val.trim_matches('"').to_ascii_lowercase();
            } else if key == MD_ECHART_KEY_TITLE {
                title_text = val.trim_matches('"').trim_matches('\'').to_string();
            } else if key == MD_ECHART_KEY_LABELS || key == MD_ECHART_KEY_XAXIS {
                labels = val
                    .trim_matches(|char_value: char| char_value == '[' || char_value == ']')
                    .split(',')
                    .map(|text_value: &str| {
                        text_value
                            .trim()
                            .trim_matches('"')
                            .trim_matches('\'')
                            .to_string()
                    })
                    .filter(|label_str: &String| !label_str.is_empty())
                    .collect();
            } else if key == MD_ECHART_KEY_SERIES {
                let (s_name, num_part): (String, &str) =
                    if let Some((item_count, rhs)) = val.split_once('=') {
                        (item_count.trim().to_string(), rhs.trim())
                    } else {
                        (
                            format!("{MD_ECHART_DEFAULT_SERIES} {}", series_list.len() + 1),
                            val,
                        )
                    };
                let nums: Vec<f32> = num_part
                    .trim_matches(|codepoint_ch: char| codepoint_ch == '[' || codepoint_ch == ']')
                    .split(',')
                    .filter_map(|content_text: &str| content_text.trim().parse::<f32>().ok())
                    .collect();
                if !nums.is_empty() {
                    series_list.push((s_name, nums));
                }
            } else if key == MD_ECHART_KEY_DATA {
                let nums: Vec<f32> = val
                    .trim_matches(|char_item: char| char_item == '[' || char_item == ']')
                    .split(',')
                    .filter_map(|source_val: &str| source_val.trim().parse::<f32>().ok())
                    .collect();
                if !nums.is_empty() {
                    series_list.push((MD_ECHART_DEFAULT_SERIES.to_string(), nums));
                }
            } else if let Ok(item_val) = val.parse::<f32>() {
                labels.push(key_raw.trim().trim_matches('"').to_string());
                if series_list.is_empty() {
                    series_list.push((MD_ECHART_DEFAULT_SERIES.to_string(), vec![item_val]));
                } else {
                    series_list[0].1.push(item_val);
                }
            }
        }
    }
    if series_list.is_empty() {
        series_list.push((MD_ECHART_DEFAULT_SERIES.to_string(), vec![10.0, 24.0, 18.0]));
    }
    let max_len: usize = series_list
        .iter()
        .map(|(_, tex_v): &(String, Vec<f32>)| tex_v.len())
        .max()
        .unwrap_or(0);
    if labels.len() < max_len {
        for idx in labels.len()..max_len {
            labels.push(format!("{MD_ECHART_FALLBACK_ITEM} {}", idx + 1));
        }
    }
    let mut opt: EuvChartOption = EuvChartOption::default();
    if !title_text.is_empty() {
        opt = opt.title(EuvChartTitle::new(title_text));
    }
    if chart_type == MD_ECHART_TYPE_PIE || chart_type == MD_ECHART_TYPE_DONUT {
        let mut slices: Vec<EuvChartPieSlice> = Vec::with_capacity(labels.len());
        let first_vals: &[f32] = series_list
            .first()
            .map(|(_, bary_v): &(String, Vec<f32>)| bary_v.as_slice())
            .unwrap_or(&[]);
        for (idx, val) in first_vals.iter().enumerate() {
            let label_text: String = labels
                .get(idx)
                .cloned()
                .unwrap_or_else(|| format!("{MD_ECHART_FALLBACK_ITEM} {}", idx + 1));
            slices.push(EuvChartPieSlice::new(label_text, val.max(0.0)));
        }
        let mut pie: EuvChartPieSeries = EuvChartPieSeries::new(slices);
        if chart_type == MD_ECHART_TYPE_DONUT {
            pie = pie.donut(0.5);
        }
        opt = opt
            .legend(EuvChartLegend::at(EuvChartPosition::Bottom))
            .tooltip(EuvChartTooltip::item())
            .add_series(EuvChartSeries::new(
                MD_ECHART_DEFAULT_SERIES,
                EuvChartSeriesData::Pie(pie),
            ));
        return opt;
    }
    opt = opt
        .legend(EuvChartLegend::at(EuvChartPosition::Top))
        .tooltip(EuvChartTooltip::axis(EuvChartAxisPointerType::Line))
        .x_axis(EuvChartAxis::category(labels))
        .y_axis(EuvChartAxis::default());
    let is_line: bool = chart_type == MD_ECHART_TYPE_LINE || chart_type == MD_ECHART_TYPE_AREA;
    let is_area: bool = chart_type == MD_ECHART_TYPE_AREA;
    for (s_name, vals) in series_list {
        let data: EuvChartSeriesData = if is_line {
            let mut ls: EuvChartLineSeries = EuvChartLineSeries::from_values(vals).smooth(true);
            if is_area {
                ls = ls.area(0.24);
            }
            EuvChartSeriesData::Line(ls)
        } else {
            EuvChartSeriesData::Bar(EuvChartBarSeries::from_values(vals).bar_radius(4.0))
        };
        opt = opt.add_series(EuvChartSeries::new(s_name, data));
    }
    opt
}

/// Checks whether a trimmed line closes a fenced code block opened with `(fence_byte, min_len)`.
///
/// # Arguments
///
/// - `&str` - Trimmed input line.
/// - `u8` - Fence marker byte.
/// - `usize` - Minimum fence length.
///
/// # Returns
///
/// - `bool` - `true` when the line closes the fence.
#[inline(always)]
fn is_code_fence_close(trimmed: &str, fence_byte: u8, min_len: usize) -> bool {
    let count: usize = trimmed
        .bytes()
        .take_while(|blue_val: &u8| *blue_val == fence_byte)
        .count();
    count >= min_len && trimmed[count..].trim().is_empty()
}

/// Checks whether a trimmed line is a thematic horizontal rule (`---`, `***`, `___`) without heap allocation.
///
/// # Arguments
///
/// - `&str` - Trimmed input line.
///
/// # Returns
///
/// - `bool` - `true` when the line is a valid Markdown horizontal rule.
#[inline(always)]
fn is_horizontal_rule(trimmed: &str) -> bool {
    let bytes: &[u8] = trimmed.as_bytes();
    let first: u8 = match bytes.first() {
        Some(&blue_val)
            if blue_val == MD_BYTE_DASH
                || blue_val == MD_BYTE_STAR
                || blue_val == CODE_BYTE_UNDERSCORE =>
        {
            blue_val
        }
        _ => return false,
    };
    let mut count: usize = 0;
    if trimmed.is_ascii() {
        for &byte_val in bytes {
            if byte_val == first {
                count += 1;
            } else if !byte_val.is_ascii_whitespace() {
                return false;
            }
        }
    } else {
        let first_ch: char = first as char;
        for ch in trimmed.chars() {
            if ch == first_ch {
                count += 1;
            } else if !ch.is_whitespace() {
                return false;
            }
        }
    }
    count >= 3
}

/// Parses a single named or numeric HTML character entity at the start of `rest` (`&lt;`, `&gt;`, `&amp;`, `&quot;`, `&apos;`, `&nbsp;`, `&#39;`, `&#x27;`, etc.).
///
/// # Arguments
///
/// - `&str` - Input slice starting at `'&'`.
///
/// # Returns
///
/// - `Option<(char, usize)>` - Decoded Unicode scalar and total bytes consumed including `'&'` and `';'`.
fn decode_html_entity_at(rest: &str) -> Option<(char, usize)> {
    let after_amp: &str = rest.strip_prefix('&')?;
    let semi_pos: usize = after_amp.find(';')?;
    if semi_pos == 0 || semi_pos > 10 {
        return None;
    }
    let body: &str = &after_amp[..semi_pos];
    let ch: char = if let Some(num) = body.strip_prefix('#') {
        let code: u32 = if let Some(hex) = num.strip_prefix('x').or_else(|| num.strip_prefix('X')) {
            if hex.is_empty() || hex.len() > 6 {
                return None;
            }
            u32::from_str_radix(hex, 16).ok()?
        } else {
            if num.is_empty() || num.len() > 7 {
                return None;
            }
            num.parse::<u32>().ok()?
        };
        if code == 0 {
            return None;
        }
        char::from_u32(code)?
    } else if body.eq_ignore_ascii_case(MD_HTML_ENTITY_LT) {
        '<'
    } else if body.eq_ignore_ascii_case(MD_HTML_ENTITY_GT) {
        '>'
    } else if body.eq_ignore_ascii_case(MD_HTML_ENTITY_AMP) {
        '&'
    } else if body.eq_ignore_ascii_case(MD_HTML_ENTITY_QUOT) {
        '"'
    } else if body.eq_ignore_ascii_case(MD_HTML_ENTITY_APOS) {
        '\''
    } else if body.eq_ignore_ascii_case(MD_HTML_ENTITY_NBSP) {
        ' '
    } else if body.eq_ignore_ascii_case(MD_HTML_ENTITY_COPY) {
        '©'
    } else if body.eq_ignore_ascii_case(MD_HTML_ENTITY_MDASH) {
        '—'
    } else if body.eq_ignore_ascii_case(MD_HTML_ENTITY_NDASH) {
        '–'
    } else if body.eq_ignore_ascii_case(MD_HTML_ENTITY_HELLIP) {
        '…'
    } else {
        return None;
    };
    Some((ch, 1 + semi_pos + 1))
}

/// Decodes all recognized HTML character entities inside a non-code Markdown prose or URL slice.
///
/// # Arguments
///
/// - `&str` - Source UTF-8 string.
///
/// # Returns
///
/// - `String` - String with recognized HTML entities decoded.
pub(crate) fn decode_html_entities_str(input: &str) -> String {
    if !input.as_bytes().contains(&MD_BYTE_AMP) {
        return input.to_string();
    }
    let mut out: String = String::with_capacity(input.len());
    let mut pos: usize = 0;
    let bytes: &[u8] = input.as_bytes();
    while pos < bytes.len() {
        if bytes[pos] == MD_BYTE_AMP
            && let Some((ch, consumed)) = decode_html_entity_at(&input[pos..])
        {
            out.push(ch);
            pos += consumed;
            continue;
        }
        if let Some(ch) = input[pos..].chars().next() {
            out.push(ch);
            pos += ch.len_utf8();
        } else {
            break;
        }
    }
    out
}

/// Parses a VuePress/VitePress container callout opening line (`::: tip`, `::: warning Custom Title`, `::: info`, etc.).
///
/// # Arguments
///
/// - `&str` - Trimmed input line.
///
/// # Returns
///
/// - `Option<(EuvMarkdownAlertKind, Option<String>)>` - Matching alert kind and optional custom title if this opens a container callout.
fn parse_container_callout_open(trimmed: &str) -> Option<(EuvMarkdownAlertKind, Option<String>)> {
    let after: &str = trimmed.strip_prefix(MD_CALLOUT_FENCE)?.trim();
    if after.is_empty() {
        return None;
    }
    let kw: &str = after.split_whitespace().next()?;
    let rest_title: &str = after[kw.len()..].trim();
    let title: Option<String> = if rest_title.is_empty() {
        None
    } else {
        Some(rest_title.to_string())
    };
    let kind: EuvMarkdownAlertKind =
        if kw.eq_ignore_ascii_case(MD_CALLOUT_NOTE) || kw.eq_ignore_ascii_case(MD_CALLOUT_INFO) {
            EuvMarkdownAlertKind::Note
        } else if kw.eq_ignore_ascii_case(MD_CALLOUT_TIP) {
            EuvMarkdownAlertKind::Tip
        } else if kw.eq_ignore_ascii_case(MD_CALLOUT_IMPORTANT) {
            EuvMarkdownAlertKind::Important
        } else if kw.eq_ignore_ascii_case(MD_CALLOUT_WARNING) {
            EuvMarkdownAlertKind::Warning
        } else if kw.eq_ignore_ascii_case(MD_CALLOUT_DANGER)
            || kw.eq_ignore_ascii_case(MD_CALLOUT_CAUTION)
        {
            EuvMarkdownAlertKind::Caution
        } else {
            EuvMarkdownAlertKind::Note
        };
    Some((kind, title))
}

/// Checks whether a container callout line opens a collapsible `::: details [Title]` disclosure block.
///
/// # Arguments
///
/// - `&str` - Trimmed input line.
///
/// # Returns
///
/// - `Option<String>` - Disclosure summary title when the line opens a `::: details` container.
fn parse_container_details_open(trimmed: &str) -> Option<String> {
    let after: &str = trimmed.strip_prefix(MD_CALLOUT_FENCE)?.trim();
    let kw: &str = after.split_whitespace().next()?;
    if !kw.eq_ignore_ascii_case(MD_CALLOUT_DETAILS) {
        return None;
    }
    let title: &str = after[kw.len()..].trim();
    Some(if title.is_empty() {
        MD_DETAILS_DEFAULT_SUMMARY.to_string()
    } else {
        title.to_string()
    })
}

/// Checks whether a raw line starts a 4-space or tab indented Markdown code block.
///
/// # Arguments
///
/// - `&str` - Raw input line.
///
/// # Returns
///
/// - `bool` - `true` when the line is indented as a code block and is not blank or a list item.
#[inline(always)]
fn is_indented_code_line(raw: &str) -> bool {
    !raw.trim().is_empty()
        && (raw.starts_with(MD_INDENT_CODE_SPACES) || raw.starts_with('\t'))
        && !is_list_line(raw)
}

/// Strips one 4-space or single-tab code indentation level from `raw`.
///
/// # Arguments
///
/// - `&str` - Raw indented code line.
///
/// # Returns
///
/// - `&str` - Line slice with one level of code indentation removed.
#[inline(always)]
fn strip_code_indent(raw: &str) -> &str {
    if let Some(rest) = raw.strip_prefix(MD_INDENT_CODE_SPACES) {
        rest
    } else if let Some(rest) = raw.strip_prefix('\t') {
        rest
    } else {
        raw.trim_start_matches(' ')
    }
}

/// Checks in zero allocations whether `body_lines[idx]` starts a new block construct that terminates a paragraph.
///
/// # Arguments
///
/// - `&[&str]` - Filtered document body lines.
/// - `usize` - Candidate continuation line index.
///
/// # Returns
///
/// - `bool` - `true` when line `idx` must terminate the current paragraph.
#[inline(always)]
fn is_paragraph_terminator(body_lines: &[&str], idx: usize) -> bool {
    let cur_raw: &str = body_lines[idx];
    let cur: &str = cur_raw.trim();
    cur.is_empty()
        || parse_code_fence_open(cur).is_some()
        || cur.starts_with("$$")
        || parse_container_callout_open(cur).is_some()
        || parse_heading_line(cur).is_some()
        || cur.starts_with('>')
        || (cur.as_bytes().contains(&MD_BYTE_PIPE)
            && idx + 1 < body_lines.len()
            && is_table_separator(body_lines[idx + 1].trim()))
        || (cur.starts_with("![") && cur.ends_with(')'))
        || cur.starts_with(MD_DETAILS_OPEN_TAG)
        || is_horizontal_rule(cur)
        || is_list_line(cur_raw)
        || (idx + 1 < body_lines.len() && body_lines[idx + 1].trim_start().starts_with(": "))
}

/// Counts leading indentation width of `raw` in spaces (treating one `\t` as 4 spaces).
///
/// # Arguments
///
/// - `&str` - Raw input line.
///
/// # Returns
///
/// - `usize` - Leading indentation width in spaces.
fn count_leading_indent(raw: &str) -> usize {
    let mut cols: usize = 0;
    for blue_val in raw.bytes() {
        if blue_val == CODE_BYTE_SPACE {
            cols += 1;
        } else if blue_val == b'\t' {
            cols += 4;
        } else {
            break;
        }
    }
    cols
}

/// Strips up to `max_cols` columns of leading spaces (or one leading tab) from `raw`.
///
/// # Arguments
///
/// - `&str` - Raw input line.
/// - `usize` - Maximum leading space columns to strip.
///
/// # Returns
///
/// - `&str` - Dedented line slice.
fn strip_leading_indent(raw: &str, max_cols: usize) -> &str {
    if max_cols == 0 {
        return raw;
    }
    if let Some(after_tab) = raw.strip_prefix('\t') {
        return after_tab;
    }
    let bytes: &[u8] = raw.as_bytes();
    let mut pos: usize = 0;
    while pos < bytes.len() && pos < max_cols && bytes[pos] == CODE_BYTE_SPACE {
        pos += 1;
    }
    &raw[pos..]
}

/// Recursively parses nested Markdown lines into child `EuvMarkdownBlock` nodes bounded by `MD_MAX_BLOCK_NEST_DEPTH`.
///
/// # Arguments
///
/// - `&[String]` - Raw inner container lines.
/// - `usize` - Current recursion depth.
///
/// # Returns
///
/// - `Vec<EuvMarkdownBlock>` - Parsed child blocks (empty if `depth >= MD_MAX_BLOCK_NEST_DEPTH` or input has no content).
fn parse_nested_markdown_blocks(lines: &[String], depth: usize) -> Vec<EuvMarkdownBlock> {
    if depth >= MD_MAX_BLOCK_NEST_DEPTH
        || lines
            .iter()
            .all(|text_value: &String| text_value.trim().is_empty())
    {
        return Vec::new();
    }
    let joined: String = lines.join("\n");
    parse_markdown_blocks_depth(&joined, depth + 1)
}

/// Parses a complete GitHub-Flavored & Extended Markdown document into structured `EuvMarkdownBlock` nodes.
///
/// # Arguments
///
/// - `&str` - Raw Markdown source text.
///
/// # Returns
///
/// - `Vec<EuvMarkdownBlock>` - Ordered block-level Markdown AST.
#[must_use]
pub(crate) fn parse_markdown_blocks(source: &str) -> Vec<EuvMarkdownBlock> {
    parse_markdown_blocks_depth(source, 0)
}

/// Parses Markdown blocks recursively with explicit container nesting `depth` bounded by `MD_MAX_BLOCK_NEST_DEPTH`.
///
/// # Arguments
///
/// - `&str` - Raw Markdown source text.
/// - `usize` - Current block recursion depth (`0` at document root).
///
/// # Returns
///
/// - `Vec<EuvMarkdownBlock>` - Ordered block-level Markdown AST.
#[must_use]
pub(crate) fn parse_markdown_blocks_depth(source: &str, depth: usize) -> Vec<EuvMarkdownBlock> {
    let raw_lines: Vec<&str> = source.lines().collect();
    let mut refs: HashMap<String, String> = HashMap::new();
    let mut footnotes: Vec<EuvMarkdownFootnote> = Vec::new();
    let mut filtered_lines: Option<Vec<&str>> = None;
    if source.contains("]:") {
        let mut scan_idx: usize = 0;
        let mut in_fence: Option<(u8, usize)> = None;
        while scan_idx < raw_lines.len() {
            let line: &str = raw_lines[scan_idx];
            let trimmed: &str = line.trim();
            if let Some((framebuffer, fl)) = in_fence {
                if is_code_fence_close(trimmed, framebuffer, fl) {
                    in_fence = None;
                }
                if let Some(ref mut buf) = filtered_lines {
                    buf.push(line);
                }
                scan_idx += 1;
                continue;
            }
            if let Some((frame_pixels, fl, _)) = parse_code_fence_open(trimmed) {
                in_fence = Some((frame_pixels, fl));
                if let Some(ref mut buf) = filtered_lines {
                    buf.push(line);
                }
                scan_idx += 1;
                continue;
            }
            if trimmed.starts_with('[') {
                if let Some((fn_id, mut fn_body)) = parse_footnote_def(trimmed) {
                    if filtered_lines.is_none() {
                        let mut buf: Vec<&str> = Vec::with_capacity(raw_lines.len());
                        buf.extend_from_slice(&raw_lines[..scan_idx]);
                        filtered_lines = Some(buf);
                    }
                    scan_idx += 1;
                    while scan_idx < raw_lines.len()
                        && (raw_lines[scan_idx].starts_with("  ")
                            || raw_lines[scan_idx].starts_with('\t'))
                    {
                        let cont: &str = raw_lines[scan_idx].trim();
                        if !cont.is_empty() {
                            if !fn_body.is_empty() {
                                fn_body.push(' ');
                            }
                            fn_body.push_str(cont);
                        }
                        scan_idx += 1;
                    }
                    footnotes.push(EuvMarkdownFootnote::new(fn_id, fn_body));
                    continue;
                }
                if let Some((key, url)) = parse_link_ref_def(trimmed) {
                    if filtered_lines.is_none() {
                        let mut buf: Vec<&str> = Vec::with_capacity(raw_lines.len());
                        buf.extend_from_slice(&raw_lines[..scan_idx]);
                        filtered_lines = Some(buf);
                    }
                    let _: Option<String> = refs.insert(key, url);
                    scan_idx += 1;
                    continue;
                }
            }
            if let Some(ref mut buf) = filtered_lines {
                buf.push(line);
            }
            scan_idx += 1;
        }
    }
    let body_lines: &[&str] = filtered_lines.as_deref().unwrap_or(&raw_lines);
    let refs_opt: Option<&HashMap<String, String>> =
        if refs.is_empty() { None } else { Some(&refs) };
    let total: usize = body_lines.len();
    let mut idx: usize = 0;
    let mut blocks: Vec<EuvMarkdownBlock> = Vec::with_capacity((total / 4).clamp(4, 32));
    while idx < total {
        let raw: &str = body_lines[idx];
        let trimmed: &str = raw.trim();
        if trimmed.is_empty() {
            idx += 1;
            continue;
        }
        if let Some((framebuffer_primary, fl, info)) = parse_code_fence_open(trimmed) {
            let fence_indent: usize = count_leading_indent(raw);
            let (lang, title, highlight_lines): (String, Option<String>, Vec<usize>) =
                parse_code_fence_info(info);
            idx += 1;
            let code_start: usize = idx;
            while idx < total
                && !is_code_fence_close(body_lines[idx].trim(), framebuffer_primary, fl)
            {
                idx += 1;
            }
            let joined: String = if fence_indent > 0 {
                body_lines[code_start..idx]
                    .iter()
                    .map(|line_item: &&str| strip_leading_indent(line_item, fence_indent))
                    .collect::<Vec<&str>>()
                    .join("\n")
            } else {
                body_lines[code_start..idx].join("\n")
            };
            if idx < total {
                idx += 1;
            }
            if lang.eq_ignore_ascii_case(CODE_LANG_MERMAID) {
                blocks.push(EuvMarkdownBlock::Mermaid { source: joined });
            } else if lang.eq_ignore_ascii_case(CODE_LANG_ECHART)
                || lang.eq_ignore_ascii_case(CODE_LANG_ECHARTS)
            {
                blocks.push(EuvMarkdownBlock::EChart { source: joined });
            } else if lang.eq_ignore_ascii_case(CODE_LANG_MATH)
                || lang.eq_ignore_ascii_case(CODE_LANG_LATEX)
            {
                blocks.push(EuvMarkdownBlock::MathBlock(joined));
            } else {
                blocks.push(EuvMarkdownBlock::CodeBlock {
                    language: lang,
                    title,
                    highlight_lines,
                    code: joined,
                });
            }
            continue;
        }
        if is_indented_code_line(raw) {
            let mut code_lines: Vec<&str> = Vec::new();
            while idx < total {
                let line_raw: &str = body_lines[idx];
                if line_raw.starts_with(MD_INDENT_CODE_SPACES) || line_raw.starts_with('\t') {
                    code_lines.push(strip_code_indent(line_raw));
                    idx += 1;
                } else if line_raw.trim().is_empty()
                    && idx + 1 < total
                    && (body_lines[idx + 1].starts_with(MD_INDENT_CODE_SPACES)
                        || body_lines[idx + 1].starts_with('\t'))
                {
                    code_lines.push("");
                    idx += 1;
                } else {
                    break;
                }
            }
            blocks.push(EuvMarkdownBlock::CodeBlock {
                language: CODE_DEFAULT_LANG.to_string(),
                title: None,
                highlight_lines: Vec::new(),
                code: code_lines.join("\n"),
            });
            continue;
        }
        if let Some(after_math) = trimmed.strip_prefix("$$") {
            if let Some(inline_body) = after_math.strip_suffix("$$")
                && !inline_body.trim().is_empty()
            {
                blocks.push(EuvMarkdownBlock::MathBlock(inline_body.trim().to_string()));
                idx += 1;
                continue;
            }
            idx += 1;
            let mut math_lines: Vec<&str> = Vec::new();
            let first_rem: &str = after_math.trim();
            if !first_rem.is_empty() {
                math_lines.push(first_rem);
            }
            while idx < total && !body_lines[idx].trim().ends_with("$$") {
                math_lines.push(body_lines[idx].trim());
                idx += 1;
            }
            if idx < total {
                let tail: &str = body_lines[idx]
                    .trim()
                    .strip_suffix("$$")
                    .unwrap_or("")
                    .trim();
                if !tail.is_empty() {
                    math_lines.push(tail);
                }
                idx += 1;
            }
            blocks.push(EuvMarkdownBlock::MathBlock(math_lines.join("\n")));
            continue;
        }
        if let Some(details_summary) = parse_container_details_open(trimmed) {
            let body: Vec<String> = collect_container_block_lines(body_lines, &mut idx);
            let children: Vec<EuvMarkdownBlock> = parse_nested_markdown_blocks(&body, depth);
            blocks.push(EuvMarkdownBlock::Details {
                summary: details_summary,
                open: false,
                body,
                children,
            });
            continue;
        }
        if let Some((callout_kind, callout_title)) = parse_container_callout_open(trimmed) {
            let c_lines: Vec<String> = collect_container_block_lines(body_lines, &mut idx);
            let children: Vec<EuvMarkdownBlock> = parse_nested_markdown_blocks(&c_lines, depth);
            blocks.push(EuvMarkdownBlock::Quote {
                kind: callout_kind,
                title: callout_title,
                depth: depth + 1,
                lines: c_lines,
                children,
            });
            continue;
        }
        if trimmed.starts_with(MD_DETAILS_OPEN_TAG) {
            let tag_end: usize = trimmed.find('>').unwrap_or(trimmed.len());
            let open_tag_slice: &str = &trimmed[..tag_end];
            let starts_open: bool = open_tag_slice
                .to_ascii_lowercase()
                .contains(MD_DETAILS_OPEN_ATTR);
            let mut summary: String = MD_DETAILS_DEFAULT_SUMMARY.to_string();
            let mut body: Vec<String> = Vec::new();
            let inline_after: &str = if tag_end < trimmed.len() {
                trimmed[tag_end + 1..].trim()
            } else {
                ""
            };
            if let Some(after_sum) = inline_after.strip_prefix(MD_SUMMARY_OPEN_TAG) {
                if let Some(close_pos) = after_sum.find(MD_SUMMARY_CLOSE_TAG) {
                    summary = after_sum[..close_pos].trim().to_string();
                    let tail: &str = after_sum[close_pos + MD_SUMMARY_CLOSE_TAG.len()..].trim();
                    if let Some(before_close) = tail.strip_suffix(MD_DETAILS_CLOSE_TAG) {
                        if !before_close.trim().is_empty() {
                            body.push(before_close.trim().to_string());
                        }
                        let children: Vec<EuvMarkdownBlock> =
                            parse_nested_markdown_blocks(&body, depth);
                        idx += 1;
                        blocks.push(EuvMarkdownBlock::Details {
                            summary,
                            open: starts_open,
                            body,
                            children,
                        });
                        continue;
                    }
                    if !tail.is_empty() {
                        body.push(tail.to_string());
                    }
                } else {
                    summary = after_sum.trim().to_string();
                }
            }
            idx += 1;
            let mut in_fence: Option<(u8, usize)> = None;
            while idx < total {
                let line_raw: &str = body_lines[idx];
                let lt: &str = line_raw.trim();
                if let Some((framebuffer_local, fl)) = in_fence {
                    if is_code_fence_close(lt, framebuffer_local, fl) {
                        in_fence = None;
                    }
                    body.push(line_raw.to_string());
                    idx += 1;
                    continue;
                }
                if let Some((framebuffer_cur, fl, _)) = parse_code_fence_open(lt) {
                    in_fence = Some((framebuffer_cur, fl));
                    body.push(line_raw.to_string());
                    idx += 1;
                    continue;
                }
                if lt.starts_with(MD_DETAILS_CLOSE_TAG) {
                    idx += 1;
                    break;
                }
                if let Some(after) = lt.strip_prefix(MD_SUMMARY_OPEN_TAG) {
                    summary = after
                        .strip_suffix(MD_SUMMARY_CLOSE_TAG)
                        .unwrap_or(after)
                        .trim()
                        .to_string();
                } else {
                    body.push(line_raw.to_string());
                }
                idx += 1;
            }
            let children: Vec<EuvMarkdownBlock> = parse_nested_markdown_blocks(&body, depth);
            blocks.push(EuvMarkdownBlock::Details {
                summary,
                open: starts_open,
                body,
                children,
            });
            continue;
        }
        if is_horizontal_rule(trimmed) {
            blocks.push(EuvMarkdownBlock::Divider);
            idx += 1;
            continue;
        }
        if let Some((level, heading_txt)) = parse_heading_line(trimmed) {
            blocks.push(EuvMarkdownBlock::Heading {
                level,
                text: heading_txt.to_string(),
            });
            idx += 1;
            continue;
        }
        if let Some((alt, url)) = parse_standalone_image_line(trimmed) {
            blocks.push(EuvMarkdownBlock::Image { alt, url });
            idx += 1;
            continue;
        }
        if is_html_wrapper_only_line(trimmed) {
            idx += 1;
            continue;
        }
        if trimmed.starts_with('>') {
            let mut q_lines: Vec<String> = Vec::new();
            while idx < total && body_lines[idx].trim_start().starts_with('>') {
                let after_gt: &str = body_lines[idx].trim_start().strip_prefix('>').unwrap_or("");
                let stripped: &str = after_gt.strip_prefix(' ').unwrap_or(after_gt);
                q_lines.push(stripped.to_string());
                idx += 1;
            }
            let (kind, clean_lines): (EuvMarkdownAlertKind, Vec<String>) =
                classify_quote_alert(q_lines);
            let children: Vec<EuvMarkdownBlock> = parse_nested_markdown_blocks(&clean_lines, depth);
            blocks.push(EuvMarkdownBlock::Quote {
                kind,
                title: None,
                depth: depth + 1,
                lines: clean_lines,
                children,
            });
            continue;
        }
        if trimmed.as_bytes().contains(&MD_BYTE_PIPE)
            && idx + 1 < total
            && let Some(alignments) = try_parse_table_alignments(body_lines[idx + 1].trim())
        {
            let headers: Vec<String> = split_table_row(trimmed);
            idx += 2;
            let mut rows: Vec<Vec<String>> = Vec::new();
            while idx < total {
                let row_t: &str = body_lines[idx].trim();
                if row_t.is_empty() || !row_t.as_bytes().contains(&MD_BYTE_PIPE) {
                    break;
                }
                rows.push(split_table_row(row_t));
                idx += 1;
            }
            blocks.push(EuvMarkdownBlock::Table {
                headers,
                alignments,
                rows,
            });
            continue;
        }
        if let Some((ordered, start_num, first_item)) = parse_list_line(raw) {
            let mut items: Vec<EuvMarkdownListItem> = vec![first_item];
            idx += 1;
            while idx < total {
                if let Some((item_ord, _, item)) = parse_list_line(body_lines[idx])
                    && (item_ord == ordered || item.get_depth() > 0)
                {
                    items.push(item);
                    idx += 1;
                    continue;
                }
                let mut probe: usize = idx;
                while probe < total && body_lines[probe].trim().is_empty() {
                    probe += 1;
                }
                if probe < total {
                    let probe_raw: &str = body_lines[probe];
                    if let Some((item_ord, _, item)) = parse_list_line(probe_raw)
                        && (item_ord == ordered || item.get_depth() > 0)
                    {
                        items.push(item);
                        idx = probe + 1;
                        continue;
                    }
                    let cont_indent: usize = count_leading_indent(probe_raw);
                    if cont_indent >= 2 && !is_list_line(probe_raw) {
                        let base_indent: usize = cont_indent.min(4);
                        let mut cont_lines: Vec<String> = Vec::new();
                        let mut in_fence: Option<(u8, usize)> = None;
                        idx = probe;
                        while idx < total {
                            let lr: &str = body_lines[idx];
                            let lt: &str = lr.trim();
                            if let Some((framebuffer_slot, fl)) = in_fence {
                                if is_code_fence_close(lt, framebuffer_slot, fl) {
                                    in_fence = None;
                                }
                                cont_lines.push(strip_leading_indent(lr, base_indent).to_string());
                                idx += 1;
                                continue;
                            }
                            if lt.is_empty() {
                                let mut next_nb: usize = idx + 1;
                                while next_nb < total && body_lines[next_nb].trim().is_empty() {
                                    next_nb += 1;
                                }
                                if next_nb < total
                                    && count_leading_indent(body_lines[next_nb]) >= 2
                                    && !is_list_line(body_lines[next_nb])
                                {
                                    cont_lines.push(String::new());
                                    idx += 1;
                                    continue;
                                }
                                break;
                            }
                            if count_leading_indent(lr) < 2 || is_list_line(lr) {
                                break;
                            }
                            let dedented: &str = strip_leading_indent(lr, base_indent);
                            if let Some((framebuffer_2, fl, _)) =
                                parse_code_fence_open(dedented.trim())
                            {
                                in_fence = Some((framebuffer_2, fl));
                            }
                            cont_lines.push(dedented.to_string());
                            idx += 1;
                        }
                        if !cont_lines.is_empty()
                            && let Some(last_item) = items.last_mut()
                        {
                            let parsed_kids: Vec<EuvMarkdownBlock> =
                                parse_nested_markdown_blocks(&cont_lines, depth);
                            last_item.get_mut_children().extend(parsed_kids);
                        }
                        continue;
                    }
                }
                break;
            }
            blocks.push(EuvMarkdownBlock::List {
                ordered,
                start: start_num,
                items,
            });
            continue;
        }
        if idx + 1 < total && body_lines[idx + 1].trim_start().starts_with(": ") {
            let mut def_items: Vec<EuvMarkdownDefItem> = Vec::new();
            while idx + 1 < total && body_lines[idx + 1].trim_start().starts_with(": ") {
                let term: String = body_lines[idx].trim().to_string();
                idx += 1;
                let mut defs: Vec<String> = Vec::new();
                while idx < total {
                    let dt: &str = body_lines[idx].trim_start();
                    if let Some(after_def) = dt.strip_prefix(": ") {
                        defs.push(after_def.trim().to_string());
                        idx += 1;
                    } else {
                        break;
                    }
                }
                def_items.push(EuvMarkdownDefItem::new(term, defs));
                while idx < total && body_lines[idx].trim().is_empty() {
                    if idx + 2 < total && body_lines[idx + 2].trim_start().starts_with(": ") {
                        idx += 1;
                    } else {
                        break;
                    }
                }
            }
            blocks.push(EuvMarkdownBlock::DefinitionList(def_items));
            continue;
        }
        let para_start: usize = idx;
        idx += 1;
        while idx < total && !is_paragraph_terminator(body_lines, idx) {
            idx += 1;
        }
        if idx == para_start + 1 {
            let single_seg: &str = if trimmed.ends_with('\\') {
                trimmed.strip_suffix('\\').unwrap_or(trimmed).trim_end()
            } else {
                trimmed
            };
            blocks.push(EuvMarkdownBlock::Paragraph(
                parse_markdown_inlines_with_refs(single_seg, refs_opt),
            ));
        } else {
            let mut para_cap: usize = idx - para_start;
            for line_ref in &body_lines[para_start..idx] {
                para_cap += line_ref.len();
            }
            let mut para_buf: String = String::with_capacity(para_cap);
            for &cur_raw in &body_lines[para_start..idx] {
                let cur: &str = cur_raw.trim();
                let hard_break: bool = cur_raw.ends_with("  ") || cur.ends_with('\\');
                let clean_seg: &str = if cur.ends_with('\\') {
                    cur.strip_suffix('\\').unwrap_or(cur).trim_end()
                } else {
                    cur
                };
                if !para_buf.is_empty() && !para_buf.ends_with('\n') {
                    para_buf.push(' ');
                }
                para_buf.push_str(clean_seg);
                if hard_break {
                    para_buf.push('\n');
                }
            }
            let trimmed_para: &str = para_buf.trim_end_matches('\n');
            blocks.push(EuvMarkdownBlock::Paragraph(
                parse_markdown_inlines_with_refs(trimmed_para, refs_opt),
            ));
        }
    }
    if !footnotes.is_empty() {
        blocks.push(EuvMarkdownBlock::Footnotes(footnotes));
    }
    blocks
}

/// Parses an ATX heading line (`# Title` .. `###### Title`) without heap allocation, stripping optional `{#custom-anchor}` suffixes.
///
/// # Arguments
///
/// - `&str` - Trimmed input line.
///
/// # Returns
///
/// - `Option<(u8, &str)>` - Heading level and borrowed trimmed heading text if valid.
#[inline(always)]
fn parse_heading_line(trimmed: &str) -> Option<(u8, &str)> {
    if !trimmed.starts_with('#') {
        return None;
    }
    let hashes: usize = trimmed
        .bytes()
        .take_while(|blue_val: &u8| *blue_val == CODE_BYTE_HASH)
        .count();
    if hashes == 0 || hashes > 6 {
        return None;
    }
    let rest: &str = trimmed[hashes..].strip_prefix(' ')?;
    let no_closing: &str = rest.trim().trim_end_matches('#').trim();
    let clean: &str = if let Some(anchor_pos) = no_closing.rfind("{#")
        && no_closing.ends_with('}')
    {
        no_closing[..anchor_pos].trim_end()
    } else {
        no_closing
    };
    Some((hashes as u8, clean))
}

/// Classifies a blockquote block into a plain quote or GitHub Alert variant (`[!NOTE]`, `[!TIP]`, etc.) without heap allocation.
///
/// # Arguments
///
/// - `Vec<String>` - Raw stripped blockquote lines.
///
/// # Returns
///
/// - `(EuvMarkdownAlertKind, Vec<String>)` - Resolved alert kind and body lines.
pub(crate) fn classify_quote_alert(mut lines: Vec<String>) -> (EuvMarkdownAlertKind, Vec<String>) {
    let first_trimmed: &str = match lines.first() {
        Some(source_val) => source_val.trim(),
        None => return (EuvMarkdownAlertKind::Quote, lines),
    };
    let kind: EuvMarkdownAlertKind = if first_trimmed.eq_ignore_ascii_case(MD_ALERT_TAG_NOTE) {
        EuvMarkdownAlertKind::Note
    } else if first_trimmed.eq_ignore_ascii_case(MD_ALERT_TAG_TIP) {
        EuvMarkdownAlertKind::Tip
    } else if first_trimmed.eq_ignore_ascii_case(MD_ALERT_TAG_IMPORTANT) {
        EuvMarkdownAlertKind::Important
    } else if first_trimmed.eq_ignore_ascii_case(MD_ALERT_TAG_WARNING) {
        EuvMarkdownAlertKind::Warning
    } else if first_trimmed.eq_ignore_ascii_case(MD_ALERT_TAG_CAUTION) {
        EuvMarkdownAlertKind::Caution
    } else {
        return (EuvMarkdownAlertKind::Quote, lines);
    };
    let _: String = lines.remove(0);
    (kind, lines)
}

/// Strips optional outer leading and trailing pipe delimiters from a trimmed table row.
///
/// # Arguments
///
/// - `&str` - Trimmed Markdown table row line.
///
/// # Returns
///
/// - `&str` - Inner pipe-delimited cell slice.
#[inline(always)]
fn table_row_inner(trimmed: &str) -> &str {
    let without_lead: &str = trimmed.strip_prefix('|').unwrap_or(trimmed);
    without_lead.strip_suffix('|').unwrap_or(without_lead)
}

/// Checks whether a Markdown line is a GFM table alignment separator row (`| --- | :---: |`) without heap allocation.
///
/// # Arguments
///
/// - `&str` - Trimmed candidate separator line.
///
/// # Returns
///
/// - `bool` - `true` when the row is a valid table separator.
#[inline(always)]
fn is_table_separator(trimmed: &str) -> bool {
    if !trimmed.as_bytes().contains(&MD_BYTE_DASH) {
        return false;
    }
    let inner: &str = table_row_inner(trimmed);
    let mut has_any: bool = false;
    for cell in inner.split('|') {
        has_any = true;
        let text_value: &str = cell.trim();
        if text_value.is_empty()
            || !text_value.as_bytes().contains(&MD_BYTE_DASH)
            || !text_value
                .bytes()
                .all(|blue_val: u8| blue_val == MD_BYTE_DASH || blue_val == CODE_BYTE_COLON)
        {
            return false;
        }
    }
    has_any
}

/// Validates and parses column alignments from a GFM table separator row in a single pass with zero intermediate string allocations.
///
/// # Arguments
///
/// - `&str` - Trimmed candidate separator row line.
///
/// # Returns
///
/// - `Option<Vec<EuvMarkdownAlign>>` - Parsed column alignments when valid, or `None`.
fn try_parse_table_alignments(trimmed: &str) -> Option<Vec<EuvMarkdownAlign>> {
    if !is_table_separator(trimmed) {
        return None;
    }
    let inner: &str = table_row_inner(trimmed);
    let mut alignments: Vec<EuvMarkdownAlign> = Vec::with_capacity(4);
    for cell in inner.split('|') {
        let text_value: &str = cell.trim();
        let left: bool = text_value.starts_with(':');
        let right: bool = text_value.ends_with(':');
        let align: EuvMarkdownAlign = if left && right {
            EuvMarkdownAlign::Center
        } else if right {
            EuvMarkdownAlign::Right
        } else {
            EuvMarkdownAlign::Left
        };
        alignments.push(align);
    }
    Some(alignments)
}

/// Splits a pipe-delimited Markdown table row into trimmed cell strings while respecting escaped `\|` and inline code spans.
///
/// # Arguments
///
/// - `&str` - Trimmed table row line.
///
/// # Returns
///
/// - `Vec<String>` - Cell strings.
fn split_table_row(trimmed: &str) -> Vec<String> {
    let inner: &str = table_row_inner(trimmed);
    let mut cells: Vec<String> = Vec::new();
    let mut current: String = String::new();
    let mut in_code: bool = false;
    let mut chars: Chars<'_> = inner.chars();
    while let Some(ch) = chars.next() {
        if ch == '\\' {
            if let Some(next_ch) = chars.next() {
                if next_ch == '|' {
                    current.push('|');
                } else {
                    current.push('\\');
                    current.push(next_ch);
                }
                continue;
            }
            current.push('\\');
            continue;
        }
        if ch == '`' {
            in_code = !in_code;
            current.push(ch);
            continue;
        }
        if ch == '|' && !in_code {
            cells.push(current.trim().to_string());
            current.clear();
            continue;
        }
        current.push(ch);
    }
    cells.push(current.trim().to_string());
    cells
}

/// Checks whether a raw line starts an unordered, ordered, or task list item without heap allocation.
///
/// # Arguments
///
/// - `&str` - Raw input line.
///
/// # Returns
///
/// - `bool` - `true` when the line matches a Markdown list item prefix.
#[inline(always)]
fn is_list_line(raw: &str) -> bool {
    let bytes: &[u8] = raw.as_bytes();
    let mut leading: usize = 0;
    while leading < bytes.len() && (bytes[leading] == CODE_BYTE_SPACE || bytes[leading] == b'\t') {
        leading += 1;
    }
    let trimmed: &str = raw[leading..].trim_end();
    let tb: &[u8] = trimmed.as_bytes();
    let first: u8 = match tb.first() {
        Some(&blue_val) => blue_val,
        None => return false,
    };
    if (first == MD_BYTE_DASH || first == MD_BYTE_STAR || first == MD_BYTE_PLUS)
        && tb.len() >= 2
        && tb[1] == CODE_BYTE_SPACE
    {
        return true;
    }
    if !first.is_ascii_digit() {
        return false;
    }
    let mut delta_val: usize = 1;
    while delta_val < tb.len() && tb[delta_val].is_ascii_digit() {
        delta_val += 1;
    }
    delta_val + 1 < tb.len()
        && tb[delta_val] == CODE_BYTE_DOT
        && tb[delta_val + 1] == CODE_BYTE_SPACE
}

/// Parses an unordered (`- `, `* `, `+ `), ordered (`1. `), or GFM task (`- [x] `) list line.
///
/// # Arguments
///
/// - `&str` - Raw input line (leading spaces or tabs determine nesting depth).
///
/// # Returns
///
/// - `Option<(bool, usize, EuvMarkdownListItem)>` - `(ordered, ordinal_start, parsed_item)` when the line is a list item.
fn parse_list_line(raw: &str) -> Option<(bool, usize, EuvMarkdownListItem)> {
    let bytes: &[u8] = raw.as_bytes();
    let mut leading_bytes: usize = 0;
    let mut leading_spaces: usize = 0;
    while leading_bytes < bytes.len() {
        if bytes[leading_bytes] == CODE_BYTE_SPACE {
            leading_spaces += 1;
            leading_bytes += 1;
        } else if bytes[leading_bytes] == b'\t' {
            leading_spaces += 2;
            leading_bytes += 1;
        } else {
            break;
        }
    }
    let trimmed: &str = raw[leading_bytes..].trim_end();
    let first: u8 = *trimmed.as_bytes().first()?;
    if first == MD_BYTE_DASH || first == MD_BYTE_STAR || first == MD_BYTE_PLUS {
        let after: &str = trimmed[1..].strip_prefix(' ')?;
        let depth: usize = leading_spaces / 2;
        let (checked, body): (Option<bool>, &str) = if let Some(rest) = after
            .strip_prefix("[x] ")
            .or_else(|| after.strip_prefix("[X] "))
        {
            (Some(true), rest)
        } else if let Some(rest) = after.strip_prefix("[ ] ") {
            (Some(false), rest)
        } else {
            (None, after)
        };
        return Some((
            false,
            1,
            EuvMarkdownListItem::new(body.trim().to_string(), depth, checked),
        ));
    }
    if !first.is_ascii_digit() {
        return None;
    }
    let digit_len: usize = trimmed
        .bytes()
        .take_while(|blue_val: &u8| blue_val.is_ascii_digit())
        .count();
    if let Some(after_dot) = trimmed[digit_len..].strip_prefix(". ") {
        let depth: usize = leading_spaces / 2;
        let start_num: usize = trimmed[..digit_len].parse::<usize>().unwrap_or(1);
        return Some((
            true,
            start_num,
            EuvMarkdownListItem::new(after_dot.trim().to_string(), depth, None),
        ));
    }
    None
}

/// Estimates visible horizontal text width of a Markdown table cell in logical pixels without ellipsis truncation.
///
/// # Arguments
///
/// - `&str` - Raw Markdown cell or header content.
/// - `f32` - Text font size in logical pixels.
/// - `bool` - Whether the text uses bold weight.
///
/// # Returns
///
/// - `f32` - Estimated single-line display width in logical pixels.
#[must_use]
fn estimate_markdown_cell_width(raw: &str, font_size: f32, is_bold: bool) -> f32 {
    let mut pill_extra_px: f32 = 0.0;
    let mut has_inline_bold: bool = is_bold;
    let visible: String = if has_inline_markdown_trigger(raw) {
        let inlines: Vec<EuvMarkdownInline> = parse_markdown_inlines(raw);
        let mut plain: String = String::with_capacity(raw.len());
        for seg in inlines.into_iter() {
            match seg {
                EuvMarkdownInline::Bold(source_val) | EuvMarkdownInline::BoldItalic(source_val) => {
                    has_inline_bold = true;
                    plain.push_str(source_val.as_str());
                }
                EuvMarkdownInline::Code(scale_val)
                | EuvMarkdownInline::Kbd(scale_val)
                | EuvMarkdownInline::Math(scale_val)
                | EuvMarkdownInline::Highlight(scale_val) => {
                    pill_extra_px += 16.0;
                    plain.push_str(scale_val.as_str());
                }
                EuvMarkdownInline::Text(series_item)
                | EuvMarkdownInline::Italic(series_item)
                | EuvMarkdownInline::Strike(series_item)
                | EuvMarkdownInline::Superscript(series_item)
                | EuvMarkdownInline::Subscript(series_item) => plain.push_str(series_item.as_str()),
                EuvMarkdownInline::Link { label, .. } => {
                    pill_extra_px += 8.0;
                    if has_inline_markdown_trigger(label.as_str()) {
                        for sub in parse_markdown_inlines(label.as_str()).into_iter() {
                            match sub {
                                EuvMarkdownInline::Code(text_slice)
                                | EuvMarkdownInline::Kbd(text_slice)
                                | EuvMarkdownInline::Math(text_slice)
                                | EuvMarkdownInline::Highlight(text_slice) => {
                                    pill_extra_px += 16.0;
                                    plain.push_str(text_slice.as_str());
                                }
                                EuvMarkdownInline::Text(source_val_primary)
                                | EuvMarkdownInline::Bold(source_val_primary)
                                | EuvMarkdownInline::Italic(source_val_primary)
                                | EuvMarkdownInline::BoldItalic(source_val_primary)
                                | EuvMarkdownInline::Strike(source_val_primary)
                                | EuvMarkdownInline::Superscript(source_val_primary)
                                | EuvMarkdownInline::Subscript(source_val_primary) => {
                                    plain.push_str(source_val_primary.as_str())
                                }
                                EuvMarkdownInline::Image { alt, .. }
                                | EuvMarkdownInline::LinkedImage { alt, .. } => {
                                    plain.push_str(alt.as_str());
                                }
                                _ => {}
                            }
                        }
                    } else {
                        plain.push_str(label.as_str());
                    }
                }
                EuvMarkdownInline::Image { alt, .. }
                | EuvMarkdownInline::LinkedImage { alt, .. } => plain.push_str(alt.as_str()),
                EuvMarkdownInline::FootnoteRef(id) => {
                    plain.push('[');
                    plain.push_str(id.as_str());
                    plain.push(']');
                }
                EuvMarkdownInline::HardBreak => plain.push('\n'),
            }
        }
        plain
    } else {
        raw.to_string()
    };
    let weight_scale: f32 = if has_inline_bold { 1.08 } else { 1.0 };
    let mut best_line_w: f32 = 0.0;
    for line in visible.split('\n') {
        let mut line_w: f32 = pill_extra_px;
        for ch in line.chars() {
            let factor: f32 = if !ch.is_ascii() {
                1.18
            } else if matches!(
                ch,
                'i' | 'l' | 'I' | '1' | '.' | ',' | ':' | ';' | '|' | '!' | '\'' | ' '
            ) {
                0.40
            } else if ch.is_ascii_uppercase() || matches!(ch, 'w' | 'm' | '@' | '%' | '#' | '&') {
                0.78
            } else {
                0.62
            };
            line_w += font_size * factor * weight_scale;
        }
        if line_w > best_line_w {
            best_line_w = line_w;
        }
    }
    best_line_w
}

/// Computes dynamic per-column widths and total natural table width for `EuvMarkdownTable`.
///
/// # Arguments
///
/// - `&[String]` - Table column header texts.
/// - `&[Vec<String>]` - Table row cell matrix.
///
/// # Returns
///
/// - `(Vec<f32>, f32)` - Per-column widths in logical pixels and their sum.
#[must_use]
pub(crate) fn compute_markdown_table_column_widths(
    headers: &[String],
    rows: &[Vec<String>],
) -> (Vec<f32>, f32) {
    let mut col_count: usize = headers.len();
    for row in rows.iter() {
        if row.len() > col_count {
            col_count = row.len();
        }
    }
    if col_count == 0 {
        return (Vec::new(), 0.0);
    }
    let mut widths: Vec<f32> = Vec::with_capacity(col_count);
    let mut total: f32 = 0.0;
    for ci in 0..col_count {
        let mut max_text_w: f32 = headers
            .get(ci)
            .map(|height_val: &String| {
                estimate_markdown_cell_width(height_val.as_str(), MD_TABLE_HEADER_FONT_SIZE, true)
            })
            .unwrap_or(0.0);
        for row in rows.iter() {
            if let Some(cell) = row.get(ci) {
                let cell_w: f32 =
                    estimate_markdown_cell_width(cell.as_str(), MD_TABLE_BODY_FONT_SIZE, false);
                if cell_w > max_text_w {
                    max_text_w = cell_w;
                }
            }
        }
        let col_w: f32 = (max_text_w + MD_TABLE_CELL_H_PAD_ALLOWANCE)
            .clamp(MD_TABLE_COL_MIN_WIDTH, MD_TABLE_COL_MAX_WIDTH);
        widths.push(col_w);
        total += col_w;
    }
    (widths, total)
}

/// Clamps an interactive image lightbox zoom factor strictly within `[MD_LIGHTBOX_MIN_ZOOM, MD_LIGHTBOX_MAX_ZOOM]`.
///
/// # Arguments
///
/// - `f32` - Candidate zoom scale factor.
///
/// # Returns
///
/// - `f32` - Finite zoom factor clamped to `[0.5, 4.0]`.
#[must_use]
pub(crate) fn clamp_lightbox_zoom(zoom: f32) -> f32 {
    if !zoom.is_finite() {
        return 1.0;
    }
    zoom.clamp(MD_LIGHTBOX_MIN_ZOOM, MD_LIGHTBOX_MAX_ZOOM)
}

/// Computes the next lightbox zoom factor from a vertical mouse-wheel or trackpad scroll delta using symmetric exponential scaling.
///
/// # Arguments
///
/// - `f32` - Active zoom scale factor.
/// - `f32` - Vertical scroll delta in logical pixels (negative zooms in, positive zooms out).
///
/// # Returns
///
/// - `f32` - Clamped next zoom factor in `[MD_LIGHTBOX_MIN_ZOOM, MD_LIGHTBOX_MAX_ZOOM]`.
#[must_use]
pub(crate) fn compute_lightbox_wheel_zoom(current_zoom: f32, delta_y: f32) -> f32 {
    let base: f32 = clamp_lightbox_zoom(current_zoom);
    if !delta_y.is_finite() || delta_y.abs() <= 0.01 {
        return base;
    }
    let factor: f32 = (-delta_y * MD_LIGHTBOX_WHEEL_SENSITIVITY)
        .exp()
        .clamp(MD_LIGHTBOX_WHEEL_MIN_FACTOR, MD_LIGHTBOX_WHEEL_MAX_FACTOR);
    clamp_lightbox_zoom(base * factor)
}

/// Computes the fitted `1.0x` display size for an image inside the full-viewport lightbox stage within `90%` width and `82%` height preserving natural aspect ratio.
///
/// # Arguments
///
/// - `u32` - Natural decoded image width in pixels.
/// - `u32` - Natural decoded image height in pixels.
/// - `Size` - Active logical viewport size.
/// - `SafeAreaInsets` - Active safe-area insets.
///
/// # Returns
///
/// - `(f32, f32)` - Fitted `(width, height)` in logical pixels at `1.0x` zoom.
#[must_use]
pub(crate) fn compute_lightbox_fit_size(
    nat_w: u32,
    nat_h: u32,
    box_size: Size,
    safe: SafeAreaInsets,
) -> (f32, f32) {
    let safe_w: f32 = (box_size.get_width() - safe.get_left() - safe.get_right()).max(160.0);
    let safe_h: f32 = (box_size.get_height() - safe.get_top() - safe.get_bottom()).max(160.0);
    let avail_w: f32 = (safe_w * MD_LIGHTBOX_FIT_WIDTH_RATIO).max(1.0);
    let avail_h: f32 = (safe_h * MD_LIGHTBOX_FIT_HEIGHT_RATIO).max(1.0);
    let nw: f32 = nat_w.max(1) as f32;
    let nh: f32 = nat_h.max(1) as f32;
    let scale: f32 = (avail_w / nw).min(avail_h / nh).min(1.0);
    ((nw * scale).max(1.0), (nh * scale).max(1.0))
}

/// Clamps lightbox drag-pan translation so zoomed images remain cleanly inspectable and can never be dragged offscreen.
///
/// # Arguments
///
/// - `Point` - Candidate pan offset in logical pixels.
/// - `(f32, f32)` - Fitted `1.0x` image `(width, height)` in logical pixels.
/// - `f32` - Active zoom factor.
/// - `Size` - Active logical viewport size.
///
/// # Returns
///
/// - `Point` - Clamped pan translation (`(0, 0)` whenever `zoom <= 1.0`).
#[must_use]
pub(crate) fn clamp_lightbox_pan(
    pan: Point,
    fit_size: (f32, f32),
    zoom: f32,
    box_size: Size,
) -> Point {
    let pos_z: f32 = clamp_lightbox_zoom(zoom);
    if pos_z <= 1.001 || !pan.get_x().is_finite() || !pan.get_y().is_finite() {
        return Point::default();
    }
    let disp_w: f32 = fit_size.0 * pos_z;
    let disp_h: f32 = fit_size.1 * pos_z;
    let vp_w: f32 = box_size.get_width().max(1.0);
    let vp_h: f32 = box_size.get_height().max(1.0);
    let max_x: f32 = if disp_w > vp_w {
        (disp_w - vp_w) * 0.5 + 32.0
    } else {
        ((disp_w - fit_size.0) * 0.5)
            .min((vp_w - disp_w) * 0.5)
            .max(0.0)
    };
    let max_y: f32 = if disp_h > vp_h {
        (disp_h - vp_h) * 0.5 + 32.0
    } else {
        ((disp_h - fit_size.1) * 0.5)
            .min((vp_h - disp_h) * 0.5)
            .max(0.0)
    };
    Point::new(
        pan.get_x().clamp(-max_x, max_x),
        pan.get_y().clamp(-max_y, max_y),
    )
}

/// Formats a lightbox zoom factor as a clean integer percentage readout (for example `"100%"`, `"200%"`).
///
/// # Arguments
///
/// - `f32` - Active zoom factor.
///
/// # Returns
///
/// - `String` - Formatted percentage string.
#[must_use]
pub(crate) fn format_lightbox_zoom_pct(zoom: f32) -> String {
    let pct: u32 = (clamp_lightbox_zoom(zoom) * 100.0).round().max(1.0) as u32;
    format!("{pct}%")
}

/// Paints a crisp centered vector minus (`-`) glyph inside `bounds`.
///
/// # Arguments
///
/// - `Rect` - Target logical icon bounds.
/// - `&mut DisplayList` - Destination vector command list.
/// - `Color` - Foreground stroke color.
pub(crate) fn paint_lightbox_minus_icon(
    bounds: Rect,
    display_list: &mut DisplayList,
    color: Color,
) {
    let width_val: f32 = bounds.get_width().max(6.0);
    let height_val: f32 = bounds.get_height().max(6.0);
    let side: f32 = width_val.min(height_val);
    let ox: f32 = bounds.get_x() + (width_val - side) * 0.5;
    let oy: f32 = bounds.get_y() + (height_val - side) * 0.5;
    let stroke_width: f32 = (side * 0.12).clamp(1.4, 2.2);
    let cy: f32 = oy + side * 0.5;
    display_list.push(DrawCommand::Line {
        from: Point::new(ox + side * 0.22, cy),
        to: Point::new(ox + side * 0.78, cy),
        color,
        width: stroke_width,
    });
}

/// Paints a crisp centered vector plus (`+`) glyph inside `bounds`.
///
/// # Arguments
///
/// - `Rect` - Target logical icon bounds.
/// - `&mut DisplayList` - Destination vector command list.
/// - `Color` - Foreground stroke color.
pub(crate) fn paint_lightbox_plus_icon(bounds: Rect, display_list: &mut DisplayList, color: Color) {
    paint_lightbox_minus_icon(bounds, display_list, color);
    let width_val: f32 = bounds.get_width().max(6.0);
    let height_val: f32 = bounds.get_height().max(6.0);
    let side: f32 = width_val.min(height_val);
    let ox: f32 = bounds.get_x() + (width_val - side) * 0.5;
    let oy: f32 = bounds.get_y() + (height_val - side) * 0.5;
    let stroke_width: f32 = (side * 0.12).clamp(1.4, 2.2);
    let cx: f32 = ox + side * 0.5;
    display_list.push(DrawCommand::Line {
        from: Point::new(cx, oy + side * 0.22),
        to: Point::new(cx, oy + side * 0.78),
        color,
        width: stroke_width,
    });
}

/// Collects lines inside a `:::` fenced container block while tracking nested containers and ignoring fences inside code blocks.
///
/// # Arguments
///
/// - `&[&str]` - Full Markdown body line slice.
/// - `&mut usize` - Cursor positioned on the opening `:::` line; advanced past the matching closing fence.
///
/// # Returns
///
/// - `Vec<String>` - Inner container lines excluding the outer opening and closing fences.
#[must_use]
fn collect_container_block_lines(body_lines: &[&str], idx: &mut usize) -> Vec<String> {
    let total: usize = body_lines.len();
    *idx += 1;
    let mut out: Vec<String> = Vec::new();
    let mut in_fence: Option<(u8, usize)> = None;
    let mut container_depth: usize = 1;
    while *idx < total {
        let line_raw: &str = body_lines[*idx];
        let lt: &str = line_raw.trim();
        if let Some((fence_ch, fence_len)) = in_fence {
            if is_code_fence_close(lt, fence_ch, fence_len) {
                in_fence = None;
            }
            out.push(line_raw.to_string());
            *idx += 1;
            continue;
        }
        if let Some((fence_ch, fence_len, _)) = parse_code_fence_open(lt) {
            in_fence = Some((fence_ch, fence_len));
            out.push(line_raw.to_string());
            *idx += 1;
            continue;
        }
        if lt == MD_CALLOUT_FENCE {
            container_depth = container_depth.saturating_sub(1);
            if container_depth == 0 {
                *idx += 1;
                break;
            }
        } else if parse_container_details_open(lt).is_some()
            || parse_container_callout_open(lt).is_some()
        {
            container_depth += 1;
        }
        out.push(line_raw.to_string());
        *idx += 1;
    }
    out
}

/// Creates an initially hidden full-viewport `NodeKind::Portal` configured for Markdown fullscreen or lightbox overlays.
///
/// # Arguments
///
/// - `&mut SceneTree` - Mutable retained scene tree.
/// - `Color` - Portal background color.
/// - `i32` - Layer Z-index applied to the portal.
/// - `bool` - `true` to center children on both axes; `false` for top-start stretched layout.
/// - `Option<f32>` - Optional initial paint opacity override.
///
/// # Returns
///
/// - `NodeId` - Mounted hidden portal node handle.
#[must_use]
pub(crate) fn create_hidden_fullscreen_portal(
    tree: &mut SceneTree,
    background: Color,
    z_index: i32,
    centered: bool,
    opacity: Option<f32>,
) -> NodeId {
    let mut portal_st: Style = Style::default();
    let _: &mut LayoutStyle = portal_st
        .get_mut_layout()
        .set_display(Display::None)
        .set_flex_direction(FlexDirection::Column)
        .set_position(Position::Fixed)
        .set_top(Some(0.0))
        .set_right(Some(0.0))
        .set_bottom(Some(0.0))
        .set_left(Some(0.0))
        .set_width(Length::Percent(100.0))
        .set_height(Length::Percent(100.0))
        .set_padding(Edges::all(0.0))
        .set_margin(Edges::all(0.0))
        .set_justify_content(if centered {
            JustifyContent::Center
        } else {
            JustifyContent::Start
        })
        .set_align_items(if centered {
            AlignItems::Center
        } else {
            AlignItems::Stretch
        })
        .set_overflow(Overflow::Hidden)
        .set_z_index(z_index);
    let paint: &mut PaintStyle = portal_st.get_mut_paint();
    let _: &mut PaintStyle = paint
        .set_background(Some(background))
        .set_border(Border::default())
        .set_radius(CornerRadius::all(0.0))
        .set_pointer_events(PointerEvents::None)
        .set_stop_scroll_propagation(true)
        .set_stop_event_propagation(true);
    if let Some(op) = opacity {
        let _: &mut PaintStyle = paint.set_opacity(op);
    }
    tree.create_portal(portal_st)
}

/// Builds a lazily initialized click handler that opens and tracks a Markdown fullscreen overlay portal.
///
/// # Arguments
///
/// - `Context` - Live application context captured during mount.
/// - `(NodeId, NodeId)` - Tuple of `(scope_owner_root, fullscreen_portal)` node handles.
/// - `&'static str` - Overlay stack registration name.
/// - `ResolveBgFn` - Callback resolving the live fullscreen backdrop color on each open.
/// - `BuildCardFn` - Callback mounting the fullscreen modal card given `(&Context, fs_open)`.
///
/// # Returns
///
/// - `EventHandler` - Click handler binding fullscreen context, Escape dismissal, viewport sizing, and exit synchronization.
#[must_use]
pub(crate) fn build_markdown_fullscreen_open_handler<ResolveBgFn, BuildCardFn>(
    ctx_fs: Context,
    nodes: (NodeId, NodeId),
    overlay_name: &'static str,
    resolve_bg: ResolveBgFn,
    build_card: BuildCardFn,
) -> EventHandler
where
    ResolveBgFn: Fn() -> Color + 'static,
    BuildCardFn: Fn(&Context, Signal<bool>) -> NodeId + 'static,
{
    let (root, fs_portal): (NodeId, NodeId) = nodes;
    let fs_open_slot: Rc<Cell<Option<Signal<bool>>>> = Rc::new(Cell::new(None));
    let resolve_bg_rc: Rc<ResolveBgFn> = Rc::new(resolve_bg);
    let build_card_rc: Rc<BuildCardFn> = Rc::new(build_card);
    Rc::new(RefCell::new(move |_: &Event| {
        bind_fullscreen_context(&ctx_fs);
        if let Some(sig) = fs_open_slot.get() {
            if sig.get_untracked() {
                let _: bool = sig.set_if_changed(false);
            }
            let _: bool = sig.set_if_changed(true);
            return;
        }
        let fs_open: Signal<bool> = Signal::new(true);
        fs_open_slot.set(Some(fs_open));
        let handle_ov: SceneHandle = ctx_fs.get_scene().clone();
        let handle_vp: SceneHandle = ctx_fs.get_scene().clone();
        let prev_open: Rc<Cell<bool>> = Rc::new(Cell::new(false));
        let fs_acquired: Rc<Cell<bool>> = Rc::new(Cell::new(false));
        let in_enter_guard: Rc<Cell<bool>> = Rc::new(Cell::new(false));
        let fs_cleanup: Rc<Cell<bool>> = Rc::clone(&fs_acquired);
        let ctx_build: Context = ctx_fs.clone();
        let resolve_bg_eff: Rc<ResolveBgFn> = Rc::clone(&resolve_bg_rc);
        let build_card_eff: Rc<BuildCardFn> = Rc::clone(&build_card_rc);
        let on_fs_key: EventHandler = Rc::new(RefCell::new(move |ui_event: &Event| {
            if matches!(
                ui_event.get_kind(),
                EventKind::KeyDown(KeyCode::Escape | KeyCode::Back, _)
            ) && fs_open.get_untracked()
            {
                let _: bool = fs_open.set_if_changed(false);
            }
        }));
        ctx_fs.get_scene().with_write(
            |tree_ref: &mut SceneTree| {
                if let Some(node) = tree_ref.get_node_mut(fs_portal) {
                    let _: &mut InteractionState = node.get_mut_interaction().set_focusable(true);
                    let _: &mut EventHandlers =
                        node.get_mut_handlers().set_on_key_down(Some(on_fs_key));
                }
            },
            (),
        );
        let (ov_scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
            ReactiveRuntime::on_cleanup(move || {
                if fs_cleanup.replace(false) {
                    exit_fullscreen();
                }
            });
            let _: Effect = EuvOverlayStack::bind_signal(fs_open, overlay_name, Z_INDEX_FULLSCREEN);
            let vp_sig: Signal<Size> = ctx_build.get_viewport_size();
            let prev_vp: Rc<Cell<Size>> = Rc::new(Cell::new(vp_sig.get_untracked()));
            let prev_vp_enter: Rc<Cell<Size>> = Rc::clone(&prev_vp);
            let _: Effect = Effect::new(move || {
                let box_size: Size = vp_sig.get();
                let is_open: bool = fs_open.get();
                if !is_open || box_size == prev_vp.get() {
                    return;
                }
                prev_vp.set(box_size);
                let next_w: Length = Length::Number(box_size.get_width().max(1.0));
                let next_h: Length = Length::Number(box_size.get_height().max(1.0));
                handle_vp.with_write(
                    |tree_ref: &mut SceneTree| {
                        if let Some(node_entry) = tree_ref.get_node_mut(fs_portal) {
                            let layout: &mut LayoutStyle =
                                node_entry.get_mut_style().get_mut_layout();
                            if layout.get_width() != next_w || layout.get_height() != next_h {
                                let _: &mut LayoutStyle =
                                    layout.set_width(next_w).set_height(next_h);
                                let dirty_l: u16 = DIRTY_LAYOUT | DIRTY_SUBTREE_LAYOUT;
                                tree_ref.mark_dirty(fs_portal, dirty_l | DIRTY_PAINT);
                                Context::notify_frame_needed();
                            }
                        }
                    },
                    (),
                );
            });
            let global_fs_sig: Signal<bool> = EuvFullscreenContext::use_active();
            let ctx_fs_sig: Signal<bool> = ctx_build.immersive_fullscreen_signal();
            let saw_global_fs: Rc<Cell<bool>> = Rc::new(Cell::new(false));
            let saw_ctx_fs: Rc<Cell<bool>> = Rc::new(Cell::new(false));
            let saw_global_reset: Rc<Cell<bool>> = Rc::clone(&saw_global_fs);
            let saw_ctx_reset: Rc<Cell<bool>> = Rc::clone(&saw_ctx_fs);
            let fs_acquired_sync: Rc<Cell<bool>> = Rc::clone(&fs_acquired);
            let enter_guard_sync: Rc<Cell<bool>> = Rc::clone(&in_enter_guard);
            let _: Effect = Effect::new(move || {
                let g_active: bool = global_fs_sig.get();
                let c_active: bool = ctx_fs_sig.get();
                if enter_guard_sync.get() {
                    if g_active {
                        saw_global_fs.set(true);
                    }
                    if c_active {
                        saw_ctx_fs.set(true);
                    }
                    return;
                }
                if !fs_acquired_sync.get() {
                    saw_global_fs.set(false);
                    saw_ctx_fs.set(false);
                    return;
                }
                if g_active {
                    saw_global_fs.set(true);
                }
                if c_active {
                    saw_ctx_fs.set(true);
                }
                let external_exit: bool =
                    (saw_global_fs.get() && !g_active) || (saw_ctx_fs.get() && !c_active);
                if external_exit {
                    let _: bool = fs_open.set_if_changed(false);
                }
            });
            let cached_card_slot: Rc<Cell<(NodeId, Option<Color>)>> =
                Rc::new(Cell::new((NodeId::default(), None)));
            Effect::new(move || {
                let is_open: bool = fs_open.get();
                if is_open == prev_open.replace(is_open) {
                    return;
                }
                if is_open {
                    in_enter_guard.set(true);
                    saw_global_reset.set(false);
                    saw_ctx_reset.set(false);
                    let live_bg: Color = resolve_bg_eff();
                    prev_vp_enter.set(vp_sig.get_untracked());
                    let (cached_card, cached_bg): (NodeId, Option<Color>) = cached_card_slot.get();
                    let reuse_warm_card: bool = cached_card != NodeId::default()
                        && cached_bg == Some(live_bg)
                        && handle_ov.with_read(
                            |tree_ref: &SceneTree| {
                                tree_ref.get_node(cached_card).is_some()
                                    && tree_ref.first_child(fs_portal) == Some(cached_card)
                            },
                            false,
                        );
                    let modal_card: NodeId = if reuse_warm_card {
                        cached_card
                    } else {
                        let built: NodeId = Context::with(ctx_build.clone(), || {
                            build_card_eff(&ctx_build, fs_open)
                        });
                        cached_card_slot.set((built, Some(live_bg)));
                        built
                    };
                    let portal_shown: bool = modal_card != NodeId::default()
                        && handle_ov.with_write(
                            |tree_ref: &mut SceneTree| {
                                if tree_ref.get_node(fs_portal).is_none()
                                    || tree_ref.get_node(modal_card).is_none()
                                {
                                    return false;
                                }
                                tree_ref.cancel_subtree_transitions(fs_portal);
                                if !reuse_warm_card {
                                    tree_ref.replace_children(fs_portal, &[modal_card]);
                                }
                                let mut size_changed: bool = !reuse_warm_card;
                                if let Some(node_entry) = tree_ref.get_node_mut(fs_portal) {
                                    let computed_style: &mut Style = node_entry.get_mut_style();
                                    let next_w: Length = Length::Percent(100.0);
                                    let next_h: Length = Length::Percent(100.0);
                                    let lay: &mut LayoutStyle = computed_style.get_mut_layout();
                                    if lay.get_width() != next_w || lay.get_height() != next_h {
                                        size_changed = true;
                                    }
                                    let _: &mut LayoutStyle = lay
                                        .set_display(Display::Flex)
                                        .set_width(next_w)
                                        .set_height(next_h);
                                    let _: &mut PaintStyle = computed_style
                                        .get_mut_paint()
                                        .set_background(Some(live_bg))
                                        .set_pointer_events(PointerEvents::Auto);
                                }
                                animate_fullscreen_portal_enter(tree_ref, fs_portal);
                                let _: Vec<(EventHandler, Event)> =
                                    tree_ref.update_focus(Some(fs_portal));
                                let dirty_mask: u16 = if size_changed {
                                    (DIRTY_LAYOUT | DIRTY_SUBTREE_LAYOUT) | DIRTY_PAINT
                                } else {
                                    DIRTY_LAYOUT | DIRTY_PAINT
                                };
                                tree_ref.mark_dirty(fs_portal, dirty_mask);
                                Context::notify_frame_needed();
                                true
                            },
                            false,
                        );
                    let entered: bool = portal_shown
                        && (fs_acquired.get()
                            || enter_fullscreen_for_portal(&ctx_build, fs_portal));
                    if entered {
                        fs_acquired.set(true);
                    } else {
                        cached_card_slot.set((NodeId::default(), None));
                        handle_ov.dismiss_portal_immediate(fs_portal);
                        if fs_acquired.replace(false) {
                            exit_fullscreen();
                        }
                        prev_open.set(false);
                        let _: bool = fs_open.set_if_changed(false);
                    }
                    in_enter_guard.set(false);
                    Context::notify_frame_needed();
                } else {
                    in_enter_guard.set(false);
                    if fs_acquired.replace(false) {
                        exit_fullscreen();
                    }
                    animate_fullscreen_portal_exit(&ctx_build, fs_portal, false);
                }
            })
        });
        ctx_fs.get_scene().with_write(
            |tree_ref: &mut SceneTree| {
                tree_ref.attach_scope(root, ov_scope);
            },
            (),
        );
    }))
}

/// Mounts a decoded aspect-ratio-preserving Markdown `NodeKind::Image` with optional alt accessibility metadata and lightbox trigger.
///
/// # Arguments
///
/// - `&mut SceneTree` - Mutable retained scene tree.
/// - `Context` - Live application context for optional lightbox trigger wiring.
/// - `ImageBuffer` - Decoded RGBA8 image buffer.
/// - `(f32, f32, f32)` - Tuple of `(display_width, max_display_height, corner_radius)`.
/// - `(&str, ThemeTokens, bool, Option<NodeId>)` - Tuple of `(alt_text, tokens, pointer_cursor, lightbox_portal)`.
///
/// # Returns
///
/// - `NodeId` - Mounted image node handle.
#[must_use]
pub(crate) fn mount_markdown_image_node(
    tree: &mut SceneTree,
    ctx: Context,
    buf: ImageBuffer,
    dims: (f32, f32, f32),
    meta: (&str, ThemeTokens, bool, Option<NodeId>),
) -> NodeId {
    let (dw, dh, radius): (f32, f32, f32) = dims;
    let (alt, tokens, pointer_cursor, lb_portal_opt): (&str, ThemeTokens, bool, Option<NodeId>) =
        meta;
    let ratio: f32 = (buf.get_width().max(1) as f32) / (buf.get_height().max(1) as f32);
    let mut img_st: Style = Style::default();
    let _: &mut LayoutStyle = img_st
        .get_mut_layout()
        .set_width(Length::Number(dw))
        .set_height(Length::Auto)
        .set_max_width(Length::Percent(100.0))
        .set_max_height(Length::Number(dh))
        .set_aspect_ratio(Some(ratio))
        .set_flex_shrink(0.0);
    let paint: &mut PaintStyle = img_st.get_mut_paint();
    let _: &mut PaintStyle = paint.set_radius(CornerRadius::all(radius));
    if pointer_cursor {
        let _: &mut PaintStyle = paint.set_cursor(CursorIcon::Pointer);
    }
    let buf_slot: Rc<RefCell<Option<ImageBuffer>>> = Rc::new(RefCell::new(Some(buf.clone())));
    let img_node: NodeId = tree.create_image(buf, img_st);
    if !alt.is_empty()
        && let Some(node) = tree.get_node_mut(img_node)
    {
        *node.get_mut_a11y() = Some(A11yProps::new(A11yRole::Image, alt.to_string()));
    }
    if let Some(lb_portal) = lb_portal_opt {
        attach_image_lightbox_trigger(
            tree,
            ctx,
            img_node,
            lb_portal,
            buf_slot,
            (alt.to_string(), tokens),
        );
    }
    img_node
}

/// Creates a lightweight initially hidden full-viewport `NodeKind::Portal` reserved for `EuvMarkdown` image lightbox previews.
///
/// # Arguments
///
/// - `&mut SceneTree` - Mutable retained scene tree.
///
/// # Returns
///
/// - `NodeId` - Mounted hidden portal node handle.
pub(crate) fn create_image_lightbox_portal(tree: &mut SceneTree) -> NodeId {
    let portal_id: NodeId = create_hidden_fullscreen_portal(
        tree,
        Color::hex(MD_LIGHTBOX_SCRIM_RGB).with_alpha(MD_LIGHTBOX_SCRIM_ALPHA),
        Z_INDEX_MODAL,
        true,
        Some(0.0),
    );
    if let Some(node) = tree.get_node_mut(portal_id) {
        node.get_mut_interaction().set_focusable(true);
        *node.get_mut_a11y() = Some(A11yProps::new(
            A11yRole::Dialog,
            MD_LIGHTBOX_A11Y_PREVIEW.to_string(),
        ));
    }
    portal_id
}

/// Builds a compact circular high-contrast icon button for the floating image lightbox toolbar.
///
/// # Arguments
///
/// - `&mut SceneTree` - Mutable scene tree.
/// - `&str` - Accessible button label.
/// - `CanvasDrawCallback` - Vector icon draw callback.
/// - `EventHandler` - Click handler.
///
/// # Returns
///
/// - `NodeId` - Mounted toolbar button handle.
fn build_lightbox_icon_button(
    tree: &mut SceneTree,
    a11y_label: &str,
    painter: CanvasDrawCallback,
    on_click: EventHandler,
) -> NodeId {
    let mut btn_st: Style = Style::default();
    btn_st
        .get_mut_layout()
        .set_flex_direction(FlexDirection::Row)
        .set_width(Length::Number(MD_LIGHTBOX_BUTTON_SIZE))
        .set_height(Length::Number(MD_LIGHTBOX_BUTTON_SIZE))
        .set_flex_shrink(0.0)
        .set_justify_content(JustifyContent::Center)
        .set_align_items(AlignItems::Center)
        .set_overflow(Overflow::Hidden);
    btn_st
        .get_mut_paint()
        .set_background(Some(Color::hex(MD_LIGHTBOX_BUTTON_BACKGROUND)))
        .set_border(Border::new(
            1.0,
            Color::hex(MD_LIGHTBOX_FG_RGB).with_alpha(MD_LIGHTBOX_DIVIDER_ALPHA),
        ))
        .set_radius(CornerRadius::all(RADIUS_PILL))
        .set_cursor(CursorIcon::Pointer)
        .set_stop_event_propagation(true);
    let btn_id: NodeId = tree.create_view(btn_st);
    if let Some(node) = tree.get_node_mut(btn_id) {
        node.get_mut_handlers().set_on_click(Some(on_click));
        node.get_mut_interaction().set_focusable(true);
        *node.get_mut_a11y() = Some(A11yProps::new(A11yRole::Button, a11y_label.to_string()));
    }
    let mut icon_st: Style = Style::default();
    icon_st
        .get_mut_layout()
        .set_width(Length::Number(MD_LIGHTBOX_ICON_SIZE))
        .set_height(Length::Number(MD_LIGHTBOX_ICON_SIZE));
    let icon_id: NodeId =
        tree.create_canvas_with_caching(icon_st, CanvasCaching::RetainedStatic, painter);
    tree.append_child(btn_id, icon_id);
    btn_id
}

/// Lazily wires click-to-preview interactive lightbox behavior onto a rendered Markdown `NodeKind::Image`.
///
/// # Arguments
///
/// - `&mut SceneTree` - Mutable scene tree.
/// - `Context` - Live application context captured during render (safe for async image load callbacks).
/// - `NodeId` - Clickable rendered image node handle.
/// - `NodeId` - Associated hidden lightbox `NodeKind::Portal` handle.
/// - `Rc<RefCell<Option<ImageBuffer>>>` - Shared decoded RGBA8 buffer slot.
/// - `(String, ThemeTokens)` - Optional accessible alt caption text and fallback theme tokens.
pub(crate) fn attach_image_lightbox_trigger(
    tree: &mut SceneTree,
    ctx_open: Context,
    clickable_img: NodeId,
    lb_portal: NodeId,
    buf_slot: Rc<RefCell<Option<ImageBuffer>>>,
    meta: (String, ThemeTokens),
) {
    let (alt, tokens): (String, ThemeTokens) = meta;
    if let Some(node) = tree.get_node_mut(clickable_img) {
        node.get_mut_style()
            .get_mut_paint()
            .set_cursor(CursorIcon::Pointer);
        node.get_mut_interaction().set_focusable(true);
    }
    let lb_state_slot: LightboxSignalSlot = Rc::new(Cell::new(None));
    let on_open_lightbox: EventHandler = Rc::new(RefCell::new(move |_: &Event| {
        let Some(buf) = buf_slot
            .try_borrow()
            .ok()
            .and_then(|green_val: Ref<'_, Option<ImageBuffer>>| green_val.clone())
        else {
            return;
        };
        if let Some((open_sig, zoom_sig, pan_sig)) = lb_state_slot.get() {
            let _: bool = zoom_sig.set_if_changed(1.0);
            let _: bool = pan_sig.set_if_changed(Point::default());
            let _: bool = open_sig.set_if_changed(true);
            return;
        }
        let open_sig: Signal<bool> = Signal::new(true);
        let zoom_sig: Signal<f32> = Signal::new(1.0);
        let pan_sig: Signal<Point> = Signal::new(Point::default());
        lb_state_slot.set(Some((open_sig, zoom_sig, pan_sig)));
        let nat_w: u32 = buf.get_width().max(1);
        let nat_h: u32 = buf.get_height().max(1);
        let alt_clean: String = alt.trim().to_string();
        let vp_sig: Signal<Size> = ctx_open.get_viewport_size();
        let safe_sig: Signal<SafeAreaInsets> = ctx_open.get_safe_area();
        let init_vp: Size = vp_sig.get_untracked();
        let init_safe: SafeAreaInsets = safe_sig.get_untracked();
        let (init_fit_w, init_fit_h): (f32, f32) =
            compute_lightbox_fit_size(nat_w, nat_h, init_vp, init_safe);
        let live_g: ThemeGeometry = live_tokens_untracked(tokens).get_geometry();
        let drag_active: Rc<Cell<bool>> = Rc::new(Cell::new(false));
        let drag_moved: Rc<Cell<bool>> = Rc::new(Cell::new(false));
        let drag_start_pt: Rc<Cell<Point>> = Rc::new(Cell::new(Point::default()));
        let drag_start_pan: Rc<Cell<Point>> = Rc::new(Cell::new(Point::default()));
        let suppress_next_click: Rc<Cell<bool>> = Rc::new(Cell::new(false));
        let last_click_info: Rc<Cell<Option<(u64, Point)>>> = Rc::new(Cell::new(None));
        let fg_col: Color = Color::hex(MD_LIGHTBOX_FG_RGB);
        let on_zoom_out: EventHandler = Rc::new(RefCell::new(move |_: &Event| {
            let next_z: f32 = clamp_lightbox_zoom(zoom_sig.get_untracked() - MD_LIGHTBOX_ZOOM_STEP);
            let _: bool = zoom_sig.set_if_changed(next_z);
            let vp_now: Size = vp_sig.get_untracked();
            let fit_now: (f32, f32) =
                compute_lightbox_fit_size(nat_w, nat_h, vp_now, safe_sig.get_untracked());
            let clamped: Point =
                clamp_lightbox_pan(pan_sig.get_untracked(), fit_now, next_z, vp_now);
            let _: bool = pan_sig.set_if_changed(clamped);
        }));
        let on_zoom_in: EventHandler = Rc::new(RefCell::new(move |_: &Event| {
            let next_z: f32 = clamp_lightbox_zoom(zoom_sig.get_untracked() + MD_LIGHTBOX_ZOOM_STEP);
            let _: bool = zoom_sig.set_if_changed(next_z);
            let vp_now: Size = vp_sig.get_untracked();
            let fit_now: (f32, f32) =
                compute_lightbox_fit_size(nat_w, nat_h, vp_now, safe_sig.get_untracked());
            let clamped: Point =
                clamp_lightbox_pan(pan_sig.get_untracked(), fit_now, next_z, vp_now);
            let _: bool = pan_sig.set_if_changed(clamped);
        }));
        let on_zoom_reset: EventHandler = Rc::new(RefCell::new(move |_: &Event| {
            let _: bool = zoom_sig.set_if_changed(1.0);
            let _: bool = pan_sig.set_if_changed(Point::default());
        }));
        let on_close_btn: EventHandler = Rc::new(RefCell::new(move |_: &Event| {
            let _: bool = open_sig.set_if_changed(false);
        }));
        let on_wheel_zoom: EventHandler = Rc::new(RefCell::new(move |ui_event: &Event| {
            let EventKind::Scroll(delta) = ui_event.get_kind() else {
                return;
            };
            let dy: f32 = delta.get_y();
            if dy.abs() <= 0.01 {
                return;
            }
            let next_z: f32 = compute_lightbox_wheel_zoom(zoom_sig.get_untracked(), dy);
            let _: bool = zoom_sig.set_if_changed(next_z);
            let vp_now: Size = vp_sig.get_untracked();
            let fit_now: (f32, f32) =
                compute_lightbox_fit_size(nat_w, nat_h, vp_now, safe_sig.get_untracked());
            let clamped: Point =
                clamp_lightbox_pan(pan_sig.get_untracked(), fit_now, next_z, vp_now);
            let _: bool = pan_sig.set_if_changed(clamped);
        }));
        let da_down: Rc<Cell<bool>> = Rc::clone(&drag_active);
        let dm_down: Rc<Cell<bool>> = Rc::clone(&drag_moved);
        let ds_pt_down: Rc<Cell<Point>> = Rc::clone(&drag_start_pt);
        let ds_pan_down: Rc<Cell<Point>> = Rc::clone(&drag_start_pan);
        let on_img_down: EventHandler = Rc::new(RefCell::new(move |interaction_event: &Event| {
            let EventKind::PointerDown(sample_point) = interaction_event.get_kind() else {
                return;
            };
            if zoom_sig.get_untracked() > 1.001 {
                da_down.set(true);
                dm_down.set(false);
                ds_pt_down.set(*sample_point);
                ds_pan_down.set(pan_sig.get_untracked());
            }
        }));
        let da_move: Rc<Cell<bool>> = Rc::clone(&drag_active);
        let dm_move: Rc<Cell<bool>> = Rc::clone(&drag_moved);
        let ds_pt_move: Rc<Cell<Point>> = Rc::clone(&drag_start_pt);
        let ds_pan_move: Rc<Cell<Point>> = Rc::clone(&drag_start_pan);
        let on_img_move: EventHandler = Rc::new(RefCell::new(move |event_payload: &Event| {
            if !da_move.get() {
                return;
            }
            let EventKind::PointerMove(target_point) = event_payload.get_kind() else {
                return;
            };
            let start: Point = ds_pt_move.get();
            let dx: f32 = target_point.get_x() - start.get_x();
            let dy: f32 = target_point.get_y() - start.get_y();
            if dx.hypot(dy) >= MD_LIGHTBOX_DRAG_THRESHOLD_PX {
                dm_move.set(true);
            }
            if dm_move.get() {
                let base_pan: Point = ds_pan_move.get();
                let pos_z: f32 = zoom_sig.get_untracked();
                let vp_now: Size = vp_sig.get_untracked();
                let fit_now: (f32, f32) =
                    compute_lightbox_fit_size(nat_w, nat_h, vp_now, safe_sig.get_untracked());
                let clamped: Point = clamp_lightbox_pan(
                    Point::new(base_pan.get_x() + dx, base_pan.get_y() + dy),
                    fit_now,
                    pos_z,
                    vp_now,
                );
                let _: bool = pan_sig.set_if_changed(clamped);
            }
        }));
        let da_up: Rc<Cell<bool>> = Rc::clone(&drag_active);
        let dm_up: Rc<Cell<bool>> = Rc::clone(&drag_moved);
        let sup_up: Rc<Cell<bool>> = Rc::clone(&suppress_next_click);
        let on_drag_end: EventHandler = Rc::new(RefCell::new(move |_: &Event| {
            da_up.set(false);
            if dm_up.replace(false) {
                sup_up.set(true);
            }
        }));
        let sup_img_click: Rc<Cell<bool>> = Rc::clone(&suppress_next_click);
        let last_click_img: Rc<Cell<Option<(u64, Point)>>> = Rc::clone(&last_click_info);
        let ctx_dbl: Context = ctx_open.clone();
        let on_img_click: EventHandler = Rc::new(RefCell::new(move |dispatched_event: &Event| {
            if sup_img_click.replace(false) {
                return;
            }
            let point_coords: Point = match dispatched_event.get_kind() {
                EventKind::Click(point_val) => *point_val,
                _ => Point::default(),
            };
            let now_ms: u64 = ctx_dbl.elapsed_ms();
            let is_dbl: bool =
                last_click_img
                    .get()
                    .is_some_and(|(prev_ms, prev_pt): (u64, Point)| {
                        now_ms.saturating_sub(prev_ms) <= MD_LIGHTBOX_DBLCLICK_MS
                            && (point_coords.get_x() - prev_pt.get_x())
                                .hypot(point_coords.get_y() - prev_pt.get_y())
                                <= MD_LIGHTBOX_DBLCLICK_DIST_PX
                    });
            if is_dbl {
                last_click_img.set(None);
                let cur_z: f32 = zoom_sig.get_untracked();
                if (cur_z - 1.0).abs() < 0.05 {
                    let _: bool = zoom_sig.set_if_changed(MD_LIGHTBOX_DBLCLICK_ZOOM);
                } else {
                    let _: bool = zoom_sig.set_if_changed(1.0);
                    let _: bool = pan_sig.set_if_changed(Point::default());
                }
            } else {
                last_click_img.set(Some((now_ms, point_coords)));
            }
        }));
        let on_portal_key: EventHandler = Rc::new(RefCell::new(move |event_item: &Event| {
            if !open_sig.get_untracked() {
                return;
            }
            let EventKind::KeyDown(code, _) = event_item.get_kind() else {
                return;
            };
            match code {
                KeyCode::Escape | KeyCode::Back => {
                    let _: bool = open_sig.set_if_changed(false);
                }
                KeyCode::Character('+' | '=') => {
                    let next_z: f32 =
                        clamp_lightbox_zoom(zoom_sig.get_untracked() + MD_LIGHTBOX_ZOOM_STEP);
                    let _: bool = zoom_sig.set_if_changed(next_z);
                }
                KeyCode::Character('-') => {
                    let next_z: f32 =
                        clamp_lightbox_zoom(zoom_sig.get_untracked() - MD_LIGHTBOX_ZOOM_STEP);
                    let _: bool = zoom_sig.set_if_changed(next_z);
                    if next_z <= 1.001 {
                        let _: bool = pan_sig.set_if_changed(Point::default());
                    }
                }
                KeyCode::Character('0') => {
                    let _: bool = zoom_sig.set_if_changed(1.0);
                    let _: bool = pan_sig.set_if_changed(Point::default());
                }
                _ => {}
            }
        }));
        let paint_minus: CanvasDrawCallback = Rc::new(RefCell::new(
            move |bounds: Rect, display_list: &mut DisplayList| {
                paint_lightbox_minus_icon(bounds, display_list, fg_col);
            },
        ));
        let paint_plus: CanvasDrawCallback = Rc::new(RefCell::new(
            move |bounds: Rect, draw_commands: &mut DisplayList| {
                paint_lightbox_plus_icon(bounds, draw_commands, fg_col);
            },
        ));
        let paint_close: CanvasDrawCallback = Rc::new(RefCell::new(
            move |bounds: Rect, command_list: &mut DisplayList| {
                draw_euv_icon(EuvIconName::Close, bounds, command_list, fg_col);
            },
        ));
        let scene_build: SceneHandle = ctx_open.get_scene().clone();
        let (preview_img, zoom_txt_node, chrome_wrap): (NodeId, NodeId, NodeId) = scene_build
            .with_write(
                |scene_tree: &mut SceneTree| {
                    let mut stage_st: Style = Style::default();
                    stage_st
                        .get_mut_layout()
                        .set_position(Position::Absolute)
                        .set_top(Some(0.0))
                        .set_right(Some(0.0))
                        .set_bottom(Some(0.0))
                        .set_left(Some(0.0))
                        .set_width(Length::Percent(100.0))
                        .set_height(Length::Percent(100.0))
                        .set_flex_direction(FlexDirection::Column)
                        .set_justify_content(JustifyContent::Center)
                        .set_align_items(AlignItems::Center)
                        .set_overflow(Overflow::Hidden);
                    stage_st.get_mut_paint().set_stop_scroll_propagation(true);
                    let stage_node: NodeId = scene_tree.create_view(stage_st);
                    let mut img_st: Style = Style::default();
                    img_st
                        .get_mut_layout()
                        .set_width(Length::Number(init_fit_w))
                        .set_height(Length::Number(init_fit_h))
                        .set_flex_shrink(0.0);
                    img_st
                        .get_mut_paint()
                        .set_radius(CornerRadius::all(live_g.get_radius_md()))
                        .set_cursor(CursorIcon::Pointer)
                        .set_stop_scroll_propagation(true)
                        .set_stop_event_propagation(true);
                    let preview_id: NodeId = scene_tree.create_image(buf, img_st);
                    if let Some(node) = scene_tree.get_node_mut(preview_id) {
                        let height_val: &mut EventHandlers = node.get_mut_handlers();
                        height_val.set_on_click(Some(Rc::clone(&on_img_click)));
                        height_val.set_on_pointer_down(Some(Rc::clone(&on_img_down)));
                        height_val.set_on_pointer_move(Some(Rc::clone(&on_img_move)));
                        height_val.set_on_pointer_up(Some(Rc::clone(&on_drag_end)));
                        height_val.set_on_pointer_cancel(Some(Rc::clone(&on_drag_end)));
                        height_val.set_on_scroll(Some(Rc::clone(&on_wheel_zoom)));
                        let label: String = if alt_clean.is_empty() {
                            MD_LIGHTBOX_A11Y_PREVIEW.to_string()
                        } else {
                            alt_clean.clone()
                        };
                        *node.get_mut_a11y() = Some(A11yProps::new(A11yRole::Image, label));
                    }
                    scene_tree.append_child(stage_node, preview_id);
                    let mut chrome_st: Style = Style::default();
                    chrome_st
                        .get_mut_layout()
                        .set_position(Position::Absolute)
                        .set_bottom(Some(20.0 + init_safe.get_bottom()))
                        .set_left(Some(0.0))
                        .set_right(Some(0.0))
                        .set_flex_direction(FlexDirection::Column)
                        .set_justify_content(JustifyContent::Center)
                        .set_align_items(AlignItems::Center)
                        .set_row_gap(SPACE_SM)
                        .set_column_gap(SPACE_SM);
                    let chrome_id: NodeId = scene_tree.create_view(chrome_st);
                    let sup_scrim: Rc<Cell<bool>> = Rc::clone(&suppress_next_click);
                    let on_scrim_click: EventHandler =
                        Rc::new(RefCell::new(move |ui_event_primary: &Event| {
                            let target: NodeId = ui_event_primary.get_target();
                            if (target == lb_portal || target == stage_node || target == chrome_id)
                                && !sup_scrim.replace(false)
                            {
                                let _: bool = open_sig.set_if_changed(false);
                            }
                        }));
                    if let Some(node) = scene_tree.get_node_mut(lb_portal) {
                        node.get_mut_handlers().set_on_click(Some(on_scrim_click));
                    }
                    for scrim_id in [lb_portal, stage_node, chrome_id].into_iter() {
                        if let Some(node) = scene_tree.get_node_mut(scrim_id) {
                            let span_height: &mut EventHandlers = node.get_mut_handlers();
                            span_height.set_on_pointer_up(Some(Rc::clone(&on_drag_end)));
                            span_height.set_on_pointer_cancel(Some(Rc::clone(&on_drag_end)));
                            span_height.set_on_scroll(Some(Rc::clone(&on_wheel_zoom)));
                            span_height.set_on_key_down(Some(Rc::clone(&on_portal_key)));
                        }
                    }
                    let mut pill_st: Style = Style::default();
                    pill_st
                        .get_mut_layout()
                        .set_flex_direction(FlexDirection::Row)
                        .set_align_items(AlignItems::Center)
                        .set_justify_content(JustifyContent::Center)
                        .set_padding(Edges::symmetric(6.0, 10.0))
                        .set_row_gap(SPACE_XS)
                        .set_column_gap(SPACE_XS)
                        .set_overflow(Overflow::Hidden);
                    pill_st
                        .get_mut_paint()
                        .set_background(Some(
                            Color::hex(MD_LIGHTBOX_SURFACE_RGB)
                                .with_alpha(MD_LIGHTBOX_TOOLBAR_BG_ALPHA),
                        ))
                        .set_border(Border::new(
                            1.0,
                            Color::hex(MD_LIGHTBOX_FG_RGB).with_alpha(MD_LIGHTBOX_BORDER_ALPHA),
                        ))
                        .set_radius(CornerRadius::all(RADIUS_PILL))
                        .set_pointer_events(PointerEvents::Auto)
                        .set_stop_event_propagation(true)
                        .set_stop_scroll_propagation(true);
                    let pill_id: NodeId = scene_tree.create_view(pill_st);
                    let zoom_out_btn: NodeId = build_lightbox_icon_button(
                        scene_tree,
                        MD_LIGHTBOX_A11Y_ZOOM_OUT,
                        paint_minus,
                        on_zoom_out,
                    );
                    let mut reset_btn_st: Style = Style::default();
                    reset_btn_st
                        .get_mut_layout()
                        .set_flex_direction(FlexDirection::Row)
                        .set_min_width(Length::Number(56.0))
                        .set_height(Length::Number(MD_LIGHTBOX_BUTTON_SIZE))
                        .set_flex_shrink(0.0)
                        .set_padding(Edges::symmetric(0.0, 10.0))
                        .set_justify_content(JustifyContent::Center)
                        .set_align_items(AlignItems::Center)
                        .set_overflow(Overflow::Hidden);
                    reset_btn_st
                        .get_mut_paint()
                        .set_background(Some(Color::hex(MD_LIGHTBOX_BUTTON_BACKGROUND)))
                        .set_border(Border::new(
                            1.0,
                            Color::hex(MD_LIGHTBOX_FG_RGB).with_alpha(MD_LIGHTBOX_DIVIDER_ALPHA),
                        ))
                        .set_radius(CornerRadius::all(RADIUS_PILL))
                        .set_cursor(CursorIcon::Pointer)
                        .set_stop_event_propagation(true);
                    let reset_btn_id: NodeId = scene_tree.create_view(reset_btn_st);
                    if let Some(node) = scene_tree.get_node_mut(reset_btn_id) {
                        node.get_mut_handlers().set_on_click(Some(on_zoom_reset));
                        node.get_mut_interaction().set_focusable(true);
                        *node.get_mut_a11y() = Some(A11yProps::new(
                            A11yRole::Button,
                            MD_LIGHTBOX_A11Y_RESET_ZOOM.to_string(),
                        ));
                    }
                    let mut z_txt_st: Style = Style::default();
                    z_txt_st
                        .get_mut_text()
                        .set_family(FontFamily::Monospace)
                        .set_font_size(12.5)
                        .set_weight(FontWeight::SemiBold)
                        .set_color(fg_col)
                        .set_align(TextAlign::Center)
                        .set_overflow(TextOverflow::Clip);
                    let z_txt_id: NodeId =
                        scene_tree.create_text(format_lightbox_zoom_pct(1.0), z_txt_st);
                    scene_tree.append_child(reset_btn_id, z_txt_id);
                    let zoom_in_btn: NodeId = build_lightbox_icon_button(
                        scene_tree,
                        MD_LIGHTBOX_A11Y_ZOOM_IN,
                        paint_plus,
                        on_zoom_in,
                    );
                    let mut div_st: Style = Style::default();
                    div_st
                        .get_mut_layout()
                        .set_width(Length::Number(1.0))
                        .set_height(Length::Number(18.0))
                        .set_margin(Edges::symmetric(0.0, 2.0));
                    div_st.get_mut_paint().set_background(Some(
                        Color::hex(MD_LIGHTBOX_FG_RGB).with_alpha(MD_LIGHTBOX_DIVIDER_ALPHA),
                    ));
                    let div_id: NodeId = scene_tree.create_view(div_st);
                    let close_btn: NodeId = build_lightbox_icon_button(
                        scene_tree,
                        MD_LIGHTBOX_A11Y_CLOSE,
                        paint_close,
                        on_close_btn,
                    );
                    scene_tree.append_children(
                        pill_id,
                        &[zoom_out_btn, reset_btn_id, zoom_in_btn, div_id, close_btn],
                    );
                    scene_tree.append_child(chrome_id, pill_id);
                    scene_tree.replace_children(lb_portal, &[stage_node, chrome_id]);
                    (preview_id, z_txt_id, chrome_id)
                },
                (NodeId::default(), NodeId::default(), NodeId::default()),
            );
        let handle_geo: SceneHandle = ctx_open.get_scene().clone();
        let handle_open: SceneHandle = ctx_open.get_scene().clone();
        let prev_open: Rc<Cell<bool>> = Rc::new(Cell::new(false));
        let da_close: Rc<Cell<bool>> = Rc::clone(&drag_active);
        let dm_close: Rc<Cell<bool>> = Rc::clone(&drag_moved);
        let lc_close: Rc<Cell<Option<(u64, Point)>>> = Rc::clone(&last_click_info);
        let (ov_scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
            let _: Effect = EuvOverlayStack::bind_signal(
                open_sig,
                MD_IMAGE_LIGHTBOX_OVERLAY_NAME,
                Z_INDEX_MODAL,
            );
            let _: Effect = Effect::new(move || {
                let coord_z: f32 = clamp_lightbox_zoom(zoom_sig.get());
                let raw_pan: Point = pan_sig.get();
                let box_size: Size = vp_sig.get();
                let safe: SafeAreaInsets = safe_sig.get();
                let fit: (f32, f32) = compute_lightbox_fit_size(nat_w, nat_h, box_size, safe);
                let pan: Point = clamp_lightbox_pan(raw_pan, fit, coord_z, box_size);
                let disp_w: f32 = (fit.0 * coord_z).max(1.0);
                let disp_h: f32 = (fit.1 * coord_z).max(1.0);
                let pct_str: String = format_lightbox_zoom_pct(coord_z);
                handle_geo.with_write(
                    |tree_ref: &mut SceneTree| {
                        let dirty_l: u16 = DIRTY_LAYOUT | DIRTY_SUBTREE_LAYOUT;
                        if let Some(item_count) = tree_ref.get_node_mut(preview_img) {
                            let computed_style: &mut Style = item_count.get_mut_style();
                            computed_style
                                .get_mut_layout()
                                .set_width(Length::Number(disp_w))
                                .set_height(Length::Number(disp_h));
                            computed_style
                                .get_mut_paint()
                                .set_transform(Transform2D::new(
                                    pan.get_x(),
                                    pan.get_y(),
                                    1.0,
                                    1.0,
                                    0.0,
                                ))
                                .set_cursor(if coord_z > 1.001 {
                                    CursorIcon::Grab
                                } else {
                                    CursorIcon::Pointer
                                });
                            tree_ref.mark_dirty(preview_img, dirty_l | DIRTY_PAINT);
                        }
                        tree_ref.set_text(zoom_txt_node, pct_str);
                        if let Some(node_entry) = tree_ref.get_node_mut(chrome_wrap) {
                            node_entry
                                .get_mut_style()
                                .get_mut_layout()
                                .set_bottom(Some(20.0 + safe.get_bottom()));
                            tree_ref.mark_dirty(chrome_wrap, dirty_l | DIRTY_PAINT);
                        }
                    },
                    (),
                );
            });
            Effect::new(move || {
                let is_open: bool = open_sig.get();
                if is_open == prev_open.replace(is_open) {
                    return;
                }
                if is_open {
                    handle_open.with_write(
                        |blend_factor: &mut SceneTree| {
                            let from_op: f32 = blend_factor
                                .get_node(lb_portal)
                                .filter(|scene_node: &&SceneNode| {
                                    scene_node.style_ref().get_layout().get_display()
                                        != Display::None
                                })
                                .map(|target_node: &SceneNode| {
                                    target_node.style_ref().get_paint().get_opacity()
                                })
                                .unwrap_or(0.0);
                            blend_factor.cancel_subtree_transitions(lb_portal);
                            if let Some(total_len) = blend_factor.get_node_mut(lb_portal) {
                                let element_style: &mut Style = total_len.get_mut_style();
                                element_style.get_mut_layout().set_display(Display::Flex);
                                element_style
                                    .get_mut_paint()
                                    .set_pointer_events(PointerEvents::Auto)
                                    .set_opacity(from_op)
                                    .set_transform(Transform2D::default());
                            }
                            let _: Vec<(EventHandler, Event)> =
                                blend_factor.update_focus(Some(lb_portal));
                            let dirty_l: u16 = DIRTY_LAYOUT | DIRTY_SUBTREE_LAYOUT;
                            blend_factor.mark_dirty(lb_portal, dirty_l | DIRTY_PAINT);
                            blend_factor.start_transition(
                                *NodeTransition::fade(
                                    lb_portal,
                                    from_op,
                                    1.0,
                                    motion_duration(MOTION_STANDARD_SECS),
                                    false,
                                )
                                .set_easing(MOTION_EASE_ENTER),
                            );
                        },
                        (),
                    );
                } else {
                    da_close.set(false);
                    dm_close.set(false);
                    lc_close.set(None);
                    let _: bool = zoom_sig.set_if_changed(1.0);
                    let _: bool = pan_sig.set_if_changed(Point::default());
                    handle_open.with_write(
                        |time_step: &mut SceneTree| {
                            time_step.cancel_subtree_transitions(lb_portal);
                            if let Some(item_count_primary) = time_step.get_node_mut(lb_portal) {
                                let resolved_style: &mut Style = item_count_primary.get_mut_style();
                                resolved_style.get_mut_layout().set_display(Display::None);
                                resolved_style
                                    .get_mut_paint()
                                    .set_pointer_events(PointerEvents::None)
                                    .set_opacity(0.0)
                                    .set_transform(Transform2D::default());
                            }
                            let dirty_l: u16 = DIRTY_LAYOUT | DIRTY_SUBTREE_LAYOUT;
                            time_step.mark_dirty(lb_portal, dirty_l | DIRTY_PAINT);
                            let root_id: NodeId = time_step.get_root();
                            if root_id != NodeId::default() {
                                time_step.mark_dirty(root_id, dirty_l | DIRTY_PAINT);
                            }
                        },
                        (),
                    );
                    Context::notify_frame_needed();
                }
            })
        });
        ctx_open.get_scene().with_write(
            |token_val: &mut SceneTree| {
                token_val.attach_scope(lb_portal, ov_scope);
            },
            (),
        );
    }));
    if let Some(node) = tree.get_node_mut(clickable_img) {
        node.get_mut_handlers().set_on_click(Some(on_open_lightbox));
    }
}
