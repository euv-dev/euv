use super::*;

/// Single sort criterion pairing a column key with an ascending or descending direction.
#[derive(Clone, Data, Debug, Eq, New, PartialEq)]
pub struct EuvDataGridSort {
    /// Target column key matching `EuvDataGridColumn::key`.
    pub(crate) column_key: String,
    /// Ordering direction for this column.
    #[get(type(copy))]
    pub(crate) direction: EuvDataGridSortDir,
}

/// Column schema definition for `EuvDataGrid` (visible, sortable, and 140px wide by default).
#[derive(Clone, Data, Debug, New, PartialEq)]
pub struct EuvDataGridColumn {
    /// Unique stable column identifier key.
    pub(crate) key: String,
    /// Visible column header label.
    pub(crate) title: String,
    /// Optional explicit logical width in pixels (`<= 0.0` defaults to `140.0`).
    #[new(skip)]
    #[get(type(copy))]
    pub(crate) width: f32,
    /// Disables header click sorting when `true` (`false` = sortable by default).
    #[new(skip)]
    #[get(type(copy))]
    pub(crate) unsortable: bool,
    /// Hides the column initially when `true` (`false` = visible by default).
    #[new(skip)]
    #[get(type(copy))]
    pub(crate) initially_hidden: bool,
    /// Parses numeric values for natural numeric sorting when `true`.
    #[new(skip)]
    #[get(type(copy))]
    pub(crate) numeric: bool,
}

/// Enterprise data grid with multi-column sorting, live search filtering, checkbox selection with select-all, column visibility toggles, zebra/hover rows, pagination, empty-filter state, and horizontal scrolling.
#[component]
#[derive(Clone, Data, Debug, New, Props)]
pub struct EuvDataGrid {
    /// Ordered column schema definitions.
    pub(crate) columns: Vec<EuvDataGridColumn>,
    /// Matrix of string row cells aligned by column index.
    pub(crate) rows: Vec<Vec<String>>,
    /// Number of rows displayed per page (`10` by default).
    #[new(skip)]
    #[get(skip)]
    #[prop(custom)]
    pub(crate) page_size: Option<usize>,
    /// Optional maximum logical scroll viewport height in pixels (`None` defaults to `420.0`).
    #[new(skip)]
    #[get(skip)]
    #[get_mut(skip)]
    #[set(pub(crate))]
    #[prop(custom)]
    pub(crate) max_height: Option<f32>,
    /// Enables row selection checkboxes and select-all header when `true` (`true` by default).
    #[new(skip)]
    #[get(skip)]
    #[prop(custom)]
    pub(crate) selectable: Option<bool>,
    /// Displays the live quick-filter search bar when `true` (`true` by default).
    #[new(skip)]
    #[get(skip)]
    #[prop(custom)]
    pub(crate) searchable: Option<bool>,
    /// Optional controlled live search filter text signal.
    #[new(skip)]
    #[get(skip)]
    #[prop(custom)]
    pub(crate) filter: Option<Signal<String>>,
    /// Optional controlled multi-column sort criteria stack signal.
    #[new(skip)]
    #[get(skip)]
    #[prop(custom)]
    pub(crate) sorts: Option<Signal<Vec<EuvDataGridSort>>>,
    /// Optional controlled selected original row indices signal.
    #[new(skip)]
    #[get(skip)]
    #[prop(custom)]
    pub(crate) selected_rows: Option<Signal<Vec<usize>>>,
    /// Optional controlled 1-based current page number signal.
    #[new(skip)]
    #[get(skip)]
    #[prop(custom)]
    pub(crate) page: Option<Signal<usize>>,
    /// Optional controlled hidden column keys signal for column visibility toggling.
    #[new(skip)]
    #[get(skip)]
    #[prop(custom)]
    pub(crate) hidden_columns: Option<Signal<Vec<String>>>,
    /// Active theme token bundle.
    #[get(type(copy))]
    pub(crate) tokens: ThemeTokens,
    /// Optional style overrides merged onto the outer data grid container (`style! { ... }`).
    #[new(skip)]
    #[get(type(copy))]
    pub(crate) style: Option<Style>,
    /// Optional per-sub-part style overrides merged onto internal child nodes (`EuvPartStyles`).
    #[new(skip)]
    pub(crate) parts: EuvPartStyles,
}
