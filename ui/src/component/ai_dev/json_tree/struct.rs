use super::*;

/// Single flattened interactive tree row rendered by `EuvJsonTree`.
#[derive(Clone, Data, Debug, Default, Eq, PartialEq)]
pub struct JsonFlatRow {
    /// Canonical JSONPath identifying this node (e.g. `"$.users[0].name"`).
    pub(crate) path: String,
    /// Tree nesting depth (`0` = root).
    #[get(type(copy))]
    pub(crate) depth: usize,
    /// Property key or array index label.
    pub(crate) key_label: String,
    /// Value classification for type badge coloring.
    #[get(type(copy))]
    pub(crate) kind: JsonValueKind,
    /// Concise value display text or container count summary (`"{3}"`, `"[5]"`).
    pub(crate) summary: String,
    /// Copyable scalar or compact JSON string value.
    pub(crate) copy_value: String,
    /// Number of direct children (`0` for scalars).
    #[get(type(copy))]
    pub(crate) child_count: usize,
    /// `true` when the row represents a non-empty expandable object or array.
    #[get(type(copy))]
    pub(crate) expandable: bool,
    /// `true` when this expandable row is currently collapsed.
    #[get(type(copy))]
    pub(crate) collapsed: bool,
}

/// Zero-dependency interactive collapsible JSON tree inspector with type color badges, item counts, search filter, and click-to-copy JSONPath/value.
#[component]
#[derive(Clone, CustomDebug, Data, New, Props)]
pub struct EuvJsonTree {
    /// Raw JSON source text.
    pub(crate) source: String,
    /// Active theme tokens.
    #[get(type(copy))]
    pub(crate) tokens: ThemeTokens,
    /// Optional header title label.
    #[new(skip)]
    #[prop(custom)]
    pub(crate) title: String,
    /// Initial auto-expanded depth (`0` defaults to `2`).
    #[new(skip)]
    #[get(type(copy))]
    #[prop(custom)]
    pub(crate) default_expand_depth: usize,
    /// Whether the inline search filter box is displayed (`true` by default).
    #[new(skip)]
    #[get(type(copy))]
    #[prop(custom, default = true)]
    pub(crate) show_search: bool,
    /// Optional maximum logical rows viewport height in pixels (`None` defaults to `420.0`).
    #[new(skip)]
    #[get(skip)]
    #[get_mut(skip)]
    #[set(pub(crate))]
    #[prop(custom)]
    pub(crate) max_height: Option<f32>,
    /// Optional style overrides merged onto the outer container (`style! { ... }`).
    #[new(skip)]
    #[get(type(copy))]
    pub(crate) style: Option<Style>,
    /// Optional callback invoked when the user copies a JSONPath or value.
    #[new(skip)]
    #[debug(skip)]
    #[get(skip)]
    #[prop(custom)]
    pub(crate) on_copy: Option<MarkdownStrCallback>,
    /// Optional per-sub-part style overrides merged onto internal child nodes (`EuvPartStyles`).
    #[new(skip)]
    pub(crate) parts: EuvPartStyles,
}
