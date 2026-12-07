use super::*;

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
        let cleaned: String = raw
            .chars()
            .filter(|ch: &char| ch.is_ascii_digit() || *ch == '.' || *ch == '-')
            .collect();
        cleaned.parse::<f64>().ok().filter(|v: &f64| v.is_finite())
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
    if let (Some(num_a), Some(num_b)) = (lhs.0, rhs.0)
        && let Some(ord) = num_a.partial_cmp(&num_b)
    {
        return ord;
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
