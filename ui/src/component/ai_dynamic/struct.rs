use super::*;

/// Complete declarative AI dynamic UI specification rendered by `EuvAiDynamicUi`.
#[derive(Clone, Data, Debug, Deserialize, New, PartialEq, Serialize)]
pub struct AiDynamicSpec {
    /// Schema format version (`1` by default).
    #[get(type(copy))]
    #[serde(default = "default_ai_dynamic_version")]
    pub(crate) version: u32,
    /// Optional top-level display heading for the dynamic UI surface.
    #[serde(default)]
    pub(crate) title: String,
    /// Optional secondary subtitle displayed beneath the heading.
    #[serde(default)]
    pub(crate) subtitle: String,
    /// Initial reactive key-value JSON state seeded on mount and restored by `AiDynamicOp::ResetState`.
    #[serde(default)]
    pub(crate) initial_state: AiDynamicStateMap,
    /// Root declarative node tree.
    pub(crate) root: AiDynamicNode,
}

/// Single named tab pane inside `AiDynamicNode::Tabs`.
#[derive(Clone, Data, Debug, Default, Deserialize, New, PartialEq, Serialize)]
pub struct AiDynamicTabPane {
    /// Visible tab button label.
    pub(crate) label: String,
    /// Child dynamic nodes rendered while this tab is active.
    #[serde(default)]
    pub(crate) children: Vec<AiDynamicNode>,
}

/// Single label-value pair inside `AiDynamicNode::KeyValue`.
#[derive(Clone, Data, Debug, Default, Deserialize, Eq, New, PartialEq, Serialize)]
pub struct AiDynamicKeyValue {
    /// Property key label (supports template interpolation).
    pub(crate) key: String,
    /// Property value text (supports template interpolation).
    pub(crate) value: String,
}

/// Single numeric datum plotted inside `AiDynamicNode::Chart`.
#[derive(Clone, Data, Debug, Default, Deserialize, New, PartialEq, Serialize)]
pub struct AiDynamicChartDatum {
    /// Category axis label (supports template interpolation).
    pub(crate) label: String,
    /// Static fallback numeric value used when `value_expr` is empty.
    #[get(type(copy))]
    #[serde(default)]
    pub(crate) value: f32,
    /// Optional sandboxed numeric expression evaluated live against reactive state.
    #[serde(default)]
    pub(crate) value_expr: String,
}

/// Single hierarchical file or folder entry inside `AiDynamicNode::FileExplorer`.
#[derive(Clone, Data, Debug, Default, Deserialize, Eq, New, PartialEq, Serialize)]
pub struct AiDynamicFileNode {
    /// Workspace-relative POSIX path uniquely identifying this entry.
    pub(crate) path: String,
    /// Display file or folder basename.
    pub(crate) name: String,
    /// Whether this entry represents a directory.
    #[get(type(copy))]
    #[serde(default)]
    pub(crate) is_dir: bool,
    /// Optional Git status tag (`"modified"`, `"added"`, `"untracked"`, `"deleted"`, `"renamed"`, `"ignored"`, `"conflict"`, `"staged"`).
    #[serde(default)]
    pub(crate) git_status: String,
    /// Nested child entries for directory nodes.
    #[serde(default)]
    pub(crate) children: Vec<Self>,
}

/// Active transient toast message rendered inside `EuvAiDynamicUi`.
#[derive(Clone, Data, Debug, Eq, New, PartialEq)]
pub struct AiDynamicToastState {
    /// Visible toast message text.
    pub(crate) message: String,
    /// Semantic notification tone.
    #[get(type(copy))]
    pub(crate) tone: AiDynamicTone,
    /// Monotonic sequence counter distinguishing consecutive identical messages.
    #[get(type(copy))]
    pub(crate) seq: u64,
}

/// Loop evaluation scope carrying active `Repeat` item and index bindings through templates, expressions, and ops.
#[derive(Clone, Data, Debug, Default, PartialEq)]
pub struct AiDynamicEvalScope {
    /// Bound loop item variable name (e.g. `"item"`).
    pub(crate) item_var: String,
    /// Active loop item JSON value when inside a `Repeat` iteration.
    #[get(skip)]
    pub(crate) item_val: Option<Value>,
    /// Bound loop index variable name (e.g. `"index"`).
    pub(crate) index_var: String,
    /// Active 0-based loop index when inside a `Repeat` iteration.
    #[get(type(copy))]
    pub(crate) index_val: Option<usize>,
}

/// Internal runtime bundle shared across mounted dynamic nodes and event handlers.
#[derive(Clone, CustomDebug, Data, New)]
pub(crate) struct AiDynamicRuntime {
    /// Reactive state map driving live templates, expressions, controls, and control flow.
    #[get(type(copy))]
    pub(crate) state: Signal<AiDynamicStateMap>,
    /// Immutable snapshot of the initial state restored by `AiDynamicOp::ResetState`.
    pub(crate) initial_state: Rc<AiDynamicStateMap>,
    /// Reactive toast banner signal rendered at the top of the dynamic surface.
    #[get(type(copy))]
    pub(crate) toast: Signal<Option<AiDynamicToastState>>,
    /// Monotonic toast sequence counter.
    pub(crate) toast_seq: Rc<Cell<u64>>,
    /// Active inline WebView preview target `(title, url)` toggled by `OpenWebView` / `CloseWebView`.
    #[get(type(copy))]
    pub(crate) active_webview: Signal<Option<(String, String)>>,
    /// Optional host event callback invoked for `EmitAction`, `OpenWebView`, `CloseWebView`, and `CopyText`.
    #[debug(skip)]
    #[get(skip)]
    pub(crate) host_callback: Option<AiDynamicHostCallback>,
    /// Base theme tokens resolved live via `use_live_tokens`.
    #[get(type(copy))]
    pub(crate) tokens: ThemeTokens,
}

/// Cursor-based recursive-descent parser evaluating sandboxed dynamic UI expressions.
pub(crate) struct AiDynamicExprParser<'a> {
    /// Token slice produced by the expression lexer.
    pub(crate) tokens: &'a [AiDynamicExprToken],
    /// Current lookahead cursor offset.
    pub(crate) pos: usize,
    /// Active reactive state map consulted during variable lookups.
    pub(crate) state: &'a AiDynamicStateMap,
    /// Optional loop evaluation scope carrying `item` and `index` bindings.
    pub(crate) scope: &'a AiDynamicEvalScope,
    /// Current recursion depth enforcing `AI_DYNAMIC_MAX_EXPR_DEPTH`.
    pub(crate) depth: usize,
}

/// First-class declarative AI Dynamic UI Rendering Engine component mounting static, reactive, or progressively streaming JSON specifications into native `euv-ui` widgets with isolated reactive state and full Light/Dark theme reactivity.
#[component]
#[derive(Clone, CustomDebug, Data, New, Props)]
pub struct EuvAiDynamicUi {
    /// Specification source (`Spec`, `SpecSignal`, or live streaming `JsonSignal`).
    pub(crate) source: AiDynamicSource,
    /// Active design tokens controlling 100% of surface, text, border, and semantic colors.
    #[get(type(copy))]
    pub(crate) tokens: ThemeTokens,
    /// Optional controlled external reactive state signal (creates isolated internal state when omitted).
    #[new(skip)]
    #[get(skip)]
    #[prop(custom)]
    pub(crate) state: Option<Signal<AiDynamicStateMap>>,
    /// Optional host bridge callback receiving `EmitAction`, `OpenWebView`, `CloseWebView`, and `CopyText` events.
    #[new(skip)]
    #[debug(skip)]
    #[get(skip)]
    #[prop(custom)]
    pub(crate) on_host_event: Option<AiDynamicHostCallback>,
    /// Hides the built-in specification title/subtitle header bar when `true`.
    #[new(skip)]
    #[get(type(copy))]
    #[prop(custom)]
    pub(crate) hide_header: bool,
    /// Enables progressive partial-JSON auto-closing and live streaming badge when mounted from `AiDynamicSource::JsonSignal`.
    #[new(skip)]
    #[get(type(copy))]
    #[prop(custom)]
    pub(crate) streaming_mode: bool,
    /// Optional style overrides merged onto the outer dynamic UI container (`style! { ... }`).
    #[new(skip)]
    #[get(type(copy))]
    pub(crate) style: Option<Style>,
}
