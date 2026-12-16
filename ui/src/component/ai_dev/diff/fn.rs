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

/// Finds the middle snake `(x0, y0, x1, y1)` of an optimal edit script between `lhs` and `rhs` using Myers bidirectional `O((N + M) D)` search in `O(N + M)` space.
///
/// # Arguments
///
/// - `&[Item]` - Left sequence slice.
/// - `&[Item]` - Right sequence slice.
/// - `&mut Vec<isize>` - Reusable forward frontier buffer `vf`.
/// - `&mut Vec<isize>` - Reusable reverse frontier buffer `vb`.
///
/// # Returns
///
/// - `(usize, usize, usize, usize)` - Optimal middle snake `(x_start, y_start, x_end, y_end)` in local coordinates.
#[must_use]
fn myers_find_middle_snake<Item>(
    lhs: &[Item],
    rhs: &[Item],
    vf: &mut Vec<isize>,
    vb: &mut Vec<isize>,
) -> (usize, usize, usize, usize)
where
    Item: Eq,
{
    let n_len: usize = lhs.len();
    let m_len: usize = rhs.len();
    let n_i: isize = n_len as isize;
    let m_i: isize = m_len as isize;
    let delta: isize = n_i - m_i;
    let odd: bool = (delta & 1) != 0;
    let max_d: isize = (n_i + m_i + 1) / 2;
    let off: isize = max_d + 1;
    let buf_len: usize = (2 * max_d + 3) as usize;
    vf.clear();
    vf.resize(buf_len, 0);
    vb.clear();
    vb.resize(buf_len, 0);
    let mut d: isize = 0;
    while d <= max_d {
        let mut k: isize = -d;
        while k <= d {
            let x_init: isize =
                if k == -d || (k != d && vf[(off + k - 1) as usize] < vf[(off + k + 1) as usize]) {
                    vf[(off + k + 1) as usize]
                } else {
                    vf[(off + k - 1) as usize] + 1
                };
            let y_init: isize = x_init - k;
            let mut x: isize = x_init;
            let mut y: isize = y_init;
            while x < n_i && y < m_i && lhs[x as usize] == rhs[y as usize] {
                x += 1;
                y += 1;
            }
            vf[(off + k) as usize] = x;
            if odd && k >= delta - (d - 1) && k <= delta + (d - 1) {
                let rk: isize = delta - k;
                if x + vb[(off + rk) as usize] >= n_i {
                    return (
                        x_init.clamp(0, n_i) as usize,
                        y_init.clamp(0, m_i) as usize,
                        x.clamp(0, n_i) as usize,
                        y.clamp(0, m_i) as usize,
                    );
                }
            }
            k += 2;
        }
        let mut c: isize = -d;
        while c <= d {
            let u_init: isize =
                if c == -d || (c != d && vb[(off + c - 1) as usize] < vb[(off + c + 1) as usize]) {
                    vb[(off + c + 1) as usize]
                } else {
                    vb[(off + c - 1) as usize] + 1
                };
            let v_init: isize = u_init - c;
            let mut u: isize = u_init;
            let mut v: isize = v_init;
            while u < n_i && v < m_i && lhs[(n_i - 1 - u) as usize] == rhs[(m_i - 1 - v) as usize] {
                u += 1;
                v += 1;
            }
            vb[(off + c) as usize] = u;
            if !odd && c >= delta - d && c <= delta + d {
                let fk: isize = delta - c;
                if vf[(off + fk) as usize] + u >= n_i {
                    return (
                        (n_i - u).clamp(0, n_i) as usize,
                        (m_i - v).clamp(0, m_i) as usize,
                        (n_i - u_init).clamp(0, n_i) as usize,
                        (m_i - v_init).clamp(0, m_i) as usize,
                    );
                }
            }
            c += 2;
        }
        d += 1;
    }
    (n_len, m_len, n_len, m_len)
}

/// Recursively collects exact LCS matching index pairs `(a_idx, b_idx)` using linear-space Myers divide-and-conquer.
///
/// # Arguments
///
/// - `&[Item]` - Full left sequence.
/// - `&[Item]` - Full right sequence.
/// - `(usize, usize, usize, usize)` - Active half-open sub-range `(a_start, a_end, b_start, b_end)`.
/// - `&mut Vec<isize>` - Reusable forward frontier buffer.
/// - `&mut Vec<isize>` - Reusable reverse frontier buffer.
/// - `&mut Vec<(usize, usize)>` - Output matched index pairs in strictly increasing order.
fn myers_collect_matches<Item>(
    lhs: &[Item],
    rhs: &[Item],
    bounds: (usize, usize, usize, usize),
    vf: &mut Vec<isize>,
    vb: &mut Vec<isize>,
    out: &mut Vec<(usize, usize)>,
) where
    Item: Eq,
{
    let (mut a0, mut a1, mut b0, mut b1): (usize, usize, usize, usize) = bounds;
    while a0 < a1 && b0 < b1 && lhs[a0] == rhs[b0] {
        out.push((a0, b0));
        a0 += 1;
        b0 += 1;
    }
    let mut suffix_count: usize = 0;
    while a1 > a0 && b1 > b0 && lhs[a1 - 1] == rhs[b1 - 1] {
        a1 -= 1;
        b1 -= 1;
        suffix_count += 1;
    }
    if a0 < a1 && b0 < b1 {
        let (sx0, sy0, sx1, sy1): (usize, usize, usize, usize) =
            myers_find_middle_snake(&lhs[a0..a1], &rhs[b0..b1], vf, vb);
        let mid_a0: usize = a0 + sx0;
        let mid_b0: usize = b0 + sy0;
        let mid_a1: usize = a0 + sx1;
        let mid_b1: usize = b0 + sy1;
        myers_collect_matches(lhs, rhs, (a0, mid_a0, b0, mid_b0), vf, vb, out);
        let mut diag_a: usize = mid_a0;
        let mut diag_b: usize = mid_b0;
        while diag_a < mid_a1 && diag_b < mid_b1 {
            out.push((diag_a, diag_b));
            diag_a += 1;
            diag_b += 1;
        }
        myers_collect_matches(lhs, rhs, (mid_a1, a1, mid_b1, b1), vf, vb, out);
    }
    for s_idx in 0..suffix_count {
        out.push((a1 + s_idx, b1 + s_idx));
    }
}

/// Computes `O(U log U)` Patience LIS anchors on unique common items and delegates residual gaps to linear-space Myers diff.
///
/// # Arguments
///
/// - `&[Item]` - Left sequence slice.
/// - `&[Item]` - Right sequence slice.
///
/// # Returns
///
/// - `Vec<(usize, usize)>` - Strictly increasing matched index pairs `(a_idx, b_idx)`.
#[must_use]
fn patience_myers_matches<Item>(lhs: &[Item], rhs: &[Item]) -> Vec<(usize, usize)>
where
    Item: Eq + Hash,
{
    let mut out: Vec<(usize, usize)> = Vec::with_capacity(lhs.len().min(rhs.len()));
    let mut a0: usize = 0;
    let mut b0: usize = 0;
    let mut a1: usize = lhs.len();
    let mut b1: usize = rhs.len();
    while a0 < a1 && b0 < b1 && lhs[a0] == rhs[b0] {
        out.push((a0, b0));
        a0 += 1;
        b0 += 1;
    }
    let mut suffix_len: usize = 0;
    while a1 > a0 && b1 > b0 && lhs[a1 - 1] == rhs[b1 - 1] {
        a1 -= 1;
        b1 -= 1;
        suffix_len += 1;
    }
    if a0 < a1 && b0 < b1 {
        let mut a_counts: HashMap<&Item, (usize, usize)> = HashMap::with_capacity(a1 - a0);
        for (offset, item) in lhs[a0..a1].iter().enumerate() {
            let entry: &mut (usize, usize) = a_counts.entry(item).or_insert((0, a0 + offset));
            entry.0 += 1;
        }
        let mut b_counts: HashMap<&Item, (usize, usize)> = HashMap::with_capacity(b1 - b0);
        for (offset, item) in rhs[b0..b1].iter().enumerate() {
            let entry: &mut (usize, usize) = b_counts.entry(item).or_insert((0, b0 + offset));
            entry.0 += 1;
        }
        let mut unique_pairs: Vec<(usize, usize)> = Vec::new();
        for (offset, item) in lhs[a0..a1].iter().enumerate() {
            if let (Some(&(ac, _)), Some(&(bc, bi))) = (a_counts.get(item), b_counts.get(item))
                && ac == 1
                && bc == 1
            {
                unique_pairs.push((a0 + offset, bi));
            }
        }
        let mut vf: Vec<isize> = Vec::new();
        let mut vb: Vec<isize> = Vec::new();
        if !unique_pairs.is_empty() {
            let u_len: usize = unique_pairs.len();
            let mut tails: Vec<usize> = Vec::with_capacity(u_len);
            let mut prev_link: Vec<usize> = vec![usize::MAX; u_len];
            for (p_idx, &(_, bi)) in unique_pairs.iter().enumerate() {
                let pos: usize =
                    tails.partition_point(|&tail_i: &usize| unique_pairs[tail_i].1 < bi);
                if pos > 0 {
                    prev_link[p_idx] = tails[pos - 1];
                }
                if pos == tails.len() {
                    tails.push(p_idx);
                } else {
                    tails[pos] = p_idx;
                }
            }
            let mut anchors: Vec<(usize, usize)> = Vec::with_capacity(tails.len());
            if let Some(&last_i) = tails.last() {
                let mut cur_i: usize = last_i;
                loop {
                    anchors.push(unique_pairs[cur_i]);
                    let prev_i: usize = prev_link[cur_i];
                    if prev_i == usize::MAX {
                        break;
                    }
                    cur_i = prev_i;
                }
                anchors.reverse();
            }
            let mut prev_a: usize = a0;
            let mut prev_b: usize = b0;
            for (anc_a, anc_b) in anchors.into_iter() {
                myers_collect_matches(
                    lhs,
                    rhs,
                    (prev_a, anc_a, prev_b, anc_b),
                    &mut vf,
                    &mut vb,
                    &mut out,
                );
                out.push((anc_a, anc_b));
                prev_a = anc_a + 1;
                prev_b = anc_b + 1;
            }
            myers_collect_matches(
                lhs,
                rhs,
                (prev_a, a1, prev_b, b1),
                &mut vf,
                &mut vb,
                &mut out,
            );
        } else {
            myers_collect_matches(lhs, rhs, (a0, a1, b0, b1), &mut vf, &mut vb, &mut out);
        }
    }
    for s_idx in 0..suffix_len {
        out.push((a1 + s_idx, b1 + s_idx));
    }
    out
}

/// Computes inline word-level diff spans between a paired removed line and added line using Patience LIS + linear-space Myers diff.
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
pub(crate) fn compute_word_diff(
    old_line: &str,
    new_line: &str,
) -> (Vec<DiffWordSpan>, Vec<DiffWordSpan>) {
    let old_toks: Vec<String> = tokenize_diff_words(old_line);
    let new_toks: Vec<String> = tokenize_diff_words(new_line);
    let old_len: usize = old_toks.len();
    let new_len: usize = new_toks.len();
    if old_len == 0 && new_len == 0 {
        return (Vec::new(), Vec::new());
    }
    let matches: Vec<(usize, usize)> = patience_myers_matches(&old_toks, &new_toks);
    let mut old_spans: Vec<DiffWordSpan> = Vec::with_capacity(old_len);
    let mut new_spans: Vec<DiffWordSpan> = Vec::with_capacity(new_len);
    let mut old_index: usize = 0;
    let mut new_index: usize = 0;
    for (ma, mb) in matches.into_iter() {
        while old_index < ma {
            old_spans.push(DiffWordSpan::new(old_toks[old_index].clone(), true));
            old_index += 1;
        }
        while new_index < mb {
            new_spans.push(DiffWordSpan::new(new_toks[new_index].clone(), true));
            new_index += 1;
        }
        old_spans.push(DiffWordSpan::new(old_toks[ma].clone(), false));
        new_spans.push(DiffWordSpan::new(new_toks[mb].clone(), false));
        old_index = ma + 1;
        new_index = mb + 1;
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

/// Computes a minimal line diff between `old_text` and `new_text` using Patience LIS anchors + linear-space Myers divide-and-conquer with paired inline word highlights.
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
pub(crate) fn compute_line_diff(old_text: &str, new_text: &str) -> Vec<DiffLine> {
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
    let matches: Vec<(usize, usize)> = patience_myers_matches(&old_lines, &new_lines);
    let mut out: Vec<DiffLine> = Vec::with_capacity(old_lines.len().max(new_lines.len()));
    let mut old_index: usize = 0;
    let mut new_index: usize = 0;
    for (ma, mb) in matches.into_iter() {
        while old_index < ma {
            let text: String = old_lines[old_index].to_string();
            out.push(DiffLine::new(
                DiffLineKind::Removed,
                Some(old_index + 1),
                None,
                text.clone(),
                vec![DiffWordSpan::new(text, false)],
            ));
            old_index += 1;
        }
        while new_index < mb {
            let text: String = new_lines[new_index].to_string();
            out.push(DiffLine::new(
                DiffLineKind::Added,
                None,
                Some(new_index + 1),
                text.clone(),
                vec![DiffWordSpan::new(text, false)],
            ));
            new_index += 1;
        }
        let text: String = old_lines[ma].to_string();
        out.push(DiffLine::new(
            DiffLineKind::Context,
            Some(ma + 1),
            Some(mb + 1),
            text.clone(),
            vec![DiffWordSpan::new(text, false)],
        ));
        old_index = ma + 1;
        new_index = mb + 1;
    }
    while old_index < old_lines.len() {
        let text: String = old_lines[old_index].to_string();
        out.push(DiffLine::new(
            DiffLineKind::Removed,
            Some(old_index + 1),
            None,
            text.clone(),
            vec![DiffWordSpan::new(text, false)],
        ));
        old_index += 1;
    }
    while new_index < new_lines.len() {
        let text: String = new_lines[new_index].to_string();
        out.push(DiffLine::new(
            DiffLineKind::Added,
            None,
            Some(new_index + 1),
            text.clone(),
            vec![DiffWordSpan::new(text, false)],
        ));
        new_index += 1;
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
pub(crate) fn summarize_diff(lines: &[DiffLine]) -> DiffSummary {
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
pub(crate) fn group_diff_hunks(lines: &[DiffLine], context_lines: usize) -> Vec<DiffHunk> {
    if lines.is_empty() {
        return Vec::new();
    }
    let ctx: usize = if context_lines == 0 {
        DIFF_DEFAULT_CONTEXT_LINES
    } else {
        context_lines
    };
    let mut diff_marks: Vec<isize> = vec![0; lines.len() + 1];
    for (idx, line) in lines.iter().enumerate() {
        if line.get_kind() != DiffLineKind::Context {
            let keep_start: usize = idx.saturating_sub(ctx);
            let keep_end: usize = (idx + ctx + 1).min(lines.len());
            diff_marks[keep_start] += 1;
            diff_marks[keep_end] -= 1;
        }
    }
    let mut keep: Vec<bool> = Vec::with_capacity(lines.len());
    let mut running: isize = 0;
    for &delta in diff_marks.iter().take(lines.len()) {
        running += delta;
        keep.push(running > 0);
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
pub(crate) fn diff_line_colors(
    kind: DiffLineKind,
    palette: ThemePalette,
) -> (Color, Color, Color, Color) {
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
    _palette: ThemePalette,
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
            let row_bg: Color = blend_over(eva.get_diff_add_line(), base_bg);
            let word_bg: Color = blend_over(eva.get_diff_add_text(), base_bg);
            (
                row_bg,
                row_bg,
                word_bg,
                eva.get_diff_add(),
                eva.get_diff_gutter_add(),
            )
        }
        DiffLineKind::Removed => {
            let row_bg: Color = blend_over(eva.get_diff_del_line(), base_bg);
            let word_bg: Color = blend_over(eva.get_diff_del_text(), base_bg);
            (
                row_bg,
                row_bg,
                word_bg,
                eva.get_diff_del(),
                eva.get_diff_del(),
            )
        }
    }
}

/// Resolves `(display_badge, CodeLang)` from an explicit `EuvCodeLanguage`, diff revision titles, or fallback source code content.
///
/// # Arguments
///
/// - `&EuvCodeLanguage` - Explicit language override (`Auto` falls back to title filenames and content inference).
/// - `&str` - Original file revision title.
/// - `&str` - Modified file revision title.
/// - `&str` - Representative source code sample.
///
/// # Returns
///
/// - `(String, CodeLang)` - Uppercase language badge label and resolved `CodeLang` tokenizer hint.
#[must_use]
pub(crate) fn resolve_diff_code_lang(
    language: &EuvCodeLanguage,
    old_title: &str,
    new_title: &str,
    sample_code: &str,
) -> (String, CodeLang) {
    if !language.is_auto() {
        let trimmed: &str = language.as_str().trim();
        if !trimmed.is_empty() {
            return (trimmed.to_ascii_uppercase(), language.to_code_lang());
        }
    }
    for title in [new_title, old_title] {
        let detected: EuvCodeLanguage = EuvCodeLanguage::from_filename(title);
        if !detected.is_auto() {
            let badge: String = detected.as_str().to_ascii_uppercase();
            return (badge, detected.to_code_lang());
        }
    }
    let inferred: &str = infer_code_language(sample_code);
    let resolved: EuvCodeLanguage = EuvCodeLanguage::from(inferred);
    (inferred.to_ascii_uppercase(), resolved.to_code_lang())
}

/// Intersects syntax-highlighted `CodeSpan` ranges (using cross-line `CodeTokenizerState`) with word-level `DiffWordSpan` change flags so VS Code diff lines preserve full Eva syntax coloring and independent bracket pair depth alongside inline word highlights.
///
/// # Arguments
///
/// - `&str` - Raw source line text.
/// - `&[DiffWordSpan]` - Inline word-level diff spans covering the exact bytes of `line_text`.
/// - `CodeLang` - Pre-resolved language hint for Eva tokenization.
/// - `&mut CodeTokenizerState` - Mutable cross-line tokenizer state.
///
/// # Returns
///
/// - `Vec<(String, CodeTokenKind, bool)>` - Ordered `(slice, token_kind, word_changed)` triples.
#[must_use]
pub(crate) fn intersect_diff_syntax_and_words_stateful(
    line_text: &str,
    word_spans: &[DiffWordSpan],
    lang: CodeLang,
    tok_state: &mut CodeTokenizerState,
) -> Vec<(String, CodeTokenKind, bool)> {
    if line_text.is_empty() {
        return Vec::new();
    }
    let syntax_spans: Vec<CodeSpan> = tokenize_code_line_stateful(line_text, lang, tok_state);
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

/// Resolves `DiffViewMode::Auto` into two-column `SideBySide` when `available_width >= DIFF_SIDE_BY_SIDE_MIN_WIDTH` or single-column `Unified` when narrower, preserving explicit user-selected modes.
///
/// # Arguments
///
/// - `DiffViewMode` - Requested or user-selected diff presentation mode.
/// - `f32` - Available logical container or viewport width in pixels.
///
/// # Returns
///
/// - `DiffViewMode` - Concrete `DiffViewMode::SideBySide` or `DiffViewMode::Unified`.
#[inline(always)]
#[must_use]
pub(crate) fn resolve_effective_diff_mode(
    mode: DiffViewMode,
    available_width: f32,
) -> DiffViewMode {
    match mode {
        DiffViewMode::Auto => {
            if available_width >= DIFF_SIDE_BY_SIDE_MIN_WIDTH {
                DiffViewMode::SideBySide
            } else {
                DiffViewMode::Unified
            }
        }
        explicit => explicit,
    }
}

/// Computes the effective logical width available to `EuvDiffViewer` from viewport width and any explicit pixel `width` or `max_width` style override.
///
/// # Arguments
///
/// - `f32` - Current logical viewport width in pixels.
/// - `Option<Style>` - Optional explicit style override applied to the diff viewer root.
///
/// # Returns
///
/// - `f32` - Effective logical width in pixels used for responsive column layout decisions.
#[must_use]
pub(crate) fn resolve_diff_available_width(
    viewport_width: f32,
    style_override: Option<Style>,
) -> f32 {
    let mut cap: Option<f32> = None;
    if let Some(st) = style_override {
        let lay: LayoutStyle = st.get_layout();
        if let Length::Number(px) = lay.get_width()
            && px > 0.0
        {
            cap = Some(cap.map_or(px, |prev: f32| prev.min(px)));
        }
        if let Length::Number(px) = lay.get_max_width()
            && px > 0.0
        {
            cap = Some(cap.map_or(px, |prev: f32| prev.min(px)));
        }
    }
    match cap {
        Some(limit) if viewport_width > 0.0 => viewport_width.min(limit),
        Some(limit) => limit,
        None => viewport_width,
    }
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
    let mut tok_state: CodeTokenizerState = CodeTokenizerState::default();
    intersect_diff_syntax_and_words_stateful(line_text, word_spans, lang, &mut tok_state)
}
