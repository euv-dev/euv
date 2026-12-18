/// Version identifier for the euv AI Runtime & Layout Introspection Schema v1 protocol.
pub const AI_SCHEMA_PROTOCOL_VERSION: &str = "euv.ai.schema.v1";

/// Version identifier for the euv AI Runtime & Layout Introspection Schema v2 protocol.
pub const AI_SCHEMA_V2_PROTOCOL_VERSION: &str = "euv.ai.schema.v2";

/// Canonical redaction marker replacing sensitive input or secret-keyed node content in AI snapshots.
pub const AI_SCHEMA_REDACTED_VALUE: &str = "[REDACTED]";

/// Canonical same-frame capture source identifier for CPU software framebuffer capture.
pub const AI_CAPTURE_SOURCE_SOFTWARE_BUFFER: &str = "software_buffer";

/// Canonical same-frame capture source identifier for GPU readback capture.
pub const AI_CAPTURE_SOURCE_GPU_READBACK: &str = "gpu_readback";

/// Canonical same-frame capture source identifier for OS window capture.
pub const AI_CAPTURE_SOURCE_OS_WINDOW: &str = "os_window";

/// Canonical same-frame capture source identifier when frame pixels cannot be verified synchronized.
pub const AI_CAPTURE_SOURCE_UNSYNCED: &str = "unsynced";

/// Actionability check result code indicating the target node is unique, visible, enabled, and receives hit-testing.
pub const AI_ACTIONABILITY_OK: &str = "OK";

/// Actionability check result code indicating zero visible nodes matched the locator.
pub const AI_ACTIONABILITY_NOT_FOUND: &str = "LOCATOR_NOT_FOUND";

/// Actionability check result code indicating more than one visible node matched the locator.
pub const AI_ACTIONABILITY_AMBIGUOUS: &str = "AMBIGUOUS_LOCATOR";

/// Actionability check result code indicating the target node is disabled.
pub const AI_ACTIONABILITY_DISABLED: &str = "DISABLED";

/// Actionability check result code indicating another layer or node occludes the target hit-test point.
pub const AI_ACTIONABILITY_OCCLUDED: &str = "OCCLUDED";

/// Actionability check result code indicating the target node is unmeasured without valid layout geometry.
pub const AI_ACTIONABILITY_UNMEASURED: &str = "UNMEASURED";

/// Formal JSON Schema specification describing `AiSchemaRequest`, `AiSchemaResponse`, and `AiRuntimeSnapshot`.
pub const AI_SCHEMA_JSON_SPEC: &str = r#"{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "title": "euv AI Runtime & Layout Schema v1/v2",
  "protocol": "euv.ai.schema.v1",
  "supportedProtocols": ["euv.ai.schema.v1", "euv.ai.schema.v2"],
  "devOnly": true,
  "httpEndpoints": [
    "GET /schema",
    "GET /ai/schema",
    "GET /snapshot",
    "GET /ai/snapshot",
    "GET /ai/snapshot/v2",
    "GET /ai/observation",
    "GET /ai/a11y",
    "GET /ai/health",
    "POST /query",
    "POST /ai/query",
    "POST /ai/action",
    "GET /ai/config",
    "POST /ai/config",
    "POST /ai/batch",
    "POST /ai/script",
    "POST /ai/e2e",
    "GET /ai/diagnostics",
    "GET /ai/hit-test",
    "POST /ai/hit-test",
    "GET /ai/anomalies"
  ],
  "requests": [
    { "op": "DescribeSchema" },
    { "op": "Snapshot", "include_layout_tree": true },
    { "op": "SnapshotV2", "include_layout_tree": true, "include_rgba_hash": false },
    { "op": "AccessibilityTree" },
    { "op": "GetConfig", "keys": [] },
    { "op": "QueryNodes", "selector": { "type": "ByText", "value": "Overview" } },
    { "op": "QueryNodesProjected", "selector": { "type": "ByComponentKey", "value": "OrderRow" }, "fields": ["test_id", "row_key", "screen_bounds"], "offset": 0, "limit": 20 },
    { "op": "QuerySubtree", "root_selector": { "type": "ByTestId", "value": "orders.list" }, "max_depth": 3, "fields": [] },
    { "op": "QueryDelta", "since_revision": 1, "fields": [] },
    { "op": "CheckActionable", "selector": { "type": "ByTestId", "value": "orders.editor.save" } },
    { "op": "HitTest", "x": 100.0, "y": 108.0 },
    { "op": "ExplainHitTest", "x": 100.0, "y": 108.0, "selector": null },
    { "op": "InspectDiagnostics", "include_layout_tree": false, "hit_test_x": null, "hit_test_y": null, "max_events": 64 },
    { "op": "AuditAnomalies", "strict": false, "include_ghost_diff": false, "channel_tolerance": 1 },
    { "op": "CaptureScreenshot", "only_on_failure": true, "failed": false, "path": null, "strict_anomalies": false },
    { "op": "ExecuteAction", "action": { "kind": "Click", "selector": { "type": "ByText", "value": "Forms" } } },
    { "op": "ExecuteBatch", "actions": [{ "kind": "ApplyConfig", "entries": { "route": "/markdown", "theme.mode": "Dark" } }], "step_after_each": false, "include_snapshot": false },
    { "op": "RunTestScript", "script": { "name": "smoke", "steps": [] } }
  ],
  "selectors": [
    "ByText",
    "ByTextContains",
    "ByPlaceholder",
    "ByInputValue",
    "ByA11yLabel",
    "ByRole",
    "ByKind",
    "ByNodeIndex",
    "ByTestId",
    "ByStableKey",
    "ByComponentKey",
    "ByRowKey",
    "Interactive",
    "Nth",
    "All"
  ],
  "actions": [
    "Click",
    "ClickAt",
    "DoubleClick",
    "Hover",
    "Focus",
    "TypeText",
    "ClearInput",
    "Drag",
    "DragPoints",
    "Gesture",
    "Scroll",
    "PressKey",
    "Resize",
    "StepFrames",
    "StepGame",
    "SetFpsLimit",
    "Navigate",
    "SetTheme",
    "SetConfig",
    "ApplyConfig",
    "GameControl",
    "RightClick",
    "RightClickAt",
    "DoubleClickAt",
    "HoverAt",
    "WheelAt",
    "ScrollToNode",
    "ReplaceText",
    "PressKeyWithModifiers",
    "PressKeyChord",
    "ImePreedit",
    "ImeCommit",
    "ImeDisable",
    "WaitForSelector",
    "WaitForText",
    "WaitForIdle",
    "SetDpr",
    "AssertVisible",
    "AssertNotVisible",
    "AssertText",
    "AssertBounds",
    "AssertNoAnomalies",
    "AssertNoGhostDiff",
    "CaptureFailScreenshot"
  ],
  "snapshotFields": [
    "protocol_version",
    "schema_version",
    "frame_id",
    "scene_revision",
    "redacted_field_count",
    "window",
    "performance",
    "reactive",
    "interaction",
    "runtime",
    "game_stats",
    "accessibility_tree",
    "layout_tree",
    "anomalies"
  ]
}"#;

pub(crate) const KIND_VIEW: &str = "View";
pub(crate) const KIND_TEXT: &str = "Text";
pub(crate) const KIND_INPUT: &str = "Input";
pub(crate) const KIND_IMAGE: &str = "Image";
pub(crate) const KIND_SCROLL_VIEW: &str = "ScrollView";
pub(crate) const KIND_CANVAS: &str = "Canvas";
pub(crate) const KIND_PORTAL: &str = "Portal";
pub(crate) const KIND_FRAGMENT: &str = "Fragment";
pub(crate) const ROLE_BUTTON: &str = "Button";
pub(crate) const ROLE_TEXT_FIELD: &str = "TextField";
pub(crate) const ROLE_TEXT: &str = "Text";
pub(crate) const ROLE_SCROLL_CONTAINER: &str = "ScrollContainer";
pub(crate) const ROLE_CANVAS: &str = "Canvas";
pub(crate) const ROLE_DIALOG: &str = "Dialog";
pub(crate) const ROLE_IMAGE: &str = "Image";
pub(crate) const ROLE_CONTAINER: &str = "Container";
pub(crate) const A11Y_ROLE_GROUP: &str = "Group";
pub(crate) const A11Y_ROLE_WINDOW: &str = "Window";
pub(crate) const A11Y_ROLE_REGION: &str = "Region";
pub(crate) const A11Y_ROLE_NAVIGATION: &str = "Navigation";
pub(crate) const A11Y_ROLE_HEADING: &str = "Heading";
pub(crate) const A11Y_ROLE_TEXT_INPUT: &str = "TextInput";
pub(crate) const A11Y_ROLE_CHECKBOX: &str = "Checkbox";
pub(crate) const A11Y_ROLE_SWITCH: &str = "Switch";
pub(crate) const A11Y_ROLE_SLIDER: &str = "Slider";
pub(crate) const A11Y_ROLE_TAB: &str = "Tab";
pub(crate) const A11Y_ROLE_TAB_LIST: &str = "TabList";
pub(crate) const A11Y_ROLE_LIST: &str = "List";
pub(crate) const A11Y_ROLE_LIST_ITEM: &str = "ListItem";
pub(crate) const A11Y_ROLE_ALERT: &str = "Alert";
pub(crate) const A11Y_ROLE_PROGRESS_BAR: &str = "ProgressBar";
pub(crate) const A11Y_ROLE_SCROLL_VIEW: &str = "ScrollView";
pub(crate) const A11Y_ROLE_LINK: &str = "Link";
pub(crate) const A11Y_ROLE_MENU: &str = "Menu";
pub(crate) const A11Y_ROLE_MENU_ITEM: &str = "MenuItem";
pub(crate) const DISPLAY_FLEX: &str = "Flex";
pub(crate) const DISPLAY_BLOCK: &str = "Block";
pub(crate) const DISPLAY_GRID: &str = "Grid";
pub(crate) const DISPLAY_NONE: &str = "None";
pub(crate) const POSITION_RELATIVE: &str = "Relative";
pub(crate) const POSITION_ABSOLUTE: &str = "Absolute";
pub(crate) const POSITION_FIXED: &str = "Fixed";
pub(crate) const OVERFLOW_VISIBLE: &str = "Visible";
pub(crate) const OVERFLOW_HIDDEN: &str = "Hidden";
pub(crate) const OVERFLOW_SCROLL: &str = "Scroll";
pub(crate) const FLEX_DIR_ROW: &str = "Row";
pub(crate) const FLEX_DIR_COLUMN: &str = "Column";
pub(crate) const FLEX_DIR_ROW_REVERSE: &str = "RowReverse";
pub(crate) const FLEX_DIR_COLUMN_REVERSE: &str = "ColumnReverse";
pub(crate) const FLEX_WRAP_NO_WRAP: &str = "NoWrap";
pub(crate) const FLEX_WRAP_WRAP: &str = "Wrap";
pub(crate) const JUSTIFY_START: &str = "Start";
pub(crate) const JUSTIFY_CENTER: &str = "Center";
pub(crate) const JUSTIFY_END: &str = "End";
pub(crate) const JUSTIFY_SPACE_BETWEEN: &str = "SpaceBetween";
pub(crate) const JUSTIFY_SPACE_AROUND: &str = "SpaceAround";
pub(crate) const JUSTIFY_SPACE_EVENLY: &str = "SpaceEvenly";
pub(crate) const ALIGN_STRETCH: &str = "Stretch";
pub(crate) const ALIGN_START: &str = "Start";
pub(crate) const ALIGN_CENTER: &str = "Center";
pub(crate) const ALIGN_END: &str = "End";
pub(crate) const ALIGN_AUTO: &str = "Auto";
pub(crate) const LENGTH_AUTO_LABEL: &str = "Auto";
pub(crate) const LENGTH_FIT_CONTENT_LABEL: &str = "FitContent";
pub(crate) const FONT_FAMILY_SANS: &str = "Sans";
pub(crate) const FONT_FAMILY_MONOSPACE: &str = "Monospace";
pub(crate) const FONT_FAMILY_SERIF: &str = "Serif";
pub(crate) const TEXT_ALIGN_LEFT: &str = "Left";
pub(crate) const TEXT_ALIGN_CENTER: &str = "Center";
pub(crate) const TEXT_ALIGN_RIGHT: &str = "Right";
pub(crate) const TEXT_OVERFLOW_WRAP: &str = "Wrap";
pub(crate) const TEXT_OVERFLOW_CLIP: &str = "Clip";
pub(crate) const TEXT_OVERFLOW_ELLIPSIS: &str = "Ellipsis";
pub(crate) const POINTER_EVENTS_AUTO: &str = "Auto";
pub(crate) const POINTER_EVENTS_NONE: &str = "None";
pub(crate) const WEIGHT_LIGHT: &str = "Light";
pub(crate) const WEIGHT_NORMAL: &str = "Normal";
pub(crate) const WEIGHT_MEDIUM: &str = "Medium";
pub(crate) const WEIGHT_SEMI_BOLD: &str = "SemiBold";
pub(crate) const WEIGHT_BOLD: &str = "Bold";
pub(crate) const CURSOR_DEFAULT: &str = "Default";
pub(crate) const CURSOR_POINTER: &str = "Pointer";
pub(crate) const CURSOR_TEXT: &str = "Text";
pub(crate) const CURSOR_CROSSHAIR: &str = "Crosshair";
pub(crate) const CURSOR_MOVE: &str = "Move";
pub(crate) const CURSOR_NOT_ALLOWED: &str = "NotAllowed";
pub(crate) const CURSOR_EW_RESIZE: &str = "EwResize";
pub(crate) const CURSOR_NS_RESIZE: &str = "NsResize";
pub(crate) const CURSOR_COL_RESIZE: &str = "ColResize";
pub(crate) const CURSOR_ROW_RESIZE: &str = "RowResize";
pub(crate) const CURSOR_E_RESIZE: &str = "EResize";
pub(crate) const CURSOR_W_RESIZE: &str = "WResize";
pub(crate) const CURSOR_GRAB: &str = "Grab";
pub(crate) const CURSOR_GRABBING: &str = "Grabbing";
pub(crate) const BREAKPOINT_COMPACT: &str = "Compact";
pub(crate) const BREAKPOINT_MEDIUM: &str = "Medium";
pub(crate) const BREAKPOINT_EXPANDED: &str = "Expanded";
pub(crate) const THEME_MODE_LIGHT: &str = "Light";
pub(crate) const THEME_MODE_DARK: &str = "Dark";
pub(crate) const RENDER_MODE_AUTO: &str = "Auto";
pub(crate) const RENDER_MODE_SOFTWARE: &str = "Software";
pub(crate) const RENDER_MODE_HARDWARE: &str = "Hardware";
pub(crate) const RENDER_MODE_HYBRID: &str = "Hybrid";
pub(crate) const BACKEND_SOFTWARE_CPU: &str = "SoftwareCpu";
pub(crate) const BACKEND_METAL: &str = "Metal";
pub(crate) const BACKEND_VULKAN: &str = "Vulkan";
pub(crate) const BACKEND_DIRECT3D12: &str = "Direct3D12";
pub(crate) const BACKEND_DIRECT3D11: &str = "Direct3D11";
pub(crate) const BACKEND_OPEN_GL_ES: &str = "OpenGlEs";
pub(crate) const BACKEND_WEB_GPU: &str = "WebGpu";
pub(crate) const BACKEND_WEB_GL2: &str = "WebGl2";
pub(crate) const BACKEND_CANVAS2D: &str = "Canvas2d";
pub(crate) const BACKEND_HEADLESS: &str = "Headless";
pub(crate) const PLATFORM_WEB: &str = "Web";
pub(crate) const PLATFORM_ANDROID: &str = "Android";
pub(crate) const PLATFORM_IOS: &str = "Ios";
pub(crate) const PLATFORM_IPAD_OS: &str = "IpadOs";
pub(crate) const PLATFORM_MAC_OS: &str = "MacOs";
pub(crate) const PLATFORM_WINDOWS: &str = "Windows";
pub(crate) const PLATFORM_LINUX: &str = "Linux";
pub(crate) const PLATFORM_HARMONY_OS: &str = "HarmonyOs";
pub(crate) const PLATFORM_WEARABLE: &str = "Wearable";
pub(crate) const PLATFORM_MINI_APP: &str = "MiniApp";
pub(crate) const PLATFORM_QUICK_APP: &str = "QuickApp";
pub(crate) const PLATFORM_TERMINAL: &str = "Terminal";
pub(crate) const PLATFORM_TERMINAL_CLI: &str = "TerminalCli";
pub(crate) const PLATFORM_HEADLESS: &str = "Headless";
pub(crate) const HEX_LOWER_DIGITS: &[u8; 16] = b"0123456789abcdef";
pub(crate) const ASCII_HASH_BYTE: u8 = b'#';
pub(crate) const TEST_ID_HINT_PREFIX: &str = "test_id:";
pub(crate) const KEY_HINT_PREFIX: &str = "key:";
pub(crate) const COMPONENT_HINT_PREFIX: &str = "component:";
pub(crate) const ROW_KEY_HINT_PREFIX: &str = "row_key:";
pub(crate) const SOURCE_HINT_PREFIX: &str = "src:";
pub(crate) const UNMEASURED_HINT_MARKER: &str = "state:unmeasured";
pub(crate) const VIRTUAL_UNMOUNTED_HINT_MARKER: &str = "virtual:unmounted";
pub(crate) const ROW_KEY_ORDERS_PREFIX: &str = "orders.row.";
pub(crate) const CONTROL_RESULT_FIELD: &str = "control_result";
pub(crate) const REDACTION_REASON_PASSWORD: &str = "password_input";
pub(crate) const REDACTION_REASON_SENSITIVE_KEY: &str = "sensitive_identifier";
pub(crate) const REDACTION_MASK_RGBA: [u8; 4] = [0x18, 0x18, 0x1B, 0xFF];
pub(crate) const FNV1A_OFFSET_BASIS_64: u64 = 0xcbf2_9ce4_8422_2325;
pub(crate) const FNV1A_PRIME_64: u64 = 0x0100_0000_01b3;
pub(crate) const DEFAULT_E2E_RUN_ID: &str = "dev-bridge-e2e";
pub(crate) const DEFAULT_E2E_APP_BUILD: &str = "dev-local";
pub(crate) const FIELD_CHILDREN: &str = "children";
pub(crate) const ACTIONABILITY_DETAIL_OK: &str =
    "target is unique, visible, enabled, and hit-tested";
pub(crate) const ACTIONABILITY_DETAIL_ZERO: &str = "zero visible nodes matched selector";
pub(crate) const ACTIONABILITY_DETAIL_DISABLED: &str = "target node is disabled";
pub(crate) const ACTIONABILITY_DETAIL_UNMEASURED: &str = "target node is unmeasured";
pub(crate) const ACTIONABILITY_DETAIL_NO_HIT: &str = "hit_test returned no node at target center";
pub(crate) const SENSITIVE_KEY_TOKENS: &[&str] = &[
    "password",
    "passwd",
    "secret",
    "token",
    "api_key",
    "apikey",
    "private_key",
    "credential",
    "ssn",
    "cvv",
];
pub(crate) const ERR_INVALID_REQUEST_JSON: &str = "Invalid AI schema request JSON";
pub(crate) const ERR_NO_NAVIGATE_HOOK: &str = "Navigate hook is not registered on this runtime";
pub(crate) const ERR_NO_THEME_HOOK: &str = "Theme hook is not registered on this runtime";
pub(crate) const ERR_NO_GAME_HOOK: &str = "GameControl hook is not registered on this runtime";
pub(crate) const ERR_NO_CONFIG_HOOK: &str = "Config hook is not registered on this runtime";
pub(crate) const CONFIG_KEY_FPS_LIMIT: &str = "fps_limit";
pub(crate) const CONFIG_KEY_VIEWPORT: &str = "viewport";
pub(crate) const CONFIG_KEY_ROUTE: &str = "route";
pub(crate) const CONFIG_KEY_THEME_SCHEME: &str = "theme.scheme";
pub(crate) const CONFIG_KEY_THEME_MODE: &str = "theme.mode";
pub(crate) const CONFIG_KEY_RENDER_MODE: &str = "render.active_mode";
pub(crate) const CONFIG_KEY_RENDER_BACKEND: &str = "render.active_backend";
pub(crate) const CONFIG_KEY_PLATFORM: &str = "runtime.platform";
pub(crate) const CONFIG_FIELD_WIDTH: &str = "width";
pub(crate) const CONFIG_FIELD_HEIGHT: &str = "height";
pub(crate) const CONFIG_FIELD_SCALE: &str = "scale";
pub(crate) const ERR_FPS_LIMIT_TYPE: &str = "fps_limit expects null or unsigned integer";
pub(crate) const ERR_VIEWPORT_TYPE: &str = "viewport expects object with numeric width and height";
pub(crate) const ERR_ROUTE_TYPE: &str = "route expects a string value";
pub(crate) const ERR_THEME_SCHEME_TYPE: &str = "theme.scheme expects a string value";
pub(crate) const ERR_THEME_MODE_TYPE: &str = "theme.mode expects a string value";
pub(crate) const URI_PREFIX_AUTOMATION: &str = "euv://automation/";
pub(crate) const URI_PREFIX_CONTROL: &str = "euv://control/";
pub(crate) const URI_CMD_REQUEST: &str = "request";
pub(crate) const URI_CMD_SNAPSHOT: &str = "snapshot";
pub(crate) const URI_CMD_SNAPSHOT_V2: &str = "snapshot_v2";
pub(crate) const URI_CMD_QUERY: &str = "query";
pub(crate) const URI_CMD_CLICK: &str = "click";
pub(crate) const URI_CMD_GET_CONFIG: &str = "get_config";
pub(crate) const URI_CMD_NAVIGATE: &str = "navigate";
pub(crate) const URI_CMD_CONFIG: &str = "config";
pub(crate) const URI_PARAM_JSON: &str = "json";
pub(crate) const URI_PARAM_INCLUDE_LAYOUT_TREE: &str = "include_layout_tree";
pub(crate) const URI_PARAM_INCLUDE_RGBA_HASH: &str = "include_rgba_hash";
pub(crate) const URI_PARAM_TEST_ID: &str = "test_id";
pub(crate) const URI_PARAM_STABLE_KEY: &str = "stable_key";
pub(crate) const URI_PARAM_LABEL: &str = "label";
pub(crate) const URI_PARAM_TEXT: &str = "text";
pub(crate) const URI_PARAM_KEYS: &str = "keys";
pub(crate) const URI_PARAM_ROUTE: &str = "route";
pub(crate) const URI_BOOL_FALSE: &str = "false";
pub(crate) const URI_BOOL_ZERO: &str = "0";
pub(crate) const URI_BOOL_TRUE: &str = "true";
pub(crate) const URI_BOOL_ONE: &str = "1";
/// ASCII `+` byte decoded as space in URI query components.
pub(crate) const URI_BYTE_PLUS: u8 = b'+';
/// ASCII space byte emitted when decoding `+` in URI query components.
pub(crate) const URI_BYTE_SPACE: u8 = b' ';
/// ASCII `%` byte introducing a two-hex-digit percent escape sequence.
pub(crate) const URI_BYTE_PERCENT: u8 = b'%';
/// ASCII `'0'` byte lower bound for decimal hex digits.
pub(crate) const ASCII_BYTE_ZERO: u8 = b'0';
/// ASCII `'9'` byte upper bound for decimal hex digits.
pub(crate) const ASCII_BYTE_NINE: u8 = b'9';
/// ASCII `'a'` byte lower bound for lowercase hex digits.
pub(crate) const ASCII_BYTE_LOWER_A: u8 = b'a';
/// ASCII `'f'` byte upper bound for lowercase hex digits.
pub(crate) const ASCII_BYTE_LOWER_F: u8 = b'f';
/// ASCII `'A'` byte lower bound for uppercase hex digits.
pub(crate) const ASCII_BYTE_UPPER_A: u8 = b'A';
/// ASCII `'F'` byte upper bound for uppercase hex digits.
pub(crate) const ASCII_BYTE_UPPER_F: u8 = b'F';
pub(crate) const FULL_REDRAW_NONE: &str = "None";
pub(crate) const FULL_REDRAW_FIRST_FRAME: &str = "FirstFrame";
pub(crate) const FULL_REDRAW_RESIZE: &str = "Resize";
pub(crate) const FULL_REDRAW_DPI_CHANGE: &str = "DpiChange";
pub(crate) const FULL_REDRAW_LAYOUT_FALLBACK: &str = "LayoutFallback";
pub(crate) const FULL_REDRAW_PORTAL_BACKDROP: &str = "PortalBackdrop";
pub(crate) const FULL_REDRAW_DAMAGE_OVERFLOW: &str = "DamageOverflow";
pub(crate) const FULL_REDRAW_FORCED: &str = "Forced";
pub(crate) const ERROR_BOUNDARY_STATE_HEALTHY: &str = "Healthy";
pub(crate) const ERROR_BOUNDARY_STATE_DEGRADED: &str = "Degraded";
pub(crate) const ERROR_BOUNDARY_STATE_TRIPPED: &str = "Tripped";
pub(crate) const FAULT_ORIGIN_USER_CALLBACK: &str = "UserCallback";
pub(crate) const FAULT_ORIGIN_REACTIVE_EFFECT: &str = "ReactiveEffect";
pub(crate) const FAULT_ORIGIN_RENDER_HOOK: &str = "RenderHook";
pub(crate) const FAULT_ORIGIN_DISPATCHER_TASK: &str = "DispatcherTask";
pub(crate) const FAULT_ORIGIN_ASSET_LOADER: &str = "AssetLoader";
pub(crate) const FAULT_ORIGIN_COMPONENT_MOUNT: &str = "ComponentMount";
pub(crate) const HIT_OUTCOME_HIT: &str = "hit";
pub(crate) const HIT_OUTCOME_OCCLUDED: &str = "occluded";
pub(crate) const HIT_OUTCOME_ANCESTOR: &str = "ancestor_of_hit";
pub(crate) const HIT_OUTCOME_DESCENDANT: &str = "descendant_of_hit";
pub(crate) const HIT_OUTCOME_POINTER_NONE: &str = "pointer_events_none";
pub(crate) const HIT_OUTCOME_DISPLAY_NONE: &str = "display_none";
pub(crate) const HIT_OUTCOME_ZERO_OPACITY: &str = "zero_opacity";
pub(crate) const HIT_OUTCOME_CLIPPED_OUT: &str = "clipped_out";
pub(crate) const HIT_OUTCOME_OUTSIDE_BOUNDS: &str = "outside_bounds";
pub(crate) const HIT_OUTCOME_UNMEASURED: &str = "unmeasured";
pub(crate) const HIT_REASON_WINNING: &str = "topmost hit-testable node at point";
pub(crate) const HIT_REASON_DISPLAY_NONE_SELF: &str = "node has Display::None";
pub(crate) const HIT_REASON_DISPLAY_NONE_ANC: &str = "ancestor has Display::None";
pub(crate) const HIT_REASON_POINTER_NONE_SELF: &str = "pointer_events is None";
pub(crate) const HIT_REASON_POINTER_NONE_ANC: &str = "ancestor pointer_events is None";
pub(crate) const HIT_REASON_ZERO_OPACITY: &str = "opacity <= 0.001";
pub(crate) const HIT_REASON_UNMEASURED: &str = "node is unmeasured or zero-sized";
pub(crate) const HIT_REASON_CLIPPED_OUT: &str = "clipped out by ancestor clip_bounds";
pub(crate) const HIT_REASON_OUTSIDE_BOUNDS: &str = "point outside screen_bounds";
pub(crate) const HIT_REASON_ANCESTOR: &str = "ancestor of winning hit node";
pub(crate) const HIT_REASON_DESCENDANT: &str = "descendant skipped before winning hit node";
pub(crate) const HIT_REASON_OCCLUDED_UNKNOWN: &str = "occluded by a higher-priority node";
pub(crate) const SCREENSHOT_REASON_SKIPPED: &str = "skipped_no_failure";
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const SCREENSHOT_REASON_CAPTURED: &str = "captured";
#[cfg(not(target_arch = "wasm32"))]
pub(crate) const SCREENSHOT_REASON_NO_FB: &str = "no_framebuffer";
#[cfg(target_arch = "wasm32")]
pub(crate) const SCREENSHOT_REASON_UNSUPPORTED_WASM: &str = "unsupported_on_wasm32";
pub(crate) const SCREENSHOT_RESULT_FIELD: &str = "screenshot_path";
pub(crate) const COMPACT_HISTORY_CAPACITY: usize = 16;
pub(crate) const COMPACT_TEXT_MAX_CHARS: usize = 120;
pub(crate) const COMPACT_STATE_DISABLED: &str = "disabled";
pub(crate) const COMPACT_STATE_FOCUSED: &str = "focused";
pub(crate) const COMPACT_STATE_HOVERED: &str = "hovered";
pub(crate) const COMPACT_STATE_PRESSED: &str = "pressed";
pub(crate) const COMPACT_STATE_REDACTED: &str = "redacted";
pub(crate) const COMPACT_TRUNCATE_ELLIPSIS: &str = "...";
