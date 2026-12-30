/// Default logical width of a `EuvDataGrid` column when not explicitly configured.
pub(crate) const DATAGRID_DEFAULT_COL_WIDTH: f32 = 140.0;

/// Minimum allowed logical width of a `EuvDataGrid` column.
pub(crate) const DATAGRID_MIN_COL_WIDTH: f32 = 72.0;

/// Fixed logical width of the row selection checkbox column.
pub(crate) const DATAGRID_CHECK_COL_WIDTH: f32 = 44.0;

/// Default number of rows displayed per page in `EuvDataGrid`.
pub(crate) const DATAGRID_DEFAULT_PAGE_SIZE: usize = 10;

/// Default maximum logical height in pixels bounding the `EuvDataGrid` vertical scroll viewport.
pub(crate) const DATAGRID_DEFAULT_MAX_HEIGHT: f32 = 420.0;

/// Default search input placeholder inside `EuvDataGrid`.
pub(crate) const DATAGRID_SEARCH_PLACEHOLDER: &str = "Filter rows...";

/// Column visibility toolbar label.
pub(crate) const DATAGRID_COLUMNS_LABEL: &str = "Columns";

/// Clear selection action button label.
pub(crate) const DATAGRID_CLEAR_SELECTION: &str = "Clear";

/// Previous page navigation button label.
pub(crate) const DATAGRID_PREV_PAGE: &str = "Prev";

/// Next page navigation button label.
pub(crate) const DATAGRID_NEXT_PAGE: &str = "Next";

/// Empty filter state heading inside `EuvDataGrid`.
pub(crate) const DATAGRID_EMPTY_TITLE: &str = "No matching rows";

/// Empty filter state subtitle inside `EuvDataGrid`.
pub(crate) const DATAGRID_EMPTY_DESC: &str =
    "Adjust the search filter or visible columns to display records.";

/// Accessibility label for the `EuvDataGrid` region.
pub(crate) const DATAGRID_A11Y_LABEL: &str = "Interactive data grid";

/// Accessibility label for the select-all header checkbox.
pub(crate) const DATAGRID_SELECT_ALL_A11Y: &str = "Select all visible rows";

/// Accessibility label for a row selection checkbox.
pub(crate) const DATAGRID_SELECT_ROW_A11Y: &str = "Select row";

/// Accessibility label prefix for sortable column headers.
pub(crate) const DATAGRID_SORT_COL_A11Y_PREFIX: &str = "Sort column";

/// Ascending sort indicator glyph.
pub(crate) const DATAGRID_SORT_ASC_MARK: &str = "^";

/// Descending sort indicator glyph.
pub(crate) const DATAGRID_SORT_DESC_MARK: &str = "v";

/// Multi-sort mode toggle button label when active.
pub(crate) const DATAGRID_MULTI_SORT_ON: &str = "Multi-Sort: On";

/// Multi-sort mode toggle button label when inactive.
pub(crate) const DATAGRID_MULTI_SORT_OFF: &str = "Multi-Sort: Off";
