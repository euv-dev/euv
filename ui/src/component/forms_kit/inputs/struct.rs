use super::*;

/// Live-filtered suggestion input with highlighted matching substrings, keyboard Up/Down/Enter/Escape navigation, and empty-match fallback.
#[component]
#[derive(Clone, CustomDebug, Data, New, Props)]
pub struct EuvAutocomplete {
    /// Bound reactive input text signal.
    #[get(type(copy))]
    pub(crate) value: Signal<String>,
    /// Ordered candidate suggestion strings.
    pub(crate) suggestions: Vec<String>,
    /// Input placeholder text.
    #[new(skip)]
    pub(crate) placeholder: String,
    /// Fallback text displayed when a non-empty query produces zero matches.
    #[new(skip)]
    pub(crate) empty_text: String,
    /// Maximum number of suggestions displayed simultaneously (`0` defaults to `8`).
    #[new(skip)]
    #[get(type(copy))]
    #[prop(default = AUTOCOMPLETE_DEFAULT_MAX_RESULTS)]
    pub(crate) max_results: usize,
    /// Displays top suggestions even when the input value is empty when `true`.
    #[new(skip)]
    #[get(type(copy))]
    pub(crate) open_on_empty: bool,
    /// Disables editing and suggestion selection when `true`.
    #[new(skip)]
    #[get(type(copy))]
    pub(crate) disabled: bool,
    /// Optional callback invoked with the chosen suggestion text.
    #[new(skip)]
    #[debug(skip)]
    #[get(skip)]
    #[prop(custom)]
    pub(crate) on_select: Option<EuvInputStrCallback>,
    /// Active UI theme tokens.
    #[get(type(copy))]
    pub(crate) tokens: ThemeTokens,
    /// Optional style overrides merged onto the root container (`style! { ... }`).
    #[new(skip)]
    #[get(type(copy))]
    pub(crate) style: Option<Style>,
    /// Optional trailing inline action node placed inside the autocomplete input row without overlapping text.
    #[new(skip)]
    #[get(type(copy))]
    #[prop(custom)]
    pub(crate) trailing: Option<NodeId>,
    /// Optional list of trailing inline action nodes placed inside the autocomplete input row with concentric spacing.
    #[new(skip)]
    #[prop(custom)]
    pub(crate) trailing_actions: Vec<NodeId>,
    /// Optional per-sub-part style overrides merged onto internal child nodes (`EuvPartStyles`).
    #[new(skip)]
    pub(crate) parts: EuvPartStyles,
}

/// Standardized search bar with leading search icon, reactive clear button, optional loading spinner, optional shortcut keycap (`⌘K`), and Enter/Escape key handlers.
#[component]
#[derive(Clone, CustomDebug, Data, New, Props)]
pub struct EuvSearchBar {
    /// Bound reactive search query string signal.
    #[get(type(copy))]
    pub(crate) value: Signal<String>,
    /// Input placeholder text.
    #[new(skip)]
    pub(crate) placeholder: String,
    /// Static loading indicator flag.
    #[new(skip)]
    #[get(type(copy))]
    pub(crate) loading: bool,
    /// Optional reactive loading flag signal (takes precedence over static `loading` when set).
    #[new(skip)]
    #[get(skip)]
    pub(crate) loading_signal: Option<Signal<bool>>,
    /// Optional keyboard shortcut keycap hint (e.g. `"⌘K"`).
    #[new(skip)]
    pub(crate) shortcut: String,
    /// Disables input editing and actions when `true`.
    #[new(skip)]
    #[get(type(copy))]
    pub(crate) disabled: bool,
    /// Optional callback invoked with the current query string when pressing Enter.
    #[new(skip)]
    #[debug(skip)]
    #[get(skip)]
    #[prop(custom)]
    pub(crate) on_submit: Option<EuvInputStrCallback>,
    /// Optional callback invoked when clearing via the clear button or Escape key.
    #[new(skip)]
    #[debug(skip)]
    #[get(skip)]
    #[prop(custom)]
    pub(crate) on_clear: Option<EventHandler>,
    /// Active UI theme tokens.
    #[get(type(copy))]
    pub(crate) tokens: ThemeTokens,
    /// Optional style overrides merged onto the search capsule (`style! { ... }`).
    #[new(skip)]
    #[get(type(copy))]
    pub(crate) style: Option<Style>,
    /// Optional trailing inline action node placed inside the search bar row without overlapping text.
    #[new(skip)]
    #[get(type(copy))]
    #[prop(custom)]
    pub(crate) trailing: Option<NodeId>,
    /// Optional list of trailing inline action nodes placed inside the search bar row with concentric spacing.
    #[new(skip)]
    #[prop(custom)]
    pub(crate) trailing_actions: Vec<NodeId>,
    /// Optional per-sub-part style overrides merged onto internal child nodes (`EuvPartStyles`).
    #[new(skip)]
    pub(crate) parts: EuvPartStyles,
}

/// Candidate mention entry suggested by `EuvMentionInput` when typing `@trigger` tokens.
#[derive(Clone, Data, Debug, Eq, New, PartialEq)]
pub struct EuvMentionCandidate {
    /// Handle inserted after the trigger symbol (e.g. `"alice"` -> `"@alice "`).
    pub(crate) handle: String,
    /// Human-readable display name.
    pub(crate) label: String,
    /// Optional role or team subtitle shown beside the handle.
    #[new(skip)]
    pub(crate) role: String,
    /// Optional explicit 1-2 character avatar initials.
    #[new(skip)]
    pub(crate) avatar: String,
}

/// Text input or composer detecting `@trigger` tokens, popping up a filterable candidate list, and inserting `@handle ` seamlessly at the trigger position.
#[component]
#[derive(Clone, CustomDebug, Data, New, Props)]
pub struct EuvMentionInput {
    /// Bound reactive text value signal.
    #[get(type(copy))]
    pub(crate) value: Signal<String>,
    /// Filterable candidate mention directory.
    pub(crate) candidates: Vec<EuvMentionCandidate>,
    /// Trigger character activating mention suggestions (`'@'` by default).
    #[new(skip)]
    #[get(type(copy))]
    #[prop(default = MENTION_DEFAULT_TRIGGER)]
    pub(crate) trigger: char,
    /// Input placeholder text.
    #[new(skip)]
    pub(crate) placeholder: String,
    /// Renders as a taller multi-line composer when `true`.
    #[new(skip)]
    #[get(type(copy))]
    pub(crate) multiline: bool,
    /// Disables editing and candidate insertion when `true`.
    #[new(skip)]
    #[get(type(copy))]
    pub(crate) disabled: bool,
    /// Optional callback invoked with the inserted candidate `handle`.
    #[new(skip)]
    #[debug(skip)]
    #[get(skip)]
    #[prop(custom)]
    pub(crate) on_mention: Option<EuvInputStrCallback>,
    /// Active UI theme tokens.
    #[get(type(copy))]
    pub(crate) tokens: ThemeTokens,
    /// Optional style overrides merged onto the root container (`style! { ... }`).
    #[new(skip)]
    #[get(type(copy))]
    pub(crate) style: Option<Style>,
    /// Optional trailing inline action node placed inside the mention input row without overlapping text.
    #[new(skip)]
    #[get(type(copy))]
    #[prop(custom)]
    pub(crate) trailing: Option<NodeId>,
    /// Optional list of trailing inline action nodes placed inside the mention input row with concentric spacing.
    #[new(skip)]
    #[prop(custom)]
    pub(crate) trailing_actions: Vec<NodeId>,
    /// Optional per-sub-part style overrides merged onto internal child nodes (`EuvPartStyles`).
    #[new(skip)]
    pub(crate) parts: EuvPartStyles,
}
