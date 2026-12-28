use super::*;

/// Searchable multi-value selector displaying removable selected chips inside its trigger, `+N` overflow collapse, Select All / Clear All actions, and keyboard navigation.
#[component]
#[derive(Clone, Data, Debug, New, Props)]
pub struct EuvMultiSelect {
    /// Ordered selectable option labels.
    pub(crate) options: Vec<String>,
    /// Reactive list of selected option indices (kept sorted and deduplicated).
    #[get(type(copy))]
    pub(crate) selected: Signal<Vec<usize>>,
    /// Reactive dropdown popover open state.
    #[get(type(copy))]
    pub(crate) open: Signal<bool>,
    /// Optional controlled search query signal (creates internal state when omitted).
    #[new(skip)]
    #[get(skip)]
    pub(crate) query: Option<Signal<String>>,
    /// Placeholder shown when zero options are selected.
    #[new(skip)]
    pub(crate) placeholder: String,
    /// Maximum number of individual chips shown in the trigger before collapsing excess into `+N`.
    #[new(skip)]
    #[get(type(copy))]
    #[prop(default = MULTI_SELECT_DEFAULT_MAX_TAGS)]
    pub(crate) max_tags: usize,
    /// Disables trigger and selection edits when `true`.
    #[new(skip)]
    #[get(type(copy))]
    pub(crate) disabled: bool,
    /// Active UI theme tokens.
    #[get(type(copy))]
    pub(crate) tokens: ThemeTokens,
    /// Optional style overrides merged onto the root container (`style! { ... }`).
    #[new(skip)]
    #[get(type(copy))]
    pub(crate) style: Option<Style>,
    /// Optional per-sub-part style overrides merged onto internal child nodes (`EuvPartStyles`).
    #[new(skip)]
    pub(crate) parts: EuvPartStyles,
}

/// Rich option descriptor for `EuvRichSelect` supporting leading color swatch, vector icon, avatar initials, and muted subtitle.
#[derive(Clone, Data, Debug, Eq, New, PartialEq)]
pub struct EuvRichSelectOption {
    /// Canonical value string written into `EuvRichSelect::selected`.
    pub(crate) value: String,
    /// Primary display label.
    pub(crate) label: String,
    /// Optional secondary muted description rendered beneath the label.
    #[new(skip)]
    pub(crate) description: String,
    /// Optional leading color swatch rendered as a crisp bordered circle.
    #[new(skip)]
    #[get(skip)]
    pub(crate) swatch: Option<Color>,
    /// Optional leading built-in vector icon.
    #[new(skip)]
    #[get(skip)]
    pub(crate) icon: Option<EuvIconName>,
    /// Optional leading 1-2 character avatar monogram.
    #[new(skip)]
    pub(crate) avatar: String,
}

/// Rich option dropdown selector with color swatches, icons, avatars, subtitles, active checkmarks, keyboard ESC/Arrow navigation, and live 34-theme synchronization.
#[component]
#[derive(Clone, CustomDebug, Data, New, Props)]
pub struct EuvRichSelect {
    /// Ordered rich option descriptors.
    pub(crate) options: Vec<EuvRichSelectOption>,
    /// Reactive active option `value` string signal.
    #[get(type(copy))]
    pub(crate) selected: Signal<String>,
    /// Reactive dropdown popover open state.
    #[get(type(copy))]
    pub(crate) open: Signal<bool>,
    /// Placeholder shown when `selected` does not match any option.
    #[new(skip)]
    pub(crate) placeholder: String,
    /// Optional custom accessible trigger label (`RICH_SELECT_TRIGGER_A11Y` when empty).
    #[new(skip)]
    pub(crate) trigger_a11y_label: String,
    /// Optional maximum scroll height in logical pixels for long option menus (`<= 0.0` expands naturally).
    #[new(skip)]
    #[get(type(copy))]
    pub(crate) max_menu_height: f32,
    /// Disables trigger and selection changes when `true`.
    #[new(skip)]
    #[get(type(copy))]
    pub(crate) disabled: bool,
    /// Optional callback invoked with the chosen option value string.
    #[new(skip)]
    #[debug(skip)]
    #[get(skip)]
    #[prop(custom)]
    pub(crate) on_change: Option<EuvFormsStrCallback>,
    /// Active UI theme tokens.
    #[get(type(copy))]
    pub(crate) tokens: ThemeTokens,
    /// Optional style overrides merged onto the root container (`style! { ... }`).
    #[new(skip)]
    #[get(type(copy))]
    pub(crate) style: Option<Style>,
    /// Optional per-sub-part style overrides merged onto internal child nodes (`EuvPartStyles`).
    #[new(skip)]
    pub(crate) parts: EuvPartStyles,
}

/// Single hierarchical node inside `EuvCascader`.
#[derive(Clone, Data, Debug, Eq, New, PartialEq)]
pub struct EuvCascaderOption {
    /// Canonical path segment value stored in `EuvCascader::selected_path`.
    pub(crate) value: String,
    /// Visible label displayed in the column and breadcrumb path.
    pub(crate) label: String,
    /// Child level nodes opened in the adjacent column when this branch is active.
    #[new(skip)]
    pub(crate) children: Vec<Self>,
}

/// Multi-column hierarchical tree selector displaying breadcrumb paths (`Country / Region / City`), leaf or any-level selection, clear trigger, and ESC dismissal.
#[component]
#[derive(Clone, Data, Debug, New, Props)]
pub struct EuvCascader {
    /// Root-level hierarchical options.
    pub(crate) options: Vec<EuvCascaderOption>,
    /// Reactive selected value path from root to active node.
    #[get(type(copy))]
    pub(crate) selected_path: Signal<Vec<String>>,
    /// Reactive popover visibility signal.
    #[get(type(copy))]
    pub(crate) open: Signal<bool>,
    /// Allows selecting intermediate branch nodes in addition to leaves when `true`.
    #[new(skip)]
    #[get(type(copy))]
    pub(crate) change_on_select: bool,
    /// Placeholder shown when `selected_path` is empty.
    #[new(skip)]
    pub(crate) placeholder: String,
    /// Disables trigger and drill-down interactions when `true`.
    #[new(skip)]
    #[get(type(copy))]
    pub(crate) disabled: bool,
    /// Active UI theme tokens.
    #[get(type(copy))]
    pub(crate) tokens: ThemeTokens,
    /// Optional style overrides merged onto the root container (`style! { ... }`).
    #[new(skip)]
    #[get(type(copy))]
    pub(crate) style: Option<Style>,
    /// Optional per-sub-part style overrides merged onto internal child nodes (`EuvPartStyles`).
    #[new(skip)]
    pub(crate) parts: EuvPartStyles,
}

/// Single item entry displayed inside `EuvTransfer`.
#[derive(Clone, Data, Debug, Eq, New, PartialEq)]
pub struct EuvTransferItem {
    /// Stable unique item key tracked in `EuvTransfer::target_keys`.
    pub(crate) key: String,
    /// Primary item label.
    pub(crate) label: String,
    /// Optional muted secondary description.
    #[new(skip)]
    pub(crate) description: String,
    /// Prevents selecting or transferring this item when `true`.
    #[new(skip)]
    #[get(type(copy))]
    pub(crate) disabled: bool,
}

/// Dual-pane source <-> target list transfer widget with per-pane search filters, select-all toggles, move buttons, and live counters.
#[component]
#[derive(Clone, Data, Debug, New, Props)]
pub struct EuvTransfer {
    /// Master ordered catalog of transferable items.
    pub(crate) items: Vec<EuvTransferItem>,
    /// Reactive list of item keys currently assigned to the target (right) pane.
    #[get(type(copy))]
    pub(crate) target_keys: Signal<Vec<String>>,
    /// Optional left (source) pane title (`"Available"` when empty).
    #[new(skip)]
    pub(crate) source_title: String,
    /// Optional right (target) pane title (`"Selected"` when empty).
    #[new(skip)]
    pub(crate) target_title: String,
    /// Hides per-pane search input filters when `true` (search is enabled by default).
    #[new(skip)]
    #[get(type(copy))]
    pub(crate) hide_search: bool,
    /// Active UI theme tokens.
    #[get(type(copy))]
    pub(crate) tokens: ThemeTokens,
    /// Optional style overrides merged onto the root container (`style! { ... }`).
    #[new(skip)]
    #[get(type(copy))]
    pub(crate) style: Option<Style>,
    /// Optional per-sub-part style overrides merged onto internal child nodes (`EuvPartStyles`).
    #[new(skip)]
    pub(crate) parts: EuvPartStyles,
}
