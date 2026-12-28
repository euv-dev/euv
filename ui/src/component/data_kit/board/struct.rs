use super::*;

/// Single task or work-item card rendered inside a `EuvKanbanColumn`.
#[derive(Clone, Data, Debug, Eq, New, PartialEq)]
pub struct EuvKanbanCard {
    /// Unique stable card identifier.
    pub(crate) id: String,
    /// Card headline title.
    pub(crate) title: String,
    /// Optional supporting card summary text.
    #[new(skip)]
    pub(crate) description: String,
    /// Priority classification rendered as a semantic badge.
    #[new(skip)]
    #[get(type(copy))]
    pub(crate) priority: EuvKanbanPriority,
    /// Optional assignee name or initials rendered as an avatar badge.
    #[new(skip)]
    pub(crate) assignee: String,
    /// Optional metadata tag chips displayed on the card.
    #[new(skip)]
    pub(crate) tags: Vec<String>,
}

/// Single workflow stage column displayed inside `EuvKanbanBoard`.
#[derive(Clone, Data, Debug, Eq, New, PartialEq)]
pub struct EuvKanbanColumn {
    /// Unique stable column identifier.
    pub(crate) id: String,
    /// Visible column header title.
    pub(crate) title: String,
    /// Optional work-in-progress card count limit highlighting overflow.
    #[new(skip)]
    #[get(skip)]
    pub(crate) wip_limit: Option<usize>,
    /// Ordered cards belonging to this workflow column.
    #[new(skip)]
    pub(crate) cards: Vec<EuvKanbanCard>,
}

/// Multi-column interactive Kanban board with WIP limit indicators, priority & assignee badges, left/right card move actions, selection callbacks, and narrow-screen horizontal scrolling.
#[component]
#[derive(Clone, CustomDebug, Data, New, Props)]
pub struct EuvKanbanBoard {
    /// Reactive list of workflow columns and their cards.
    #[get(type(copy))]
    pub(crate) columns: Signal<Vec<EuvKanbanColumn>>,
    /// Optional controlled currently selected card identifier signal.
    #[new(skip)]
    #[get(skip)]
    #[prop(custom)]
    pub(crate) selected_card: Option<Signal<Option<String>>>,
    /// Optional callback invoked when a card moves across columns `(card_id, from_col, to_col)`.
    #[new(skip)]
    #[debug(skip)]
    #[get(skip)]
    #[prop(custom)]
    pub(crate) on_move: Option<EuvKanbanMoveCallback>,
    /// Optional callback invoked when a card is clicked/selected `(card_id)`.
    #[new(skip)]
    #[debug(skip)]
    #[get(skip)]
    #[prop(custom)]
    pub(crate) on_select: Option<EuvKanbanSelectCallback>,
    /// Active theme token bundle.
    #[get(type(copy))]
    pub(crate) tokens: ThemeTokens,
    /// Optional style overrides merged onto the board scroll container (`style! { ... }`).
    #[new(skip)]
    #[get(type(copy))]
    pub(crate) style: Option<Style>,
    /// Optional per-sub-part style overrides merged onto internal child nodes (`EuvPartStyles`).
    #[new(skip)]
    pub(crate) parts: EuvPartStyles,
}
