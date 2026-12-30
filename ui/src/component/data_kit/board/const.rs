/// Avatar badge diameter for card assignees in logical pixels.
pub(crate) const KANBAN_ASSIGNEE_AVATAR_SIZE: f32 = 24.0;

/// Minimum logical width in pixels for each Kanban lane on expanded horizontal layouts before horizontal scrolling activates.
pub(crate) const KANBAN_LANE_MIN_WIDTH: f32 = 280.0;

/// Maximum logical height in pixels for each Kanban lane's scrollable card list.
pub(crate) const KANBAN_LANE_MAX_HEIGHT: f32 = 420.0;

/// Maximum logical height in pixels bounding the outer Kanban board scroll viewport.
pub(crate) const KANBAN_BOARD_MAX_HEIGHT: f32 = 560.0;

/// Priority badge label for `EuvKanbanPriority::Low`.
pub(crate) const KANBAN_PRIO_LOW: &str = "Low";

/// Priority badge label for `EuvKanbanPriority::Medium`.
pub(crate) const KANBAN_PRIO_MEDIUM: &str = "Medium";

/// Priority badge label for `EuvKanbanPriority::High`.
pub(crate) const KANBAN_PRIO_HIGH: &str = "High";

/// Priority badge label for `EuvKanbanPriority::Urgent`.
pub(crate) const KANBAN_PRIO_URGENT: &str = "Urgent";

/// Priority badge label for `EuvKanbanPriority::Custom`.
pub(crate) const KANBAN_PRIO_CUSTOM: &str = "Custom";

/// Move-left button label on a Kanban card.
pub(crate) const KANBAN_MOVE_LEFT_LABEL: &str = "<- Prev";

/// Move-right button label on a Kanban card.
pub(crate) const KANBAN_MOVE_RIGHT_LABEL: &str = "Next ->";

/// Empty column placeholder caption.
pub(crate) const KANBAN_EMPTY_COLUMN: &str = "No cards in column";

/// Accessibility label for the Kanban board region.
pub(crate) const KANBAN_BOARD_A11Y_LABEL: &str = "Kanban board";
