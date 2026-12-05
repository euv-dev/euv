use super::*;

/// Finds the first case-insensitive byte span `(start, end)` of `needle` inside `haystack`, guaranteed on UTF-8 char boundaries.
///
/// # Arguments
///
/// - `&str` - Source text to inspect.
/// - `&str` - Non-empty search query.
///
/// # Returns
///
/// - `Option<(usize, usize)>` - Byte range in `haystack` matching `needle`, or `None`.
pub(crate) fn find_case_insensitive_span(haystack: &str, needle: &str) -> Option<(usize, usize)> {
    let trimmed: &str = needle.trim();
    if trimmed.is_empty() {
        return None;
    }
    if haystack.is_ascii() && trimmed.is_ascii() {
        let h_bytes: &[u8] = haystack.as_bytes();
        let n_bytes: &[u8] = trimmed.as_bytes();
        if n_bytes.len() > h_bytes.len() {
            return None;
        }
        let max_start: usize = h_bytes.len() - n_bytes.len();
        for start in 0..=max_start {
            let mut matched: bool = true;
            for offset in 0..n_bytes.len() {
                if !h_bytes[start + offset].eq_ignore_ascii_case(&n_bytes[offset]) {
                    matched = false;
                    break;
                }
            }
            if matched {
                return Some((start, start + n_bytes.len()));
            }
        }
        return None;
    }
    let lowered_needle: String = trimmed.to_lowercase();
    let char_indices: Vec<(usize, char)> = haystack.char_indices().collect::<Vec<(usize, char)>>();
    for start_pos in 0..char_indices.len() {
        let byte_start: usize = char_indices[start_pos].0;
        let mut acc: String = String::new();
        for (idx_pos, &(b_idx, ch)) in char_indices.iter().enumerate().skip(start_pos) {
            for lower_ch in ch.to_lowercase() {
                acc.push(lower_ch);
            }
            if acc == lowered_needle {
                let byte_end: usize = char_indices
                    .get(idx_pos + 1)
                    .map(|(next_b, _): &(usize, char)| *next_b)
                    .unwrap_or(haystack.len());
                let _: usize = b_idx;
                return Some((byte_start, byte_end));
            }
            if acc.len() >= lowered_needle.len() {
                break;
            }
        }
    }
    None
}

/// Returns `true` when `haystack` contains `query` case-insensitively (empty query always matches).
///
/// # Arguments
///
/// - `&str` - Candidate string.
/// - `&str` - Filter query.
///
/// # Returns
///
/// - `bool` - Whether `haystack` matches `query`.
pub(crate) fn input_matches_query(haystack: &str, query: &str) -> bool {
    let trimmed: &str = query.trim();
    if trimmed.is_empty() {
        return true;
    }
    find_case_insensitive_span(haystack, trimmed).is_some()
}

/// Computes up to two uppercase display initials from explicit `avatar`, `label`, or `handle`.
///
/// # Arguments
///
/// - `&str` - Explicit avatar string.
/// - `&str` - Primary display label.
/// - `&str` - Fallback handle string.
///
/// # Returns
///
/// - `String` - 1-2 character uppercase monogram.
pub(crate) fn compute_mention_initials(avatar: &str, label: &str, handle: &str) -> String {
    let trimmed_avatar: &str = avatar.trim();
    if !trimmed_avatar.is_empty() {
        return trimmed_avatar.chars().take(2).collect::<String>();
    }
    let source: &str = if !label.trim().is_empty() {
        label.trim()
    } else {
        handle.trim()
    };
    let mut out: String = String::new();
    for word in source.split_whitespace().take(2) {
        if let Some(first_ch) = word.chars().next() {
            for up in first_ch.to_uppercase() {
                out.push(up);
            }
        }
    }
    if out.chars().count() < 2 {
        out.clear();
        for ch in source.chars().take(2) {
            for up in ch.to_uppercase() {
                out.push(up);
            }
        }
    }
    if out.is_empty() {
        MENTION_FALLBACK_INITIALS.to_string()
    } else {
        out
    }
}
