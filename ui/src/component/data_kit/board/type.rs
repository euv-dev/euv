use super::*;

/// Callback invoked when a Kanban card moves from one column index to another: `(card_id, from_col, to_col)`.
pub type EuvKanbanMoveCallback = Rc<dyn Fn(&str, usize, usize)>;

/// Callback invoked when the user clicks/selects a Kanban card by its identifier.
pub type EuvKanbanSelectCallback = Rc<dyn Fn(&str)>;
