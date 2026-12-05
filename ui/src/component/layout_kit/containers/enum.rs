/// Split axis orientation for `EuvSplitPane`.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub enum EuvSplitOrientation {
    /// Side-by-side left/right panes separated by a vertical draggable gutter.
    #[default]
    Horizontal,
    /// Stacked top/bottom panes separated by a horizontal draggable gutter.
    Vertical,
}
