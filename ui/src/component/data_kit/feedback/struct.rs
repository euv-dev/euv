use super::*;

/// Single structured key-value entry displayed inside `EuvDescriptions`.
#[derive(Clone, Data, Debug, Eq, New, PartialEq)]
pub struct EuvDescriptionItem {
    /// Field key label.
    pub(crate) label: String,
    /// Field formatted value text.
    pub(crate) value: String,
    /// Displays an interactive vector copy button when `true`.
    #[new(skip)]
    #[get(type(copy))]
    pub(crate) copyable: bool,
}

/// Structured responsive key-value detail grid supporting bordered or clean variants, 1-3 columns, and copyable cells.
#[component]
#[derive(Clone, CustomDebug, Data, New, Props)]
pub struct EuvDescriptions {
    /// Optional section heading above the description grid.
    #[new(skip)]
    pub(crate) title: String,
    /// Ordered key-value entries.
    pub(crate) items: Vec<EuvDescriptionItem>,
    /// Column count on medium/expanded viewports (`1..=3`, collapsing to `1` on compact; defaults to `2`).
    #[new(skip)]
    #[get(skip)]
    #[prop(custom)]
    pub(crate) columns: Option<u16>,
    /// Renders bordered structured cells when `true` or clean minimalist rows when `false` (`true` by default).
    #[new(skip)]
    #[get(skip)]
    #[prop(custom)]
    pub(crate) bordered: Option<bool>,
    /// Optional callback invoked with the copied cell value when a copyable item is clicked.
    #[new(skip)]
    #[debug(skip)]
    #[get(skip)]
    #[prop(custom)]
    pub(crate) on_copy: Option<EuvFeedbackStrCallback>,
    /// Active theme token bundle.
    #[get(type(copy))]
    pub(crate) tokens: ThemeTokens,
    /// Optional style overrides merged onto the descriptions container (`style! { ... }`).
    #[new(skip)]
    #[get(type(copy))]
    pub(crate) style: Option<Style>,
    /// Optional per-sub-part style overrides merged onto internal child nodes (`EuvPartStyles`).
    #[new(skip)]
    pub(crate) parts: EuvPartStyles,
}

/// Full-state outcome feedback panel with crisp vector status emblem, title, subtitle, and optional primary/secondary actions.
#[component]
#[derive(Clone, Data, Debug, New, Props)]
pub struct EuvResult {
    /// Semantic outcome status (`Success`, `Info`, `Warning`, `Error`).
    #[get(type(copy))]
    pub(crate) status: EuvResultStatus,
    /// Primary outcome headline text.
    pub(crate) title: String,
    /// Optional muted explanation subtitle text.
    #[new(skip)]
    pub(crate) subtitle: String,
    /// Optional primary call-to-action node handle.
    #[new(skip)]
    #[get(skip)]
    #[prop(custom)]
    pub(crate) primary_action: Option<NodeId>,
    /// Optional secondary action node handle.
    #[new(skip)]
    #[get(skip)]
    #[prop(custom)]
    pub(crate) secondary_action: Option<NodeId>,
    /// Active theme token bundle.
    #[get(type(copy))]
    pub(crate) tokens: ThemeTokens,
    /// Optional style overrides merged onto the result card (`style! { ... }`).
    #[new(skip)]
    #[get(type(copy))]
    pub(crate) style: Option<Style>,
    /// Optional per-sub-part style overrides merged onto internal child nodes (`EuvPartStyles`).
    #[new(skip)]
    pub(crate) parts: EuvPartStyles,
}

/// Rich empty-state placeholder card with vector illustration icon, heading, description, and optional call-to-action node.
#[component]
#[derive(Clone, Data, Debug, New, Props)]
pub struct EuvEmptyState {
    /// Empty-state headline text.
    pub(crate) title: String,
    /// Optional supporting explanation text.
    #[new(skip)]
    pub(crate) description: String,
    /// Optional call-to-action button or control node handle.
    #[new(skip)]
    #[get(skip)]
    #[prop(custom)]
    pub(crate) action: Option<NodeId>,
    /// Optional built-in vector icon displayed inside the emblem (`None` draws the default layered-tray illustration).
    #[new(skip)]
    #[get(type(copy))]
    #[prop(default = None)]
    pub(crate) icon: Option<EuvIconName>,
    /// Active theme token bundle.
    #[get(type(copy))]
    pub(crate) tokens: ThemeTokens,
    /// Optional style overrides merged onto the empty-state card (`style! { ... }`).
    #[new(skip)]
    #[get(type(copy))]
    pub(crate) style: Option<Style>,
    /// Optional per-sub-part style overrides merged onto internal child nodes (`EuvPartStyles`).
    #[new(skip)]
    pub(crate) parts: EuvPartStyles,
}

/// Single step descriptor inside an interactive `EuvTour` guided onboarding sequence.
#[derive(Clone, Data, Debug, Eq, New, PartialEq)]
pub struct EuvTourStep {
    /// Step title heading.
    pub(crate) title: String,
    /// Detailed onboarding instruction copy.
    pub(crate) description: String,
    /// Optional spotlight target caption badge identifying the highlighted feature area.
    #[new(skip)]
    pub(crate) target_label: String,
}

/// Interactive multi-step guided onboarding spotlight overlay with Prev/Next/Finish/Skip navigation, step counter, Escape dismissal, and `EuvOverlayStack` integration.
#[component]
#[derive(Clone, CustomDebug, Data, New, Props)]
pub struct EuvTour {
    /// Controlled reactive visibility flag signal.
    #[get(type(copy))]
    pub(crate) open: Signal<bool>,
    /// Controlled reactive 0-based active step index signal.
    #[get(type(copy))]
    pub(crate) step: Signal<usize>,
    /// Ordered guided tour steps.
    pub(crate) steps: Vec<EuvTourStep>,
    /// Optional callback invoked when the user finishes the final step.
    #[new(skip)]
    #[debug(skip)]
    #[get(skip)]
    #[prop(custom)]
    pub(crate) on_finish: Option<EuvFeedbackVoidCallback>,
    /// Active theme token bundle.
    #[get(type(copy))]
    pub(crate) tokens: ThemeTokens,
    /// Optional style overrides merged onto the tour popover card (`style! { ... }`).
    #[new(skip)]
    #[get(type(copy))]
    pub(crate) style: Option<Style>,
    /// Optional per-sub-part style overrides merged onto internal child nodes (`EuvPartStyles`).
    #[new(skip)]
    pub(crate) parts: EuvPartStyles,
}

/// Single notification entry managed by `EuvNotificationCenter`.
#[derive(Clone, Data, Debug, Eq, New, PartialEq)]
pub struct EuvNotificationEntry {
    /// Unique stable notification identifier.
    pub(crate) id: String,
    /// Notification headline text.
    pub(crate) title: String,
    /// Supporting notification body message.
    pub(crate) message: String,
    /// Optional relative or formatted timestamp label.
    #[new(skip)]
    pub(crate) timestamp: String,
    /// Semantic notification tone badge.
    #[new(skip)]
    #[get(type(copy))]
    pub(crate) tone: EuvTone,
    /// Whether this entry has already been marked as read.
    #[new(skip)]
    #[get(type(copy))]
    pub(crate) read: bool,
    /// Optional target route or deep-link URI navigated when the entry is clicked.
    #[new(skip)]
    pub(crate) target_route: String,
}

/// Interactive notification center panel with live unread counter badge, All/Unread filter tabs, Mark All Read, per-item read/dismiss actions, and empty-state view.
#[component]
#[derive(Clone, CustomDebug, Data, New, Props)]
pub struct EuvNotificationCenter {
    /// Controlled reactive list of notification entries.
    #[get(type(copy))]
    pub(crate) entries: Signal<Vec<EuvNotificationEntry>>,
    /// Optional controlled filter flag (`true` = Unread only, `false` = All).
    #[new(skip)]
    #[get(skip)]
    #[prop(custom)]
    pub(crate) unread_only: Option<Signal<bool>>,
    /// Optional panel heading (`"Notifications"` when empty).
    #[new(skip)]
    pub(crate) title: String,
    /// Optional callback invoked when a notification entry body is clicked.
    #[new(skip)]
    #[debug(skip)]
    #[get(skip)]
    #[prop(custom)]
    pub(crate) on_select: Option<EuvNotificationSelectCallback>,
    /// Active theme token bundle.
    #[get(type(copy))]
    pub(crate) tokens: ThemeTokens,
    /// Optional style overrides merged onto the notification center card (`style! { ... }`).
    #[new(skip)]
    #[get(type(copy))]
    pub(crate) style: Option<Style>,
    /// Optional per-sub-part style overrides merged onto internal child nodes (`EuvPartStyles`).
    #[new(skip)]
    pub(crate) parts: EuvPartStyles,
}
