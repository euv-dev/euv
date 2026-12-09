/// Identifies which mobile touch selection grab handle is being dragged.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum TouchSelectionHandleKind {
    /// Leading (start) selection boundary teardrop handle.
    Start,
    /// Trailing (end) selection boundary teardrop handle.
    End,
}

/// Identifies an interactive action button inside the floating mobile selection toolbar capsule.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub enum TouchSelectionToolbarAction {
    /// Copies the active selected UTF-8 text to the OS clipboard and dismisses touch selection.
    Copy,
    /// Expands the active selection to cover all selectable text in scope or the entire input value.
    SelectAll,
}
