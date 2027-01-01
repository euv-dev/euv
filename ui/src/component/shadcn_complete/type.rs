use super::*;

/// Callback invoked when the user clicks a toast entry inside `EuvSonner` `(index, title, description)`.
pub type EuvSonnerSelectCallback = Rc<dyn Fn(usize, &str, &str)>;

/// Cached `(ascending_order, descending_order)` row index permutations for one `EuvDataTable` column.
pub(crate) type DataTableColSortOrders = (Vec<usize>, Vec<usize>);

/// Lazily populated per-column sort-order cache shared across `EuvDataTable` reactive renders.
pub(crate) type DataTableSortCache = Rc<RefCell<Vec<Option<DataTableColSortOrders>>>>;
