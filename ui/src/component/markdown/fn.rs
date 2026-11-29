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
        let b: u8 = bytes[idx];
        if !b.is_ascii_whitespace() {
            return Some(b);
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
        let b: u8 = bytes[idx];
        if !b.is_ascii_whitespace() {
            return Some(b);
        }
    }
    None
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
) -> CodeTokenKind {
    let first_byte: u8 = bytes[start];
    if first_byte.is_ascii_uppercase() {
        return match word {
            KW_CTRL_SELF_UPPER => CodeTokenKind::Control,
            KW_CONST_NONE | KW_CONST_SOME | KW_CONST_OK => CodeTokenKind::Constant,
            KW_CONST_ERR | KW_CONST_NAN | KW_CONST_INFINITY => CodeTokenKind::Constant,
            KW_CONST_TRUE_PY | KW_CONST_FALSE_PY => CodeTokenKind::Constant,
            KW_RES_RESULT | KW_RES_OPTION => CodeTokenKind::Property,
            _ => CodeTokenKind::Type,
        };
    }
    let word_len: usize = word.len();
    if (2..=9).contains(&word_len) && first_byte != CODE_BYTE_UNDERSCORE {
        let matched: Option<CodeTokenKind> = match word {
            KW_FN | KW_LET | KW_MUT | KW_PUB | KW_MOD => Some(CodeTokenKind::Keyword),
            KW_STRUCT | KW_ENUM | KW_TRAIT | KW_IMPL => Some(CodeTokenKind::Keyword),
            KW_CONST | KW_STATIC | KW_TYPE | KW_REF => Some(CodeTokenKind::Keyword),
            KW_ASYNC | KW_FUNCTION | KW_CLASS => Some(CodeTokenKind::Keyword),
            KW_INTERFACE | KW_VAR | KW_DEF | KW_LAMBDA => Some(CodeTokenKind::Keyword),
            KW_LOCAL | KW_TABLE | KW_CREATE => Some(CodeTokenKind::Keyword),
            KW_CTRL_USE | KW_CTRL_FOR | KW_CTRL_IN => Some(CodeTokenKind::Control),
            KW_CTRL_WHILE | KW_CTRL_LOOP | KW_CTRL_IF => Some(CodeTokenKind::Control),
            KW_CTRL_ELSE | KW_CTRL_MATCH | KW_CTRL_RETURN => Some(CodeTokenKind::Control),
            KW_CTRL_BREAK | KW_CTRL_CONTINUE => Some(CodeTokenKind::Control),
            KW_CTRL_WHERE | KW_CTRL_AS | KW_CTRL_MOVE => Some(CodeTokenKind::Control),
            KW_CTRL_AWAIT | KW_CTRL_UNSAFE => Some(CodeTokenKind::Control),
            KW_CTRL_EXTERN | KW_CTRL_CRATE | KW_CTRL_SUPER => Some(CodeTokenKind::Control),
            KW_CTRL_SELF | KW_CTRL_DYN | KW_CTRL_EXPORT => Some(CodeTokenKind::Control),
            KW_CTRL_IMPORT | KW_CTRL_FROM => Some(CodeTokenKind::Control),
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

/// Scans a non-empty source-code line into contiguous `(start, end, CodeTokenKind)` byte ranges without heap allocation.
///
/// # Arguments
///
/// - `&str` - Non-empty source line to scan.
/// - `CodeLang` - Pre-resolved language hint.
/// - `F` - Visitor invoked with `(start, end, kind)` for each contiguous token range.
#[inline(always)]
fn scan_code_line_ranges<F>(line: &str, lang: CodeLang, mut emit: F)
where
    F: FnMut(usize, usize, CodeTokenKind),
{
    let len: usize = line.len();
    if lang == CodeLang::Diff {
        if line.starts_with('+') && !line.starts_with("+++") {
            emit(0, len, CodeTokenKind::DiffAdd);
            return;
        }
        if line.starts_with('-') && !line.starts_with("---") {
            emit(0, len, CodeTokenKind::DiffDel);
            return;
        }
    }
    let trimmed: &str = line.trim_start();
    if trimmed.starts_with("//")
        || trimmed.starts_with("--")
        || (trimmed.starts_with('#') && !trimmed.starts_with("#[") && !trimmed.starts_with("#!["))
    {
        emit(0, len, CodeTokenKind::Comment);
        return;
    }
    if trimmed.starts_with("#[") || trimmed.starts_with("#![") {
        emit(0, len, CodeTokenKind::Macro);
        return;
    }
    let bytes: &[u8] = line.as_bytes();
    let mut i: usize = 0;
    while i < len {
        let ch: u8 = bytes[i];
        if ch == CODE_BYTE_SLASH && i + 1 < len && bytes[i + 1] == CODE_BYTE_SLASH {
            emit(i, len, CodeTokenKind::Comment);
            break;
        }
        if ch == CODE_BYTE_SQUOTE
            && lang == CodeLang::Rust
            && i + 1 < len
            && (bytes[i + 1].is_ascii_alphabetic() || bytes[i + 1] == CODE_BYTE_UNDERSCORE)
            && (i + 2 >= len || bytes[i + 2] != CODE_BYTE_SQUOTE)
        {
            let start: usize = i;
            i += 2;
            while i < len && (bytes[i].is_ascii_alphanumeric() || bytes[i] == CODE_BYTE_UNDERSCORE)
            {
                i += 1;
            }
            emit(start, i, CodeTokenKind::Macro);
            continue;
        }
        if ch == CODE_BYTE_DQUOTE || ch == CODE_BYTE_SQUOTE || ch == CODE_BYTE_BACKTICK {
            let quote: u8 = ch;
            let start: usize = i;
            i += 1;
            while i < len {
                if bytes[i] == CODE_BYTE_BACKSLASH && i + 1 < len {
                    let esc_len: usize = line[i + 1..]
                        .chars()
                        .next()
                        .map(char::len_utf8)
                        .unwrap_or(1);
                    i += 1 + esc_len;
                    continue;
                }
                if bytes[i] == quote {
                    i += 1;
                    break;
                }
                let step: usize = line[i..].chars().next().map(char::len_utf8).unwrap_or(1);
                i += step;
            }
            let kind: CodeTokenKind = if lang == CodeLang::Json {
                let mut look: usize = i;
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
            emit(start, i, kind);
            continue;
        }
        if ch.is_ascii_digit() {
            let start: usize = i;
            i += 1;
            while i < len
                && (bytes[i].is_ascii_alphanumeric()
                    || bytes[i] == CODE_BYTE_DOT
                    || bytes[i] == CODE_BYTE_UNDERSCORE)
            {
                i += 1;
            }
            emit(start, i, CodeTokenKind::Number);
            continue;
        }
        if ch.is_ascii_alphabetic() || ch == CODE_BYTE_UNDERSCORE {
            let start: usize = i;
            i += 1;
            while i < len && (bytes[i].is_ascii_alphanumeric() || bytes[i] == CODE_BYTE_UNDERSCORE)
            {
                i += 1;
            }
            if i < len && bytes[i] == CODE_BYTE_BANG {
                i += 1;
                emit(start, i, CodeTokenKind::Macro);
                continue;
            }
            let word: &str = &line[start..i];
            let kind: CodeTokenKind = classify_code_ident(word, bytes, start, i, lang);
            emit(start, i, kind);
            continue;
        }
        if ch.is_ascii_whitespace() {
            let start: usize = i;
            i += 1;
            while i < len && bytes[i].is_ascii_whitespace() {
                i += 1;
            }
            emit(start, i, CodeTokenKind::Plain);
            continue;
        }
        let start: usize = i;
        let kind: CodeTokenKind = if ch < 0x80 {
            i += 1;
            if CODE_PUNCT_BYTES.contains(&ch) {
                CodeTokenKind::Punctuation
            } else if CODE_OP_BYTES.contains(&ch) {
                CodeTokenKind::Operator
            } else {
                CodeTokenKind::Plain
            }
        } else {
            let ch_len: usize = line[i..].chars().next().map(char::len_utf8).unwrap_or(1);
            i += ch_len;
            CodeTokenKind::Plain
        };
        emit(start, i, kind);
    }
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
pub fn tokenize_code_line_with_lang(line: &str, lang: CodeLang) -> Vec<CodeSpan> {
    if line.is_empty() {
        return vec![CodeSpan::new(" ".to_string(), CodeTokenKind::Plain)];
    }
    let mut out: Vec<CodeSpan> = Vec::with_capacity((line.len() / 8).clamp(2, 16));
    let mut pending: Option<(usize, usize, CodeTokenKind)> = None;
    scan_code_line_ranges(
        line,
        lang,
        |start: usize, end: usize, kind: CodeTokenKind| {
            push_merged_code_span(&mut out, &mut pending, line, start, end, kind);
        },
    );
    if let Some((p_start, p_end, p_kind)) = pending {
        out.push(CodeSpan::new(line[p_start..p_end].to_string(), p_kind));
    }
    out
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
pub fn tokenize_code_line(line: &str, language: &str) -> Vec<CodeSpan> {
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
fn format_usize_fast(mut n: usize) -> String {
    let mut buf: [u8; 20] = [0u8; 20];
    let mut pos: usize = buf.len();
    loop {
        pos -= 1;
        buf[pos] = CODE_BYTE_ZERO + ((n % 10) as u8);
        n /= 10;
        if n == 0 {
            break;
        }
    }
    let len: usize = buf.len() - pos;
    let mut out: String = String::with_capacity(len);
    for &b in &buf[pos..] {
        out.push(b as char);
    }
    out
}

/// Measures the natural horizontal width, line count, and mounts all syntax-highlighted line rows directly into an already-borrowed `SceneTree`.
///
/// # Arguments
///
/// - `&mut SceneTree` - Mutable scene tree.
/// - `&str` - Raw source code string.
/// - `CodeLang` - Pre-resolved syntax highlighting language.
/// - `CodeThemePalette` - Resolved Eva Light/Dark Bold palette.
/// - `&[usize]` - 1-based highlighted line numbers.
/// - `(bool, f32, TextSelectMode)` - Rendering options `(show_nums, code_font_size, text_select)`.
///
/// # Returns
///
/// - `(f32, usize, Vec<NodeId>)` - Required natural content width in logical pixels, total line count, and mounted line row handles.
pub(crate) fn build_code_line_nodes_in_tree(
    tree: &mut SceneTree,
    code: &str,
    code_lang: CodeLang,
    eva: CodeThemePalette,
    highlight_lines: &[usize],
    opts: (bool, f32, TextSelectMode),
) -> (f32, usize, Vec<NodeId>) {
    let (show_nums, code_font_size, _text_select): (bool, f32, TextSelectMode) = opts;
    let mono_cell_w: f32 = code_font_size * MONOSPACE_ADVANCE_RATIO;
    let gutter_w: f32 = if show_nums { CODE_GUTTER_WIDTH } else { 0.0 };
    let has_highlights: bool = !highlight_lines.is_empty();
    let mut base_span_style: Style = Style::default();
    base_span_style.get_mut_layout().set_flex_shrink(0.0);
    base_span_style
        .get_mut_text()
        .set_font_size(code_font_size)
        .set_family(FontFamily::Monospace)
        .set_overflow(TextOverflow::Clip);
    let mut base_row_style: Style = Style::default();
    base_row_style
        .get_mut_layout()
        .set_flex_direction(FlexDirection::Row)
        .set_min_width(Length::Percent(100.0))
        .set_min_height(Length::Px((code_font_size * 1.62).max(20.0)))
        .set_padding(Edges::symmetric(1.0, SPACE_SM))
        .set_align_items(AlignItems::Center);
    base_row_style
        .get_mut_paint()
        .set_background(Some(COLOR_TRANSPARENT));
    let mut gutter_row_style: Style = Style::default().text_select(TextSelectMode::None);
    gutter_row_style
        .get_mut_layout()
        .set_flex_direction(FlexDirection::Row)
        .set_width(Length::Px(CODE_GUTTER_WIDTH))
        .set_flex_shrink(0.0)
        .set_padding(Edges::new(0.0, SPACE_SM, 0.0, 0.0))
        .set_justify_content(JustifyContent::End)
        .set_align_items(AlignItems::Center);
    let mut base_gutter_text_style: Style = Style::default().text_select(TextSelectMode::None);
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
        .set_flex_shrink(0.0)
        .set_align_items(AlignItems::Center);
    let plain_fg: Color = eva.get_foreground();
    let line_hl_bg: Color = eva.get_line_highlight();
    let est_lines: usize = (code.len() / 32).clamp(1, 256);
    let mut max_cols: usize = 0;
    let mut line_nodes: Vec<NodeId> = Vec::with_capacity(est_lines);
    let mut span_nodes: Vec<NodeId> = Vec::with_capacity(16);
    let mut line_no: usize = 0;
    for line_text in code.lines().chain(code.is_empty().then_some("")) {
        line_no += 1;
        let is_hl: bool = has_highlights && highlight_lines.contains(&line_no);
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
                .map(|c: char| if c.is_ascii() { 1 } else { 2 })
                .sum()
        };
        if line_cols > max_cols {
            max_cols = line_cols;
        }
        let leading_spaces: usize = expanded_line
            .bytes()
            .take_while(|b: &u8| *b == CODE_BYTE_SPACE)
            .count();
        let trimmed_line: &str = &expanded_line[leading_spaces..];
        let indent_px: f32 = (leading_spaces as f32) * mono_cell_w;
        span_nodes.clear();
        if trimmed_line.is_empty() {
            let mut sp_style: Style = base_span_style;
            sp_style.get_mut_text().set_color(plain_fg);
            span_nodes.push(tree.create_node(NodeKind::Text(" ".to_string()), sp_style));
        } else {
            let mut pending: Option<(usize, usize, Color, FontWeight, bool)> = None;
            scan_code_line_ranges(
                trimmed_line,
                code_lang,
                |start: usize, end: usize, kind: CodeTokenKind| {
                    let (fg, weight): (Color, FontWeight) = eva.token_style(kind);
                    let is_italic: bool = kind == CodeTokenKind::Comment;
                    if let Some((p_start, p_end, p_fg, p_weight, p_italic)) = pending {
                        if p_fg == fg
                            && p_weight == weight
                            && p_italic == is_italic
                            && p_end == start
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
        let mut row_style: Style = base_row_style;
        if is_hl {
            row_style.get_mut_paint().set_background(Some(line_hl_bg));
        }
        let line_row: NodeId = tree.create_node(NodeKind::View, row_style);
        let mut code_row_style: Style = base_code_row_style;
        code_row_style
            .get_mut_layout()
            .set_padding(Edges::new(0.0, SPACE_MD, 0.0, indent_px));
        let code_row: NodeId = tree.create_node(NodeKind::View, code_row_style);
        tree.append_children(code_row, &span_nodes);
        if show_nums {
            let gutter_row: NodeId = tree.create_node(NodeKind::View, gutter_row_style);
            let mut num_style: Style = base_gutter_text_style;
            if is_hl {
                num_style.get_mut_text().set_color(plain_fg);
            }
            let gutter_text: NodeId =
                tree.create_node(NodeKind::Text(format_usize_fast(line_no)), num_style);
            tree.append_child(gutter_row, gutter_text);
            tree.append_children(line_row, &[gutter_row, code_row]);
        } else {
            tree.append_child(line_row, code_row);
        }
        line_nodes.push(line_row);
    }
    let line_count: usize = line_nodes.len();
    let natural_w: f32 = gutter_w + (max_cols as f32) * mono_cell_w + SPACE_MD * 2.0 + 24.0;
    (natural_w, line_count, line_nodes)
}

/// Measures the natural horizontal width, line count, and mounts all syntax-highlighted line rows for `EuvCodeBlock` inside a single `SceneTree` write borrow.
///
/// # Arguments
///
/// - `&str` - Raw source code string.
/// - `CodeLang` - Pre-resolved syntax highlighting language.
/// - `CodeThemePalette` - Resolved Eva Light/Dark Bold palette.
/// - `bool` - Whether the line-number gutter is visible.
/// - `&[usize]` - 1-based highlighted line numbers.
/// - `f32` - Monospace font size in logical pixels.
/// - `TextSelectMode` - Active text selection and copy mode for code lines.
///
/// # Returns
///
/// - `(f32, usize, Vec<NodeId>)` - Required natural content width in logical pixels, total line count, and mounted line row handles.
pub(crate) fn build_code_line_nodes(
    code: &str,
    code_lang: CodeLang,
    eva: CodeThemePalette,
    show_nums: bool,
    highlight_lines: &[usize],
    code_font_size: f32,
    text_select: TextSelectMode,
) -> (f32, usize, Vec<NodeId>) {
    let ctx: Context = current_context();
    ctx.get_scene().with_write(
        |tree: &mut SceneTree| {
            build_code_line_nodes_in_tree(
                tree,
                code,
                code_lang,
                eva,
                highlight_lines,
                (show_nums, code_font_size, text_select),
            )
        },
        (0.0, 0, Vec::new()),
    )
}

/// Draws the crisp four-corner vector expand icon used on `EuvCodeBlock` Fullscreen buttons.
///
/// # Arguments
///
/// - `Rect` - Logical icon canvas bounds.
/// - `&mut DisplayList` - Active draw command list.
/// - `Color` - Stroke color.
pub(crate) fn draw_code_fullscreen_icon(bounds: Rect, dl: &mut DisplayList, col: Color) {
    draw_euv_icon(EuvIconName::Maximize, bounds, dl, col);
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
    let cb: &[u8] = candidate.as_bytes();
    let min_len: usize = kb.len().min(cb.len());
    let mut i: usize = 0;
    while i < min_len {
        let c: u8 = cb[i].to_ascii_lowercase();
        if kb[i] != c {
            return kb[i].cmp(&c);
        }
        i += 1;
    }
    kb.len().cmp(&cb.len())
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
pub fn resolve_emoji_shortcode(code: &str) -> Option<&'static str> {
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
    let mut i: usize = 0;
    while i < len {
        if bytes[i] == CODE_BYTE_COLON {
            let rest: &str = &raw[i + 1..];
            if let Some(close_rel) = rest.find(':') {
                let code: &str = &rest[..close_rel];
                if let Some(emoji) = resolve_emoji_shortcode(code) {
                    out.push_str(emoji);
                    i += 1 + close_rel + 1;
                    continue;
                }
            }
        }
        if let Some(ch) = raw[i..].chars().next() {
            out.push(ch);
            i += ch.len_utf8();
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
        for (i, ch) in after_open.char_indices() {
            if ch == '{' {
                depth += 1;
            } else if ch == '}' {
                depth -= 1;
                if depth == 0 {
                    end_idx = i;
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
pub fn format_latex_math(raw: &str) -> String {
    let mut out: String = String::with_capacity(raw.len());
    let mut rest: &str = raw.trim();
    while !rest.is_empty() {
        if let Some(after_bs) = rest.strip_prefix('\\') {
            let cmd_len: usize = after_bs
                .bytes()
                .take_while(|b: &u8| b.is_ascii_alphabetic())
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
            if inner.chars().all(|c: char| to_unicode_sup(c).is_some()) {
                for c in inner.chars() {
                    if let Some(sup_ch) = to_unicode_sup(c) {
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
            if inner.chars().all(|c: char| to_unicode_sub(c).is_some()) {
                for c in inner.chars() {
                    if let Some(sub_ch) = to_unicode_sub(c) {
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
fn is_md_escapable_byte(b: u8) -> bool {
    MD_ESCAPABLE_BYTE_LUT[b as usize]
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
        .take_while(|b: &&u8| **b == CODE_BYTE_BACKTICK)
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
                    && !raw.bytes().all(|b: u8| b == CODE_BYTE_SPACE)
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
        let b: u8 = bytes[idx];
        if b == CODE_BYTE_BACKSLASH && idx + 1 < len {
            let esc_len: usize = haystack[idx + 1..]
                .chars()
                .next()
                .map(char::len_utf8)
                .unwrap_or(1);
            idx += 1 + esc_len;
            continue;
        }
        if b == CODE_BYTE_BACKTICK {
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
        let b: u8 = bytes[idx];
        if b == CODE_BYTE_BACKSLASH && idx + 1 < len {
            let esc_len: usize = after_lb[idx + 1..]
                .chars()
                .next()
                .map(char::len_utf8)
                .unwrap_or(1);
            idx += 1 + esc_len;
            continue;
        }
        if b == CODE_BYTE_BACKTICK {
            if let Some((_, consumed)) = parse_backtick_code_span(&after_lb[idx..]) {
                idx += consumed;
                continue;
            }
            idx += 1;
            continue;
        }
        if b == MD_BYTE_LBRACKET {
            depth += 1;
            idx += 1;
            continue;
        }
        if b == b']' {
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
        let b: u8 = bytes[idx];
        if b == CODE_BYTE_BACKSLASH && idx + 1 < len {
            let esc_len: usize = after_lp[idx + 1..]
                .chars()
                .next()
                .map(char::len_utf8)
                .unwrap_or(1);
            idx += 1 + esc_len;
            continue;
        }
        if b == CODE_BYTE_LPAREN {
            depth += 1;
            idx += 1;
            continue;
        }
        if b == CODE_BYTE_RPAREN {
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
            || lower.as_bytes()[pos - 1] == b'<';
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
                .split(|c: char| c.is_whitespace() || c == '>' || c == '/')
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
            (InlineWrapStyle::Bold, EuvMarkdownInline::Text(s)) => EuvMarkdownInline::Bold(s),
            (InlineWrapStyle::Bold, EuvMarkdownInline::Italic(s)) => {
                EuvMarkdownInline::BoldItalic(s)
            }
            (InlineWrapStyle::Italic, EuvMarkdownInline::Text(s)) => EuvMarkdownInline::Italic(s),
            (InlineWrapStyle::Italic, EuvMarkdownInline::Bold(s)) => {
                EuvMarkdownInline::BoldItalic(s)
            }
            (InlineWrapStyle::BoldItalic, EuvMarkdownInline::Text(s))
            | (InlineWrapStyle::BoldItalic, EuvMarkdownInline::Bold(s))
            | (InlineWrapStyle::BoldItalic, EuvMarkdownInline::Italic(s)) => {
                EuvMarkdownInline::BoldItalic(s)
            }
            (InlineWrapStyle::Strike, EuvMarkdownInline::Text(s)) => EuvMarkdownInline::Strike(s),
            (InlineWrapStyle::Highlight, EuvMarkdownInline::Text(s)) => {
                EuvMarkdownInline::Highlight(s)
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
pub fn resolve_markdown_asset_url(raw_url: &str, asset_base: &str) -> String {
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
                            .map(|c: char| !c.is_alphanumeric())
                            .unwrap_or(true)
                        && let Some(end) = find_delim_outside_code(after, "_")
                        && end > 0
                        && after[end + 1..]
                            .chars()
                            .next()
                            .map(|c: char| !c.is_alphanumeric())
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
                                flush_plain(&mut plain_buf, &mut out);
                                let mut full_url: String =
                                    String::with_capacity(prefix_orig.len() + url_end);
                                full_url.push_str(&prefix_orig);
                                full_url.push_str(&rest[..url_end]);
                                out.push(EuvMarkdownInline::Link {
                                    label: full_url.clone(),
                                    url: full_url,
                                });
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
                        && after_col[..end].bytes().all(|b: u8| {
                            b.is_ascii_alphanumeric()
                                || b == CODE_BYTE_UNDERSCORE
                                || b == MD_BYTE_PLUS
                                || b == MD_BYTE_DASH
                        })
                        && let Some(glyph) = resolve_emoji_shortcode(&after_col[..end])
                    {
                        plain_buf.push_str(glyph);
                        advanced = 2 + end;
                    }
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
pub fn parse_markdown_inlines(text: &str) -> Vec<EuvMarkdownInline> {
    parse_markdown_inlines_with_refs(text, None)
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
        .and_then(|s: &str| s.strip_suffix('>'))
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
    let count: usize = trimmed.bytes().take_while(|b: &u8| *b == first).count();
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
pub fn parse_code_fence_info(info: &str) -> (String, Option<String>, Vec<usize>) {
    let trimmed: &str = info.trim();
    if trimmed.is_empty() {
        return (CODE_DEFAULT_LANG.to_string(), None, Vec::new());
    }
    let lang_end: usize = trimmed
        .find(|c: char| c.is_whitespace() || c == '{')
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
pub fn markdown_heading_slug(text: &str) -> String {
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
    let lower: String = src.to_ascii_lowercase();
    let needle: String = format!("\"{key}\"");
    let pos: usize = lower.find(&needle)?;
    let after_key: &str = src[pos + needle.len()..].trim_start();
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
    let lower: String = src.to_ascii_lowercase();
    let needle: String = format!("\"{key}\"");
    let Some(pos) = lower.find(&needle) else {
        return Vec::new();
    };
    let rest: &str = &src[pos + needle.len()..];
    let Some(lb) = rest.find('[') else {
        return Vec::new();
    };
    let Some(rb) = rest[lb + 1..].find(']') else {
        return Vec::new();
    };
    rest[lb + 1..lb + 1 + rb]
        .split(',')
        .map(|s: &str| s.trim().trim_matches('"').trim_matches('\'').to_string())
        .filter(|s: &String| !s.is_empty())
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
    let lower: String = src.to_ascii_lowercase();
    let needle: String = format!("\"{key}\"");
    let Some(pos) = lower.find(&needle) else {
        return Vec::new();
    };
    let rest: &str = &src[pos + needle.len()..];
    let Some(lb) = rest.find('[') else {
        return Vec::new();
    };
    let Some(rb) = rest[lb + 1..].find(']') else {
        return Vec::new();
    };
    rest[lb + 1..lb + 1 + rb]
        .split(',')
        .filter_map(|s: &str| s.trim().parse::<f32>().ok())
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
pub fn parse_markdown_echart_option(source: &str) -> EuvChartOption {
    let trimmed: &str = source.trim();
    let mut chart_type: String = String::new();
    let mut title_text: String = String::new();
    let mut labels: Vec<String> = Vec::new();
    let mut series_list: Vec<(String, Vec<f32>)> = Vec::new();
    if trimmed.starts_with('{') {
        if let Some(ty) = extract_json_string_field(trimmed, MD_ECHART_KEY_TYPE) {
            chart_type = ty.to_ascii_lowercase();
        }
        if let Some(t) = extract_json_string_field(trimmed, MD_ECHART_KEY_TITLE) {
            title_text = t;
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
                    .trim_matches(|c: char| c == '[' || c == ']')
                    .split(',')
                    .map(|s: &str| s.trim().trim_matches('"').trim_matches('\'').to_string())
                    .filter(|s: &String| !s.is_empty())
                    .collect();
            } else if key == MD_ECHART_KEY_SERIES {
                let (s_name, num_part): (String, &str) = if let Some((n, rhs)) = val.split_once('=')
                {
                    (n.trim().to_string(), rhs.trim())
                } else {
                    (
                        format!("{MD_ECHART_DEFAULT_SERIES} {}", series_list.len() + 1),
                        val,
                    )
                };
                let nums: Vec<f32> = num_part
                    .trim_matches(|c: char| c == '[' || c == ']')
                    .split(',')
                    .filter_map(|s: &str| s.trim().parse::<f32>().ok())
                    .collect();
                if !nums.is_empty() {
                    series_list.push((s_name, nums));
                }
            } else if key == MD_ECHART_KEY_DATA {
                let nums: Vec<f32> = val
                    .trim_matches(|c: char| c == '[' || c == ']')
                    .split(',')
                    .filter_map(|s: &str| s.trim().parse::<f32>().ok())
                    .collect();
                if !nums.is_empty() {
                    series_list.push((MD_ECHART_DEFAULT_SERIES.to_string(), nums));
                }
            } else if let Ok(v) = val.parse::<f32>() {
                labels.push(key_raw.trim().trim_matches('"').to_string());
                if series_list.is_empty() {
                    series_list.push((MD_ECHART_DEFAULT_SERIES.to_string(), vec![v]));
                } else {
                    series_list[0].1.push(v);
                }
            }
        }
    }
    if series_list.is_empty() {
        series_list.push((MD_ECHART_DEFAULT_SERIES.to_string(), vec![10.0, 24.0, 18.0]));
    }
    let max_len: usize = series_list
        .iter()
        .map(|(_, v): &(String, Vec<f32>)| v.len())
        .max()
        .unwrap_or(0);
    if labels.len() < max_len {
        for idx in labels.len()..max_len {
            labels.push(format!("{MD_ECHART_FALLBACK_ITEM} {}", idx + 1));
        }
    }
    let mut opt: EuvChartOption = EuvChartOption::new();
    if !title_text.is_empty() {
        opt = opt.title(EuvChartTitle::new(title_text));
    }
    if chart_type == MD_ECHART_TYPE_PIE || chart_type == MD_ECHART_TYPE_DONUT {
        let mut slices: Vec<EuvChartPieSlice> = Vec::with_capacity(labels.len());
        let first_vals: &[f32] = series_list
            .first()
            .map(|(_, v): &(String, Vec<f32>)| v.as_slice())
            .unwrap_or(&[]);
        for (idx, val) in first_vals.iter().enumerate() {
            let lbl: String = labels
                .get(idx)
                .cloned()
                .unwrap_or_else(|| format!("{MD_ECHART_FALLBACK_ITEM} {}", idx + 1));
            slices.push(EuvChartPieSlice::new(lbl, val.max(0.0)));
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
        .y_axis(EuvChartAxis::value());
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
        .take_while(|b: &u8| *b == fence_byte)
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
        Some(&b) if b == MD_BYTE_DASH || b == MD_BYTE_STAR || b == CODE_BYTE_UNDERSCORE => b,
        _ => return false,
    };
    let mut count: usize = 0;
    if trimmed.is_ascii() {
        for &b in bytes {
            if b == first {
                count += 1;
            } else if !b.is_ascii_whitespace() {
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

/// Parses a VuePress/container callout opening line (`::: tip`, `::: warning`, etc.).
///
/// # Arguments
///
/// - `&str` - Trimmed input line.
///
/// # Returns
///
/// - `Option<EuvMarkdownAlertKind>` - Matching alert kind if this opens a container callout.
fn parse_container_callout_open(trimmed: &str) -> Option<EuvMarkdownAlertKind> {
    let after: &str = trimmed.strip_prefix(MD_CALLOUT_FENCE)?.trim();
    if after.is_empty() {
        return None;
    }
    let kw: &str = after.split_whitespace().next()?;
    if kw.eq_ignore_ascii_case(MD_CALLOUT_NOTE) {
        Some(EuvMarkdownAlertKind::Note)
    } else if kw.eq_ignore_ascii_case(MD_CALLOUT_TIP) {
        Some(EuvMarkdownAlertKind::Tip)
    } else if kw.eq_ignore_ascii_case(MD_CALLOUT_IMPORTANT) {
        Some(EuvMarkdownAlertKind::Important)
    } else if kw.eq_ignore_ascii_case(MD_CALLOUT_WARNING) {
        Some(EuvMarkdownAlertKind::Warning)
    } else if kw.eq_ignore_ascii_case(MD_CALLOUT_DANGER)
        || kw.eq_ignore_ascii_case(MD_CALLOUT_CAUTION)
    {
        Some(EuvMarkdownAlertKind::Caution)
    } else {
        Some(EuvMarkdownAlertKind::Note)
    }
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
pub fn parse_markdown_blocks(source: &str) -> Vec<EuvMarkdownBlock> {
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
            if let Some((fb, fl)) = in_fence {
                if is_code_fence_close(trimmed, fb, fl) {
                    in_fence = None;
                }
                if let Some(ref mut buf) = filtered_lines {
                    buf.push(line);
                }
                scan_idx += 1;
                continue;
            }
            if let Some((fb, fl, _)) = parse_code_fence_open(trimmed) {
                in_fence = Some((fb, fl));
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
        if let Some((fb, fl, info)) = parse_code_fence_open(trimmed) {
            let (lang, title, highlight_lines): (String, Option<String>, Vec<usize>) =
                parse_code_fence_info(info);
            idx += 1;
            let code_start: usize = idx;
            while idx < total && !is_code_fence_close(body_lines[idx].trim(), fb, fl) {
                idx += 1;
            }
            let joined: String = body_lines[code_start..idx].join("\n");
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
            idx += 1;
            let mut body: Vec<String> = Vec::new();
            while idx < total && body_lines[idx].trim() != MD_CALLOUT_FENCE {
                body.push(body_lines[idx].to_string());
                idx += 1;
            }
            if idx < total {
                idx += 1;
            }
            blocks.push(EuvMarkdownBlock::Details {
                summary: details_summary,
                open: false,
                body,
            });
            continue;
        }
        if let Some(callout_kind) = parse_container_callout_open(trimmed) {
            idx += 1;
            let mut c_lines: Vec<String> = Vec::new();
            while idx < total && body_lines[idx].trim() != MD_CALLOUT_FENCE {
                let lt: &str = body_lines[idx].trim();
                if !lt.is_empty() {
                    c_lines.push(lt.to_string());
                }
                idx += 1;
            }
            if idx < total {
                idx += 1;
            }
            blocks.push(EuvMarkdownBlock::Quote {
                kind: callout_kind,
                depth: 1,
                lines: c_lines,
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
                        idx += 1;
                        blocks.push(EuvMarkdownBlock::Details {
                            summary,
                            open: starts_open,
                            body,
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
            while idx < total && !body_lines[idx].trim().starts_with(MD_DETAILS_CLOSE_TAG) {
                let lt: &str = body_lines[idx].trim();
                if let Some(after) = lt.strip_prefix(MD_SUMMARY_OPEN_TAG) {
                    summary = after
                        .strip_suffix(MD_SUMMARY_CLOSE_TAG)
                        .unwrap_or(after)
                        .trim()
                        .to_string();
                } else {
                    body.push(body_lines[idx].to_string());
                }
                idx += 1;
            }
            if idx < total {
                idx += 1;
            }
            blocks.push(EuvMarkdownBlock::Details {
                summary,
                open: starts_open,
                body,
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
            while idx < total && body_lines[idx].trim().starts_with('>') {
                let inner: &str = body_lines[idx]
                    .trim()
                    .strip_prefix('>')
                    .unwrap_or("")
                    .trim_start();
                q_lines.push(inner.to_string());
                idx += 1;
            }
            let (kind, clean_lines): (EuvMarkdownAlertKind, Vec<String>) =
                classify_quote_alert(q_lines);
            blocks.push(EuvMarkdownBlock::Quote {
                kind,
                depth: 1,
                lines: clean_lines,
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
                } else {
                    break;
                }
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
        .take_while(|b: &u8| *b == CODE_BYTE_HASH)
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
        Some(s) => s.trim(),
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
        let t: &str = cell.trim();
        if t.is_empty()
            || !t.as_bytes().contains(&MD_BYTE_DASH)
            || !t
                .bytes()
                .all(|b: u8| b == MD_BYTE_DASH || b == CODE_BYTE_COLON)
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
        let t: &str = cell.trim();
        let left: bool = t.starts_with(':');
        let right: bool = t.ends_with(':');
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
        Some(&b) => b,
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
    let mut d: usize = 1;
    while d < tb.len() && tb[d].is_ascii_digit() {
        d += 1;
    }
    d + 1 < tb.len() && tb[d] == CODE_BYTE_DOT && tb[d + 1] == CODE_BYTE_SPACE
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
        .take_while(|b: &u8| b.is_ascii_digit())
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
    let visible: String = if has_inline_markdown_trigger(raw) {
        let inlines: Vec<EuvMarkdownInline> = parse_markdown_inlines(raw);
        let mut plain: String = String::with_capacity(raw.len());
        for seg in inlines.into_iter() {
            match seg {
                EuvMarkdownInline::Text(s)
                | EuvMarkdownInline::Bold(s)
                | EuvMarkdownInline::Italic(s)
                | EuvMarkdownInline::BoldItalic(s)
                | EuvMarkdownInline::Strike(s)
                | EuvMarkdownInline::Highlight(s)
                | EuvMarkdownInline::Code(s)
                | EuvMarkdownInline::Kbd(s)
                | EuvMarkdownInline::Superscript(s)
                | EuvMarkdownInline::Subscript(s)
                | EuvMarkdownInline::Math(s) => plain.push_str(s.as_str()),
                EuvMarkdownInline::Link { label, .. } => {
                    if has_inline_markdown_trigger(label.as_str()) {
                        for sub in parse_markdown_inlines(label.as_str()).into_iter() {
                            match sub {
                                EuvMarkdownInline::Text(s)
                                | EuvMarkdownInline::Bold(s)
                                | EuvMarkdownInline::Italic(s)
                                | EuvMarkdownInline::BoldItalic(s)
                                | EuvMarkdownInline::Strike(s)
                                | EuvMarkdownInline::Highlight(s)
                                | EuvMarkdownInline::Code(s)
                                | EuvMarkdownInline::Kbd(s)
                                | EuvMarkdownInline::Superscript(s)
                                | EuvMarkdownInline::Subscript(s)
                                | EuvMarkdownInline::Math(s) => plain.push_str(s.as_str()),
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
    let weight_scale: f32 = if is_bold { 1.08 } else { 1.0 };
    let mut best_line_w: f32 = 0.0;
    for line in visible.split('\n') {
        let mut line_w: f32 = 0.0;
        for ch in line.chars() {
            let factor: f32 = if !ch.is_ascii() {
                1.15
            } else if matches!(
                ch,
                'i' | 'l' | 'I' | '1' | '.' | ',' | ':' | ';' | '|' | '!' | '\'' | ' '
            ) {
                0.38
            } else if ch.is_ascii_uppercase() || matches!(ch, 'w' | 'm' | '@' | '%' | '#' | '&') {
                0.76
            } else {
                0.60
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
            .map(|h: &String| {
                estimate_markdown_cell_width(h.as_str(), MD_TABLE_HEADER_FONT_SIZE, true)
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
