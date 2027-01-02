use super::*;

/// Declarative native-parity style descriptor compiled directly into `euv::Style` for dynamic components.
#[derive(Clone, Data, Debug, Default, Deserialize, PartialEq, Serialize)]
#[serde(default)]
pub struct AiDynamicStyle {
    /// Width CSS-like token (`"100%"`, `"240"`, `"fit"`, `"auto"`).
    pub(crate) width: String,
    /// Height token (`"100%"`, `"180"`, `"fit"`, `"auto"`).
    pub(crate) height: String,
    /// Minimum width token.
    pub(crate) min_width: String,
    /// Maximum width token.
    pub(crate) max_width: String,
    /// Minimum height token.
    pub(crate) min_height: String,
    /// Maximum height token.
    pub(crate) max_height: String,
    /// Uniform inner padding in logical pixels.
    #[get(type(copy))]
    pub(crate) padding: Option<f32>,
    /// Horizontal inner padding in logical pixels.
    #[get(type(copy))]
    pub(crate) padding_x: Option<f32>,
    /// Vertical inner padding in logical pixels.
    #[get(type(copy))]
    pub(crate) padding_y: Option<f32>,
    /// Top inner padding override in logical pixels.
    #[get(type(copy))]
    pub(crate) padding_top: Option<f32>,
    /// Right inner padding override in logical pixels.
    #[get(type(copy))]
    pub(crate) padding_right: Option<f32>,
    /// Bottom inner padding override in logical pixels.
    #[get(type(copy))]
    pub(crate) padding_bottom: Option<f32>,
    /// Left inner padding override in logical pixels.
    #[get(type(copy))]
    pub(crate) padding_left: Option<f32>,
    /// Uniform outer margin in logical pixels.
    #[get(type(copy))]
    pub(crate) margin: Option<f32>,
    /// Spacing gap between flex children in logical pixels.
    #[get(type(copy))]
    pub(crate) gap: Option<f32>,
    /// Flex direction (`"row"` or `"column"`).
    pub(crate) flex_direction: String,
    /// Enables flex wrapping when `Some(true)`.
    #[get(type(copy))]
    pub(crate) flex_wrap: Option<bool>,
    /// Main-axis justification (`"start"`, `"center"`, `"end"`, `"between"`, `"around"`, `"evenly"`).
    pub(crate) justify: String,
    /// Cross-axis alignment (`"start"`, `"center"`, `"end"`, `"stretch"`).
    pub(crate) align: String,
    /// Flex grow factor (`>= 0.0`).
    #[get(type(copy))]
    pub(crate) flex_grow: Option<f32>,
    /// Flex shrink factor (`>= 0.0`).
    #[get(type(copy))]
    pub(crate) flex_shrink: Option<f32>,
    /// Positioning mode (`"relative"` or `"absolute"`).
    pub(crate) position: String,
    /// Top inset offset in logical pixels.
    #[get(type(copy))]
    pub(crate) top: Option<f32>,
    /// Right inset offset in logical pixels.
    #[get(type(copy))]
    pub(crate) right: Option<f32>,
    /// Bottom inset offset in logical pixels.
    #[get(type(copy))]
    pub(crate) bottom: Option<f32>,
    /// Left inset offset in logical pixels.
    #[get(type(copy))]
    pub(crate) left: Option<f32>,
    /// Stacking z-index layer.
    #[get(type(copy))]
    pub(crate) z_index: Option<i32>,
    /// Solid background hex color (`#RRGGBB`/`#RRGGBBAA`) or theme token name.
    pub(crate) background: String,
    /// Optional 2-stop linear gradient starting color.
    pub(crate) gradient_start: String,
    /// Optional 2-stop linear gradient ending color.
    pub(crate) gradient_end: String,
    /// Optional linear gradient angle in degrees.
    #[get(type(copy))]
    pub(crate) gradient_angle: Option<f32>,
    /// Foreground text hex color or theme token name.
    pub(crate) color: String,
    /// Border hex color or theme token name.
    pub(crate) border_color: String,
    /// Border thickness in logical pixels.
    #[get(type(copy))]
    pub(crate) border_width: Option<f32>,
    /// Corner radius in logical pixels.
    #[get(type(copy))]
    pub(crate) radius: Option<f32>,
    /// Top-left corner radius override in logical pixels.
    #[get(type(copy))]
    pub(crate) radius_tl: Option<f32>,
    /// Top-right corner radius override in logical pixels.
    #[get(type(copy))]
    pub(crate) radius_tr: Option<f32>,
    /// Bottom-right corner radius override in logical pixels.
    #[get(type(copy))]
    pub(crate) radius_br: Option<f32>,
    /// Bottom-left corner radius override in logical pixels.
    #[get(type(copy))]
    pub(crate) radius_bl: Option<f32>,
    /// Element opacity multiplier in `0.0..=1.0`.
    #[get(type(copy))]
    pub(crate) opacity: Option<f32>,
    /// Optional frosted-glass backdrop blur radius in logical pixels (`> 0.0` activates native backdrop blur).
    #[get(type(copy))]
    pub(crate) backdrop_blur: Option<f32>,
    /// Optional 2D paint horizontal translation in logical pixels.
    #[get(type(copy))]
    pub(crate) translate_x: Option<f32>,
    /// Optional 2D paint vertical translation in logical pixels.
    #[get(type(copy))]
    pub(crate) translate_y: Option<f32>,
    /// Optional 2D paint horizontal scale multiplier (`1.0` = identity).
    #[get(type(copy))]
    pub(crate) scale_x: Option<f32>,
    /// Optional 2D paint vertical scale multiplier (`1.0` = identity).
    #[get(type(copy))]
    pub(crate) scale_y: Option<f32>,
    /// Optional 2D paint clockwise rotation angle in degrees.
    #[get(type(copy))]
    pub(crate) rotate_deg: Option<f32>,
    /// Optional declarative mount entrance transition duration in milliseconds (honors reduced motion).
    #[get(type(copy))]
    pub(crate) transition_ms: Option<u32>,
    /// Optional spring curve preset (`"gentle"`, `"snappy"`, `"bouncy"`) applied to mount transitions.
    pub(crate) spring_preset: String,
    /// Optional CSS `grid-template-columns` specification (`"220px 1fr 2fr"`, `"minmax(160px, 1fr) 2fr"`).
    pub(crate) grid_template: String,
    /// Optional grid column span (`>= 1`) when placed inside a `Display::Grid` container.
    #[get(type(copy))]
    pub(crate) col_span: Option<u16>,
    /// Optional pointer hit-testing policy (`"none"` or `"auto"`).
    pub(crate) pointer_events: String,
    /// Optional drop shadow blur radius in logical pixels.
    #[get(type(copy))]
    pub(crate) shadow_blur: Option<f32>,
    /// Optional drop shadow vertical offset in logical pixels.
    #[get(type(copy))]
    pub(crate) shadow_y: Option<f32>,
    /// Optional drop shadow hex color.
    pub(crate) shadow_color: String,
    /// Overflow clipping behavior (`"visible"`, `"hidden"`, `"scroll"`).
    pub(crate) overflow: String,
    /// Pointer cursor style (`"default"`, `"pointer"`, `"grab"`).
    pub(crate) cursor: String,
    /// Font size in logical pixels.
    #[get(type(copy))]
    pub(crate) font_size: Option<f32>,
    /// Font weight (`"normal"`, `"medium"`, `"semibold"`, `"bold"`).
    pub(crate) font_weight: String,
    /// Horizontal text alignment (`"left"`, `"center"`, `"right"`).
    pub(crate) text_align: String,
    /// Uses monospace font family when `Some(true)`.
    #[get(type(copy))]
    pub(crate) monospace: Option<bool>,
}

/// Complete declarative AI dynamic UI specification rendered by `EuvAiDynamicUi`.
#[derive(Clone, Data, Debug, Deserialize, New, PartialEq, Serialize)]
pub struct AiDynamicSpec {
    /// Schema format version (`2` by default; backward-compatible with `1`).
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
    /// Named reusable logic and script handler pipelines referenced by `CallHandler`, `Canvas2d`, and `Viewport3d`.
    #[new(skip)]
    #[serde(default)]
    pub(crate) handlers: BTreeMap<String, Vec<AiDynamicOp>>,
    /// Optional lifecycle operations executed automatically once on component mount.
    #[new(skip)]
    #[serde(default)]
    pub(crate) on_mount: Vec<AiDynamicOp>,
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

/// Single collapsible section entry inside `AiDynamicNode::Accordion`.
#[derive(Clone, Data, Debug, Default, Deserialize, Eq, New, PartialEq, Serialize)]
pub struct AiDynamicAccordionItem {
    /// Collapsible section title supporting template interpolation.
    pub(crate) title: String,
    /// Collapsible body text supporting template interpolation.
    pub(crate) content: String,
}

/// Single chronological milestone entry inside `AiDynamicNode::Timeline`.
#[derive(Clone, Data, Debug, Default, Deserialize, Eq, New, PartialEq, Serialize)]
pub struct AiDynamicTimelineItem {
    /// Milestone heading label supporting template interpolation.
    pub(crate) title: String,
    /// Timestamp or version label supporting template interpolation.
    #[serde(default)]
    pub(crate) timestamp: String,
    /// Milestone detail summary supporting template interpolation.
    #[serde(default)]
    pub(crate) detail: String,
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

/// Serializable schema-versioned state snapshot used to preserve user state across dynamic spec hot updates.
#[derive(Clone, Data, Debug, Default, Deserialize, New, PartialEq, Serialize)]
pub struct AiDynamicStateSnapshot {
    /// Schema version of the specification that produced this snapshot.
    #[get(type(copy))]
    pub(crate) version: u32,
    /// Monotonic stream or update revision associated with this snapshot.
    #[get(type(copy))]
    pub(crate) revision: u64,
    /// Captured reactive key-value state entries.
    #[serde(default)]
    pub(crate) state: AiDynamicStateMap,
}

/// Telemetry counters describing how a dynamic UI update reconciled existing scene nodes in place.
#[derive(Clone, Copy, Data, Debug, Default, Eq, PartialEq)]
pub struct AiDynamicReconcileStats {
    /// Number of unchanged keyed nodes reused in place without remounting.
    #[get(type(copy))]
    pub(crate) reused_nodes: u64,
    /// Number of newly appended nodes mounted for the first time.
    #[get(type(copy))]
    pub(crate) mounted_nodes: u64,
    /// Number of changed nodes replaced in place while preserving unchanged siblings.
    #[get(type(copy))]
    pub(crate) replaced_nodes: u64,
    /// Number of obsolete nodes disposed during reconciliation.
    #[get(type(copy))]
    pub(crate) removed_nodes: u64,
}

/// Bounded per-thread FIFO cache of tokenized dynamic expressions.
#[derive(Clone, Data, Debug, Default)]
pub(crate) struct AiDynamicExprTokenCache {
    /// Cached token slices indexed by trimmed expression string.
    pub(crate) entries: HashMap<String, Rc<Vec<AiDynamicExprToken>>>,
    /// Insertion order queue for bounded eviction.
    pub(crate) order: VecDeque<String>,
    /// Total cache hits served without re-lexing.
    #[get(type(copy))]
    pub(crate) hits: u64,
    /// Total cache misses requiring fresh lexing.
    #[get(type(copy))]
    pub(crate) misses: u64,
}

/// Mounted dynamic node slot tracked by the recursive keyed reconciler.
#[derive(CustomDebug, Data)]
pub(crate) struct AiDynamicMountedSlot {
    /// Stable reconciliation key identifying this node among siblings.
    pub(crate) key: String,
    /// Last declarative specification rendered into this slot.
    pub(crate) spec: AiDynamicNode,
    /// Outer mounted scene node handle.
    #[get(type(copy))]
    pub(crate) node_id: NodeId,
    /// Optional child-bearing container scene node when this slot supports in-place child diffing.
    #[get(type(copy))]
    pub(crate) children_host_id: Option<NodeId>,
    /// Mounted child slots owned inside `children_host_id`.
    pub(crate) child_slots: Vec<Self>,
    /// Reactive scope owning effects and timers created by this slot.
    #[debug(skip)]
    #[get(skip)]
    pub(crate) scope: Scope,
}

/// Context bundle passed down recursive dynamic UI reconciliation calls.
#[derive(Clone)]
pub(crate) struct AiDynamicReconcileCtx {
    /// Shared dynamic runtime context.
    pub(crate) runtime: AiDynamicRuntime,
    /// Active loop evaluation scope.
    pub(crate) scope: AiDynamicEvalScope,
    /// Current 1-based recursion depth.
    pub(crate) depth: usize,
    /// Whether handlers and live theme tokens match the previously mounted tree.
    pub(crate) same_env: bool,
    /// Whether newly appended nodes should play a smooth streaming entrance transition.
    pub(crate) animate_new: bool,
}

/// Persistent reconciliation state owned by a reactive `EuvAiDynamicUi` host container.
#[derive(CustomDebug, Data)]
pub(crate) struct AiDynamicReconcileState {
    /// Currently mounted root dynamic slot, if any.
    #[get(skip)]
    pub(crate) root_slot: Option<AiDynamicMountedSlot>,
    /// Non-spec placeholder scope (`EuvEmpty` or `EuvAlert`), if currently displayed.
    #[debug(skip)]
    #[get(skip)]
    pub(crate) fallback_scope: Option<Scope>,
    /// Last mounted handlers map used to detect handler changes requiring subtree refresh.
    pub(crate) handlers: Rc<BTreeMap<String, Vec<AiDynamicOp>>>,
    /// Last mounted initial-state snapshot shared across reconciliation ticks when unchanged.
    pub(crate) initial_state: Rc<AiDynamicStateMap>,
    /// Last mounted live theme tokens used to detect Light/Dark or scheme changes.
    #[get(type(copy))]
    pub(crate) tokens: Option<ThemeTokens>,
    /// Cumulative reconciliation statistics across stream and spec updates.
    #[get(type(copy))]
    pub(crate) stats: AiDynamicReconcileStats,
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
#[derive(Clone, CustomDebug, Data)]
pub(crate) struct AiDynamicRuntime {
    /// Reactive state map driving live templates, expressions, controls, and control flow.
    #[get(type(copy))]
    pub(crate) state: Signal<AiDynamicStateMap>,
    /// Immutable snapshot of the initial state restored by `AiDynamicOp::ResetState`.
    pub(crate) initial_state: Rc<AiDynamicStateMap>,
    /// Shared named reusable handlers map (`AiDynamicSpec::handlers`).
    pub(crate) handlers: Rc<BTreeMap<String, Vec<AiDynamicOp>>>,
    /// Shared native game audio bus receiving `PlaySound` cues.
    pub(crate) audio_bus: Rc<RefCell<AudioBus>>,
    /// Reactive toast banner signal rendered at the top of the dynamic surface.
    #[get(type(copy))]
    pub(crate) toast: Signal<Option<AiDynamicToastState>>,
    /// Monotonic toast sequence counter.
    pub(crate) toast_seq: Rc<Cell<u64>>,
    /// Latest structured script diagnostic rendered as a dismissible inline error card.
    #[get(type(copy))]
    pub(crate) diagnostic: Signal<Option<AiScriptDiagnostic>>,
    /// Active inline WebView preview target `(title, url)` toggled by `OpenWebView` / `CloseWebView`.
    #[get(type(copy))]
    pub(crate) active_webview: Signal<Option<(String, String)>>,
    /// Optional host event callback invoked for `EmitAction`, `OpenWebView`, `CloseWebView`, `CopyText`, `PlaySound`, `PlayTone`, and `SendPrompt`.
    #[debug(skip)]
    #[get(skip)]
    pub(crate) host_callback: Option<AiDynamicHostCallback>,
    /// Base theme tokens resolved live via `use_live_tokens`.
    #[get(type(copy))]
    pub(crate) tokens: ThemeTokens,
    /// Capability and resource quota policy enforced across ops and scripts.
    #[get(type(copy))]
    pub(crate) sandbox_policy: AiDynamicSandboxPolicy,
    /// Renders the compact live observability telemetry HUD bar when `true`.
    #[get(type(copy))]
    pub(crate) show_telemetry_hud: bool,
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
    /// Capability and resource quota policy governing dynamic scripts, audio, WebViews, host actions, and event bus access.
    #[new(skip)]
    #[get(type(copy))]
    #[prop(custom)]
    pub(crate) sandbox_policy: AiDynamicSandboxPolicy,
    /// Renders a compact single-row live telemetry and sandbox observability HUD bar when `true`.
    #[new(skip)]
    #[get(type(copy))]
    #[prop(custom)]
    pub(crate) show_telemetry_hud: bool,
    /// Optional style overrides merged onto the outer dynamic UI container (`style! { ... }`).
    #[new(skip)]
    #[get(type(copy))]
    pub(crate) style: Option<Style>,
    /// Optional per-sub-part style overrides merged onto internal child nodes (`EuvPartStyles`).
    #[new(skip)]
    pub(crate) parts: EuvPartStyles,
}
