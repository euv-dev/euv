use super::*;

/// Returns `true` when `haystack` contains the already-lowercased `needle_lower` case-insensitively, avoiding per-cell heap allocation for ASCII queries.
///
/// # Arguments
///
/// - `&str` - Source cell text slice.
/// - `&str` - Already-lowercased non-empty search query needle.
/// - `bool` - `true` when `needle_lower` is pure ASCII so zero-allocation byte-window matching applies.
///
/// # Returns
///
/// - `bool` - `true` when `haystack` matches `needle_lower`.
#[must_use]
pub(crate) fn contains_case_insensitive_needle(
    haystack: &str,
    needle_lower: &str,
    needle_ascii: bool,
) -> bool {
    if needle_lower.is_empty() {
        return true;
    }
    if needle_ascii {
        let needle_bytes: &[u8] = needle_lower.as_bytes();
        let hay_bytes: &[u8] = haystack.as_bytes();
        if hay_bytes.len() < needle_bytes.len() {
            return false;
        }
        return hay_bytes
            .windows(needle_bytes.len())
            .any(|window: &[u8]| window.eq_ignore_ascii_case(needle_bytes));
    }
    haystack.to_lowercase().contains(needle_lower)
}

/// Extracts a precomputed `(numeric_opt, lower_text)` Schwartzian sort key for one `EuvDataGrid` cell in `O(len)` time.
///
/// # Arguments
///
/// - `&str` - Raw cell text.
/// - `bool` - Whether numeric `f64` extraction is enabled for this column.
///
/// # Returns
///
/// - `GridCellSortKey` - Pre-parsed finite numeric value (when requested and valid) paired with lowercased lexical key.
#[must_use]
pub(crate) fn precompute_grid_cell_key(raw: &str, numeric: bool) -> GridCellSortKey {
    let num_opt: Option<f64> = if numeric {
        let trimmed: &str = raw.trim();
        if let Ok(direct) = trimmed.parse::<f64>()
            && direct.is_finite()
        {
            Some(direct)
        } else {
            let cleaned: String = raw
                .chars()
                .filter(|ch: &char| ch.is_ascii_digit() || *ch == '.' || *ch == '-')
                .collect();
            cleaned.parse::<f64>().ok().filter(|v: &f64| v.is_finite())
        }
    } else {
        None
    };
    (num_opt, raw.to_lowercase())
}

/// Compares two precomputed `EuvDataGrid` sort keys in zero-allocation `O(1)` numeric / lexical order.
///
/// # Arguments
///
/// - `&GridCellSortKey` - Left precomputed cell key.
/// - `&GridCellSortKey` - Right precomputed cell key.
///
/// # Returns
///
/// - `Ordering` - Deterministic total ordering result.
#[must_use]
pub(crate) fn compare_grid_cell_keys(lhs: &GridCellSortKey, rhs: &GridCellSortKey) -> Ordering {
    if let (Some(num_a), Some(num_b)) = (lhs.0, rhs.0) {
        return num_a.total_cmp(&num_b);
    }
    lhs.1.cmp(&rhs.1)
}

/// Returns whether a column at `col` is currently visible given the active `hidden_keys` list.
///
/// # Arguments
///
/// - `&EuvDataGridColumn` - Column schema descriptor.
/// - `&[String]` - Active list of hidden column keys.
///
/// # Returns
///
/// - `bool` - `true` when the column should be rendered.
pub(crate) fn is_column_visible(col: &EuvDataGridColumn, hidden_keys: &[String]) -> bool {
    !hidden_keys
        .iter()
        .any(|hidden: &String| hidden == col.get_key())
}

/// Computes the effective clamped logical pixel width of a `EuvDataGridColumn`.
///
/// # Arguments
///
/// - `&EuvDataGridColumn` - Column schema descriptor.
///
/// # Returns
///
/// - `f32` - Effective column width (`>= DATAGRID_MIN_COL_WIDTH`).
pub(crate) fn effective_column_width(col: &EuvDataGridColumn) -> f32 {
    let raw: f32 = col.get_width();
    if raw.is_finite() && raw > 0.0 {
        raw.max(DATAGRID_MIN_COL_WIDTH)
    } else {
        DATAGRID_DEFAULT_COL_WIDTH
    }
}
