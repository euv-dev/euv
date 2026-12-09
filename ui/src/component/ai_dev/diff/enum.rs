/// Presentation layout mode for `EuvDiffViewer`.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
pub enum DiffViewMode {
    /// Responsive mode: displays two-column `SideBySide` when available width is sufficient and collapses to single-column `Unified` when narrower.
    #[default]
    Auto,
    /// Single-column interleaved diff with dual old/new line number gutters.
    Unified,
    /// Two-column split view placing original lines on the left and modified lines on the right.
    SideBySide,
}

/// Change classification of one line inside a computed diff.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
pub enum DiffLineKind {
    /// Line unchanged between original and modified texts.
    #[default]
    Context,
    /// Line inserted in the modified text (`+`).
    Added,
    /// Line deleted from the original text (`-`).
    Removed,
}
