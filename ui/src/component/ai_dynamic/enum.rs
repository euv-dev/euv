use super::*;

/// Semantic tone mapping directly onto `euv-ui` `EuvTone` and `SurfaceRole` theme tokens.
#[derive(
    Clone, Copy, Debug, Default, Deserialize, Eq, Hash, Ord, PartialEq, PartialOrd, Serialize,
)]
#[serde(rename_all = "snake_case")]
pub enum AiDynamicTone {
    /// Neutral default tone.
    #[default]
    Neutral,
    /// Brand primary emphasis tone.
    Primary,
    /// Positive success tone.
    Success,
    /// Caution warning tone.
    Warning,
    /// Destructive error tone.
    Destructive,
    /// Caller-defined custom hex RGB accent tone (`0xRRGGBB`).
    Custom(u32),
}

/// Visual emphasis variant for `AiDynamicNode::Button`.
#[derive(
    Clone, Copy, Debug, Default, Deserialize, Eq, Hash, Ord, PartialEq, PartialOrd, Serialize,
)]
#[serde(rename_all = "snake_case")]
pub enum AiDynamicButtonVariant {
    /// Brand primary filled button.
    #[default]
    Primary,
    /// Subtle secondary surface button.
    Secondary,
    /// Hairline bordered outline button.
    Outline,
    /// Borderless ghost button.
    Ghost,
    /// High-contrast destructive action button.
    Destructive,
    /// Caller-defined custom filled button using packed hex RGB color (`0xRRGGBB`).
    Custom(u32),
}

/// Typography emphasis style for `AiDynamicNode::Text`.
#[derive(
    Clone, Copy, Debug, Default, Deserialize, Eq, Hash, Ord, PartialEq, PartialOrd, Serialize,
)]
#[serde(rename_all = "snake_case")]
pub enum AiDynamicTextStyle {
    /// Standard readable body copy.
    #[default]
    Body,
    /// Secondary muted caption or helper copy.
    Muted,
    /// Emphasized semi-bold copy.
    Bold,
    /// Fixed-width monospace telemetry text.
    Mono,
    /// Inline code pill text.
    Code,
    /// Caller-defined custom typography parameters (`size_px`, `bold`, `mono`).
    Custom {
        /// Font size in logical pixels (clamped to `>= 8`).
        size_px: u16,
        /// Enables semi-bold weight when `true`.
        bold: bool,
        /// Selects monospace font family when `true`.
        mono: bool,
    },
}

/// Series visualization kind for `AiDynamicNode::Chart` powered by `EuvEChart`.
#[derive(
    Clone, Copy, Debug, Default, Deserialize, Eq, Hash, Ord, PartialEq, PartialOrd, Serialize,
)]
#[serde(rename_all = "snake_case")]
pub enum AiDynamicChartKind {
    /// Vertical rounded bar series.
    #[default]
    Bar,
    /// Smooth vector line series.
    Line,
    /// Smooth gradient-filled area series.
    Area,
    /// Caller-defined custom series styling with smoothing and fill opacity percentage (`0..=100`).
    Custom {
        /// Enables smooth Catmull-Rom curve interpolation when `true`.
        smooth: bool,
        /// Area fill opacity percentage in `0..=100` (`0` disables area fill).
        area_opacity_pct: u8,
    },
}

/// Cross-axis alignment preset for `Column` and `Row` containers.
#[derive(
    Clone, Copy, Debug, Default, Deserialize, Eq, Hash, Ord, PartialEq, PartialOrd, Serialize,
)]
#[serde(rename_all = "snake_case")]
pub enum AiDynamicAlign {
    /// Align items at the leading edge.
    #[default]
    Start,
    /// Center items across the cross axis.
    Center,
    /// Align items at the trailing edge.
    End,
    /// Stretch items to fill available cross-axis space.
    Stretch,
    /// Align items along their first text baseline.
    Baseline,
}

/// Input specification source consumed by `EuvAiDynamicUi`.
#[derive(Clone, Debug)]
pub enum AiDynamicSource {
    /// Static parsed specification mounted once with live reactive internal state.
    Spec(Box<AiDynamicSpec>),
    /// Reactive optional specification signal that hot-swaps the rendered tree when updated.
    SpecSignal(Signal<Option<AiDynamicSpec>>),
    /// Reactive raw or progressively streaming JSON or OpenUI-Lang signal parsed and rendered live.
    JsonSignal(Signal<String>),
    /// Reactive progressive streaming signal accepting both OpenUI-Lang and JSON with state-preserving reconciliation.
    StreamSignal(Signal<String>),
}

/// Host bridge event emitted by sandboxed dynamic UI operations to the embedding application.
#[derive(Clone, Debug, PartialEq)]
pub enum AiDynamicHostEvent {
    /// Custom application action dispatched by `AiDynamicOp::EmitAction`.
    EmitAction {
        /// Semantic action identifier.
        action: String,
        /// Evaluated JSON payload value.
        payload: Value,
    },
    /// Request to open an HTTP(S) URL inside a host WebView sheet or browser surface.
    OpenWebView {
        /// Validated HTTP(S) target URL.
        url: String,
        /// Display title for the WebView surface.
        title: String,
    },
    /// Request to close an active host WebView surface.
    CloseWebView,
    /// Request to copy evaluated text into the host clipboard.
    CopyText {
        /// Evaluated clipboard payload.
        text: String,
    },
    /// Request to play a semantic game sound effect via `euv::AudioBus`.
    PlaySound {
        /// Sound cue name (`laser`, `explosion`, `pickup`, `bounce`, `dash`, `click`, `gameover`, `victory`).
        cue: String,
        /// Linear gain in `0.0..=1.0`.
        volume: f32,
        /// Stereo pan in `-1.0..=1.0`.
        pan: f32,
        /// Pitch multiplier in `0.25..=4.0`.
        pitch: f32,
    },
    /// Request to synthesize a procedural audio tone (`sine`, `square`, `triangle`, `saw`).
    PlayTone {
        /// Tone frequency in Hz.
        freq_hz: f32,
        /// Duration in milliseconds.
        duration_ms: u32,
        /// Waveform identifier.
        wave: String,
        /// Linear gain in `0.0..=1.0`.
        volume: f32,
    },
    /// Follow-up prompt or slash command emitted toward an embedding agent chat host.
    SendPrompt {
        /// Evaluated prompt text.
        prompt: String,
    },
    /// Request to display a native OS notification banner.
    SendNotification {
        /// Evaluated notification heading.
        title: String,
        /// Evaluated notification body.
        body: String,
    },
    /// Request to trigger a native tactile haptic waveform (`light`, `medium`, `heavy`, `selection`, `success`, `warning`, `error`).
    Haptic {
        /// Waveform identifier string.
        style: String,
    },
    /// Request to initiate a native OS runtime permission prompt with rationale.
    RequestPermission {
        /// Canonical permission category identifier (for example `"camera"` or `"notifications"`).
        permission: String,
        /// User-facing privacy rationale string.
        rationale: String,
    },
    /// Request to execute an async HTTP(S) fetch (`AiDynamicOp::HttpFetch`) writing parsed JSON or text into reactive state.
    HttpFetch {
        /// Validated `http://` or `https://` target URL.
        url: String,
        /// Normalized uppercase HTTP method (`GET`, `POST`, `PUT`, `PATCH`, `DELETE`, `HEAD`).
        method: String,
        /// Optional evaluated request body string.
        body: Option<String>,
        /// Evaluated HTTP request headers.
        headers: BTreeMap<String, String>,
        /// Destination reactive state key storing parsed JSON or plain-text response.
        target_key: String,
        /// Optional reactive state key storing error diagnostics.
        error_key: String,
        /// Optional boolean reactive state key set to `true` while in flight and `false` on completion.
        loading_key: String,
    },
}

/// Structured error returned when parsing or validating an `AiDynamicSpec` fails.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum AiDynamicParseError {
    /// Input contained only whitespace or an empty fence.
    EmptyInput,
    /// Input could not be decoded as valid JSON even after resilient repair.
    InvalidJson(String),
    /// Specification exceeded tree depth, node count, or handler operation safety budgets.
    BudgetExceeded(String),
    /// Specification violated a semantic structural contract.
    InvalidSpec(String),
}

/// Deterministic, sandboxed reactive logic operation executed by `EuvAiDynamicUi` controls.
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(tag = "op", rename_all = "snake_case")]
pub enum AiDynamicOp {
    /// Assigns a static JSON value to `state[key]`.
    SetState {
        /// Target state key.
        key: String,
        /// JSON value to assign.
        #[serde(default)]
        value: Value,
    },
    /// Flips a boolean state entry (`!bool(state[key])`).
    ToggleState {
        /// Target boolean state key.
        key: String,
    },
    /// Adds a numeric delta to `state[key]` (defaults to `1.0`).
    Increment {
        /// Target numeric state key.
        key: String,
        /// Signed numeric delta added to the current value.
        #[serde(default = "default_ai_dynamic_increment")]
        delta: f64,
    },
    /// Evaluates a sandboxed expression and stores the result into `state[key]`.
    EvalExpr {
        /// Target state key.
        key: String,
        /// Sandboxed expression or template string.
        expr: String,
    },
    /// Evaluates `value_expr` and appends the resulting value to array `state[key]`.
    AppendItem {
        /// Target JSON array state key.
        key: String,
        /// Expression producing the item value (supports JSON object/string/number expressions and templates).
        value_expr: String,
    },
    /// Evaluates `index_expr` and removes the element at that index from array `state[key]`.
    RemoveItem {
        /// Target JSON array state key.
        key: String,
        /// Expression evaluating to the 0-based element index.
        index_expr: String,
    },
    /// Evaluates `index_expr` and `value_expr`, updating `state[key][index][field]`.
    UpdateItemField {
        /// Target JSON array state key.
        key: String,
        /// Expression evaluating to the 0-based element index.
        index_expr: String,
        /// Object field name to update on the element.
        field: String,
        /// Expression producing the new field value.
        value_expr: String,
    },
    /// Evaluates `index_expr` and toggles boolean field `state[key][index][field]`.
    ToggleItemField {
        /// Target JSON array state key.
        key: String,
        /// Expression evaluating to the 0-based element index.
        index_expr: String,
        /// Boolean object field name to toggle on the element.
        field: String,
    },
    /// Keeps only elements of array `state[key]` where `predicate_expr` evaluates truthy (binds `item` and `index`).
    FilterItems {
        /// Target JSON array state key.
        key: String,
        /// Per-element boolean predicate expression.
        predicate_expr: String,
    },
    /// Restores the reactive state map back to `AiDynamicSpec::initial_state`.
    ResetState,
    /// Branches operation execution dynamically based on `condition_expr`.
    If {
        /// Boolean condition expression.
        condition_expr: String,
        /// Operations executed when `condition_expr` evaluates truthy.
        #[serde(default)]
        then_ops: Vec<Self>,
        /// Operations executed when `condition_expr` evaluates falsy.
        #[serde(default)]
        else_ops: Vec<Self>,
    },
    /// Displays a reactive semantic toast notification banner inside `EuvAiDynamicUi`.
    Toast {
        /// Expression or template producing the toast text.
        message_expr: String,
        /// Semantic toast tone.
        #[serde(default)]
        tone: AiDynamicTone,
    },
    /// Evaluates `text_expr` and emits `AiDynamicHostEvent::CopyText`.
    CopyText {
        /// Expression or template producing text to copy.
        text_expr: String,
    },
    /// Evaluates `url_expr` and `title_expr`, validates HTTP(S), and emits `AiDynamicHostEvent::OpenWebView`.
    OpenWebView {
        /// Expression or template producing the target HTTP(S) URL.
        url_expr: String,
        /// Optional expression or template producing the WebView sheet title.
        #[serde(default)]
        title_expr: String,
    },
    /// Emits `AiDynamicHostEvent::CloseWebView` and dismisses any inline WebView indicator.
    CloseWebView,
    /// Evaluates `payload_expr` and dispatches `AiDynamicHostEvent::EmitAction` to the host app.
    EmitAction {
        /// Action identifier string.
        action: String,
        /// Optional expression producing the JSON payload.
        #[serde(default)]
        payload_expr: String,
    },
    /// Executes a fuel-bounded sandboxed [`AiDynamicScriptVm`] script mutating `state` and emitting audio/host commands.
    RunScript {
        /// Script source code executed against `state` and `event`.
        code: String,
    },
    /// Invokes a reusable named handler defined in `AiDynamicSpec::handlers`.
    CallHandler {
        /// Handler identifier inside `handlers`.
        handler_id: String,
        /// Optional local argument map evaluated before calling.
        #[serde(default)]
        args: BTreeMap<String, String>,
    },
    /// Sets a nested dotted or indexed state path (for example `player.pos.x` or `grid.0.2`).
    SetPath {
        /// Dotted state path.
        path: String,
        /// Expression producing the new JSON value.
        value_expr: String,
    },
    /// Iterates over an array expression, executing `ops` for each element within safety limits.
    ForEach {
        /// Expression evaluating to a JSON array.
        items_expr: String,
        /// Loop variable name exposing the current element.
        #[serde(default = "default_ai_dynamic_item_var")]
        item_var: String,
        /// Loop variable name exposing the zero-based index.
        #[serde(default = "default_ai_dynamic_index_var")]
        index_var: String,
        /// Operations executed per item.
        #[serde(default)]
        ops: Vec<Self>,
    },
    /// Repeatedly executes `ops` while `condition_expr` evaluates truthy up to `max_iterations`.
    While {
        /// Boolean continuation condition expression.
        condition_expr: String,
        /// Maximum permitted loop iterations.
        #[serde(default = "default_ai_dynamic_while_max")]
        max_iterations: usize,
        /// Operations executed per iteration.
        #[serde(default)]
        ops: Vec<Self>,
    },
    /// Maps every element of `state[source_key]` through `value_expr` and stores the resulting array in `state[target_key]`.
    MapItems {
        /// Source reactive array key.
        source_key: String,
        /// Destination reactive array key.
        target_key: String,
        /// Loop item variable name.
        #[serde(default = "default_ai_dynamic_item_var")]
        item_var: String,
        /// Loop index variable name.
        #[serde(default = "default_ai_dynamic_index_var")]
        index_var: String,
        /// Expression producing each transformed element.
        value_expr: String,
    },
    /// Sorts the array at `state[key]` in place by optional object field `by_field`.
    SortItems {
        /// Target reactive array key.
        key: String,
        /// Optional object property name to sort by.
        #[serde(default)]
        by_field: String,
        /// Sorts descending when `true`.
        #[serde(default)]
        descending: bool,
    },
    /// Plays a named `euv::SoundCue` game sound effect via `AudioBus` and `AiDynamicHostEvent::PlaySound`.
    PlaySound {
        /// Sound cue name (`laser`, `explosion`, `pickup`, `bounce`, `dash`, `click`, `gameover`, `victory`).
        cue: String,
        /// Linear gain in `0.0..=1.0`.
        #[serde(default = "default_ai_dynamic_sound_vol")]
        volume: f32,
        /// Stereo pan in `-1.0..=1.0`.
        #[serde(default)]
        pan: f32,
        /// Pitch multiplier in `0.25..=4.0`.
        #[serde(default = "default_ai_dynamic_one_f32")]
        pitch: f32,
    },
    /// Plays a procedural synthesized audio tone via `AiDynamicHostEvent::PlayTone`.
    PlayTone {
        /// Frequency in Hz.
        freq_hz: f32,
        /// Duration in milliseconds.
        #[serde(default = "default_ai_dynamic_tone_ms")]
        duration_ms: u32,
        /// Waveform name (`sine`, `square`, `triangle`, `saw`).
        #[serde(default)]
        wave: String,
        /// Linear gain in `0.0..=1.0`.
        #[serde(default = "default_ai_dynamic_sound_vol")]
        volume: f32,
    },
    /// Evaluates `prompt_expr` and emits `AiDynamicHostEvent::SendPrompt` to an embedding agent chat host.
    SendPrompt {
        /// Expression or template producing the prompt string.
        prompt_expr: String,
    },
    /// Navigates the dynamic application to `route` by updating the reactive `__route` state key.
    Navigate {
        /// Destination route expression or literal path (for example `"/settings"`).
        route: String,
    },
    /// Publishes an evaluated JSON payload onto `topic` in the cross-component dynamic UI event bus.
    EmitBus {
        /// Destination event bus topic identifier.
        topic: String,
        /// Optional expression producing the JSON payload (`null` when empty).
        #[serde(default)]
        payload_expr: String,
    },
    /// Emits a native OS notification via `AiDynamicHostEvent::SendNotification` (sandbox-gated by `allow_host_actions`).
    SendNotification {
        /// Expression or template evaluating to the notification title.
        title_expr: String,
        /// Expression or template evaluating to the notification body.
        #[serde(default)]
        body_expr: String,
    },
    /// Triggers a native tactile haptic pulse via `AiDynamicHostEvent::Haptic` (sandbox-gated by `allow_host_actions`).
    Haptic {
        /// Waveform identifier (`light`, `medium`, `heavy`, `selection`, `success`, `warning`, `error`).
        #[serde(default)]
        style: String,
    },
    /// Requests a native OS runtime permission via `AiDynamicHostEvent::RequestPermission` (sandbox-gated by `allow_host_actions`).
    RequestPermission {
        /// Target permission identifier (for example `"camera"`, `"microphone"`, `"notifications"`).
        permission: String,
        /// User-facing privacy rationale template.
        #[serde(default)]
        rationale: String,
    },
    /// Performs an async HTTP(S) request via native worker thread or browser `window.fetch`, writing parsed JSON (or text fallback) into `state[target_key]` and errors into `state[error_key]` (sandbox-gated by `allow_host_actions`).
    HttpFetch {
        /// Expression or template evaluating to the `http://` or `https://` target URL.
        url_expr: String,
        /// Optional HTTP method (`GET`, `POST`, `PUT`, `PATCH`, `DELETE`, `HEAD`; defaults to `GET`).
        #[serde(default)]
        method: String,
        /// Optional expression evaluating to the request body (JSON objects/arrays are serialized automatically).
        #[serde(default)]
        body_expr: String,
        /// Optional request headers whose values support template interpolation.
        #[serde(default)]
        headers: BTreeMap<String, String>,
        /// Destination state key populated with parsed JSON or plain-text response.
        target_key: String,
        /// Optional state key cleared on start and populated with an error string on failure.
        #[serde(default)]
        error_key: String,
        /// Optional boolean state key set to `true` while in flight and `false` upon completion.
        #[serde(default)]
        loading_key: String,
    },
}

/// Composable declarative UI node tree rendered natively via canonical `euv-ui` primitives.
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum AiDynamicNode {
    /// Vertical flex layout container.
    Column {
        /// Optional vertical spacing between children in logical pixels.
        #[serde(default = "default_ai_dynamic_gap")]
        gap: f32,
        /// Optional uniform inner padding in logical pixels.
        #[serde(default)]
        padding: f32,
        /// Cross-axis item alignment.
        #[serde(default)]
        align: AiDynamicAlign,
        /// Ordered child nodes.
        #[serde(default)]
        children: Vec<Self>,
    },
    /// Horizontal flex layout container with optional wrapping.
    Row {
        /// Optional horizontal spacing between children in logical pixels.
        #[serde(default = "default_ai_dynamic_gap")]
        gap: f32,
        /// Whether items wrap onto subsequent lines on narrow viewports.
        #[serde(default = "default_ai_dynamic_true")]
        wrap: bool,
        /// Cross-axis item alignment.
        #[serde(default = "default_ai_dynamic_align_center")]
        align: AiDynamicAlign,
        /// Optional horizontal layout direction (`"rtl"`, `"ltr"`, or a BCP-47 locale tag).
        #[serde(default)]
        dir: String,
        /// Ordered child nodes.
        #[serde(default)]
        children: Vec<Self>,
    },
    /// Responsive multi-column grid layout (`1..=6` columns or explicit CSS `template` tracks).
    Grid {
        /// Target column count clamped to `1..=6`.
        #[serde(default = "default_ai_dynamic_grid_cols")]
        columns: usize,
        /// Optional CSS `grid-template-columns` specification (`"220px 1fr 2fr"`, `"minmax(160px, 1fr) 2fr"`, `"repeat(3, 1fr)"`).
        #[serde(default)]
        template: String,
        /// Spacing between grid cells in logical pixels.
        #[serde(default = "default_ai_dynamic_gap")]
        gap: f32,
        /// Optional horizontal layout direction (`"rtl"`, `"ltr"`, or a BCP-47 locale tag).
        #[serde(default)]
        dir: String,
        /// Ordered grid child nodes.
        #[serde(default)]
        children: Vec<Self>,
    },
    /// Elevated `EuvCard` container with optional title, subtitle, and children.
    Card {
        /// Optional card heading (supports template interpolation).
        #[serde(default)]
        title: String,
        /// Optional muted subtitle (supports template interpolation).
        #[serde(default)]
        subtitle: String,
        /// Ordered body nodes.
        #[serde(default)]
        children: Vec<Self>,
    },
    /// Tabbed pane group powered by `EuvTabs`.
    Tabs {
        /// Optional state key binding the active 0-based tab index.
        #[serde(default)]
        state_key: String,
        /// Ordered tab panes.
        #[serde(default)]
        tabs: Vec<AiDynamicTabPane>,
    },
    /// Expandable disclosure section powered by `EuvCollapsible`.
    Collapsible {
        /// Section disclosure header title (supports template interpolation).
        title: String,
        /// Whether the section starts expanded when no `state_key` overrides it.
        #[serde(default)]
        default_open: bool,
        /// Optional boolean state key tracking expanded state.
        #[serde(default)]
        state_key: String,
        /// Ordered child nodes displayed when expanded.
        #[serde(default)]
        children: Vec<Self>,
    },
    /// Bounded vertical scroll container with explicit maximum height.
    Scroll {
        /// Maximum logical viewport height in pixels.
        #[serde(default = "default_ai_dynamic_scroll_max_h")]
        max_height: f32,
        /// Ordered scrollable child nodes.
        #[serde(default)]
        children: Vec<Self>,
    },
    /// Structural hairline divider powered by `EuvDivider`.
    Divider {
        /// Renders a vertical divider when `true`, horizontal when `false`.
        #[serde(default)]
        vertical: bool,
    },
    /// Fixed empty spacing block in logical pixels.
    Spacer {
        /// Logical spacer extent in pixels.
        #[serde(default = "default_ai_dynamic_spacer_px")]
        size: f32,
    },
    /// Typographic heading (`level` in `1..=4`, supports template interpolation).
    Heading {
        /// Heading hierarchy level (`1..=4`).
        #[serde(default = "default_ai_dynamic_heading_level")]
        level: u8,
        /// Heading text or template.
        text: String,
    },
    /// Styled body, muted, bold, monospace, or inline-code text (supports template interpolation).
    Text {
        /// Text content or template.
        text: String,
        /// Typography style variant.
        #[serde(default)]
        style: AiDynamicTextStyle,
        /// Optional semantic tone tint.
        #[serde(default)]
        tone: AiDynamicTone,
    },
    /// Compact semantic status pill powered by `EuvBadge`.
    Badge {
        /// Badge label text or template.
        label: String,
        /// Semantic tone.
        #[serde(default)]
        tone: AiDynamicTone,
    },
    /// Semantic notification callout powered by `EuvAlert`.
    Alert {
        /// Alert heading text or template.
        title: String,
        /// Supporting alert description or template.
        #[serde(default)]
        description: String,
        /// Semantic tone.
        #[serde(default)]
        tone: AiDynamicTone,
    },
    /// KPI metric tile displaying label, primary value, optional delta, and semantic tone.
    Stat {
        /// KPI caption label.
        label: String,
        /// Primary displayed metric value or template.
        value: String,
        /// Optional trend or delta caption.
        #[serde(default)]
        delta: String,
        /// Semantic tone accent.
        #[serde(default)]
        tone: AiDynamicTone,
    },
    /// Reactive linear progress bar powered by `EuvProgress` and evaluated live from `value_expr`.
    Progress {
        /// Optional caption label rendered above the progress bar.
        #[serde(default)]
        label: String,
        /// Sandboxed numeric expression clamped to `0.0..=1.0`.
        value_expr: String,
        /// Displays a formatted percentage readout when `true`.
        #[serde(default = "default_ai_dynamic_true")]
        show_percent: bool,
    },
    /// Structured label-value metadata rows with live template interpolation.
    KeyValue {
        /// Ordered key-value entries.
        #[serde(default)]
        items: Vec<AiDynamicKeyValue>,
    },
    /// Workflow step progress indicator powered by `EuvSteps`.
    Steps {
        /// Ordered step labels.
        #[serde(default)]
        labels: Vec<String>,
        /// Expression evaluating to the 0-based active step index.
        #[serde(default)]
        active_expr: String,
    },
    /// Sortable, filterable, paginated table powered by `EuvDataGrid`.
    Table {
        /// Column header titles.
        #[serde(default)]
        columns: Vec<String>,
        /// Static row string matrix (used when `rows_key` is empty).
        #[serde(default)]
        rows: Vec<Vec<String>>,
        /// Optional reactive state key referencing a JSON array of arrays or objects.
        #[serde(default)]
        rows_key: String,
        /// Rows displayed per page (`8` by default).
        #[serde(default = "default_ai_dynamic_table_page_size")]
        page_size: usize,
    },
    /// Structured empty-state placeholder powered by `EuvEmpty`.
    Empty {
        /// Empty-state heading.
        title: String,
        /// Supporting explanation text.
        #[serde(default)]
        description: String,
    },
    /// GitHub-flavored Markdown document rendered via `EuvMarkdown`.
    Markdown {
        /// Markdown source or template.
        source: String,
    },
    /// Eva-themed syntax-highlighted code block rendered via `EuvCodeBlock`.
    CodeBlock {
        /// Source code content or template.
        code: String,
        /// Optional language tag (`"rust"`, `"json"`, `"typescript"`, etc.).
        #[serde(default)]
        language: String,
        /// Optional header filename label.
        #[serde(default)]
        filename: String,
    },
    /// Native vector Mermaid diagram rendered via `EuvMermaid`.
    Mermaid {
        /// Mermaid diagram source or template.
        source: String,
    },
    /// Native vector ECharts visualization rendered via `EuvEChart` (`Bar`, `Line`, or `Area`).
    Chart {
        /// Chart title heading.
        #[serde(default)]
        title: String,
        /// Visualization series style (`bar`, `line`, `area`).
        #[serde(default)]
        kind: AiDynamicChartKind,
        /// Ordered plotted data points (each supporting static `value` or reactive `value_expr`).
        #[serde(default)]
        data: Vec<AiDynamicChartDatum>,
        /// Logical viewport height in pixels.
        #[serde(default = "default_ai_dynamic_chart_h")]
        height: f32,
    },
    /// Embedded VS Code-style File Explorer powered by `EuvFileExplorer` and all 1,664 embedded icons.
    FileExplorer {
        /// Optional Explorer header title.
        #[serde(default)]
        title: String,
        /// Hierarchical file and folder nodes.
        #[serde(default)]
        nodes: Vec<AiDynamicFileNode>,
        /// Viewport height in logical pixels.
        #[serde(default = "default_ai_dynamic_explorer_h")]
        height: f32,
        /// Optional state key updated with the selected POSIX file path.
        #[serde(default)]
        state_key: String,
        /// Optional operations executed when a file or folder is selected.
        #[serde(default)]
        on_select: Vec<AiDynamicOp>,
    },
    /// Native WebView preview card with URL validation and one-click `OpenWebView` host dispatch.
    WebView {
        /// Preview card title.
        #[serde(default)]
        title: String,
        /// Target HTTP(S) URL or template.
        url: String,
        /// Optional supporting preview caption.
        #[serde(default)]
        description: String,
    },
    /// Interactive push button powered by `EuvButton` executing `on_click` operations.
    Button {
        /// Visible button label (supports template interpolation).
        label: String,
        /// Visual emphasis variant.
        #[serde(default)]
        variant: AiDynamicButtonVariant,
        /// Expands to fill available horizontal width when `true`.
        #[serde(default)]
        full_width: bool,
        /// Optional boolean expression disabling the button when truthy.
        #[serde(default)]
        disabled_expr: String,
        /// Operations executed sequentially when clicked.
        #[serde(default)]
        on_click: Vec<AiDynamicOp>,
    },
    /// Two-way bound text input powered by `EuvInput`.
    Input {
        /// State key storing the live input string.
        state_key: String,
        /// Input placeholder prompt.
        #[serde(default)]
        placeholder: String,
        /// Masks input characters when `true`.
        #[serde(default)]
        password: bool,
        /// Optional operations executed when the input value changes.
        #[serde(default)]
        on_change: Vec<AiDynamicOp>,
        /// Optional operations executed when the user presses Enter.
        #[serde(default)]
        on_submit: Vec<AiDynamicOp>,
    },
    /// Two-way bound boolean toggle switch powered by `EuvSwitch`.
    Switch {
        /// State key storing the boolean value.
        state_key: String,
        /// Label displayed beside the switch.
        label: String,
        /// Optional operations executed after toggling.
        #[serde(default)]
        on_change: Vec<AiDynamicOp>,
    },
    /// Two-way bound checkbox control powered by `EuvCheckbox`.
    Checkbox {
        /// State key storing the boolean value (optional when driven solely via `checked_expr` + `on_change`).
        #[serde(default)]
        state_key: String,
        /// Optional boolean expression overriding checked state (useful inside `Repeat` rows).
        #[serde(default)]
        checked_expr: String,
        /// Label displayed beside the checkbox.
        label: String,
        /// Optional operations executed when toggled.
        #[serde(default)]
        on_change: Vec<AiDynamicOp>,
    },
    /// Two-way bound numeric range slider powered by `EuvSlider`.
    Slider {
        /// State key storing the numeric slider value.
        state_key: String,
        /// Optional caption label rendered beside the live numeric readout.
        #[serde(default)]
        label: String,
        /// Minimum slider bound.
        #[serde(default)]
        min: f32,
        /// Maximum slider bound.
        #[serde(default = "default_ai_dynamic_slider_max")]
        max: f32,
        /// Quantization step increment (`> 0.0`).
        #[serde(default = "default_ai_dynamic_slider_step")]
        step: f32,
        /// Optional operations executed when the value changes.
        #[serde(default)]
        on_change: Vec<AiDynamicOp>,
    },
    /// Two-way bound dropdown selector powered by `EuvSelect`.
    Select {
        /// State key storing the selected option string or index.
        state_key: String,
        /// Optional field caption label.
        #[serde(default)]
        label: String,
        /// Ordered selectable option labels.
        #[serde(default)]
        options: Vec<String>,
        /// Optional operations executed when selection changes.
        #[serde(default)]
        on_change: Vec<AiDynamicOp>,
    },
    /// Two-way bound segmented control powered by `EuvSegmented`.
    Segmented {
        /// State key storing the selected option string or index.
        state_key: String,
        /// Ordered segmented option labels.
        #[serde(default)]
        options: Vec<String>,
        /// Optional operations executed when selection changes.
        #[serde(default)]
        on_change: Vec<AiDynamicOp>,
    },
    /// Live reactive conditional branching node evaluating `when_expr`.
    Conditional {
        /// Sandboxed boolean condition expression.
        when_expr: String,
        /// Nodes rendered when `when_expr` evaluates truthy.
        #[serde(default)]
        then_nodes: Vec<Self>,
        /// Nodes rendered when `when_expr` evaluates falsy.
        #[serde(default)]
        else_nodes: Vec<Self>,
    },
    /// Live reactive list repeater iterating over JSON array `state[items_key]`.
    Repeat {
        /// State key containing a JSON array of items.
        items_key: String,
        /// Loop variable name exposed in templates and expressions (`"item"` by default).
        #[serde(default = "default_ai_dynamic_item_var")]
        item_var: String,
        /// Loop index variable name exposed in templates and expressions (`"index"` by default).
        #[serde(default = "default_ai_dynamic_index_var")]
        index_var: String,
        /// Template nodes instantiated once per array item.
        #[serde(default)]
        template: Vec<Self>,
        /// Optional muted placeholder displayed when the array is empty.
        #[serde(default)]
        empty_text: String,
    },
    /// Arbitrary native-parity styled container supporting full `AiDynamicStyle`, reactive `style_expr`, and click handlers.
    Box {
        /// Declarative native `euv::Style` overrides.
        #[serde(default)]
        style: AiDynamicStyle,
        /// Optional expression evaluating to a JSON style override object at runtime.
        #[serde(default)]
        style_expr: String,
        /// Optional click operations executed when the box is pressed.
        #[serde(default)]
        on_click: Vec<AiDynamicOp>,
        /// Ordered child nodes.
        #[serde(default)]
        children: Vec<Self>,
    },
    /// Overlay Z-stack container (`Position::Relative`) letting children layer freely with absolute insets (for game HUDs and overlays).
    Stack {
        /// Declarative native `euv::Style` overrides for the stack container.
        #[serde(default)]
        style: AiDynamicStyle,
        /// Layered child nodes rendered in painter order.
        #[serde(default)]
        children: Vec<Self>,
    },
    /// Interactive 60fps GPU 2D `DisplayList` game and graphics canvas with pre-compiled scripts, held-key input, pointer/wheel events, and fullscreen portal.
    #[serde(rename = "canvas2d", alias = "canvas_2d", alias = "game_canvas")]
    Canvas2d {
        /// Canvas logical width in pixels.
        #[serde(default = "default_ai_dynamic_canvas_w")]
        width: f32,
        /// Canvas logical height in pixels.
        #[serde(default = "default_ai_dynamic_canvas_h")]
        height: f32,
        /// Optional hex or theme token background color.
        #[serde(default)]
        background: String,
        /// Optional static declarative 2D draw commands.
        #[serde(default)]
        commands: Vec<AiCanvasDrawCmd>,
        /// Optional sandboxed `AiDynamicScriptVm` draw script compiled once and executed every frame.
        #[serde(default)]
        draw_script: String,
        /// Optional named handler invoked once when the canvas mounts.
        #[serde(default)]
        on_mount_handler: String,
        /// Optional named handler invoked every `tick_ms` (`event.dt`, `event.time`, `event.frame`, `event.keys`, `event.pointer`).
        #[serde(default)]
        on_tick_handler: String,
        /// Tick interval in milliseconds (`0` disables timer; positive clamps to `16..=1000`).
        #[serde(default)]
        tick_ms: u32,
        /// Optional named handler invoked on both `KeyDown` and `KeyUp` (`event.key`, `event.down`, `event.keys`).
        #[serde(default)]
        on_key_handler: String,
        /// Optional named handler invoked on pointer press (`event.x`, `event.y`).
        #[serde(default)]
        on_pointer_down_handler: String,
        /// Optional named handler invoked on pointer move (`event.x`, `event.y`, `event.down`).
        #[serde(default)]
        on_pointer_move_handler: String,
        /// Optional named handler invoked on pointer release (`event.x`, `event.y`).
        #[serde(default)]
        on_pointer_up_handler: String,
        /// Optional named handler invoked on scroll wheel (`event.delta_x`, `event.delta_y`).
        #[serde(default)]
        on_wheel_handler: String,
        /// Renders Play/Pause, Reset, and touch D-pad controls beneath the canvas when `true`.
        #[serde(default)]
        interactive_controls: bool,
        /// Shows a native 1-click fullscreen portal toggle when `true`.
        #[serde(default = "default_ai_dynamic_true")]
        allow_fullscreen: bool,
    },
    /// Interactive 3D GPU lit scene viewport supporting declarative objects or 60fps `scene3d_*` scripts, orbit/zoom, raycast picking, and fullscreen.
    #[serde(rename = "viewport3d", alias = "viewport_3d", alias = "scene3d")]
    Viewport3d {
        /// Optional viewport heading title.
        #[serde(default)]
        title: String,
        /// Fallback single 3D primitive shape when `commands` and `draw_script` are empty.
        #[serde(default)]
        shape: AiScene3dShape,
        /// Optional hex accent color for fallback shape.
        #[serde(default)]
        accent_hex: String,
        /// Enables automatic idle orbit rotation when `true`.
        #[serde(default = "default_ai_dynamic_true")]
        auto_rotate: bool,
        /// Logical viewport height in pixels.
        #[serde(default = "default_ai_dynamic_s3d_h")]
        height: f32,
        /// Optional declarative 3D scene commands.
        #[serde(default)]
        commands: Vec<AiScene3dCmd>,
        /// Optional sandboxed `AiDynamicScriptVm` 3D scene script compiled once and evaluated every frame.
        #[serde(default)]
        draw_script: String,
        /// Optional named handler invoked every `tick_ms`.
        #[serde(default)]
        on_tick_handler: String,
        /// Tick interval in milliseconds (`0` disables script timer; positive clamps to `16..=1000`).
        #[serde(default)]
        tick_ms: u32,
        /// Optional named handler invoked on keyboard input.
        #[serde(default)]
        on_key_handler: String,
        /// Optional named handler invoked when clicking a 3D mesh (`event.object_id`, `event.x`, `event.y`).
        #[serde(default)]
        on_pick_handler: String,
        /// Shows a native 1-click fullscreen portal toggle when `true`.
        #[serde(default = "default_ai_dynamic_true")]
        allow_fullscreen: bool,
    },
    /// Declarative native `EuvModal` overlay bound to `state_key` or `open_expr`.
    Modal {
        /// Dialog title supporting template interpolation.
        #[serde(default)]
        title: String,
        /// Optional boolean state key controlling open state (cleared when dismissed).
        #[serde(default)]
        state_key: String,
        /// Optional boolean expression opening the modal when truthy.
        #[serde(default)]
        open_expr: String,
        /// Modal body child nodes.
        #[serde(default)]
        children: Vec<Self>,
    },
    /// Two-way bound multi-line textarea powered by `EuvTextarea`.
    Textarea {
        /// Reactive string state key.
        state_key: String,
        /// Placeholder prompt text.
        #[serde(default)]
        placeholder: String,
        /// Logical height in pixels.
        #[serde(default = "default_ai_dynamic_textarea_h")]
        height: f32,
        /// Optional operations executed on text change.
        #[serde(default)]
        on_change: Vec<AiDynamicOp>,
    },
    /// Two-way bound radio group powered by `EuvRadioGroup`.
    RadioGroup {
        /// Reactive state key storing selected option string or index.
        state_key: String,
        /// Optional group heading label.
        #[serde(default)]
        label: String,
        /// Selectable option labels.
        #[serde(default)]
        options: Vec<String>,
        /// Optional operations executed when selection changes.
        #[serde(default)]
        on_change: Vec<AiDynamicOp>,
    },
    /// Native syntax-highlighted code diff viewer powered by `EuvDiffViewer`.
    DiffViewer {
        /// Original revision header label.
        #[serde(default)]
        old_title: String,
        /// Modified revision header label.
        #[serde(default)]
        new_title: String,
        /// Original source text or template.
        old_text: String,
        /// Modified source text or template.
        new_text: String,
        /// Uses side-by-side layout when `true`.
        #[serde(default)]
        side_by_side: bool,
    },
    /// Native collapsible JSON tree inspector powered by `EuvJsonTree`.
    JsonTree {
        /// Optional inspector header title.
        #[serde(default)]
        title: String,
        /// Raw JSON string or template.
        source: String,
    },
    /// Circular initials avatar powered by `EuvAvatar`.
    Avatar {
        /// 1-2 character initials or template.
        initials: String,
        /// Diameter in logical pixels.
        #[serde(default = "default_ai_dynamic_avatar_sz")]
        size: f32,
    },
    /// Native vector activity spinner powered by `EuvSpinner`.
    Spinner {
        /// Diameter in logical pixels.
        #[serde(default = "default_ai_dynamic_spinner_sz")]
        size: f32,
        /// Optional caption displayed beside the spinner.
        #[serde(default)]
        label: String,
    },
    /// Native collapsible accordion powered by `EuvAccordion`.
    Accordion {
        /// Collapsible section items.
        #[serde(default)]
        items: Vec<AiDynamicAccordionItem>,
        /// Optional reactive numeric state key tracking the expanded index (`-1` when collapsed).
        #[serde(default)]
        state_key: String,
    },
    /// Native chronological vertical timeline powered by `EuvTimeline`.
    Timeline {
        /// Ordered chronological milestone entries.
        #[serde(default)]
        items: Vec<AiDynamicTimelineItem>,
    },
    /// Native interactive breadcrumb navigation trail powered by `EuvBreadcrumb`.
    Breadcrumb {
        /// Ordered trail segment labels.
        #[serde(default)]
        items: Vec<String>,
        /// Optional reactive numeric state key tracking the active segment index.
        #[serde(default)]
        state_key: String,
        /// Optional operations executed when a breadcrumb segment is selected.
        #[serde(default)]
        on_select: Vec<AiDynamicOp>,
    },
    /// Native incremental streaming Markdown block powered by `EuvStreamingMarkdown`.
    #[serde(rename = "streaming_markdown", alias = "stream_md")]
    StreamingMarkdown {
        /// Markdown source text or template interpolation string.
        text: String,
        /// Displays the live streaming caret when `true`.
        #[serde(default)]
        streaming: bool,
    },
    /// Native OS-consistent permission rationale prompt card powered by `EuvPermissionPrompt`.
    PermissionPrompt {
        /// Canonical permission category identifier (`"camera"`, `"microphone"`, `"notifications"`, etc.).
        permission: String,
        /// Optional heading override.
        #[serde(default)]
        title: String,
        /// Privacy rationale template string.
        #[serde(default)]
        rationale: String,
        /// Optional expression or template resolving to `"granted"`, `"denied"`, `"limited"`, `"restricted"`, or `"pending"`.
        #[serde(default)]
        status_expr: String,
        /// Optional confirmation button label override.
        #[serde(default)]
        allow_label: String,
        /// Optional decline button label override.
        #[serde(default)]
        deny_label: String,
        /// Operations executed when the user clicks Allow.
        #[serde(default)]
        on_allow: Vec<AiDynamicOp>,
        /// Operations executed when the user clicks Not Now.
        #[serde(default)]
        on_deny: Vec<AiDynamicOp>,
    },
}

/// Internal lexical token produced while parsing sandboxed `AiDynamicOp` and node expressions.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum AiDynamicExprToken {
    /// Numeric literal.
    Number(f64),
    /// String literal.
    Str(String),
    /// Boolean literal.
    Bool(bool),
    /// Null literal.
    Null,
    /// Identifier token.
    Ident(String),
    /// Property access dot (`.`).
    Dot,
    /// Argument separator comma (`,`).
    Comma,
    /// Left parenthesis (`(`).
    LParen,
    /// Right parenthesis (`)`).
    RParen,
    /// Left bracket (`[`).
    LBracket,
    /// Right bracket (`]`).
    RBracket,
    /// Left brace (`{`).
    LBrace,
    /// Right brace (`}`).
    RBrace,
    /// Ternary question mark (`?`).
    Question,
    /// Ternary colon (`:`).
    Colon,
    /// Addition or string concatenation (`+`).
    Plus,
    /// Subtraction or unary negation (`-`).
    Minus,
    /// Multiplication (`*`).
    Star,
    /// Division (`/`).
    Slash,
    /// Modulo (`%`).
    Percent,
    /// Equality (`==`).
    EqEq,
    /// Inequality (`!=`).
    NotEq,
    /// Less than (`<`).
    Lt,
    /// Less than or equal (`<=`).
    LtEq,
    /// Greater than (`>`).
    Gt,
    /// Greater than or equal (`>=`).
    GtEq,
    /// Logical AND (`&&`).
    AndAnd,
    /// Logical OR (`||`).
    OrOr,
    /// Logical NOT (`!`).
    Bang,
}
