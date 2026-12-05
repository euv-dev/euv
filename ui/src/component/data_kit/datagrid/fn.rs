use super::*;

/// Compares two data grid cell strings using numeric parsing when `numeric` is `true` or ASCII case-insensitive lexical ordering otherwise.
///
/// # Arguments
///
/// - `&str` - Left cell string.
/// - `&str` - Right cell string.
/// - `bool` - Whether to attempt numeric `f64` comparison first.
///
/// # Returns
///
/// - `Ordering` - Deterministic total ordering result.
pub(crate) fn compare_grid_cells(lhs: &str, rhs: &str, numeric: bool) -> Ordering {
    if numeric {
        let lhs_clean: String = lhs
            .chars()
            .filter(|ch: &char| ch.is_ascii_digit() || *ch == '.' || *ch == '-')
            .collect();
        let rhs_clean: String = rhs
            .chars()
            .filter(|ch: &char| ch.is_ascii_digit() || *ch == '.' || *ch == '-')
            .collect();
        if let (Ok(num_a), Ok(num_b)) = (lhs_clean.parse::<f64>(), rhs_clean.parse::<f64>())
            && let Some(ord) = num_a.partial_cmp(&num_b)
        {
            return ord;
        }
    }
    let lhs_low: String = lhs.to_lowercase();
    let rhs_low: String = rhs.to_lowercase();
    lhs_low.cmp(&rhs_low)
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
