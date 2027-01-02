/// Schema version number emitted by `ai_dynamic_ui_json_schema` and accepted by `AiDynamicSpec`.
pub const AI_DYNAMIC_SCHEMA_VERSION: u32 = 2;

/// Maximum permitted nesting depth for `AiDynamicNode` trees.
pub const AI_DYNAMIC_MAX_DEPTH: usize = 16;

/// Maximum permitted node count inside a single eagerly mounted partition of an `AiDynamicSpec`.
pub const AI_DYNAMIC_MAX_NODES: usize = 512;

/// Maximum permitted cumulative node count across all lazy partitions (`Tabs` panes and `Collapsible` branches) inside a single `AiDynamicSpec`.
pub const AI_DYNAMIC_MAX_TOTAL_PARTITIONED_NODES: usize = 4096;

/// Maximum permitted operation count inside a single event handler (`on_click`, `on_change`, `on_submit`, `on_select`).
pub const AI_DYNAMIC_MAX_OPS_PER_HANDLER: usize = 64;

/// Maximum permitted recursive expression evaluation depth.
pub const AI_DYNAMIC_MAX_EXPR_DEPTH: usize = 32;

/// Maximum permitted number of rendered iterations in a `Repeat` node to prevent runaway expansion.
pub const AI_DYNAMIC_MAX_REPEAT_ITEMS: usize = 256;

/// Maximum permitted column count in a `Grid` layout node.
pub const AI_DYNAMIC_MAX_GRID_COLS: usize = 6;

/// Default logical gap in pixels between sibling dynamic layout nodes.
pub const AI_DYNAMIC_DEFAULT_GAP: f32 = 10.0;

/// Default logical spacing size in pixels for `AiDynamicNode::Spacer`.
pub const AI_DYNAMIC_DEFAULT_SPACER_PX: f32 = 12.0;

/// Default column count for `AiDynamicNode::Grid`.
pub const AI_DYNAMIC_DEFAULT_GRID_COLS: usize = 2;

/// Default maximum height in logical pixels for `AiDynamicNode::Scroll`.
pub const AI_DYNAMIC_DEFAULT_SCROLL_MAX_H: f32 = 320.0;

/// Default chart height in logical pixels for `AiDynamicNode::Chart`.
pub const AI_DYNAMIC_DEFAULT_CHART_H: f32 = 260.0;

/// Default file explorer height in logical pixels for `AiDynamicNode::FileExplorer`.
pub const AI_DYNAMIC_DEFAULT_EXPLORER_H: f32 = 240.0;

/// Default heading level (`1..=4`) for `AiDynamicNode::Heading`.
pub const AI_DYNAMIC_DEFAULT_HEADING_LEVEL: u8 = 2;

/// Default slider upper bound for `AiDynamicNode::Slider`.
pub const AI_DYNAMIC_DEFAULT_SLIDER_MAX: f32 = 100.0;

/// Default slider step increment for `AiDynamicNode::Slider`.
pub const AI_DYNAMIC_DEFAULT_SLIDER_STEP: f32 = 1.0;

/// Default numeric increment delta for `AiDynamicOp::Increment`.
pub const AI_DYNAMIC_DEFAULT_INCREMENT: f64 = 1.0;

/// Default page size for `AiDynamicNode::Table` backed by `EuvDataGrid`.
pub const AI_DYNAMIC_DEFAULT_TABLE_PAGE_SIZE: usize = 8;

/// Default item variable name bound inside `AiDynamicNode::Repeat`.
pub const AI_DYNAMIC_DEFAULT_ITEM_VAR: &str = "item";

/// Default index variable name bound inside `AiDynamicNode::Repeat`.
pub const AI_DYNAMIC_DEFAULT_INDEX_VAR: &str = "index";

/// Default maximum iteration cap for `AiDynamicOp::While`.
pub const AI_DYNAMIC_DEFAULT_WHILE_MAX: usize = 256;

/// Default logical height in pixels for `AiDynamicNode::Textarea`.
pub const AI_DYNAMIC_DEFAULT_TEXTAREA_H: f32 = 96.0;

/// Default logical diameter in pixels for `AiDynamicNode::Avatar`.
pub const AI_DYNAMIC_DEFAULT_AVATAR_SZ: f32 = 36.0;

/// Default logical diameter in pixels for `AiDynamicNode::Spinner`.
pub const AI_DYNAMIC_DEFAULT_SPINNER_SZ: f32 = 22.0;

/// Default duration in milliseconds for `AiDynamicOp::PlayTone`.
pub const AI_DYNAMIC_DEFAULT_TONE_MS: u32 = 120;

/// Default audio playback volume in `0.0..=1.0`.
pub const AI_DYNAMIC_DEFAULT_SOUND_VOL: f32 = 0.8;

/// Maximum cached tokenized expression entries retained per thread.
pub const AI_DYNAMIC_EXPR_CACHE_CAPACITY: usize = 512;

/// Reserved state key updated by `AiDynamicOp::Navigate` for multi-view dynamic specs.
pub const AI_DYNAMIC_ROUTE_STATE_KEY: &str = "__route";

/// Concise machine-readable LLM prompt contract describing the `euv-ui` AI Dynamic UI v2 schema and OpenUI-Lang streaming syntax.
pub const AI_DYNAMIC_PROMPT_CONTRACT: &str = r#"Output either a zero-JSON OpenUI-Lang program (`root = Column([...])`) OR a JSON object matching the euv-ui AiDynamicSpec v1/v2 schema:
{
  "version": 2,
  "title": "Short app or game title",
  "subtitle": "Optional subtitle",
  "initial_state": { "key": "value" },
  "on_mount": [ { "op": "run_script", "code": "..." } ],
  "handlers": { "tick": [ { "op": "run_script", "code": "..." } ] },
  "root": { "type": "column", "children": [...] }
}
Supported node types (50):
- Layout: box (full native style + grid_template + col_span + position sticky + align baseline + spring_preset + style_expr + on_click), stack (Z-overlay absolute positioning), column, row (optional dir: "rtl"|"ltr"|locale), grid (columns 1..=6 or CSS template "220px 1fr 2fr" / "minmax(160px, 1fr) 2fr", optional dir), card, tabs, collapsible, accordion, scroll, divider, spacer, modal
- Display: heading (level 1..=4), text (style: body|muted|bold|mono|code), badge, alert, stat, progress (value_expr 0..=1), key_value, steps (active_expr), timeline, breadcrumb, table, empty, avatar, spinner, permission_prompt (permission, title, rationale, status_expr, allow_label, deny_label, on_allow, on_deny)
- Rich: markdown, streaming_markdown, code_block, diff_viewer, json_tree, mermaid, chart (bar|line|area), file_explorer, web_view
- Graphics & 60-240Hz Games: canvas2d (GameCanvas with pre-compiled draw_script, on_mount_handler, on_tick_handler, tick_ms 4..=1000 with fixed_dt/alpha/fps, on_key_handler with held event.keys, pointer down/move/up, wheel, controls, fullscreen), viewport3d (Scene3d with PBR metallic/roughness/emissive meshes, multi-point lights, fog, contact shadows, camera/light/grid/orbit/zoom/pick/tick/fullscreen)
- Interactive: button (on_click ops), input (state_key, on_submit), textarea, switch, checkbox, radio_group, slider, select, segmented
- Control Flow: conditional (when_expr, then_nodes, else_nodes), repeat (items_key, item_var, index_var, template, empty_text)
Supported ops (32, tag "op"):
set_state, toggle_state, increment, eval_expr, append_item, remove_item, update_item_field, toggle_item_field, filter_items, reset_state, if, toast, copy_text, open_web_view, close_web_view, emit_action, run_script, call_handler, set_path, for_each, while, map_items, sort_items, play_sound, play_tone, send_prompt, navigate, emit_bus, send_notification, haptic, request_permission, http_fetch.
Script VM (`run_script` / `draw_script`) supports user-defined `fn name(a, b) { ... }`, arrow lambdas (`x => expr`, `(a, b) => expr`), `let`, `if/else`, `match`, `try/catch/throw`, `while`, `for i in 0..n`, `for x in arr`, ternary `a ? b : c`, `??`, method calls (`arr.push(x)`, `arr.len()`, `arr.map(fn)`, `arr.filter(fn)`, `arr.reduce(fn, init)`, `arr.find(fn)`, `arr.some(fn)`, `arr.every(fn)`), cross-component event bus (`bus_emit`, `bus_last`, `bus_topics`), full math + `noise2d`, physics & particles (`ray_sphere_hit`, `ray_aabb_hit`, `resolve_circle_collision`, `particle_burst`, `step_particles`, `draw_particles`), 2D DisplayList (`clear`, `rect`, `rect_stroke`, `gradient_rect`, `radial_gradient`, `conic_gradient`, `shadow`, `circle`, `circle_stroke`, `ellipse`, `triangle`, `polygon`, `polyline`, `line`, `dashed_line`, `arc`, `text`, `grid`, `sprite_grid`, `clip_rect`, `clip_rounded`, `pop_clip`), 3D Scene (`scene3d_sky`, `scene3d_camera`, `scene3d_light`, `scene3d_point_light`, `scene3d_fog`, `scene3d_shadow_plane`, `scene3d_grid`, `scene3d_mesh`, `scene3d_pbr_mesh`, `scene3d_line`, `scene3d_text`), and audio (`play_sound`, `play_tone`), and i18n (`is_rtl`, `plural_category`, `format_number`, `format_currency`).
Limits: max depth 16, max nodes 512 per partition (4096 across lazy Tabs/Collapsible partitions), max 64 ops per handler, 250k script fuel steps."#;

pub(crate) const AI_DYNAMIC_ERR_EMPTY: &str = "AI dynamic UI input is empty";
pub(crate) const AI_DYNAMIC_OP_CLASSIFY_MAX_DEPTH: usize = 8;
pub(crate) const AI_DYNAMIC_STREAM_ENTER_SECS: f32 = 0.16;
pub(crate) const AI_DYNAMIC_STREAM_ENTER_Y_OFFSET: f32 = 6.0;
pub(crate) const AI_DYNAMIC_ERR_NOT_OBJECT: &str =
    "AI dynamic UI root payload must be a JSON object";
pub(crate) const AI_DYNAMIC_ERR_DEPTH_LIMIT: &str =
    "AI dynamic UI node tree exceeded maximum depth limit (16)";
pub(crate) const AI_DYNAMIC_ERR_NODE_LIMIT: &str =
    "AI dynamic UI node tree exceeded maximum node count limit (512)";
pub(crate) const AI_DYNAMIC_ERR_TOTAL_NODE_LIMIT: &str =
    "AI dynamic UI partitioned node tree exceeded maximum total node limit (4096)";
pub(crate) const AI_DYNAMIC_ERR_HTTP_METHOD: &str =
    "HTTP fetch method must be one of GET, POST, PUT, PATCH, DELETE, HEAD";
pub(crate) const AI_DYNAMIC_ERR_OPS_LIMIT: &str =
    "AI dynamic UI event handler exceeded maximum operation count limit (64)";
pub(crate) const AI_DYNAMIC_ERR_INVALID_URL: &str =
    "WebView URL must start with http:// or https://";
pub(crate) const AI_DYNAMIC_EMPTY_SPEC_TITLE: &str = "Awaiting Dynamic UI Specification";
pub(crate) const AI_DYNAMIC_EMPTY_SPEC_DESC: &str = "Provide a valid JSON AiDynamicSpec payload or stream tokens to render native euv-ui components live.";
pub(crate) const AI_DYNAMIC_STREAMING_BADGE: &str = "Streaming Live";
pub(crate) const AI_DYNAMIC_WEBVIEW_OPEN_BTN: &str = "Open WebView";
pub(crate) const AI_DYNAMIC_WEBVIEW_CLOSE_BTN: &str = "Close";
pub(crate) const AI_DYNAMIC_WEBVIEW_DEFAULT_TITLE: &str = "Web Preview";
pub(crate) const AI_DYNAMIC_WEBVIEW_OPENED_PREFIX: &str = "Opened WebView:";
pub(crate) const AI_DYNAMIC_WEBVIEW_CLOSED_MSG: &str = "Closed WebView preview";
pub(crate) const AI_DYNAMIC_COPIED_PREFIX: &str = "Copied to clipboard:";
pub(crate) const AI_DYNAMIC_DISMISS_LABEL: &str = "Dismiss";
pub(crate) const AI_DYNAMIC_CHART_DEFAULT_SERIES: &str = "Value";
pub(crate) const AI_DYNAMIC_KEY_VERSION: &str = "version";
pub(crate) const AI_DYNAMIC_KEY_TITLE: &str = "title";
pub(crate) const AI_DYNAMIC_KEY_SUBTITLE: &str = "subtitle";
pub(crate) const AI_DYNAMIC_KEY_INITIAL_STATE: &str = "initial_state";
pub(crate) const AI_DYNAMIC_KEY_STATE: &str = "state";
pub(crate) const AI_DYNAMIC_KEY_ROOT: &str = "root";
pub(crate) const AI_DYNAMIC_KEY_SPEC: &str = "spec";
pub(crate) const AI_DYNAMIC_KEY_UI: &str = "ui";
pub(crate) const AI_DYNAMIC_KEY_TYPE: &str = "type";
pub(crate) const AI_DYNAMIC_KEY_KIND: &str = "kind";
pub(crate) const AI_DYNAMIC_KEY_COMPONENT: &str = "component";
pub(crate) const AI_DYNAMIC_KEY_OP: &str = "op";
pub(crate) const AI_DYNAMIC_KEY_ACTION: &str = "action";
pub(crate) const AI_DYNAMIC_KEY_CHILDREN: &str = "children";
pub(crate) const AI_DYNAMIC_KEY_THEN_NODES: &str = "then_nodes";
pub(crate) const AI_DYNAMIC_KEY_ELSE_NODES: &str = "else_nodes";
pub(crate) const AI_DYNAMIC_KEY_TEMPLATE: &str = "template";
pub(crate) const AI_DYNAMIC_KEY_TABS: &str = "tabs";
pub(crate) const AI_DYNAMIC_KEY_ON_CLICK: &str = "on_click";
pub(crate) const AI_DYNAMIC_KEY_ON_CHANGE: &str = "on_change";
pub(crate) const AI_DYNAMIC_KEY_ON_SUBMIT: &str = "on_submit";
pub(crate) const AI_DYNAMIC_KEY_ON_SELECT: &str = "on_select";
pub(crate) const AI_DYNAMIC_KEY_THEN_OPS: &str = "then_ops";
pub(crate) const AI_DYNAMIC_KEY_ELSE_OPS: &str = "else_ops";
pub(crate) const AI_DYNAMIC_FENCE_PREFIX: &str = "```";
pub(crate) const AI_DYNAMIC_URL_HTTP: &str = "http://";
pub(crate) const AI_DYNAMIC_URL_HTTPS: &str = "https://";
pub(crate) const AI_DYNAMIC_TEMPLATE_OPEN: &str = "{{";
pub(crate) const AI_DYNAMIC_TEMPLATE_CLOSE: &str = "}}";
pub(crate) const AI_DYNAMIC_ALIAS_COLUMN: &str = "column";
pub(crate) const AI_DYNAMIC_ALIAS_ROW: &str = "row";
pub(crate) const AI_DYNAMIC_ALIAS_BUTTON: &str = "button";
pub(crate) const AI_DYNAMIC_ALIAS_WEB_VIEW: &str = "web_view";
pub(crate) const AI_DYNAMIC_ALIAS_REPEAT: &str = "repeat";
pub(crate) const AI_DYNAMIC_ALIAS_CONDITIONAL: &str = "conditional";
pub(crate) const AI_DYNAMIC_ALIAS_CODE_BLOCK: &str = "code_block";
pub(crate) const AI_DYNAMIC_ALIAS_FILE_EXPLORER: &str = "file_explorer";
pub(crate) const AI_DYNAMIC_ALIAS_KEY_VALUE: &str = "key_value";
pub(crate) const AI_DYNAMIC_ALIAS_OPEN_WEB_VIEW: &str = "open_web_view";
pub(crate) const AI_DYNAMIC_ALIAS_CLOSE_WEB_VIEW: &str = "close_web_view";
pub(crate) const AI_DYNAMIC_KW_TRUE: &str = "true";
pub(crate) const AI_DYNAMIC_KW_FALSE: &str = "false";
pub(crate) const AI_DYNAMIC_KW_NULL: &str = "null";
pub(crate) const AI_DYNAMIC_FN_LEN: &str = "len";
pub(crate) const AI_DYNAMIC_FN_ROUND: &str = "round";
pub(crate) const AI_DYNAMIC_FN_FLOOR: &str = "floor";
pub(crate) const AI_DYNAMIC_FN_CEIL: &str = "ceil";
pub(crate) const AI_DYNAMIC_FN_ABS: &str = "abs";
pub(crate) const AI_DYNAMIC_FN_MIN: &str = "min";
pub(crate) const AI_DYNAMIC_FN_MAX: &str = "max";
pub(crate) const AI_DYNAMIC_FN_UPPER: &str = "upper";
pub(crate) const AI_DYNAMIC_FN_LOWER: &str = "lower";
pub(crate) const AI_DYNAMIC_FN_TRIM: &str = "trim";
pub(crate) const AI_DYNAMIC_FN_CONTAINS: &str = "contains";
pub(crate) const AI_DYNAMIC_FN_COUNT_WHERE: &str = "count_where";
pub(crate) const AI_DYNAMIC_FN_STR: &str = "str";
pub(crate) const AI_DYNAMIC_FN_NUM: &str = "num";
pub(crate) const AI_DYNAMIC_OP_SET_STATE: &str = "set_state";
pub(crate) const AI_DYNAMIC_OP_TOGGLE_STATE: &str = "toggle_state";
pub(crate) const AI_DYNAMIC_OP_INCREMENT: &str = "increment";
pub(crate) const AI_DYNAMIC_OP_EVAL_EXPR: &str = "eval_expr";
pub(crate) const AI_DYNAMIC_OP_APPEND_ITEM: &str = "append_item";
pub(crate) const AI_DYNAMIC_OP_REMOVE_ITEM: &str = "remove_item";
pub(crate) const AI_DYNAMIC_OP_UPDATE_ITEM_FIELD: &str = "update_item_field";
pub(crate) const AI_DYNAMIC_OP_TOGGLE_ITEM_FIELD: &str = "toggle_item_field";
pub(crate) const AI_DYNAMIC_OP_FILTER_ITEMS: &str = "filter_items";
pub(crate) const AI_DYNAMIC_OP_RESET_STATE: &str = "reset_state";
pub(crate) const AI_DYNAMIC_OP_TOAST: &str = "toast";
pub(crate) const AI_DYNAMIC_OP_COPY_TEXT: &str = "copy_text";
pub(crate) const AI_DYNAMIC_OP_EMIT_ACTION: &str = "emit_action";
pub(crate) const AI_DYNAMIC_ALIAS_STAT: &str = "stat";
pub(crate) const AI_DYNAMIC_ALIAS_ALERT: &str = "alert";
pub(crate) const AI_DYNAMIC_ALIAS_DIVIDER: &str = "divider";
pub(crate) const AI_DYNAMIC_ALIAS_SWITCH: &str = "switch";
pub(crate) const AI_DYNAMIC_ALIAS_SELECT: &str = "select";
pub(crate) const AI_DYNAMIC_ALIAS_MERMAID: &str = "mermaid";
pub(crate) const AI_DYNAMIC_ALIAS_TABLE: &str = "table";
pub(crate) const AI_DYNAMIC_ALIAS_VSTACK: &str = "vstack";
pub(crate) const AI_DYNAMIC_ALIAS_VBOX: &str = "vbox";
pub(crate) const AI_DYNAMIC_ALIAS_STACK: &str = "stack";
pub(crate) const AI_DYNAMIC_ALIAS_HSTACK: &str = "hstack";
pub(crate) const AI_DYNAMIC_ALIAS_HBOX: &str = "hbox";
pub(crate) const AI_DYNAMIC_ALIAS_WEBVIEW: &str = "webview";
pub(crate) const AI_DYNAMIC_ALIAS_LIST: &str = "list";
pub(crate) const AI_DYNAMIC_ALIAS_FOR_EACH: &str = "for_each";
pub(crate) const AI_DYNAMIC_ALIAS_LOOP: &str = "loop";
pub(crate) const AI_DYNAMIC_ALIAS_WHEN: &str = "when";
pub(crate) const AI_DYNAMIC_ALIAS_BRANCH: &str = "branch";
pub(crate) const AI_DYNAMIC_ALIAS_CODE: &str = "code";
pub(crate) const AI_DYNAMIC_ALIAS_EXPLORER: &str = "explorer";
pub(crate) const AI_DYNAMIC_ALIAS_FILE_TREE: &str = "file_tree";
pub(crate) const AI_DYNAMIC_ALIAS_FILES: &str = "files";
pub(crate) const AI_DYNAMIC_ALIAS_KEY_VALUES: &str = "key_values";
pub(crate) const AI_DYNAMIC_ALIAS_METRIC: &str = "metric";
pub(crate) const AI_DYNAMIC_ALIAS_CALLOUT: &str = "callout";
pub(crate) const AI_DYNAMIC_ALIAS_SEPARATOR: &str = "separator";
pub(crate) const AI_DYNAMIC_ALIAS_TOGGLE: &str = "toggle";
pub(crate) const AI_DYNAMIC_ALIAS_DROPDOWN: &str = "dropdown";
pub(crate) const AI_DYNAMIC_ALIAS_DIAGRAM: &str = "diagram";
pub(crate) const AI_DYNAMIC_ALIAS_DATA_TABLE: &str = "data_table";
pub(crate) const AI_DYNAMIC_ALIAS_GRID_TABLE: &str = "grid_table";
pub(crate) const AI_DYNAMIC_ALIAS_EVAL: &str = "eval";
pub(crate) const AI_DYNAMIC_ALIAS_COMPUTE: &str = "compute";
pub(crate) const AI_DYNAMIC_ALIAS_PUSH: &str = "push";
pub(crate) const AI_DYNAMIC_ALIAS_APPEND: &str = "append";
pub(crate) const AI_DYNAMIC_ALIAS_REMOVE: &str = "remove";
pub(crate) const AI_DYNAMIC_ALIAS_DELETE_ITEM: &str = "delete_item";
pub(crate) const AI_DYNAMIC_ALIAS_UPDATE_ITEM: &str = "update_item";
pub(crate) const AI_DYNAMIC_ALIAS_TOGGLE_ITEM: &str = "toggle_item";
pub(crate) const AI_DYNAMIC_ALIAS_FILTER: &str = "filter";
pub(crate) const AI_DYNAMIC_ALIAS_RESET: &str = "reset";
pub(crate) const AI_DYNAMIC_ALIAS_NOTIFY: &str = "notify";
pub(crate) const AI_DYNAMIC_ALIAS_COPY: &str = "copy";
pub(crate) const AI_DYNAMIC_ALIAS_OPEN_WEBVIEW: &str = "open_webview";
pub(crate) const AI_DYNAMIC_ALIAS_CLOSE_WEBVIEW: &str = "close_webview";
pub(crate) const AI_DYNAMIC_ALIAS_EMIT: &str = "emit";
pub(crate) const AI_DYNAMIC_ALIAS_DISPATCH: &str = "dispatch";
pub(crate) const AI_DYNAMIC_STEP_FALLBACK: &str = "Step";
pub(crate) const AI_DYNAMIC_SCHEMA_OBJ: &str = "object";
pub(crate) const AI_DYNAMIC_SCHEMA_STR: &str = "string";
pub(crate) const AI_DYNAMIC_SCHEMA_INT: &str = "integer";
pub(crate) const AI_DYNAMIC_SCHEMA_ARR: &str = "array";
pub(crate) const AI_DYNAMIC_SCHEMA_NODE_REF: &str = "#/$defs/AiDynamicNode";
pub(crate) const AI_DYNAMIC_SCHEMA_OP_REF: &str = "#/$defs/AiDynamicOp";
pub(crate) const AI_DYNAMIC_KEY_DEFS: &str = "$defs";
pub(crate) const AI_DYNAMIC_KEY_SCHEMA: &str = "$schema";
pub(crate) const AI_DYNAMIC_KEY_DESC: &str = "description";
pub(crate) const AI_DYNAMIC_KEY_PROPS: &str = "properties";
pub(crate) const AI_DYNAMIC_KEY_REQUIRED: &str = "required";
pub(crate) const AI_DYNAMIC_KEY_ENUM: &str = "enum";
pub(crate) const AI_DYNAMIC_KEY_REF: &str = "$ref";
pub(crate) const AI_DYNAMIC_KEY_ITEMS: &str = "items";
pub(crate) const AI_DYNAMIC_KEY_MINIMUM: &str = "minimum";
pub(crate) const AI_DYNAMIC_KEY_MAXIMUM: &str = "maximum";
pub(crate) const AI_DYNAMIC_KEY_DEFAULT: &str = "default";
pub(crate) const AI_DYNAMIC_KEY_ADD_PROPS: &str = "additionalProperties";
pub(crate) const AI_DYNAMIC_NODE_DEF_NAME: &str = "AiDynamicNode";
pub(crate) const AI_DYNAMIC_OP_DEF_NAME: &str = "AiDynamicOp";
pub(crate) const AI_DYNAMIC_NODE_TYPES: &[&str] = &[
    "box",
    "stack",
    "column",
    "row",
    "grid",
    "card",
    "tabs",
    "collapsible",
    "scroll",
    "divider",
    "spacer",
    "modal",
    "heading",
    "text",
    "badge",
    "alert",
    "stat",
    "progress",
    "key_value",
    "steps",
    "table",
    "empty",
    "avatar",
    "spinner",
    "markdown",
    "code_block",
    "diff_viewer",
    "json_tree",
    "mermaid",
    "chart",
    "file_explorer",
    "web_view",
    "canvas2d",
    "viewport3d",
    "button",
    "input",
    "textarea",
    "switch",
    "checkbox",
    "radio_group",
    "slider",
    "select",
    "segmented",
    "conditional",
    "repeat",
    "accordion",
    "timeline",
    "breadcrumb",
    "streaming_markdown",
    "permission_prompt",
];
pub(crate) const AI_DYNAMIC_OP_TYPES: &[&str] = &[
    "set_state",
    "toggle_state",
    "increment",
    "eval_expr",
    "append_item",
    "remove_item",
    "update_item_field",
    "toggle_item_field",
    "filter_items",
    "reset_state",
    "if",
    "toast",
    "copy_text",
    "open_web_view",
    "close_web_view",
    "emit_action",
    "run_script",
    "call_handler",
    "set_path",
    "for_each",
    "while",
    "map_items",
    "sort_items",
    "play_sound",
    "play_tone",
    "send_prompt",
    "navigate",
    "emit_bus",
    "send_notification",
    "haptic",
    "request_permission",
    "http_fetch",
];
pub(crate) const AI_DYNAMIC_KEY_HANDLERS: &str = "handlers";
pub(crate) const AI_DYNAMIC_KEY_ON_MOUNT: &str = "on_mount";
pub(crate) const AI_DYNAMIC_ALIAS_BOX: &str = "box";
pub(crate) const AI_DYNAMIC_ALIAS_CANVAS2D: &str = "canvas2d";
pub(crate) const AI_DYNAMIC_ALIAS_VIEWPORT3D: &str = "viewport3d";
pub(crate) const AI_DYNAMIC_ALIAS_MODAL: &str = "modal";
pub(crate) const AI_DYNAMIC_ALIAS_RADIO_GROUP: &str = "radio_group";
pub(crate) const AI_DYNAMIC_ALIAS_DIFF_VIEWER: &str = "diff_viewer";
pub(crate) const AI_DYNAMIC_ALIAS_JSON_TREE: &str = "json_tree";
pub(crate) const AI_DYNAMIC_OP_RUN_SCRIPT: &str = "run_script";
pub(crate) const AI_DYNAMIC_OP_CALL_HANDLER: &str = "call_handler";
pub(crate) const AI_DYNAMIC_OP_FOR_EACH: &str = "for_each";
pub(crate) const AI_DYNAMIC_OP_MAP_ITEMS: &str = "map_items";
pub(crate) const AI_DYNAMIC_OP_SORT_ITEMS: &str = "sort_items";
pub(crate) const AI_DYNAMIC_OP_PLAY_SOUND: &str = "play_sound";
pub(crate) const AI_DYNAMIC_OP_PLAY_TONE: &str = "play_tone";
pub(crate) const AI_DYNAMIC_OP_SEND_PROMPT: &str = "send_prompt";
pub(crate) const AI_DYNAMIC_OP_EMIT_BUS: &str = "emit_bus";
pub(crate) const AI_DYNAMIC_OP_HTTP_FETCH: &str = "http_fetch";
pub(crate) const AI_DYNAMIC_ALIAS_FETCH: &str = "fetch";
pub(crate) const AI_DYNAMIC_HTTP_METHOD_GET: &str = "GET";
pub(crate) const AI_DYNAMIC_DIAG_CODE_PARSE: &str = "E_SPEC_PARSE";
pub(crate) const AI_DYNAMIC_DIAG_LINE_PREFIX: &str = "Line";
pub(crate) const AI_DYNAMIC_HUD_POLICY_STRICT: &str = "Strict Sandbox";
pub(crate) const AI_DYNAMIC_HUD_POLICY_SANDBOX: &str = "Sandboxed";
pub(crate) const AI_DYNAMIC_HUD_ZERO_FAULTS: &str = "0 faults";
pub(crate) const AI_DYNAMIC_DIAG_HINT_POLICY: &str =
    "Blocked by active AiDynamicSandboxPolicy capability guard.";
pub(crate) const AI_DYNAMIC_DIAG_HINT_QUOTA: &str =
    "Halted safely to preserve frame budget and memory bounds.";
pub(crate) const AI_DYNAMIC_DEFAULT_OLD_TITLE: &str = "Before";
pub(crate) const AI_DYNAMIC_DEFAULT_NEW_TITLE: &str = "After";
pub(crate) const AI_DYNAMIC_DEFAULT_MODAL_TITLE: &str = "Dialog";
pub(crate) const AI_DYNAMIC_GIT_MODIFIED: &str = "modified";
pub(crate) const AI_DYNAMIC_GIT_ADDED: &str = "added";
pub(crate) const AI_DYNAMIC_GIT_UNTRACKED: &str = "untracked";
pub(crate) const AI_DYNAMIC_GIT_DELETED: &str = "deleted";
pub(crate) const AI_DYNAMIC_GIT_RENAMED: &str = "renamed";
pub(crate) const AI_DYNAMIC_GIT_IGNORED: &str = "ignored";
pub(crate) const AI_DYNAMIC_GIT_CONFLICT: &str = "conflict";
pub(crate) const AI_DYNAMIC_GIT_STAGED: &str = "staged";
pub(crate) const AI_DYNAMIC_SCHEMA_DRAFT: &str = "https://json-schema.org/draft/2020-12/schema";
pub(crate) const AI_DYNAMIC_SCHEMA_TITLE: &str = "AiDynamicSpec";
pub(crate) const AI_DYNAMIC_SCHEMA_DESC: &str =
    "Declarative reactive UI specification rendered natively by euv-ui EuvAiDynamicUi.";
pub(crate) const AI_DYNAMIC_EXPLORER_DEFAULT_TITLE: &str = "WORKSPACE";
pub(crate) const AI_DYNAMIC_TABLE_COL_PREFIX: &str = "col_";
