use super::*;

/// Splits one source line into word, whitespace, and punctuation tokens for inline word-level diffing.
///
/// # Arguments
///
/// - `&str` - Single source line.
///
/// # Returns
///
/// - `Vec<String>` - Ordered lexical tokens preserving exact original text when joined.
fn tokenize_diff_words(line: &str) -> Vec<String> {
    let mut tokens: Vec<String> = Vec::new();
    let chars: Vec<char> = line.chars().collect();
    let mut idx: usize = 0;
    while idx < chars.len() {
        let ch: char = chars[idx];
        if ch.is_alphanumeric() || ch == '_' {
            let start: usize = idx;
            while idx < chars.len() && (chars[idx].is_alphanumeric() || chars[idx] == '_') {
                idx += 1;
            }
            tokens.push(chars[start..idx].iter().collect());
        } else if ch.is_whitespace() {
            let start: usize = idx;
            while idx < chars.len() && chars[idx].is_whitespace() {
                idx += 1;
            }
            tokens.push(chars[start..idx].iter().collect());
        } else {
            tokens.push(ch.to_string());
            idx += 1;
        }
    }
    tokens
}

/// Coalesces adjacent `DiffWordSpan` items sharing the same `changed` flag.
///
/// # Arguments
///
/// - `Vec<DiffWordSpan>` - Raw per-token spans.
///
/// # Returns
///
/// - `Vec<DiffWordSpan>` - Minimal merged inline spans.
fn coalesce_word_spans(spans: Vec<DiffWordSpan>) -> Vec<DiffWordSpan> {
    let mut merged: Vec<DiffWordSpan> = Vec::new();
    for span in spans.into_iter() {
        if let Some(last) = merged.last_mut()
            && last.get_changed() == span.get_changed()
        {
            last.get_mut_text().push_str(span.get_text().as_str());
            continue;
        }
        merged.push(span);
    }
    merged
}

/// Computes inline word-level diff spans between a paired removed line and added line using LCS.
///
/// # Arguments
///
/// - `&str` - Original line text.
/// - `&str` - Modified line text.
///
/// # Returns
///
/// - `(Vec<DiffWordSpan>, Vec<DiffWordSpan>)` - `(old_line_spans, new_line_spans)`.
#[must_use]
pub fn compute_word_diff(old_line: &str, new_line: &str) -> (Vec<DiffWordSpan>, Vec<DiffWordSpan>) {
    let old_toks: Vec<String> = tokenize_diff_words(old_line);
    let new_toks: Vec<String> = tokenize_diff_words(new_line);
    let old_len: usize = old_toks.len();
    let new_len: usize = new_toks.len();
    if old_len == 0 && new_len == 0 {
        return (Vec::new(), Vec::new());
    }
    if old_len.saturating_mul(new_len) > DIFF_MAX_DP_CELLS {
        return (
            vec![DiffWordSpan::new(old_line.to_string(), true)],
            vec![DiffWordSpan::new(new_line.to_string(), true)],
        );
    }
    let cols: usize = new_len + 1;
    let mut lcs_table: Vec<usize> = vec![0; (old_len + 1) * cols];
    let mut row_index: usize = old_len;
    while row_index > 0 {
        row_index -= 1;
        let mut col_index: usize = new_len;
        while col_index > 0 {
            col_index -= 1;
            let cur_idx: usize = row_index * cols + col_index;
            if old_toks[row_index] == new_toks[col_index] {
                lcs_table[cur_idx] = lcs_table[(row_index + 1) * cols + (col_index + 1)] + 1;
            } else {
                lcs_table[cur_idx] = lcs_table[(row_index + 1) * cols + col_index]
                    .max(lcs_table[row_index * cols + (col_index + 1)]);
            }
        }
    }
    let mut old_spans: Vec<DiffWordSpan> = Vec::new();
    let mut new_spans: Vec<DiffWordSpan> = Vec::new();
    let mut old_index: usize = 0;
    let mut new_index: usize = 0;
    while old_index < old_len && new_index < new_len {
        if old_toks[old_index] == new_toks[new_index] {
            old_spans.push(DiffWordSpan::new(old_toks[old_index].clone(), false));
            new_spans.push(DiffWordSpan::new(new_toks[new_index].clone(), false));
            old_index += 1;
            new_index += 1;
        } else if lcs_table[(old_index + 1) * cols + new_index]
            >= lcs_table[old_index * cols + (new_index + 1)]
        {
            old_spans.push(DiffWordSpan::new(old_toks[old_index].clone(), true));
            old_index += 1;
        } else {
            new_spans.push(DiffWordSpan::new(new_toks[new_index].clone(), true));
            new_index += 1;
        }
    }
    while old_index < old_len {
        old_spans.push(DiffWordSpan::new(old_toks[old_index].clone(), true));
        old_index += 1;
    }
    while new_index < new_len {
        new_spans.push(DiffWordSpan::new(new_toks[new_index].clone(), true));
        new_index += 1;
    }
    (
        coalesce_word_spans(old_spans),
        coalesce_word_spans(new_spans),
    )
}

/// Computes a minimal LCS line diff between `old_text` and `new_text` with paired inline word-level diff highlights.
///
/// # Arguments
///
/// - `&str` - Original multi-line text.
/// - `&str` - Modified multi-line text.
///
/// # Returns
///
/// - `Vec<DiffLine>` - Ordered edit script with dual line numbers and inline word spans.
#[must_use]
pub fn compute_line_diff(old_text: &str, new_text: &str) -> Vec<DiffLine> {
    let old_lines: Vec<&str> = if old_text.is_empty() {
        Vec::new()
    } else {
        old_text.lines().collect()
    };
    let new_lines: Vec<&str> = if new_text.is_empty() {
        Vec::new()
    } else {
        new_text.lines().collect()
    };
    let mut prefix: usize = 0;
    while prefix < old_lines.len()
        && prefix < new_lines.len()
        && old_lines[prefix] == new_lines[prefix]
    {
        prefix += 1;
    }
    let mut old_end: usize = old_lines.len();
    let mut new_end: usize = new_lines.len();
    while old_end > prefix && new_end > prefix && old_lines[old_end - 1] == new_lines[new_end - 1] {
        old_end -= 1;
        new_end -= 1;
    }
    let mut out: Vec<DiffLine> = Vec::with_capacity(old_lines.len().max(new_lines.len()));
    let mut prefix_index: usize = 0;
    while prefix_index < prefix {
        let text: String = old_lines[prefix_index].to_string();
        out.push(DiffLine::new(
            DiffLineKind::Context,
            Some(prefix_index + 1),
            Some(prefix_index + 1),
            text.clone(),
            vec![DiffWordSpan::new(text, false)],
        ));
        prefix_index += 1;
    }
    let mid_old: &[&str] = &old_lines[prefix..old_end];
    let mid_new: &[&str] = &new_lines[prefix..new_end];
    let mid_old_len: usize = mid_old.len();
    let mid_new_len: usize = mid_new.len();
    if mid_old_len.saturating_mul(mid_new_len) <= DIFF_MAX_DP_CELLS {
        let cols: usize = mid_new_len + 1;
        let mut lcs_table: Vec<usize> = vec![0; (mid_old_len + 1) * cols];
        let mut row_index: usize = mid_old_len;
        while row_index > 0 {
            row_index -= 1;
            let mut col_index: usize = mid_new_len;
            while col_index > 0 {
                col_index -= 1;
                let cell: usize = row_index * cols + col_index;
                if mid_old[row_index] == mid_new[col_index] {
                    lcs_table[cell] = lcs_table[(row_index + 1) * cols + (col_index + 1)] + 1;
                } else {
                    lcs_table[cell] = lcs_table[(row_index + 1) * cols + col_index]
                        .max(lcs_table[row_index * cols + (col_index + 1)]);
                }
            }
        }
        let mut old_index: usize = 0;
        let mut new_index: usize = 0;
        while old_index < mid_old_len && new_index < mid_new_len {
            if mid_old[old_index] == mid_new[new_index] {
                let text: String = mid_old[old_index].to_string();
                out.push(DiffLine::new(
                    DiffLineKind::Context,
                    Some(prefix + old_index + 1),
                    Some(prefix + new_index + 1),
                    text.clone(),
                    vec![DiffWordSpan::new(text, false)],
                ));
                old_index += 1;
                new_index += 1;
            } else if lcs_table[(old_index + 1) * cols + new_index]
                >= lcs_table[old_index * cols + (new_index + 1)]
            {
                let text: String = mid_old[old_index].to_string();
                out.push(DiffLine::new(
                    DiffLineKind::Removed,
                    Some(prefix + old_index + 1),
                    None,
                    text.clone(),
                    vec![DiffWordSpan::new(text, false)],
                ));
                old_index += 1;
            } else {
                let text: String = mid_new[new_index].to_string();
                out.push(DiffLine::new(
                    DiffLineKind::Added,
                    None,
                    Some(prefix + new_index + 1),
                    text.clone(),
                    vec![DiffWordSpan::new(text, false)],
                ));
                new_index += 1;
            }
        }
        while old_index < mid_old_len {
            let text: String = mid_old[old_index].to_string();
            out.push(DiffLine::new(
                DiffLineKind::Removed,
                Some(prefix + old_index + 1),
                None,
                text.clone(),
                vec![DiffWordSpan::new(text, false)],
            ));
            old_index += 1;
        }
        while new_index < mid_new_len {
            let text: String = mid_new[new_index].to_string();
            out.push(DiffLine::new(
                DiffLineKind::Added,
                None,
                Some(prefix + new_index + 1),
                text.clone(),
                vec![DiffWordSpan::new(text, false)],
            ));
            new_index += 1;
        }
    } else {
        for (old_index, line_str) in mid_old.iter().enumerate() {
            let text: String = (*line_str).to_string();
            out.push(DiffLine::new(
                DiffLineKind::Removed,
                Some(prefix + old_index + 1),
                None,
                text.clone(),
                vec![DiffWordSpan::new(text, false)],
            ));
        }
        for (new_index, line_str) in mid_new.iter().enumerate() {
            let text: String = (*line_str).to_string();
            out.push(DiffLine::new(
                DiffLineKind::Added,
                None,
                Some(prefix + new_index + 1),
                text.clone(),
                vec![DiffWordSpan::new(text, false)],
            ));
        }
    }
    let mut suffix_old: usize = old_end;
    let mut suffix_new: usize = new_end;
    while suffix_old < old_lines.len() && suffix_new < new_lines.len() {
        let text: String = old_lines[suffix_old].to_string();
        out.push(DiffLine::new(
            DiffLineKind::Context,
            Some(suffix_old + 1),
            Some(suffix_new + 1),
            text.clone(),
            vec![DiffWordSpan::new(text, false)],
        ));
        suffix_old += 1;
        suffix_new += 1;
    }
    attach_paired_word_diffs(&mut out);
    out
}

/// Pairs consecutive `Removed` and `Added` runs inside `lines` and populates inline `word_spans`.
///
/// # Arguments
///
/// - `&mut [DiffLine]` - Mutable computed line diff sequence.
fn attach_paired_word_diffs(lines: &mut [DiffLine]) {
    let mut idx: usize = 0;
    while idx < lines.len() {
        if lines[idx].get_kind() != DiffLineKind::Removed {
            idx += 1;
            continue;
        }
        let rem_start: usize = idx;
        while idx < lines.len() && lines[idx].get_kind() == DiffLineKind::Removed {
            idx += 1;
        }
        let rem_end: usize = idx;
        let add_start: usize = idx;
        while idx < lines.len() && lines[idx].get_kind() == DiffLineKind::Added {
            idx += 1;
        }
        let add_end: usize = idx;
        let pair_count: usize = (rem_end - rem_start).min(add_end - add_start);
        let mut pair_index: usize = 0;
        while pair_index < pair_count {
            let old_text: String = lines[rem_start + pair_index].get_text().clone();
            let new_text: String = lines[add_start + pair_index].get_text().clone();
            let (old_spans, new_spans): (Vec<DiffWordSpan>, Vec<DiffWordSpan>) =
                compute_word_diff(old_text.as_str(), new_text.as_str());
            let _: &mut DiffLine = lines[rem_start + pair_index].set_word_spans(old_spans);
            let _: &mut DiffLine = lines[add_start + pair_index].set_word_spans(new_spans);
            pair_index += 1;
        }
    }
}

/// Summarizes total added, removed, and unchanged line counts for a computed diff.
///
/// # Arguments
///
/// - `&[DiffLine]` - Computed line diff sequence.
///
/// # Returns
///
/// - `DiffSummary` - Aggregate line counts.
#[must_use]
pub fn summarize_diff(lines: &[DiffLine]) -> DiffSummary {
    let mut added: usize = 0;
    let mut removed: usize = 0;
    let mut unchanged: usize = 0;
    for line in lines.iter() {
        match line.get_kind() {
            DiffLineKind::Added => added += 1,
            DiffLineKind::Removed => removed += 1,
            DiffLineKind::Context => unchanged += 1,
        }
    }
    DiffSummary::new(added, removed, unchanged)
}

/// Groups a flat line diff into visible hunks and collapsed unchanged context blocks.
///
/// # Arguments
///
/// - `&[DiffLine]` - Computed flat diff lines.
/// - `usize` - Number of unchanged context lines preserved around each edit (`0` defaults to `3`).
///
/// # Returns
///
/// - `Vec<DiffHunk>` - Ordered visible and collapsed diff hunks.
#[must_use]
pub fn group_diff_hunks(lines: &[DiffLine], context_lines: usize) -> Vec<DiffHunk> {
    if lines.is_empty() {
        return Vec::new();
    }
    let ctx: usize = if context_lines == 0 {
        DIFF_DEFAULT_CONTEXT_LINES
    } else {
        context_lines
    };
    let mut keep: Vec<bool> = vec![false; lines.len()];
    for (idx, line) in lines.iter().enumerate() {
        if line.get_kind() != DiffLineKind::Context {
            let keep_start: usize = idx.saturating_sub(ctx);
            let keep_end: usize = (idx + ctx + 1).min(lines.len());
            let mut keep_index: usize = keep_start;
            while keep_index < keep_end {
                keep[keep_index] = true;
                keep_index += 1;
            }
        }
    }
    let mut hunks: Vec<DiffHunk> = Vec::new();
    let mut cursor: usize = 0;
    while cursor < lines.len() {
        let is_kept: bool = keep[cursor];
        let start: usize = cursor;
        while cursor < lines.len() && keep[cursor] == is_kept {
            cursor += 1;
        }
        let slice: &[DiffLine] = &lines[start..cursor];
        let old_start: usize = slice
            .iter()
            .find_map(|ln: &DiffLine| ln.get_old_line())
            .unwrap_or(1);
        let new_start: usize = slice
            .iter()
            .find_map(|ln: &DiffLine| ln.get_new_line())
            .unwrap_or(1);
        let old_count: usize = slice
            .iter()
            .filter(|ln: &&DiffLine| ln.get_old_line().is_some())
            .count();
        let new_count: usize = slice
            .iter()
            .filter(|ln: &&DiffLine| ln.get_new_line().is_some())
            .count();
        let collapsed: usize = if is_kept { 0 } else { slice.len() };
        hunks.push(DiffHunk::new(
            old_start,
            old_count,
            new_start,
            new_count,
            slice.to_vec(),
            collapsed,
        ));
    }
    hunks
}

/// Resolves theme-safe WCAG AA `(row_bg, word_bg, fg_text, sign_color)` colors for a diff line kind across all 34 themes.
///
/// # Arguments
///
/// - `DiffLineKind` - Line change classification.
/// - `ThemePalette` - Live theme palette.
///
/// # Returns
///
/// - `(Color, Color, Color, Color)` - `(row_bg, word_highlight_bg, readable_fg, gutter_sign_color)`.
#[must_use]
pub fn diff_line_colors(kind: DiffLineKind, palette: ThemePalette) -> (Color, Color, Color, Color) {
    let card_bg: Color = palette.get_card();
    match kind {
        DiffLineKind::Context => {
            let fg: Color =
                palette.readable_foreground_with(palette.get_card_foreground(), card_bg);
            (card_bg, card_bg, fg, palette.get_muted_foreground())
        }
        DiffLineKind::Added => {
            let tint_src: Color = palette.get_success();
            let row_bg: Color = blend_over(tint_src.with_alpha(DIFF_ROW_TINT_ALPHA), card_bg);
            let word_bg: Color = blend_over(tint_src.with_alpha(DIFF_WORD_TINT_ALPHA), card_bg);
            let fg: Color =
                palette.readable_foreground_with(palette.get_card_foreground(), word_bg);
            let sign_fg: Color = palette.readable_foreground_with(tint_src, row_bg);
            (row_bg, word_bg, fg, sign_fg)
        }
        DiffLineKind::Removed => {
            let tint_src: Color = palette.get_destructive();
            let row_bg: Color = blend_over(tint_src.with_alpha(DIFF_ROW_TINT_ALPHA), card_bg);
            let word_bg: Color = blend_over(tint_src.with_alpha(DIFF_WORD_TINT_ALPHA), card_bg);
            let fg: Color =
                palette.readable_foreground_with(palette.get_card_foreground(), word_bg);
            let sign_fg: Color = palette.readable_foreground_with(tint_src, row_bg);
            (row_bg, word_bg, fg, sign_fg)
        }
    }
}

/// Resolves VS Code `Eva Light Bold` / `Eva Dark Bold` diff line surface colors `(row_bg, gutter_bg, word_bg, sign_fg, accent_bar)`.
///
/// # Arguments
///
/// - `DiffLineKind` - Line change classification.
/// - `CodeThemePalette` - Resolved Eva code palette matching `EuvCodeBlock`.
/// - `ThemePalette` - Active theme palette used for WCAG AA readability guards.
///
/// # Returns
///
/// - `(Color, Color, Color, Color, Color)` - `(row_bg, gutter_bg, word_bg, sign_fg, left_bar_color)`.
#[must_use]
pub(crate) fn diff_vscode_line_colors(
    kind: DiffLineKind,
    eva: CodeThemePalette,
    palette: ThemePalette,
) -> (Color, Color, Color, Color, Color) {
    let base_bg: Color = eva.get_background();
    match kind {
        DiffLineKind::Context => (
            base_bg,
            base_bg,
            base_bg,
            eva.get_line_number(),
            COLOR_TRANSPARENT,
        ),
        DiffLineKind::Added => {
            let accent: Color = eva.get_diff_add();
            let row_bg: Color = blend_over(accent.with_alpha(DIFF_ROW_TINT_ALPHA), base_bg);
            let gutter_bg: Color = blend_over(accent.with_alpha(DIFF_GUTTER_TINT_ALPHA), base_bg);
            let word_bg: Color = blend_over(accent.with_alpha(DIFF_WORD_TINT_ALPHA), base_bg);
            let sign_fg: Color = palette.readable_foreground_with(accent, gutter_bg);
            (row_bg, gutter_bg, word_bg, sign_fg, accent)
        }
        DiffLineKind::Removed => {
            let accent: Color = eva.get_diff_del();
            let row_bg: Color = blend_over(accent.with_alpha(DIFF_ROW_TINT_ALPHA), base_bg);
            let gutter_bg: Color = blend_over(accent.with_alpha(DIFF_GUTTER_TINT_ALPHA), base_bg);
            let word_bg: Color = blend_over(accent.with_alpha(DIFF_WORD_TINT_ALPHA), base_bg);
            let sign_fg: Color = palette.readable_foreground_with(accent, gutter_bg);
            (row_bg, gutter_bg, word_bg, sign_fg, accent)
        }
    }
}

/// Infers `(display_badge, CodeLang)` from diff revision titles or fallback source code content.
///
/// # Arguments
///
/// - `&str` - Original file revision title.
/// - `&str` - Modified file revision title.
/// - `&str` - Representative source code sample.
///
/// # Returns
///
/// - `(String, CodeLang)` - Uppercase language badge label and resolved `CodeLang` tokenizer hint.
#[must_use]
pub(crate) fn resolve_diff_code_lang(
    old_title: &str,
    new_title: &str,
    sample_code: &str,
) -> (String, CodeLang) {
    for title in [new_title, old_title] {
        let lower: String = title.trim().to_ascii_lowercase();
        if lower.ends_with(DIFF_EXT_RS) {
            return (DIFF_LANG_RUST_BADGE.to_string(), CodeLang::Rust);
        }
        if lower.ends_with(DIFF_EXT_JSON) {
            return (DIFF_LANG_JSON_BADGE.to_string(), CodeLang::Json);
        }
        if lower.ends_with(DIFF_EXT_TOML) {
            return (DIFF_LANG_TOML_BADGE.to_string(), CodeLang::Toml);
        }
        if lower.ends_with(DIFF_EXT_YAML) || lower.ends_with(DIFF_EXT_YML) {
            return (DIFF_LANG_YAML_BADGE.to_string(), CodeLang::Yaml);
        }
        if lower.ends_with(DIFF_EXT_DIFF) || lower.ends_with(DIFF_EXT_PATCH) {
            return (DIFF_LANG_DIFF_BADGE.to_string(), CodeLang::Diff);
        }
    }
    let inferred: &str = infer_code_language(sample_code);
    (inferred.to_ascii_uppercase(), CodeLang::from_name(inferred))
}

/// Intersects syntax-highlighted `CodeSpan` ranges with word-level `DiffWordSpan` change flags so VS Code diff lines preserve full Eva syntax coloring alongside inline word highlights.
///
/// # Arguments
///
/// - `&str` - Raw source line text.
/// - `&[DiffWordSpan]` - Inline word-level diff spans covering the exact bytes of `line_text`.
/// - `CodeLang` - Pre-resolved language hint for Eva tokenization.
///
/// # Returns
///
/// - `Vec<(String, CodeTokenKind, bool)>` - Ordered `(slice, token_kind, word_changed)` triples.
#[must_use]
pub(crate) fn intersect_diff_syntax_and_words(
    line_text: &str,
    word_spans: &[DiffWordSpan],
    lang: CodeLang,
) -> Vec<(String, CodeTokenKind, bool)> {
    if line_text.is_empty() {
        return Vec::new();
    }
    let syntax_spans: Vec<CodeSpan> = tokenize_code_line_with_lang(line_text, lang);
    let mut word_ranges: Vec<(usize, usize, bool)> = Vec::with_capacity(word_spans.len());
    let mut word_pos: usize = 0;
    for span in word_spans.iter() {
        let seg_len: usize = span.get_text().len();
        if seg_len > 0 {
            let word_end: usize = (word_pos + seg_len).min(line_text.len());
            word_ranges.push((word_pos, word_end, span.get_changed()));
            word_pos = word_end;
        }
    }
    if word_ranges.is_empty() {
        return syntax_spans
            .into_iter()
            .map(|code_span: CodeSpan| (code_span.get_text().clone(), code_span.get_kind(), false))
            .collect();
    }
    let mut out: Vec<(String, CodeTokenKind, bool)> =
        Vec::with_capacity(syntax_spans.len().max(word_ranges.len()));
    let mut syntax_pos: usize = 0;
    let mut word_index: usize = 0;
    for syntax_span in syntax_spans.iter() {
        let syntax_len: usize = syntax_span.get_text().len();
        if syntax_len == 0 {
            continue;
        }
        let syntax_end: usize = (syntax_pos + syntax_len).min(line_text.len());
        let mut cursor: usize = syntax_pos;
        while cursor < syntax_end {
            while word_index < word_ranges.len() && word_ranges[word_index].1 <= cursor {
                word_index += 1;
            }
            let (seg_end, is_changed): (usize, bool) = if word_index < word_ranges.len() {
                let (word_start, word_limit, word_changed): (usize, usize, bool) =
                    word_ranges[word_index];
                if cursor < word_start {
                    (syntax_end.min(word_start), false)
                } else {
                    (syntax_end.min(word_limit), word_changed)
                }
            } else {
                (syntax_end, false)
            };
            if seg_end > cursor
                && line_text.is_char_boundary(cursor)
                && line_text.is_char_boundary(seg_end)
            {
                out.push((
                    line_text[cursor..seg_end].to_string(),
                    syntax_span.get_kind(),
                    is_changed,
                ));
            }
            cursor = seg_end.max(cursor + 1);
        }
        syntax_pos = syntax_end;
    }
    out
}
