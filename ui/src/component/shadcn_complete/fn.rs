use super::*;

/// Returns `true` when pre-lowercased `haystack` contains the pre-lowercased `needle_lower` byte slice.
///
/// # Arguments
///
/// - `&[u8]` - Pre-lowercased haystack bytes (valid UTF-8 segments optionally separated by `0xFF`).
/// - `&[u8]` - Pre-lowercased UTF-8 needle bytes.
///
/// # Returns
///
/// - `bool` - `true` when `needle_lower` occurs contiguously inside `haystack`.
#[must_use]
pub(crate) fn contains_ascii_lowered_needle(haystack: &[u8], needle_lower: &[u8]) -> bool {
    let n_len: usize = needle_lower.len();
    if n_len == 0 {
        return true;
    }
    if n_len > haystack.len() {
        return false;
    }
    let first: u8 = needle_lower[0];
    let tail: &[u8] = &needle_lower[1..];
    let limit: usize = haystack.len() - n_len;
    let mut pos: usize = 0;
    while pos <= limit {
        if haystack[pos] == first && haystack[pos + 1..pos + n_len] == *tail {
            return true;
        }
        pos += 1;
    }
    false
}

/// Returns `true` when `haystack` contains `needle` using zero-allocation ASCII case-insensitive matching.
///
/// # Arguments
///
/// - `&str` - Source UTF-8 haystack text.
/// - `&str` - UTF-8 search query substring.
///
/// # Returns
///
/// - `bool` - `true` when `needle` occurs inside `haystack` ignoring ASCII letter case.
#[must_use]
pub(crate) fn contains_ascii_ignore_case(haystack: &str, needle: &str) -> bool {
    let height_val: &[u8] = haystack.as_bytes();
    let item_count: &[u8] = needle.as_bytes();
    let n_len: usize = item_count.len();
    if n_len == 0 {
        return true;
    }
    if n_len > height_val.len() {
        return false;
    }
    let first: u8 = item_count[0].to_ascii_lowercase();
    let tail: &[u8] = &item_count[1..];
    let limit: usize = height_val.len() - n_len;
    let mut pos: usize = 0;
    while pos <= limit {
        if height_val[pos].to_ascii_lowercase() == first
            && height_val[pos + 1..pos + n_len].eq_ignore_ascii_case(tail)
        {
            return true;
        }
        pos += 1;
    }
    false
}

/// Computes dynamic per-column natural widths and total width for `EuvDataTable` so cells render without ellipsis truncation.
///
/// # Arguments
///
/// - `&[String]` - Table column header labels.
/// - `&[Vec<String>]` - Table row cell matrix.
///
/// # Returns
///
/// - `(Vec<f32>, f32)` - Per-column widths in logical pixels and their sum.
#[must_use]
pub(crate) fn compute_data_table_column_widths(
    headers: &[String],
    rows: &[Vec<String>],
) -> (Vec<f32>, f32) {
    compute_table_column_widths_bounded(headers, rows, (12.0, 13.0), (38.0, 96.0, 460.0))
}

/// Parses an optional numeric or currency/percentage string into a finite `f64` for `EuvDataTable` sorting.
///
/// # Arguments
///
/// - `&str` - Raw cell text.
///
/// # Returns
///
/// - `Option<f64>` - Parsed finite numeric value when the cell represents a number.
#[must_use]
fn parse_sortable_number(raw: &str) -> Option<f64> {
    let trimmed: &str = raw.trim();
    if trimmed.is_empty() {
        return None;
    }
    let stripped: &str = trimmed
        .strip_prefix('$')
        .unwrap_or(trimmed)
        .strip_suffix('%')
        .unwrap_or(trimmed.strip_prefix('$').unwrap_or(trimmed))
        .trim();
    if stripped.is_empty() {
        return None;
    }
    let parsed: Option<f64> = if stripped.contains(',') {
        let cleaned: String = stripped.replace(',', "");
        cleaned.parse::<f64>().ok()
    } else {
        stripped.parse::<f64>().ok()
    };
    parsed.filter(|item_val: &f64| item_val.is_finite())
}

/// Compares two pre-parsed `EuvDataTable` cell keys `(numeric_opt, raw_str, unicode_lower_opt)` in `O(1)` numeric / zero-allocation ASCII order.
///
/// # Arguments
///
/// - `&(Option<f64>, &str, Option<String>)` - Left precomputed sort key.
/// - `&(Option<f64>, &str, Option<String>)` - Right precomputed sort key.
///
/// # Returns
///
/// - `Ordering` - Deterministic ordering between the two cells.
#[must_use]
fn compare_precomputed_data_table_keys(
    lhs: &(Option<f64>, &str, Option<String>),
    rhs: &(Option<f64>, &str, Option<String>),
) -> Ordering {
    if let (Some(na), Some(nb)) = (lhs.0, rhs.0) {
        let num_ord: Ordering = na.total_cmp(&nb);
        if num_ord != Ordering::Equal {
            return num_ord;
        }
    }
    if lhs.2.is_none() && rhs.2.is_none() {
        for (ba, bb) in lhs.1.bytes().zip(rhs.1.bytes()) {
            let ord: Ordering = ba.to_ascii_lowercase().cmp(&bb.to_ascii_lowercase());
            if ord != Ordering::Equal {
                return ord;
            }
        }
        let len_ord: Ordering = lhs.1.len().cmp(&rhs.1.len());
        if len_ord != Ordering::Equal {
            return len_ord;
        }
        return lhs.1.cmp(rhs.1);
    }
    let la_owned: Option<String> = if lhs.2.is_none() {
        Some(lhs.1.to_lowercase())
    } else {
        None
    };
    let lb_owned: Option<String> = if rhs.2.is_none() {
        Some(rhs.1.to_lowercase())
    } else {
        None
    };
    let la: &str = lhs.2.as_deref().or(la_owned.as_deref()).unwrap_or(lhs.1);
    let lb: &str = rhs.2.as_deref().or(lb_owned.as_deref()).unwrap_or(rhs.1);
    let ord: Ordering = la.cmp(lb);
    if ord != Ordering::Equal {
        return ord;
    }
    lhs.1.cmp(rhs.1)
}

/// Computes ascending and descending row index permutations for column `col_idx` using an `O(N)` Schwartzian key precomputation pass.
///
/// # Arguments
///
/// - `&[Vec<String>]` - Table row matrix.
/// - `usize` - Target column index.
///
/// # Returns
///
/// - `(Vec<usize>, Vec<usize>)` - Stable `(ascending_indices, descending_indices)` permutations.
#[must_use]
pub(crate) fn compute_data_table_col_orders(
    rows: &[Vec<String>],
    col_idx: usize,
) -> (Vec<usize>, Vec<usize>) {
    let row_count: usize = rows.len();
    let keys: Vec<(Option<f64>, &str, Option<String>)> = rows
        .iter()
        .map(|row: &Vec<String>| {
            let raw: &str = row.get(col_idx).map(String::as_str).unwrap_or("");
            let num: Option<f64> = parse_sortable_number(raw);
            let lower: Option<String> = if raw.is_ascii() {
                None
            } else {
                Some(raw.to_lowercase())
            };
            (num, raw, lower)
        })
        .collect();
    let mut asc_idx: Vec<usize> = (0..row_count).collect();
    asc_idx.sort_by(|&a_i: &usize, &b_i: &usize| {
        compare_precomputed_data_table_keys(&keys[a_i], &keys[b_i]).then_with(|| a_i.cmp(&b_i))
    });
    let mut desc_idx: Vec<usize> = (0..row_count).collect();
    desc_idx.sort_by(|&a_i: &usize, &b_i: &usize| {
        compare_precomputed_data_table_keys(&keys[b_i], &keys[a_i]).then_with(|| a_i.cmp(&b_i))
    });
    (asc_idx, desc_idx)
}

/// Computes ascending and descending row index permutations for column `col_idx` directly from a flat raw cell string arena.
///
/// # Arguments
///
/// - `&str` - Contiguous raw cell text arena storing row-major cell values.
/// - `&[usize]` - Byte offset table of length `row_count * col_count + 1`.
/// - `usize` - Total row count.
/// - `usize` - Total column count.
/// - `usize` - Target column index.
///
/// # Returns
///
/// - `(Vec<usize>, Vec<usize>)` - Stable `(ascending_indices, descending_indices)` permutations.
#[must_use]
pub(crate) fn compute_data_table_col_orders_from_arena(
    arena: &str,
    cell_offsets: &[usize],
    row_count: usize,
    col_count: usize,
    col_idx: usize,
) -> (Vec<usize>, Vec<usize>) {
    let keys: Vec<(Option<f64>, &str, Option<String>)> = (0..row_count)
        .map(|row_i: usize| {
            let raw: &str = if col_idx < col_count {
                let flat_i: usize = row_i * col_count + col_idx;
                let start: usize = cell_offsets.get(flat_i).copied().unwrap_or(0);
                let end: usize = cell_offsets.get(flat_i + 1).copied().unwrap_or(start);
                arena.get(start..end).unwrap_or("")
            } else {
                ""
            };
            let num: Option<f64> = parse_sortable_number(raw);
            let lower: Option<String> = if raw.is_ascii() {
                None
            } else {
                Some(raw.to_lowercase())
            };
            (num, raw, lower)
        })
        .collect();
    let mut asc_idx: Vec<usize> = (0..row_count).collect();
    asc_idx.sort_by(|&a_i: &usize, &b_i: &usize| {
        compare_precomputed_data_table_keys(&keys[a_i], &keys[b_i]).then_with(|| a_i.cmp(&b_i))
    });
    let mut desc_idx: Vec<usize> = (0..row_count).collect();
    desc_idx.sort_by(|&a_i: &usize, &b_i: &usize| {
        compare_precomputed_data_table_keys(&keys[b_i], &keys[a_i]).then_with(|| a_i.cmp(&b_i))
    });
    (asc_idx, desc_idx)
}

/// Maps `EuvTone` to the matching contrast-guaranteed `SurfaceRole`.
///
/// # Arguments
///
/// - `EuvTone` - Semantic component tone.
///
/// # Returns
///
/// - `SurfaceRole` - Corresponding surface role for `ThemePalette::surface`.
#[must_use]
pub(crate) fn tone_to_surface_role(tone: EuvTone) -> SurfaceRole {
    match tone {
        EuvTone::Neutral => SurfaceRole::Secondary,
        EuvTone::Primary => SurfaceRole::Primary,
        EuvTone::Success => SurfaceRole::Success,
        EuvTone::Warning => SurfaceRole::Warning,
        EuvTone::Destructive => SurfaceRole::Destructive,
        EuvTone::Custom(colors) => SurfaceRole::Custom(colors),
    }
}
