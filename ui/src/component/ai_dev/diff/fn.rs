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
    let mut dp: Vec<usize> = vec![0; (old_len + 1) * cols];
    let mut row_i: usize = old_len;
    while row_i > 0 {
        row_i -= 1;
        let mut col_j: usize = new_len;
        while col_j > 0 {
            col_j -= 1;
            let cur_idx: usize = row_i * cols + col_j;
            if old_toks[row_i] == new_toks[col_j] {
                dp[cur_idx] = dp[(row_i + 1) * cols + (col_j + 1)] + 1;
            } else {
                dp[cur_idx] = dp[(row_i + 1) * cols + col_j].max(dp[row_i * cols + (col_j + 1)]);
            }
        }
    }
    let mut old_spans: Vec<DiffWordSpan> = Vec::new();
    let mut new_spans: Vec<DiffWordSpan> = Vec::new();
    let mut idx_a: usize = 0;
    let mut idx_b: usize = 0;
    while idx_a < old_len && idx_b < new_len {
        if old_toks[idx_a] == new_toks[idx_b] {
            old_spans.push(DiffWordSpan::new(old_toks[idx_a].clone(), false));
            new_spans.push(DiffWordSpan::new(new_toks[idx_b].clone(), false));
            idx_a += 1;
            idx_b += 1;
        } else if dp[(idx_a + 1) * cols + idx_b] >= dp[idx_a * cols + (idx_b + 1)] {
            old_spans.push(DiffWordSpan::new(old_toks[idx_a].clone(), true));
            idx_a += 1;
        } else {
            new_spans.push(DiffWordSpan::new(new_toks[idx_b].clone(), true));
            idx_b += 1;
        }
    }
    while idx_a < old_len {
        old_spans.push(DiffWordSpan::new(old_toks[idx_a].clone(), true));
        idx_a += 1;
    }
    while idx_b < new_len {
        new_spans.push(DiffWordSpan::new(new_toks[idx_b].clone(), true));
        idx_b += 1;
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
    let mut p_idx: usize = 0;
    while p_idx < prefix {
        let text: String = old_lines[p_idx].to_string();
        out.push(DiffLine::new(
            DiffLineKind::Context,
            Some(p_idx + 1),
            Some(p_idx + 1),
            text.clone(),
            vec![DiffWordSpan::new(text, false)],
        ));
        p_idx += 1;
    }
    let mid_old: &[&str] = &old_lines[prefix..old_end];
    let mid_new: &[&str] = &new_lines[prefix..new_end];
    let m_len: usize = mid_old.len();
    let n_len: usize = mid_new.len();
    if m_len.saturating_mul(n_len) <= DIFF_MAX_DP_CELLS {
        let cols: usize = n_len + 1;
        let mut dp: Vec<usize> = vec![0; (m_len + 1) * cols];
        let mut r_i: usize = m_len;
        while r_i > 0 {
            r_i -= 1;
            let mut c_j: usize = n_len;
            while c_j > 0 {
                c_j -= 1;
                let cell: usize = r_i * cols + c_j;
                if mid_old[r_i] == mid_new[c_j] {
                    dp[cell] = dp[(r_i + 1) * cols + (c_j + 1)] + 1;
                } else {
                    dp[cell] = dp[(r_i + 1) * cols + c_j].max(dp[r_i * cols + (c_j + 1)]);
                }
            }
        }
        let mut idx_a: usize = 0;
        let mut idx_b: usize = 0;
        while idx_a < m_len && idx_b < n_len {
            if mid_old[idx_a] == mid_new[idx_b] {
                let text: String = mid_old[idx_a].to_string();
                out.push(DiffLine::new(
                    DiffLineKind::Context,
                    Some(prefix + idx_a + 1),
                    Some(prefix + idx_b + 1),
                    text.clone(),
                    vec![DiffWordSpan::new(text, false)],
                ));
                idx_a += 1;
                idx_b += 1;
            } else if dp[(idx_a + 1) * cols + idx_b] >= dp[idx_a * cols + (idx_b + 1)] {
                let text: String = mid_old[idx_a].to_string();
                out.push(DiffLine::new(
                    DiffLineKind::Removed,
                    Some(prefix + idx_a + 1),
                    None,
                    text.clone(),
                    vec![DiffWordSpan::new(text, false)],
                ));
                idx_a += 1;
            } else {
                let text: String = mid_new[idx_b].to_string();
                out.push(DiffLine::new(
                    DiffLineKind::Added,
                    None,
                    Some(prefix + idx_b + 1),
                    text.clone(),
                    vec![DiffWordSpan::new(text, false)],
                ));
                idx_b += 1;
            }
        }
        while idx_a < m_len {
            let text: String = mid_old[idx_a].to_string();
            out.push(DiffLine::new(
                DiffLineKind::Removed,
                Some(prefix + idx_a + 1),
                None,
                text.clone(),
                vec![DiffWordSpan::new(text, false)],
            ));
            idx_a += 1;
        }
        while idx_b < n_len {
            let text: String = mid_new[idx_b].to_string();
            out.push(DiffLine::new(
                DiffLineKind::Added,
                None,
                Some(prefix + idx_b + 1),
                text.clone(),
                vec![DiffWordSpan::new(text, false)],
            ));
            idx_b += 1;
        }
    } else {
        for (idx_a, line_str) in mid_old.iter().enumerate() {
            let text: String = (*line_str).to_string();
            out.push(DiffLine::new(
                DiffLineKind::Removed,
                Some(prefix + idx_a + 1),
                None,
                text.clone(),
                vec![DiffWordSpan::new(text, false)],
            ));
        }
        for (idx_b, line_str) in mid_new.iter().enumerate() {
            let text: String = (*line_str).to_string();
            out.push(DiffLine::new(
                DiffLineKind::Added,
                None,
                Some(prefix + idx_b + 1),
                text.clone(),
                vec![DiffWordSpan::new(text, false)],
            ));
        }
    }
    let mut s_old: usize = old_end;
    let mut s_new: usize = new_end;
    while s_old < old_lines.len() && s_new < new_lines.len() {
        let text: String = old_lines[s_old].to_string();
        out.push(DiffLine::new(
            DiffLineKind::Context,
            Some(s_old + 1),
            Some(s_new + 1),
            text.clone(),
            vec![DiffWordSpan::new(text, false)],
        ));
        s_old += 1;
        s_new += 1;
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
        let mut p_i: usize = 0;
        while p_i < pair_count {
            let old_text: String = lines[rem_start + p_i].get_text().clone();
            let new_text: String = lines[add_start + p_i].get_text().clone();
            let (old_spans, new_spans): (Vec<DiffWordSpan>, Vec<DiffWordSpan>) =
                compute_word_diff(old_text.as_str(), new_text.as_str());
            let _: &mut DiffLine = lines[rem_start + p_i].set_word_spans(old_spans);
            let _: &mut DiffLine = lines[add_start + p_i].set_word_spans(new_spans);
            p_i += 1;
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
            let lo: usize = idx.saturating_sub(ctx);
            let hi: usize = (idx + ctx + 1).min(lines.len());
            let mut k_idx: usize = lo;
            while k_idx < hi {
                keep[k_idx] = true;
                k_idx += 1;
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
