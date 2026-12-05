/// Sort ordering direction for a single `EuvDataGrid` column criterion.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum EuvDataGridSortDir {
    /// Sort values from lowest to highest (`A -> Z`, `0 -> 9`).
    #[default]
    Ascending,
    /// Sort values from highest to lowest (`Z -> A`, `9 -> 0`).
    Descending,
}
