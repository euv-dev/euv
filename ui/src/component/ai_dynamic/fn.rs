use super::*;

/// Returns the default `AiDynamicSpec` schema version (`1`).
///
/// # Returns
///
/// - `u32` - Default schema version.
pub(crate) fn default_ai_dynamic_version() -> u32 {
    AI_DYNAMIC_SCHEMA_VERSION
}

/// Returns the default spacing gap in logical pixels for layout nodes.
///
/// # Returns
///
/// - `f32` - Default layout gap.
pub(crate) fn default_ai_dynamic_gap() -> f32 {
    AI_DYNAMIC_DEFAULT_GAP
}

/// Returns the default logical size for `AiDynamicNode::Spacer`.
///
/// # Returns
///
/// - `f32` - Default spacer extent.
pub(crate) fn default_ai_dynamic_spacer_px() -> f32 {
    AI_DYNAMIC_DEFAULT_SPACER_PX
}

/// Returns the default grid column count (`2`).
///
/// # Returns
///
/// - `usize` - Default grid column count.
pub(crate) fn default_ai_dynamic_grid_cols() -> usize {
    AI_DYNAMIC_DEFAULT_GRID_COLS
}

/// Returns the default maximum scroll height in logical pixels.
///
/// # Returns
///
/// - `f32` - Default scroll viewport max height.
pub(crate) fn default_ai_dynamic_scroll_max_h() -> f32 {
    AI_DYNAMIC_DEFAULT_SCROLL_MAX_H
}

/// Returns the default chart height in logical pixels.
///
/// # Returns
///
/// - `f32` - Default chart height.
pub(crate) fn default_ai_dynamic_chart_h() -> f32 {
    AI_DYNAMIC_DEFAULT_CHART_H
}

/// Returns the default file explorer viewport height in logical pixels.
///
/// # Returns
///
/// - `f32` - Default file explorer height.
pub(crate) fn default_ai_dynamic_explorer_h() -> f32 {
    AI_DYNAMIC_DEFAULT_EXPLORER_H
}

/// Returns the default heading level (`2`).
///
/// # Returns
///
/// - `u8` - Default heading level.
pub(crate) fn default_ai_dynamic_heading_level() -> u8 {
    AI_DYNAMIC_DEFAULT_HEADING_LEVEL
}

/// Returns the default slider maximum value (`100.0`).
///
/// # Returns
///
/// - `f32` - Default slider upper bound.
pub(crate) fn default_ai_dynamic_slider_max() -> f32 {
    AI_DYNAMIC_DEFAULT_SLIDER_MAX
}

/// Returns the default slider quantization step (`1.0`).
///
/// # Returns
///
/// - `f32` - Default slider step.
pub(crate) fn default_ai_dynamic_slider_step() -> f32 {
    AI_DYNAMIC_DEFAULT_SLIDER_STEP
}

/// Returns the default numeric delta for `AiDynamicOp::Increment` (`1.0`).
///
/// # Returns
///
/// - `f64` - Default increment delta.
pub(crate) fn default_ai_dynamic_increment() -> f64 {
    AI_DYNAMIC_DEFAULT_INCREMENT
}

/// Returns the default pagination page size for `AiDynamicNode::Table` (`8`).
///
/// # Returns
///
/// - `usize` - Default table page size.
pub(crate) fn default_ai_dynamic_table_page_size() -> usize {
    AI_DYNAMIC_DEFAULT_TABLE_PAGE_SIZE
}

/// Returns `true` for serde boolean fields that default to enabled.
///
/// # Returns
///
/// - `bool` - Always `true`.
pub(crate) fn default_ai_dynamic_true() -> bool {
    true
}

/// Returns `AiDynamicAlign::Center` as the default cross-axis alignment for `Row`.
///
/// # Returns
///
/// - `AiDynamicAlign` - Center alignment.
pub(crate) fn default_ai_dynamic_align_center() -> AiDynamicAlign {
    AiDynamicAlign::Center
}

/// Returns `"item"` as the default loop variable name for `AiDynamicNode::Repeat`.
///
/// # Returns
///
/// - `String` - Default item variable identifier.
pub(crate) fn default_ai_dynamic_item_var() -> String {
    AI_DYNAMIC_DEFAULT_ITEM_VAR.to_string()
}

/// Returns `"index"` as the default loop index variable name for `AiDynamicNode::Repeat`.
///
/// # Returns
///
/// - `String` - Default index variable identifier.
pub(crate) fn default_ai_dynamic_index_var() -> String {
    AI_DYNAMIC_DEFAULT_INDEX_VAR.to_string()
}

/// Returns the default maximum iteration cap (`256`) for `AiDynamicOp::While`.
///
/// # Returns
///
/// - `usize` - Default loop cap.
pub(crate) fn default_ai_dynamic_while_max() -> usize {
    AI_DYNAMIC_DEFAULT_WHILE_MAX
}

/// Returns the default logical canvas width for `AiDynamicNode::Canvas2d`.
///
/// # Returns
///
/// - `f32` - Default canvas width.
pub(crate) fn default_ai_dynamic_canvas_w() -> f32 {
    AI_C2D_DEFAULT_WIDTH_PX
}

/// Returns the default logical canvas height for `AiDynamicNode::Canvas2d`.
///
/// # Returns
///
/// - `f32` - Default canvas height.
pub(crate) fn default_ai_dynamic_canvas_h() -> f32 {
    AI_C2D_DEFAULT_HEIGHT_PX
}

/// Returns the default logical viewport height for `AiDynamicNode::Viewport3d`.
///
/// # Returns
///
/// - `f32` - Default 3D viewport height.
pub(crate) fn default_ai_dynamic_s3d_h() -> f32 {
    AI_S3D_DEFAULT_HEIGHT_PX
}

/// Returns the default logical height for `AiDynamicNode::Textarea`.
///
/// # Returns
///
/// - `f32` - Default textarea height.
pub(crate) fn default_ai_dynamic_textarea_h() -> f32 {
    AI_DYNAMIC_DEFAULT_TEXTAREA_H
}

/// Returns the default logical diameter for `AiDynamicNode::Avatar`.
///
/// # Returns
///
/// - `f32` - Default avatar size.
pub(crate) fn default_ai_dynamic_avatar_sz() -> f32 {
    AI_DYNAMIC_DEFAULT_AVATAR_SZ
}

/// Returns the default logical diameter for `AiDynamicNode::Spinner`.
///
/// # Returns
///
/// - `f32` - Default spinner size.
pub(crate) fn default_ai_dynamic_spinner_sz() -> f32 {
    AI_DYNAMIC_DEFAULT_SPINNER_SZ
}

/// Returns the default audio playback volume (`0.8`).
///
/// # Returns
///
/// - `f32` - Default audio gain.
pub(crate) fn default_ai_dynamic_sound_vol() -> f32 {
    AI_DYNAMIC_DEFAULT_SOUND_VOL
}

/// Returns unit `1.0` pitch multiplier.
///
/// # Returns
///
/// - `f32` - Unit multiplier.
pub(crate) fn default_ai_dynamic_one_f32() -> f32 {
    1.0
}

/// Returns the default tone duration in milliseconds (`120`).
///
/// # Returns
///
/// - `u32` - Default duration in milliseconds.
pub(crate) fn default_ai_dynamic_tone_ms() -> u32 {
    AI_DYNAMIC_DEFAULT_TONE_MS
}

/// Returns the concise LLM system prompt contract documenting the `euv-ui` AI Dynamic UI schema.
///
/// # Returns
///
/// - `&'static str` - Machine-readable prompt contract string.
#[must_use]
pub(crate) fn ai_dynamic_ui_prompt_contract() -> &'static str {
    AI_DYNAMIC_PROMPT_CONTRACT
}

/// Returns the machine-readable JSON Schema (Draft 2020-12) describing `AiDynamicSpec` for LLM tool definitions.
///
/// # Returns
///
/// - `Value` - Structured JSON Schema document.
#[must_use]
pub(crate) fn ai_dynamic_ui_json_schema() -> Value {
    let node_enum: Vec<Value> = AI_DYNAMIC_NODE_TYPES
        .iter()
        .map(|item: &&str| Value::String((*item).to_string()))
        .collect();
    let op_enum: Vec<Value> = AI_DYNAMIC_OP_TYPES
        .iter()
        .map(|item: &&str| Value::String((*item).to_string()))
        .collect();
    let mut node_props: Map<String, Value> = Map::new();
    let _: Option<Value> = node_props.insert(
        AI_DYNAMIC_KEY_TYPE.to_string(),
        json!({ AI_DYNAMIC_KEY_TYPE: AI_DYNAMIC_SCHEMA_STR, AI_DYNAMIC_KEY_ENUM: node_enum }),
    );
    let _: Option<Value> = node_props.insert(
        AI_DYNAMIC_KEY_CHILDREN.to_string(),
        json!({ AI_DYNAMIC_KEY_TYPE: AI_DYNAMIC_SCHEMA_ARR, AI_DYNAMIC_KEY_ITEMS: { AI_DYNAMIC_KEY_REF: AI_DYNAMIC_SCHEMA_NODE_REF } }),
    );
    let _: Option<Value> = node_props.insert(
        AI_DYNAMIC_KEY_THEN_NODES.to_string(),
        json!({ AI_DYNAMIC_KEY_TYPE: AI_DYNAMIC_SCHEMA_ARR, AI_DYNAMIC_KEY_ITEMS: { AI_DYNAMIC_KEY_REF: AI_DYNAMIC_SCHEMA_NODE_REF } }),
    );
    let _: Option<Value> = node_props.insert(
        AI_DYNAMIC_KEY_ELSE_NODES.to_string(),
        json!({ AI_DYNAMIC_KEY_TYPE: AI_DYNAMIC_SCHEMA_ARR, AI_DYNAMIC_KEY_ITEMS: { AI_DYNAMIC_KEY_REF: AI_DYNAMIC_SCHEMA_NODE_REF } }),
    );
    let _: Option<Value> = node_props.insert(
        AI_DYNAMIC_KEY_TEMPLATE.to_string(),
        json!({ AI_DYNAMIC_KEY_TYPE: AI_DYNAMIC_SCHEMA_ARR, AI_DYNAMIC_KEY_ITEMS: { AI_DYNAMIC_KEY_REF: AI_DYNAMIC_SCHEMA_NODE_REF } }),
    );
    let _: Option<Value> = node_props.insert(
        AI_DYNAMIC_KEY_ON_CLICK.to_string(),
        json!({ AI_DYNAMIC_KEY_TYPE: AI_DYNAMIC_SCHEMA_ARR, AI_DYNAMIC_KEY_ITEMS: { AI_DYNAMIC_KEY_REF: AI_DYNAMIC_SCHEMA_OP_REF } }),
    );
    let _: Option<Value> = node_props.insert(
        AI_DYNAMIC_KEY_ON_CHANGE.to_string(),
        json!({ AI_DYNAMIC_KEY_TYPE: AI_DYNAMIC_SCHEMA_ARR, AI_DYNAMIC_KEY_ITEMS: { AI_DYNAMIC_KEY_REF: AI_DYNAMIC_SCHEMA_OP_REF } }),
    );
    let _: Option<Value> = node_props.insert(
        AI_DYNAMIC_KEY_ON_SUBMIT.to_string(),
        json!({ AI_DYNAMIC_KEY_TYPE: AI_DYNAMIC_SCHEMA_ARR, AI_DYNAMIC_KEY_ITEMS: { AI_DYNAMIC_KEY_REF: AI_DYNAMIC_SCHEMA_OP_REF } }),
    );
    let _: Option<Value> = node_props.insert(
        AI_DYNAMIC_KEY_ON_SELECT.to_string(),
        json!({ AI_DYNAMIC_KEY_TYPE: AI_DYNAMIC_SCHEMA_ARR, AI_DYNAMIC_KEY_ITEMS: { AI_DYNAMIC_KEY_REF: AI_DYNAMIC_SCHEMA_OP_REF } }),
    );
    let mut op_props: Map<String, Value> = Map::new();
    let _: Option<Value> = op_props.insert(
        AI_DYNAMIC_KEY_OP.to_string(),
        json!({ AI_DYNAMIC_KEY_TYPE: AI_DYNAMIC_SCHEMA_STR, AI_DYNAMIC_KEY_ENUM: op_enum }),
    );
    let _: Option<Value> = op_props.insert(
        AI_DYNAMIC_KEY_THEN_OPS.to_string(),
        json!({ AI_DYNAMIC_KEY_TYPE: AI_DYNAMIC_SCHEMA_ARR, AI_DYNAMIC_KEY_ITEMS: { AI_DYNAMIC_KEY_REF: AI_DYNAMIC_SCHEMA_OP_REF } }),
    );
    let _: Option<Value> = op_props.insert(
        AI_DYNAMIC_KEY_ELSE_OPS.to_string(),
        json!({ AI_DYNAMIC_KEY_TYPE: AI_DYNAMIC_SCHEMA_ARR, AI_DYNAMIC_KEY_ITEMS: { AI_DYNAMIC_KEY_REF: AI_DYNAMIC_SCHEMA_OP_REF } }),
    );
    let mut defs: Map<String, Value> = Map::new();
    let _: Option<Value> = defs.insert(
        AI_DYNAMIC_NODE_DEF_NAME.to_string(),
        json!({
            AI_DYNAMIC_KEY_TYPE: AI_DYNAMIC_SCHEMA_OBJ,
            AI_DYNAMIC_KEY_REQUIRED: [AI_DYNAMIC_KEY_TYPE],
            AI_DYNAMIC_KEY_PROPS: Value::Object(node_props),
            AI_DYNAMIC_KEY_ADD_PROPS: true,
        }),
    );
    let _: Option<Value> = defs.insert(
        AI_DYNAMIC_OP_DEF_NAME.to_string(),
        json!({
            AI_DYNAMIC_KEY_TYPE: AI_DYNAMIC_SCHEMA_OBJ,
            AI_DYNAMIC_KEY_REQUIRED: [AI_DYNAMIC_KEY_OP],
            AI_DYNAMIC_KEY_PROPS: Value::Object(op_props),
            AI_DYNAMIC_KEY_ADD_PROPS: true,
        }),
    );
    let mut root_props: Map<String, Value> = Map::new();
    let _: Option<Value> = root_props.insert(
        AI_DYNAMIC_KEY_VERSION.to_string(),
        json!({
            AI_DYNAMIC_KEY_TYPE: AI_DYNAMIC_SCHEMA_INT,
            AI_DYNAMIC_KEY_DEFAULT: AI_DYNAMIC_SCHEMA_VERSION,
            AI_DYNAMIC_KEY_MINIMUM: 1,
            AI_DYNAMIC_KEY_MAXIMUM: AI_DYNAMIC_SCHEMA_VERSION,
        }),
    );
    let _: Option<Value> = root_props.insert(
        AI_DYNAMIC_KEY_TITLE.to_string(),
        json!({ AI_DYNAMIC_KEY_TYPE: AI_DYNAMIC_SCHEMA_STR }),
    );
    let _: Option<Value> = root_props.insert(
        AI_DYNAMIC_KEY_SUBTITLE.to_string(),
        json!({ AI_DYNAMIC_KEY_TYPE: AI_DYNAMIC_SCHEMA_STR }),
    );
    let _: Option<Value> = root_props.insert(
        AI_DYNAMIC_KEY_INITIAL_STATE.to_string(),
        json!({ AI_DYNAMIC_KEY_TYPE: AI_DYNAMIC_SCHEMA_OBJ }),
    );
    let _: Option<Value> = root_props.insert(
        AI_DYNAMIC_KEY_ROOT.to_string(),
        json!({ AI_DYNAMIC_KEY_REF: AI_DYNAMIC_SCHEMA_NODE_REF }),
    );
    let mut schema: Map<String, Value> = Map::new();
    let _: Option<Value> = schema.insert(
        AI_DYNAMIC_KEY_SCHEMA.to_string(),
        Value::String(AI_DYNAMIC_SCHEMA_DRAFT.to_string()),
    );
    let _: Option<Value> = schema.insert(
        AI_DYNAMIC_KEY_TITLE.to_string(),
        Value::String(AI_DYNAMIC_SCHEMA_TITLE.to_string()),
    );
    let _: Option<Value> = schema.insert(
        AI_DYNAMIC_KEY_DESC.to_string(),
        Value::String(AI_DYNAMIC_SCHEMA_DESC.to_string()),
    );
    let _: Option<Value> = schema.insert(
        AI_DYNAMIC_KEY_TYPE.to_string(),
        Value::String(AI_DYNAMIC_SCHEMA_OBJ.to_string()),
    );
    let _: Option<Value> = schema.insert(
        AI_DYNAMIC_KEY_REQUIRED.to_string(),
        json!([AI_DYNAMIC_KEY_ROOT]),
    );
    let _: Option<Value> =
        schema.insert(AI_DYNAMIC_KEY_PROPS.to_string(), Value::Object(root_props));
    let _: Option<Value> = schema.insert(AI_DYNAMIC_KEY_DEFS.to_string(), Value::Object(defs));
    Value::Object(schema)
}

/// Extracts the inner JSON payload from optional Markdown code fences or surrounding LLM prose.
///
/// # Arguments
///
/// - `&str` - Raw LLM output text.
///
/// # Returns
///
/// - `String` - Unwrapped candidate JSON slice.
pub(crate) fn extract_json_payload(raw: &str) -> String {
    let trimmed: &str = raw.trim();
    if trimmed.is_empty() {
        return String::new();
    }
    if let Some(fence_pos) = trimmed.find(AI_DYNAMIC_FENCE_PREFIX) {
        let after_open: &str = &trimmed[fence_pos + AI_DYNAMIC_FENCE_PREFIX.len()..];
        let body_start: &str = match after_open.find('\n') {
            Some(nl) => &after_open[nl + 1..],
            None => after_open,
        };
        let body: &str = match body_start.find(AI_DYNAMIC_FENCE_PREFIX) {
            Some(close_pos) => &body_start[..close_pos],
            None => body_start,
        };
        let inner: &str = body.trim();
        if !inner.is_empty() {
            return inner.to_string();
        }
    }
    if let Some(open_brace) = trimmed.find('{') {
        let tail: &str = &trimmed[open_brace..];
        if let Some(close_brace) = tail.rfind('}') {
            return tail[..=close_brace].to_string();
        }
        return tail.to_string();
    }
    trimmed.to_string()
}

/// Removes trailing commas immediately preceding `}` or `]` outside quoted JSON strings.
///
/// # Arguments
///
/// - `&str` - Raw JSON text.
///
/// # Returns
///
/// - `String` - JSON text with trailing commas stripped.
pub(crate) fn repair_trailing_commas(input: &str) -> String {
    let bytes: &[u8] = input.as_bytes();
    let len: usize = bytes.len();
    let mut out: String = String::with_capacity(len);
    let mut idx: usize = 0;
    let mut in_string: bool = false;
    let mut escaped: bool = false;
    while idx < len {
        let byte: u8 = bytes[idx];
        if in_string {
            let Some(ch) = input[idx..].chars().next() else {
                break;
            };
            out.push(ch);
            if escaped {
                escaped = false;
            } else if ch == '\\' {
                escaped = true;
            } else if ch == '"' {
                in_string = false;
            }
            idx += ch.len_utf8();
            continue;
        }
        if byte == b'"' {
            in_string = true;
            out.push('"');
            idx += 1;
            continue;
        }
        if byte == b',' {
            let mut look: usize = idx + 1;
            while look < len && bytes[look].is_ascii_whitespace() {
                look += 1;
            }
            if look < len && (bytes[look] == b'}' || bytes[look] == b']') {
                idx += 1;
                continue;
            }
        }
        if let Some(ch) = input[idx..].chars().next() {
            out.push(ch);
            idx += ch.len_utf8();
        } else {
            break;
        }
    }
    out
}

/// Maps common LLM node-type aliases onto canonical `AiDynamicNode` tag names.
///
/// # Arguments
///
/// - `&str` - Raw node type string from JSON.
///
/// # Returns
///
/// - `String` - Canonical snake_case node type name.
pub(crate) fn normalize_node_type_alias(raw: &str) -> String {
    let lower: String = raw.trim().to_ascii_lowercase().replace('-', "_");
    let mapped: &str = match lower.as_str() {
        AI_DYNAMIC_ALIAS_VSTACK | AI_DYNAMIC_ALIAS_VBOX => AI_DYNAMIC_ALIAS_COLUMN,
        AI_DYNAMIC_ALIAS_HSTACK | AI_DYNAMIC_ALIAS_HBOX => AI_DYNAMIC_ALIAS_ROW,
        "div" | "view" | "container" => AI_DYNAMIC_ALIAS_BOX,
        "zstack" | AI_DYNAMIC_ALIAS_STACK => AI_DYNAMIC_ALIAS_STACK,
        "game_canvas" | "canvas_2d" | "canvas" => AI_DYNAMIC_ALIAS_CANVAS2D,
        "scene3d" | "viewport_3d" | "scene_3d" => AI_DYNAMIC_ALIAS_VIEWPORT3D,
        "dialog" => AI_DYNAMIC_ALIAS_MODAL,
        "radio" => AI_DYNAMIC_ALIAS_RADIO_GROUP,
        "diff" | "diff_preview" => AI_DYNAMIC_ALIAS_DIFF_VIEWER,
        "json" | "json_inspector" => AI_DYNAMIC_ALIAS_JSON_TREE,
        "btn" => AI_DYNAMIC_ALIAS_BUTTON,
        AI_DYNAMIC_ALIAS_WEBVIEW => AI_DYNAMIC_ALIAS_WEB_VIEW,
        AI_DYNAMIC_ALIAS_LIST | "for" | AI_DYNAMIC_ALIAS_FOR_EACH | AI_DYNAMIC_ALIAS_LOOP => {
            AI_DYNAMIC_ALIAS_REPEAT
        }
        "if" | AI_DYNAMIC_ALIAS_WHEN | AI_DYNAMIC_ALIAS_BRANCH => AI_DYNAMIC_ALIAS_CONDITIONAL,
        AI_DYNAMIC_ALIAS_CODE => AI_DYNAMIC_ALIAS_CODE_BLOCK,
        AI_DYNAMIC_ALIAS_EXPLORER | AI_DYNAMIC_ALIAS_FILE_TREE | AI_DYNAMIC_ALIAS_FILES => {
            AI_DYNAMIC_ALIAS_FILE_EXPLORER
        }
        "kv" | AI_DYNAMIC_ALIAS_KEY_VALUES => AI_DYNAMIC_ALIAS_KEY_VALUE,
        AI_DYNAMIC_ALIAS_METRIC | "kpi" => AI_DYNAMIC_ALIAS_STAT,
        AI_DYNAMIC_ALIAS_CALLOUT => AI_DYNAMIC_ALIAS_ALERT,
        "hr" | AI_DYNAMIC_ALIAS_SEPARATOR => AI_DYNAMIC_ALIAS_DIVIDER,
        AI_DYNAMIC_ALIAS_TOGGLE => AI_DYNAMIC_ALIAS_SWITCH,
        AI_DYNAMIC_ALIAS_DROPDOWN => AI_DYNAMIC_ALIAS_SELECT,
        AI_DYNAMIC_ALIAS_DIAGRAM => AI_DYNAMIC_ALIAS_MERMAID,
        AI_DYNAMIC_ALIAS_DATA_TABLE | AI_DYNAMIC_ALIAS_GRID_TABLE => AI_DYNAMIC_ALIAS_TABLE,
        other => other,
    };
    mapped.to_string()
}

/// Maps common LLM op aliases onto canonical `AiDynamicOp` tag names.
///
/// # Arguments
///
/// - `&str` - Raw operation name string from JSON.
///
/// # Returns
///
/// - `String` - Canonical snake_case operation name.
pub(crate) fn normalize_op_alias(raw: &str) -> String {
    let lower: String = raw.trim().to_ascii_lowercase().replace('-', "_");
    let mapped: &str = match lower.as_str() {
        "set" => AI_DYNAMIC_OP_SET_STATE,
        AI_DYNAMIC_ALIAS_TOGGLE => AI_DYNAMIC_OP_TOGGLE_STATE,
        "inc" | "add" => AI_DYNAMIC_OP_INCREMENT,
        AI_DYNAMIC_ALIAS_EVAL | AI_DYNAMIC_ALIAS_COMPUTE => AI_DYNAMIC_OP_EVAL_EXPR,
        AI_DYNAMIC_ALIAS_PUSH | AI_DYNAMIC_ALIAS_APPEND => AI_DYNAMIC_OP_APPEND_ITEM,
        AI_DYNAMIC_ALIAS_REMOVE | AI_DYNAMIC_ALIAS_DELETE_ITEM => AI_DYNAMIC_OP_REMOVE_ITEM,
        AI_DYNAMIC_ALIAS_UPDATE_ITEM => AI_DYNAMIC_OP_UPDATE_ITEM_FIELD,
        AI_DYNAMIC_ALIAS_TOGGLE_ITEM => AI_DYNAMIC_OP_TOGGLE_ITEM_FIELD,
        AI_DYNAMIC_ALIAS_FILTER => AI_DYNAMIC_OP_FILTER_ITEMS,
        AI_DYNAMIC_ALIAS_RESET => AI_DYNAMIC_OP_RESET_STATE,
        AI_DYNAMIC_ALIAS_NOTIFY => AI_DYNAMIC_OP_TOAST,
        AI_DYNAMIC_ALIAS_COPY => AI_DYNAMIC_OP_COPY_TEXT,
        AI_DYNAMIC_ALIAS_OPEN_WEBVIEW => AI_DYNAMIC_ALIAS_OPEN_WEB_VIEW,
        AI_DYNAMIC_ALIAS_CLOSE_WEBVIEW => AI_DYNAMIC_ALIAS_CLOSE_WEB_VIEW,
        AI_DYNAMIC_ALIAS_EMIT | AI_DYNAMIC_ALIAS_DISPATCH => AI_DYNAMIC_OP_EMIT_ACTION,
        "script" => AI_DYNAMIC_OP_RUN_SCRIPT,
        "call" => AI_DYNAMIC_OP_CALL_HANDLER,
        "each" => AI_DYNAMIC_OP_FOR_EACH,
        "map" => AI_DYNAMIC_OP_MAP_ITEMS,
        "sort" => AI_DYNAMIC_OP_SORT_ITEMS,
        "sound" => AI_DYNAMIC_OP_PLAY_SOUND,
        "tone" => AI_DYNAMIC_OP_PLAY_TONE,
        "prompt" => AI_DYNAMIC_OP_SEND_PROMPT,
        "bus" => AI_DYNAMIC_OP_EMIT_BUS,
        AI_DYNAMIC_ALIAS_FETCH => AI_DYNAMIC_OP_HTTP_FETCH,
        other => other,
    };
    mapped.to_string()
}

/// Normalizes an array of JSON operation objects recursively in place.
///
/// # Arguments
///
/// - `&mut Value` - JSON array of operations.
/// - `bool` - When `true`, drops incomplete trailing objects during streaming repair.
pub(crate) fn normalize_ops_value(val: &mut Value, prune_incomplete: bool) {
    let Some(arr) = val.as_array_mut() else {
        return;
    };
    let mut kept: Vec<Value> = Vec::with_capacity(arr.len());
    for mut item in arr.drain(..) {
        if let Some(obj) = item.as_object_mut() {
            if !obj.contains_key(AI_DYNAMIC_KEY_OP)
                && let Some(act_val) = obj.get(AI_DYNAMIC_KEY_ACTION).and_then(Value::as_str)
                && !act_val.is_empty()
            {
                let norm_act: String = normalize_op_alias(act_val);
                if AI_DYNAMIC_OP_TYPES.contains(&norm_act.as_str()) {
                    let _: Option<Value> =
                        obj.insert(AI_DYNAMIC_KEY_OP.to_string(), Value::String(norm_act));
                }
            }
            if let Some(op_raw) = obj.get(AI_DYNAMIC_KEY_OP).and_then(Value::as_str) {
                let norm: String = normalize_op_alias(op_raw);
                let _: Option<Value> =
                    obj.insert(AI_DYNAMIC_KEY_OP.to_string(), Value::String(norm));
            } else if prune_incomplete {
                continue;
            }
            if let Some(then_ops) = obj.get_mut(AI_DYNAMIC_KEY_THEN_OPS) {
                normalize_ops_value(then_ops, prune_incomplete);
            }
            if let Some(else_ops) = obj.get_mut(AI_DYNAMIC_KEY_ELSE_OPS) {
                normalize_ops_value(else_ops, prune_incomplete);
            }
            if prune_incomplete && from_value::<AiDynamicOp>(item.clone()).is_err() {
                continue;
            }
            kept.push(item);
        } else if !prune_incomplete {
            kept.push(item);
        }
    }
    *arr = kept;
}

/// Normalizes a JSON node object recursively, resolving aliases and optionally pruning incomplete streaming stubs.
///
/// # Arguments
///
/// - `&mut Value` - JSON node value.
/// - `bool` - When `true`, prunes incomplete child nodes missing required fields during progressive streaming.
pub(crate) fn normalize_node_value(val: &mut Value, prune_incomplete: bool) {
    let Some(obj) = val.as_object_mut() else {
        return;
    };
    if !obj.contains_key(AI_DYNAMIC_KEY_TYPE) {
        let fallback_tag: Option<String> = obj
            .get(AI_DYNAMIC_KEY_KIND)
            .or_else(|| obj.get(AI_DYNAMIC_KEY_COMPONENT))
            .and_then(Value::as_str)
            .map(ToString::to_string);
        if let Some(tag) = fallback_tag {
            let _: Option<Value> = obj.insert(AI_DYNAMIC_KEY_TYPE.to_string(), Value::String(tag));
        }
    }
    if let Some(raw_type) = obj.get(AI_DYNAMIC_KEY_TYPE).and_then(Value::as_str) {
        let norm: String = normalize_node_type_alias(raw_type);
        let _: Option<Value> = obj.insert(AI_DYNAMIC_KEY_TYPE.to_string(), Value::String(norm));
    }
    for list_key in [
        AI_DYNAMIC_KEY_CHILDREN,
        AI_DYNAMIC_KEY_THEN_NODES,
        AI_DYNAMIC_KEY_ELSE_NODES,
        AI_DYNAMIC_KEY_TEMPLATE,
    ] {
        if let Some(child_arr) = obj.get_mut(list_key).and_then(Value::as_array_mut) {
            let mut valid_children: Vec<Value> = Vec::with_capacity(child_arr.len());
            for mut child in child_arr.drain(..) {
                normalize_node_value(&mut child, prune_incomplete);
                if prune_incomplete && from_value::<AiDynamicNode>(child.clone()).is_err() {
                    continue;
                }
                valid_children.push(child);
            }
            *child_arr = valid_children;
        }
    }
    if let Some(tabs_arr) = obj
        .get_mut(AI_DYNAMIC_KEY_TABS)
        .and_then(Value::as_array_mut)
    {
        let mut valid_tabs: Vec<Value> = Vec::with_capacity(tabs_arr.len());
        for mut tab in tabs_arr.drain(..) {
            if let Some(tab_obj) = tab.as_object_mut()
                && let Some(tab_children) = tab_obj
                    .get_mut(AI_DYNAMIC_KEY_CHILDREN)
                    .and_then(Value::as_array_mut)
            {
                let mut kept_children: Vec<Value> = Vec::with_capacity(tab_children.len());
                for mut child in tab_children.drain(..) {
                    normalize_node_value(&mut child, prune_incomplete);
                    if prune_incomplete && from_value::<AiDynamicNode>(child.clone()).is_err() {
                        continue;
                    }
                    kept_children.push(child);
                }
                *tab_children = kept_children;
            }
            if prune_incomplete && from_value::<AiDynamicTabPane>(tab.clone()).is_err() {
                continue;
            }
            valid_tabs.push(tab);
        }
        *tabs_arr = valid_tabs;
    }
    for op_key in [
        AI_DYNAMIC_KEY_ON_CLICK,
        AI_DYNAMIC_KEY_ON_CHANGE,
        AI_DYNAMIC_KEY_ON_SUBMIT,
        AI_DYNAMIC_KEY_ON_SELECT,
    ] {
        if let Some(ops_val) = obj.get_mut(op_key) {
            normalize_ops_value(ops_val, prune_incomplete);
        }
    }
}

/// Counts total operations across a handler including nested `If` branches.
///
/// # Arguments
///
/// - `&[AiDynamicOp]` - Slice of operations inside a single handler.
///
/// # Returns
///
/// - `usize` - Total operation count.
pub(crate) fn count_handler_ops(ops: &[AiDynamicOp]) -> usize {
    let mut total: usize = 0;
    for op in ops {
        total = total.saturating_add(1);
        match op {
            AiDynamicOp::If {
                then_ops, else_ops, ..
            } => {
                total = total.saturating_add(count_handler_ops(then_ops));
                total = total.saturating_add(count_handler_ops(else_ops));
            }
            AiDynamicOp::ForEach { ops: inner, .. } | AiDynamicOp::While { ops: inner, .. } => {
                total = total.saturating_add(count_handler_ops(inner));
            }
            _ => {}
        }
    }
    total
}

/// Returns `true` when `url` is a safe `http://` or `https://` address (or contains a live `{{` template).
///
/// # Arguments
///
/// - `&str` - Candidate URL string.
/// - `bool` - Whether dynamic `{{...}}` template placeholders are permitted prior to runtime evaluation.
///
/// # Returns
///
/// - `bool` - Validation verdict.
pub(crate) fn is_valid_webview_url(url: &str, allow_template: bool) -> bool {
    let trimmed: &str = url.trim();
    if trimmed.is_empty() {
        return false;
    }
    if allow_template && trimmed.contains(AI_DYNAMIC_TEMPLATE_OPEN) {
        return true;
    }
    trimmed.starts_with(AI_DYNAMIC_URL_HTTP) || trimmed.starts_with(AI_DYNAMIC_URL_HTTPS)
}

/// Recursively validates tree depth, partitioned node budgets, handler operation limits, and static WebView URLs.
///
/// # Arguments
///
/// - `&AiDynamicNode` - Node currently being inspected.
/// - `usize` - Current 1-based depth.
/// - `&mut usize` - Running node counter for the current eagerly mounted partition (`<= AI_DYNAMIC_MAX_NODES`).
/// - `&mut usize` - Running cumulative node counter across all partitions (`<= AI_DYNAMIC_MAX_TOTAL_PARTITIONED_NODES`).
///
/// # Returns
///
/// - `Result<(), AiDynamicParseError>` - `Ok(())` when within all sandbox budgets.
pub(crate) fn validate_ai_dynamic_node(
    node: &AiDynamicNode,
    depth: usize,
    node_count: &mut usize,
    total_nodes: &mut usize,
) -> Result<(), AiDynamicParseError> {
    if depth > AI_DYNAMIC_MAX_DEPTH {
        return Err(AiDynamicParseError::BudgetExceeded(
            AI_DYNAMIC_ERR_DEPTH_LIMIT.to_string(),
        ));
    }
    *node_count = node_count.saturating_add(1);
    if *node_count > AI_DYNAMIC_MAX_NODES {
        return Err(AiDynamicParseError::BudgetExceeded(
            AI_DYNAMIC_ERR_NODE_LIMIT.to_string(),
        ));
    }
    *total_nodes = total_nodes.saturating_add(1);
    if *total_nodes > AI_DYNAMIC_MAX_TOTAL_PARTITIONED_NODES {
        return Err(AiDynamicParseError::BudgetExceeded(
            AI_DYNAMIC_ERR_TOTAL_NODE_LIMIT.to_string(),
        ));
    }
    match node {
        AiDynamicNode::Column { children, .. }
        | AiDynamicNode::Row { children, .. }
        | AiDynamicNode::Grid { children, .. }
        | AiDynamicNode::Card { children, .. }
        | AiDynamicNode::Scroll { children, .. }
        | AiDynamicNode::Stack { children, .. }
        | AiDynamicNode::Modal { children, .. } => {
            for child in children {
                validate_ai_dynamic_node(child, depth + 1, node_count, total_nodes)?;
            }
        }
        AiDynamicNode::Collapsible { children, .. } => {
            let mut branch_nodes: usize = 0;
            for child in children {
                validate_ai_dynamic_node(child, depth + 1, &mut branch_nodes, total_nodes)?;
            }
        }
        AiDynamicNode::Box {
            on_click, children, ..
        } => {
            if count_handler_ops(on_click) > AI_DYNAMIC_MAX_OPS_PER_HANDLER {
                return Err(AiDynamicParseError::BudgetExceeded(
                    AI_DYNAMIC_ERR_OPS_LIMIT.to_string(),
                ));
            }
            for child in children {
                validate_ai_dynamic_node(child, depth + 1, node_count, total_nodes)?;
            }
        }
        AiDynamicNode::Tabs { tabs, .. } => {
            for tab in tabs {
                let mut tab_nodes: usize = 0;
                for child in tab.get_children() {
                    validate_ai_dynamic_node(child, depth + 1, &mut tab_nodes, total_nodes)?;
                }
            }
        }
        AiDynamicNode::Conditional {
            then_nodes,
            else_nodes,
            ..
        } => {
            for child in then_nodes {
                validate_ai_dynamic_node(child, depth + 1, node_count, total_nodes)?;
            }
            for child in else_nodes {
                validate_ai_dynamic_node(child, depth + 1, node_count, total_nodes)?;
            }
        }
        AiDynamicNode::Repeat { template, .. } => {
            for child in template {
                validate_ai_dynamic_node(child, depth + 1, node_count, total_nodes)?;
            }
        }
        AiDynamicNode::Button { on_click, .. } => {
            if count_handler_ops(on_click) > AI_DYNAMIC_MAX_OPS_PER_HANDLER {
                return Err(AiDynamicParseError::BudgetExceeded(
                    AI_DYNAMIC_ERR_OPS_LIMIT.to_string(),
                ));
            }
        }
        AiDynamicNode::Input {
            on_change,
            on_submit,
            ..
        } => {
            if count_handler_ops(on_change) > AI_DYNAMIC_MAX_OPS_PER_HANDLER
                || count_handler_ops(on_submit) > AI_DYNAMIC_MAX_OPS_PER_HANDLER
            {
                return Err(AiDynamicParseError::BudgetExceeded(
                    AI_DYNAMIC_ERR_OPS_LIMIT.to_string(),
                ));
            }
        }
        AiDynamicNode::Switch { on_change, .. }
        | AiDynamicNode::Checkbox { on_change, .. }
        | AiDynamicNode::Slider { on_change, .. }
        | AiDynamicNode::Select { on_change, .. }
        | AiDynamicNode::Segmented { on_change, .. }
        | AiDynamicNode::Textarea { on_change, .. }
        | AiDynamicNode::RadioGroup { on_change, .. } => {
            if count_handler_ops(on_change) > AI_DYNAMIC_MAX_OPS_PER_HANDLER {
                return Err(AiDynamicParseError::BudgetExceeded(
                    AI_DYNAMIC_ERR_OPS_LIMIT.to_string(),
                ));
            }
        }
        AiDynamicNode::FileExplorer { on_select, .. }
        | AiDynamicNode::Breadcrumb { on_select, .. } => {
            if count_handler_ops(on_select) > AI_DYNAMIC_MAX_OPS_PER_HANDLER {
                return Err(AiDynamicParseError::BudgetExceeded(
                    AI_DYNAMIC_ERR_OPS_LIMIT.to_string(),
                ));
            }
        }
        AiDynamicNode::PermissionPrompt {
            on_allow, on_deny, ..
        } => {
            if count_handler_ops(on_allow) > AI_DYNAMIC_MAX_OPS_PER_HANDLER
                || count_handler_ops(on_deny) > AI_DYNAMIC_MAX_OPS_PER_HANDLER
            {
                return Err(AiDynamicParseError::BudgetExceeded(
                    AI_DYNAMIC_ERR_OPS_LIMIT.to_string(),
                ));
            }
        }
        AiDynamicNode::WebView { url, .. } if !is_valid_webview_url(url, true) => {
            return Err(AiDynamicParseError::InvalidSpec(
                AI_DYNAMIC_ERR_INVALID_URL.to_string(),
            ));
        }
        _ => {}
    }
    Ok(())
}

/// Decodes and validates a normalized JSON value into an `AiDynamicSpec`.
///
/// # Arguments
///
/// - `Value` - Parsed JSON document.
/// - `bool` - Whether incomplete streaming children should be pruned before deserialization.
///
/// # Returns
///
/// - `Result<AiDynamicSpec, AiDynamicParseError>` - Validated specification or structured parse error.
pub(crate) fn decode_ai_dynamic_value(
    mut value: Value,
    prune_incomplete: bool,
) -> Result<AiDynamicSpec, AiDynamicParseError> {
    if let Some(obj) = value.as_object() {
        if let Some(inner) = obj
            .get(AI_DYNAMIC_KEY_SPEC)
            .filter(|v: &&Value| v.is_object())
        {
            value = inner.clone();
        } else if let Some(inner) = obj
            .get(AI_DYNAMIC_KEY_UI)
            .filter(|v: &&Value| v.is_object())
        {
            value = inner.clone();
        }
    }
    let Some(obj) = value.as_object_mut() else {
        return Err(AiDynamicParseError::InvalidSpec(
            AI_DYNAMIC_ERR_NOT_OBJECT.to_string(),
        ));
    };
    if !obj.contains_key(AI_DYNAMIC_KEY_INITIAL_STATE)
        && let Some(state_val) = obj.remove(AI_DYNAMIC_KEY_STATE)
    {
        let _: Option<Value> = obj.insert(AI_DYNAMIC_KEY_INITIAL_STATE.to_string(), state_val);
    }
    if !obj.contains_key(AI_DYNAMIC_KEY_ROOT)
        && (obj.contains_key(AI_DYNAMIC_KEY_TYPE)
            || obj.contains_key(AI_DYNAMIC_KEY_KIND)
            || obj.contains_key(AI_DYNAMIC_KEY_COMPONENT))
    {
        let mut root_val: Value = Value::Object(obj.clone());
        normalize_node_value(&mut root_val, prune_incomplete);
        let mut wrapper: Map<String, Value> = Map::new();
        let _: Option<Value> = wrapper.insert(
            AI_DYNAMIC_KEY_VERSION.to_string(),
            Value::from(AI_DYNAMIC_SCHEMA_VERSION),
        );
        let _: Option<Value> = wrapper.insert(AI_DYNAMIC_KEY_ROOT.to_string(), root_val);
        value = Value::Object(wrapper);
    } else if let Some(root_val) = obj.get_mut(AI_DYNAMIC_KEY_ROOT) {
        normalize_node_value(root_val, prune_incomplete);
    }
    if let Some(root_obj) = value.as_object_mut() {
        if let Some(on_mount_val) = root_obj.get_mut(AI_DYNAMIC_KEY_ON_MOUNT) {
            normalize_ops_value(on_mount_val, prune_incomplete);
        }
        if let Some(handlers_map) = root_obj
            .get_mut(AI_DYNAMIC_KEY_HANDLERS)
            .and_then(Value::as_object_mut)
        {
            for (_, ops_val) in handlers_map.iter_mut() {
                normalize_ops_value(ops_val, prune_incomplete);
            }
        }
    }
    let spec: AiDynamicSpec = from_value(value)
        .map_err(|err: Error| AiDynamicParseError::InvalidJson(err.to_string()))?;
    let mut node_count: usize = 0;
    let mut total_nodes: usize = 0;
    validate_ai_dynamic_node(spec.get_root(), 1, &mut node_count, &mut total_nodes)?;
    if count_handler_ops(spec.get_on_mount()) > AI_DYNAMIC_MAX_OPS_PER_HANDLER {
        return Err(AiDynamicParseError::BudgetExceeded(
            AI_DYNAMIC_ERR_OPS_LIMIT.to_string(),
        ));
    }
    for ops in spec.get_handlers().values() {
        if count_handler_ops(ops) > AI_DYNAMIC_MAX_OPS_PER_HANDLER {
            return Err(AiDynamicParseError::BudgetExceeded(
                AI_DYNAMIC_ERR_OPS_LIMIT.to_string(),
            ));
        }
    }
    Ok(spec)
}

/// Parses an LLM-generated `AiDynamicSpec` accepting both compact zero-JSON OpenUI-Lang and JSON with resilient repair and sandbox validation.
///
/// # Arguments
///
/// - `&str` - Raw JSON, OpenUI-Lang, or Markdown-fenced LLM output.
///
/// # Returns
///
/// - `Result<AiDynamicSpec, AiDynamicParseError>` - Validated specification or structured parse error.
pub(crate) fn parse_ai_dynamic_spec(raw: &str) -> Result<AiDynamicSpec, AiDynamicParseError> {
    if raw.trim().is_empty() {
        return Err(AiDynamicParseError::EmptyInput);
    }
    if looks_like_ai_openui(raw) {
        return compile_ai_openui_to_spec(raw, false);
    }
    let extracted: String = extract_json_payload(raw);
    if extracted.is_empty() {
        return Err(AiDynamicParseError::EmptyInput);
    }
    let repaired: String = repair_trailing_commas(&extracted);
    let parsed: Value = from_str(&repaired)
        .map_err(|err: Error| AiDynamicParseError::InvalidJson(err.to_string()))?;
    decode_ai_dynamic_value(parsed, false)
}

/// Auto-closes truncated JSON strings, arrays, and objects so partially streamed LLM JSON can be parsed progressively.
///
/// # Arguments
///
/// - `&str` - Truncated JSON prefix.
///
/// # Returns
///
/// - `String` - Syntactically balanced candidate JSON string.
pub(crate) fn auto_close_partial_json(partial: &str) -> String {
    let trimmed: &str = partial.trim();
    if trimmed.is_empty() {
        return String::new();
    }
    let mut out: String = String::with_capacity(trimmed.len() + 32);
    let mut stack: Vec<char> = Vec::new();
    let mut in_string: bool = false;
    let mut escaped: bool = false;
    for ch in trimmed.chars() {
        out.push(ch);
        if in_string {
            if escaped {
                escaped = false;
            } else if ch == '\\' {
                escaped = true;
            } else if ch == '"' {
                in_string = false;
            }
            continue;
        }
        match ch {
            '"' => in_string = true,
            '{' => stack.push('}'),
            '[' => stack.push(']'),
            '}' | ']' if stack.last().copied() == Some(ch) => {
                let _: Option<char> = stack.pop();
            }
            _ => {}
        }
    }
    if in_string {
        if escaped {
            let _: Option<char> = out.pop();
        }
        out.push('"');
    }
    loop {
        let end_trimmed: &str = out.trim_end();
        let trimmed_len: usize = end_trimmed.len();
        out.truncate(trimmed_len);
        if out.ends_with(',') {
            let _: Option<char> = out.pop();
            continue;
        }
        if out.ends_with(':') {
            out.push_str(AI_DYNAMIC_KW_NULL);
            continue;
        }
        break;
    }
    if stack.last().copied() == Some('}')
        && let Some(fixed) = drop_dangling_object_key(&out)
    {
        out = fixed;
    }
    while let Some(closer) = stack.pop() {
        out.push(closer);
    }
    repair_trailing_commas(&out)
}

/// Drops a dangling object property key without a colon at the tail of a truncated JSON object.
///
/// # Arguments
///
/// - `&str` - Balanced-quote partial JSON string before closing braces.
///
/// # Returns
///
/// - `Option<String>` - Trimmed JSON string when a dangling key was removed.
pub(crate) fn drop_dangling_object_key(src: &str) -> Option<String> {
    let trimmed: &str = src.trim_end();
    if !trimmed.ends_with('"') {
        return None;
    }
    let bytes: &[u8] = trimmed.as_bytes();
    let mut quote_start: usize = bytes.len().saturating_sub(1);
    while quote_start > 0 {
        quote_start -= 1;
        if bytes[quote_start] == b'"' {
            let mut backslashes: usize = 0;
            let mut check: usize = quote_start;
            while check > 0 && bytes[check - 1] == b'\\' {
                backslashes += 1;
                check -= 1;
            }
            if backslashes.is_multiple_of(2) {
                break;
            }
        }
    }
    let before: &str = trimmed[..quote_start].trim_end();
    if before.ends_with('{') || before.ends_with(',') {
        let cleaned: &str = before.trim_end_matches(',').trim_end();
        return Some(cleaned.to_string());
    }
    None
}

/// Progressively parses a partial or streaming LLM JSON payload by auto-closing truncated structures and pruning incomplete stub nodes.
///
/// # Arguments
///
/// - `&str` - Partial or complete JSON text (optionally wrapped in an unclosed Markdown fence).
///
/// # Returns
///
/// - `Option<AiDynamicSpec>` - Valid renderable specification when enough structure has arrived.
#[must_use]
pub(crate) fn parse_streaming_ai_dynamic_spec(partial_json: &str) -> Option<AiDynamicSpec> {
    if looks_like_ai_openui(partial_json) {
        return compile_ai_openui_to_spec(partial_json, true).ok();
    }
    if let Ok(full_spec) = parse_ai_dynamic_spec(partial_json) {
        return Some(full_spec);
    }
    let extracted: String = extract_json_payload(partial_json);
    if extracted.is_empty() {
        return None;
    }
    let closed: String = auto_close_partial_json(&extracted);
    if let Ok(val) = from_str::<Value>(&closed)
        && let Ok(spec) = decode_ai_dynamic_value(val, true)
    {
        return Some(spec);
    }
    let mut cut: usize = extracted.len();
    for _ in 0..8usize {
        let slice: &str = &extracted[..cut];
        let Some(prev_delim) = slice.rfind([',', '{', '[']) else {
            break;
        };
        if prev_delim == 0 {
            break;
        }
        let candidate: String = auto_close_partial_json(&extracted[..prev_delim]);
        if let Ok(val) = from_str::<Value>(&candidate)
            && let Ok(spec) = decode_ai_dynamic_value(val, true)
        {
            return Some(spec);
        }
        cut = prev_delim;
    }
    None
}

/// Converts a JSON value to a display string without surrounding quotes for strings.
///
/// # Arguments
///
/// - `&Value` - Input JSON value.
///
/// # Returns
///
/// - `String` - Formatted display string.
pub(crate) fn value_to_display_string(val: &Value) -> String {
    match val {
        Value::Null => String::new(),
        Value::Bool(flag) => {
            if *flag {
                AI_DYNAMIC_KW_TRUE.to_string()
            } else {
                AI_DYNAMIC_KW_FALSE.to_string()
            }
        }
        Value::Number(num) => {
            if let Some(int_v) = num.as_i64() {
                int_v.to_string()
            } else if let Some(uint_v) = num.as_u64() {
                uint_v.to_string()
            } else if let Some(float_v) = num.as_f64() {
                if float_v.fract().abs() < 1e-9 && float_v.abs() < 1e15 {
                    (float_v.round() as i64).to_string()
                } else {
                    format!("{float_v:.2}")
                        .trim_end_matches('0')
                        .trim_end_matches('.')
                        .to_string()
                }
            } else {
                num.to_string()
            }
        }
        Value::String(text) => text.clone(),
        other => other.to_string(),
    }
}

/// Converts a JSON value into a finite `f64` numeric scalar (`0.0` fallback).
///
/// # Arguments
///
/// - `&Value` - Input JSON value.
///
/// # Returns
///
/// - `f64` - Numeric value.
pub(crate) fn value_to_f64(val: &Value) -> f64 {
    match val {
        Value::Number(num) => num.as_f64().filter(|n: &f64| n.is_finite()).unwrap_or(0.0),
        Value::Bool(flag) => {
            if *flag {
                1.0
            } else {
                0.0
            }
        }
        Value::String(text) => text
            .trim()
            .parse::<f64>()
            .ok()
            .filter(|n: &f64| n.is_finite())
            .unwrap_or(0.0),
        Value::Array(items) => items.len() as f64,
        _ => 0.0,
    }
}

/// Converts a JSON value into a boolean truthiness flag.
///
/// # Arguments
///
/// - `&Value` - Input JSON value.
///
/// # Returns
///
/// - `bool` - Truthiness evaluation.
pub(crate) fn value_to_bool(val: &Value) -> bool {
    match val {
        Value::Null => false,
        Value::Bool(flag) => *flag,
        Value::Number(num) => num.as_f64().is_some_and(|n: f64| n.abs() > f64::EPSILON),
        Value::String(text) => !text.is_empty() && text != AI_DYNAMIC_KW_FALSE && text != "0",
        Value::Array(items) => !items.is_empty(),
        Value::Object(map) => !map.is_empty(),
    }
}

/// Converts a finite `f64` into a compact JSON `Value::Number` (integer when integral).
///
/// # Arguments
///
/// - `f64` - Numeric value.
///
/// # Returns
///
/// - `Value` - Compact JSON number value.
pub(crate) fn f64_to_json_value(num: f64) -> Value {
    if !num.is_finite() {
        return Value::from(0);
    }
    if num.fract().abs() < 1e-9 && num >= (i64::MIN as f64) && num <= (i64::MAX as f64) {
        return Value::from(num.round() as i64);
    }
    Number::from_f64(num)
        .map(Value::Number)
        .unwrap_or_else(|| Value::from(0))
}

/// Lexes a sandboxed dynamic expression string into an ordered vector of tokens.
///
/// # Arguments
///
/// - `&str` - Raw expression text.
///
/// # Returns
///
/// - `Vec<AiDynamicExprToken>` - Token stream.
pub(crate) fn tokenize_ai_dynamic_expr(expr: &str) -> Vec<AiDynamicExprToken> {
    let chars: Vec<char> = expr.chars().collect();
    let len: usize = chars.len();
    let mut idx: usize = 0;
    let mut tokens: Vec<AiDynamicExprToken> = Vec::new();
    while idx < len {
        let ch: char = chars[idx];
        if ch.is_whitespace() {
            idx += 1;
            continue;
        }
        if ch == '"' || ch == '\'' {
            let quote: char = ch;
            idx += 1;
            let mut text: String = String::new();
            while idx < len {
                let cur: char = chars[idx];
                if cur == '\\' && idx + 1 < len {
                    let next: char = chars[idx + 1];
                    match next {
                        'n' => text.push('\n'),
                        'r' => text.push('\r'),
                        't' => text.push('\t'),
                        _ => text.push(next),
                    }
                    idx += 2;
                } else if cur == quote {
                    idx += 1;
                    break;
                } else {
                    text.push(cur);
                    idx += 1;
                }
            }
            tokens.push(AiDynamicExprToken::Str(text));
            continue;
        }
        if ch.is_ascii_digit() {
            let start: usize = idx;
            let mut has_dot: bool = false;
            while idx < len {
                let cur: char = chars[idx];
                if cur.is_ascii_digit() {
                    idx += 1;
                } else if cur == '.' && !has_dot && idx + 1 < len && chars[idx + 1].is_ascii_digit()
                {
                    has_dot = true;
                    idx += 1;
                } else {
                    break;
                }
            }
            let raw_num: String = chars[start..idx].iter().collect();
            let parsed: f64 = raw_num.parse::<f64>().unwrap_or(0.0);
            tokens.push(AiDynamicExprToken::Number(parsed));
            continue;
        }
        if ch.is_ascii_alphabetic() || ch == '_' {
            let start: usize = idx;
            while idx < len && (chars[idx].is_ascii_alphanumeric() || chars[idx] == '_') {
                idx += 1;
            }
            let ident: String = chars[start..idx].iter().collect();
            match ident.as_str() {
                AI_DYNAMIC_KW_TRUE => tokens.push(AiDynamicExprToken::Bool(true)),
                AI_DYNAMIC_KW_FALSE => tokens.push(AiDynamicExprToken::Bool(false)),
                AI_DYNAMIC_KW_NULL => tokens.push(AiDynamicExprToken::Null),
                _ => tokens.push(AiDynamicExprToken::Ident(ident)),
            }
            continue;
        }
        let next: Option<char> = chars.get(idx + 1).copied();
        match (ch, next) {
            ('=', Some('=')) => {
                tokens.push(AiDynamicExprToken::EqEq);
                idx += 2;
            }
            ('!', Some('=')) => {
                tokens.push(AiDynamicExprToken::NotEq);
                idx += 2;
            }
            ('<', Some('=')) => {
                tokens.push(AiDynamicExprToken::LtEq);
                idx += 2;
            }
            ('>', Some('=')) => {
                tokens.push(AiDynamicExprToken::GtEq);
                idx += 2;
            }
            ('&', Some('&')) => {
                tokens.push(AiDynamicExprToken::AndAnd);
                idx += 2;
            }
            ('|', Some('|')) => {
                tokens.push(AiDynamicExprToken::OrOr);
                idx += 2;
            }
            ('.', _) => {
                tokens.push(AiDynamicExprToken::Dot);
                idx += 1;
            }
            (',', _) => {
                tokens.push(AiDynamicExprToken::Comma);
                idx += 1;
            }
            ('(', _) => {
                tokens.push(AiDynamicExprToken::LParen);
                idx += 1;
            }
            (')', _) => {
                tokens.push(AiDynamicExprToken::RParen);
                idx += 1;
            }
            ('[', _) => {
                tokens.push(AiDynamicExprToken::LBracket);
                idx += 1;
            }
            (']', _) => {
                tokens.push(AiDynamicExprToken::RBracket);
                idx += 1;
            }
            ('{', _) => {
                tokens.push(AiDynamicExprToken::LBrace);
                idx += 1;
            }
            ('}', _) => {
                tokens.push(AiDynamicExprToken::RBrace);
                idx += 1;
            }
            ('?', _) => {
                tokens.push(AiDynamicExprToken::Question);
                idx += 1;
            }
            (':', _) => {
                tokens.push(AiDynamicExprToken::Colon);
                idx += 1;
            }
            ('+', _) => {
                tokens.push(AiDynamicExprToken::Plus);
                idx += 1;
            }
            ('-', _) => {
                tokens.push(AiDynamicExprToken::Minus);
                idx += 1;
            }
            ('*', _) => {
                tokens.push(AiDynamicExprToken::Star);
                idx += 1;
            }
            ('/', _) => {
                tokens.push(AiDynamicExprToken::Slash);
                idx += 1;
            }
            ('%', _) => {
                tokens.push(AiDynamicExprToken::Percent);
                idx += 1;
            }
            ('<', _) => {
                tokens.push(AiDynamicExprToken::Lt);
                idx += 1;
            }
            ('>', _) => {
                tokens.push(AiDynamicExprToken::Gt);
                idx += 1;
            }
            ('!', _) => {
                tokens.push(AiDynamicExprToken::Bang);
                idx += 1;
            }
            _ => {
                idx += 1;
            }
        }
    }
    tokens
}

/// Evaluates a sandboxed dynamic expression against `state` and `scope`.
///
/// Supports arithmetic (`+ - * / %`), comparisons (`== != < <= > >=`), logical operators (`&& || !`), ternary (`cond ? a : b`), array/object literals, property/index access, `{{...}}` template strings, and built-in safe helpers (`len`, `round`, `floor`, `ceil`, `abs`, `min`, `max`, `upper`, `lower`, `trim`, `contains`, `str`, `num`, `count_where`).
///
/// # Arguments
///
/// - `&str` - Sandboxed expression or template string.
/// - `&AiDynamicStateMap` - Active reactive state map.
/// - `&AiDynamicEvalScope` - Active loop scope carrying `item` and `index` bindings.
///
/// # Returns
///
/// - `Value` - Evaluated deterministic JSON value (`Value::Null` on empty or malformed input).
#[must_use]
pub(crate) fn eval_ai_dynamic_expr(
    expr: &str,
    state: &AiDynamicStateMap,
    scope: &AiDynamicEvalScope,
) -> Value {
    let trimmed: &str = expr.trim();
    if trimmed.is_empty() {
        return Value::Null;
    }
    if trimmed.contains(AI_DYNAMIC_TEMPLATE_OPEN) && trimmed.contains(AI_DYNAMIC_TEMPLATE_CLOSE) {
        if trimmed.starts_with(AI_DYNAMIC_TEMPLATE_OPEN)
            && trimmed.ends_with(AI_DYNAMIC_TEMPLATE_CLOSE)
            && trimmed
                [AI_DYNAMIC_TEMPLATE_OPEN.len()..trimmed.len() - AI_DYNAMIC_TEMPLATE_CLOSE.len()]
                .find(AI_DYNAMIC_TEMPLATE_OPEN)
                .is_none()
        {
            let inner: &str = &trimmed
                [AI_DYNAMIC_TEMPLATE_OPEN.len()..trimmed.len() - AI_DYNAMIC_TEMPLATE_CLOSE.len()];
            return eval_ai_dynamic_expr(inner, state, scope);
        }
        return Value::String(interpolate_ai_dynamic_template(trimmed, state, scope));
    }
    let tokens: Rc<Vec<AiDynamicExprToken>> = tokenize_ai_dynamic_expr_cached(trimmed);
    if tokens.is_empty() {
        return Value::Null;
    }
    let mut parser: AiDynamicExprParser<'_> = AiDynamicExprParser {
        tokens: tokens.as_slice(),
        pos: 0,
        state,
        scope,
        depth: 0,
    };
    parser.parse_ternary()
}

/// Tokenizes `expr` using the bounded per-thread cache to eliminate repeated lexing on reactive reads.
///
/// # Arguments
///
/// - `&str` - Trimmed sandboxed dynamic expression text.
///
/// # Returns
///
/// - `Rc<Vec<AiDynamicExprToken>>` - Shared reference-counted token slice.
pub(crate) fn tokenize_ai_dynamic_expr_cached(expr: &str) -> Rc<Vec<AiDynamicExprToken>> {
    AI_DYNAMIC_EXPR_CACHE.with(|cell: &RefCell<AiDynamicExprTokenCache>| {
        let mut cache: RefMut<'_, AiDynamicExprTokenCache> = cell.borrow_mut();
        if let Some(hit) = cache.get_entries().get(expr) {
            let shared: Rc<Vec<AiDynamicExprToken>> = Rc::clone(hit);
            let next_hits: u64 = cache.get_hits().saturating_add(1);
            let _: &mut AiDynamicExprTokenCache = cache.set_hits(next_hits);
            return shared;
        }
        let next_misses: u64 = cache.get_misses().saturating_add(1);
        let _: &mut AiDynamicExprTokenCache = cache.set_misses(next_misses);
        let tokens: Rc<Vec<AiDynamicExprToken>> = Rc::new(tokenize_ai_dynamic_expr(expr));
        if cache.get_entries().len() >= AI_DYNAMIC_EXPR_CACHE_CAPACITY
            && let Some(evicted) = cache.get_mut_order().pop_front()
        {
            let _: Option<Rc<Vec<AiDynamicExprToken>>> = cache.get_mut_entries().remove(&evicted);
        }
        let key: String = expr.to_string();
        cache.get_mut_order().push_back(key.clone());
        let _: Option<Rc<Vec<AiDynamicExprToken>>> =
            cache.get_mut_entries().insert(key, Rc::clone(&tokens));
        tokens
    })
}

/// Returns `(hits, misses)` counters from the thread-local dynamic expression token cache.
///
/// # Returns
///
/// - `(u64, u64)` - Cache hit count and miss count.
#[must_use]
pub(crate) fn ai_dynamic_expr_cache_stats() -> (u64, u64) {
    AI_DYNAMIC_EXPR_CACHE.with(|cell: &RefCell<AiDynamicExprTokenCache>| {
        let cache: Ref<'_, AiDynamicExprTokenCache> = cell.borrow();
        (cache.get_hits(), cache.get_misses())
    })
}

/// Clears the thread-local dynamic expression token cache and resets its counters.
pub(crate) fn clear_ai_dynamic_expr_cache() {
    AI_DYNAMIC_EXPR_CACHE.with(|cell: &RefCell<AiDynamicExprTokenCache>| {
        let mut cache: RefMut<'_, AiDynamicExprTokenCache> = cell.borrow_mut();
        cache.get_mut_entries().clear();
        cache.get_mut_order().clear();
        let _: &mut AiDynamicExprTokenCache = cache.set_hits(0).set_misses(0);
    });
}

/// Captures a serializable [`AiDynamicStateSnapshot`] from live dynamic UI state.
///
/// # Arguments
///
/// - `u32` - Specification schema version.
/// - `u64` - Monotonic specification or stream revision.
/// - `&AiDynamicStateMap` - Live reactive state map.
///
/// # Returns
///
/// - `AiDynamicStateSnapshot` - Captured state snapshot.
#[must_use]
pub(crate) fn capture_ai_dynamic_state_snapshot(
    version: u32,
    revision: u64,
    state: &AiDynamicStateMap,
) -> AiDynamicStateSnapshot {
    AiDynamicStateSnapshot::new(version, revision, state.clone())
}

/// Migrates a captured [`AiDynamicStateSnapshot`] onto a newly updated specification's `target_initial` state, preserving all user-edited keys while seeding newly introduced defaults.
///
/// # Arguments
///
/// - `&AiDynamicStateSnapshot` - Previously captured dynamic state snapshot.
/// - `&AiDynamicStateMap` - Target specification's `initial_state` defaults.
///
/// # Returns
///
/// - `AiDynamicStateMap` - Merged state preserving user edits plus new default keys.
#[must_use]
pub(crate) fn migrate_ai_dynamic_state_snapshot(
    snapshot: &AiDynamicStateSnapshot,
    target_initial: &AiDynamicStateMap,
) -> AiDynamicStateMap {
    let mut merged: AiDynamicStateMap = target_initial.clone();
    for (k, v) in snapshot.get_state().iter() {
        let _: Option<Value> = merged.insert(k.clone(), v.clone());
    }
    merged
}

/// Computes a deterministic sibling reconciliation key for an [`AiDynamicNode`].
///
/// # Arguments
///
/// - `&AiDynamicNode` - Declarative dynamic node.
/// - `usize` - 0-based sibling slot index.
///
/// # Returns
///
/// - `String` - Stable reconciliation key.
#[must_use]
pub(crate) fn ai_dynamic_node_stable_key(node: &AiDynamicNode, index: usize) -> String {
    match node {
        AiDynamicNode::Column { .. } => format!("col:{index}"),
        AiDynamicNode::Row { .. } => format!("row:{index}"),
        AiDynamicNode::Grid { .. } => format!("grid:{index}"),
        AiDynamicNode::Card { title, .. } => format!("card:{index}:{title}"),
        AiDynamicNode::Scroll { .. } => format!("scroll:{index}"),
        AiDynamicNode::Box { .. } => format!("box:{index}"),
        AiDynamicNode::Stack { .. } => format!("stack:{index}"),
        AiDynamicNode::Input { state_key, .. } => format!("input:{state_key}:{index}"),
        AiDynamicNode::Textarea { state_key, .. } => format!("textarea:{state_key}:{index}"),
        AiDynamicNode::Switch { state_key, .. } => format!("switch:{state_key}:{index}"),
        AiDynamicNode::Checkbox { state_key, .. } => format!("checkbox:{state_key}:{index}"),
        AiDynamicNode::Slider { state_key, .. } => format!("slider:{state_key}:{index}"),
        AiDynamicNode::Select { state_key, .. } => format!("select:{state_key}:{index}"),
        AiDynamicNode::Segmented { state_key, .. } => format!("segmented:{state_key}:{index}"),
        AiDynamicNode::RadioGroup { state_key, .. } => format!("radio:{state_key}:{index}"),
        AiDynamicNode::Tabs { state_key, .. } => format!("tabs:{state_key}:{index}"),
        AiDynamicNode::Collapsible {
            state_key, title, ..
        } => format!("collapsible:{state_key}:{title}:{index}"),
        AiDynamicNode::Canvas2d { .. } => format!("canvas2d:{index}"),
        AiDynamicNode::Viewport3d { title, .. } => format!("viewport3d:{index}:{title}"),
        AiDynamicNode::Modal {
            state_key, title, ..
        } => format!("modal:{state_key}:{title}:{index}"),
        _ => format!("node:{index}"),
    }
}

/// Returns the direct child slice for container [`AiDynamicNode`] variants that support in-place keyed reconciliation.
///
/// # Arguments
///
/// - `&AiDynamicNode` - Declarative dynamic node.
///
/// # Returns
///
/// - `Option<&[AiDynamicNode]>` - Child slice for reconcilable containers, or `None` for leaf/specialized nodes.
#[must_use]
pub(crate) fn ai_dynamic_reconcilable_children(node: &AiDynamicNode) -> Option<&[AiDynamicNode]> {
    match node {
        AiDynamicNode::Column { children, .. }
        | AiDynamicNode::Row { children, .. }
        | AiDynamicNode::Grid { children, .. }
        | AiDynamicNode::Card { children, .. }
        | AiDynamicNode::Scroll { children, .. }
        | AiDynamicNode::Box { children, .. }
        | AiDynamicNode::Stack { children, .. } => Some(children.as_slice()),
        _ => None,
    }
}

/// Returns `true` when `prev` and `next` share the same reconcilable container variant and identical shell properties (ignoring `children`).
///
/// # Arguments
///
/// - `&AiDynamicNode` - Previously mounted node specification.
/// - `&AiDynamicNode` - Incoming updated node specification.
///
/// # Returns
///
/// - `bool` - `true` when the container shell node can be preserved while reconciling its children in place.
#[must_use]
pub(crate) fn ai_dynamic_container_shell_eq(prev: &AiDynamicNode, next: &AiDynamicNode) -> bool {
    match (prev, next) {
        (
            AiDynamicNode::Column {
                gap: g1,
                padding: p1,
                align: a1,
                ..
            },
            AiDynamicNode::Column {
                gap: g2,
                padding: p2,
                align: a2,
                ..
            },
        ) => g1.to_bits() == g2.to_bits() && p1.to_bits() == p2.to_bits() && a1 == a2,
        (
            AiDynamicNode::Row {
                gap: g1,
                wrap: w1,
                align: a1,
                dir: d1,
                ..
            },
            AiDynamicNode::Row {
                gap: g2,
                wrap: w2,
                align: a2,
                dir: d2,
                ..
            },
        ) => g1.to_bits() == g2.to_bits() && w1 == w2 && a1 == a2 && d1 == d2,
        (
            AiDynamicNode::Grid {
                columns: c1,
                template: t1,
                gap: g1,
                dir: d1,
                ..
            },
            AiDynamicNode::Grid {
                columns: c2,
                template: t2,
                gap: g2,
                dir: d2,
                ..
            },
        ) => c1 == c2 && t1 == t2 && g1.to_bits() == g2.to_bits() && d1 == d2,
        (
            AiDynamicNode::Card {
                title: t1,
                subtitle: s1,
                ..
            },
            AiDynamicNode::Card {
                title: t2,
                subtitle: s2,
                ..
            },
        ) => t1 == t2 && s1 == s2,
        (
            AiDynamicNode::Scroll { max_height: h1, .. },
            AiDynamicNode::Scroll { max_height: h2, .. },
        ) => h1.to_bits() == h2.to_bits(),
        (
            AiDynamicNode::Box {
                style: st1,
                style_expr: se1,
                on_click: oc1,
                ..
            },
            AiDynamicNode::Box {
                style: st2,
                style_expr: se2,
                on_click: oc2,
                ..
            },
        ) => st1 == st2 && se1 == se2 && oc1 == oc2,
        (AiDynamicNode::Stack { style: st1, .. }, AiDynamicNode::Stack { style: st2, .. }) => {
            st1 == st2
        }
        _ => false,
    }
}

/// Mounts the empty shell of a reconcilable container node, returning `(outer_node_id, children_host_id)`.
///
/// # Arguments
///
/// - `&AiDynamicNode` - Reconcilable container node specification.
/// - `AiDynamicRuntime` - Shared dynamic runtime context.
/// - `AiDynamicEvalScope` - Active loop evaluation scope.
///
/// # Returns
///
/// - `Option<(NodeId, NodeId)>` - Outer scene node and direct child-host scene node, or `None` for non-container nodes.
pub(crate) fn mount_ai_dynamic_container_shell(
    node: &AiDynamicNode,
    runtime: AiDynamicRuntime,
    scope: AiDynamicEvalScope,
) -> Option<(NodeId, NodeId)> {
    let base_tokens: ThemeTokens = runtime.get_tokens();
    match node {
        AiDynamicNode::Column {
            gap,
            padding,
            align,
            ..
        } => {
            let safe_gap: f32 = if gap.is_finite() && *gap >= 0.0 {
                *gap
            } else {
                AI_DYNAMIC_DEFAULT_GAP
            };
            let safe_pad: f32 = if padding.is_finite() && *padding >= 0.0 {
                *padding
            } else {
                0.0
            };
            let align_items: AlignItems = map_ai_dynamic_align(*align);
            let mut col_style: Style = style! {
                Width::Size(Length::Percent(100.0))
                Width::Min(Length::Number(0.0))
                Space::Gap(Length::Number(safe_gap))
                Space::Padding(Edges::all(safe_pad))
            };
            let _: &mut LayoutStyle = col_style.get_mut_layout().set_align_items(align_items);
            let node_id: NodeId = view! {
                column {
                    style: col_style
                }
            };
            Some((node_id, node_id))
        }
        AiDynamicNode::Row {
            gap,
            wrap,
            align,
            dir,
            ..
        } => {
            let safe_gap: f32 = if gap.is_finite() && *gap >= 0.0 {
                *gap
            } else {
                AI_DYNAMIC_DEFAULT_GAP
            };
            let align_items: AlignItems = map_ai_dynamic_align(*align);
            let wrap_mode: FlexWrap = if *wrap {
                FlexWrap::Wrap
            } else {
                FlexWrap::NoWrap
            };
            let layout_dir: LayoutDirection = parse_ai_dynamic_direction(dir);
            let mut row_style: Style = style! {
                Width::Size(Length::Percent(100.0))
                Width::Min(Length::Number(0.0))
                Space::Gap(Length::Number(safe_gap))
            };
            let _: &mut LayoutStyle = row_style
                .get_mut_layout()
                .set_flex_wrap(wrap_mode)
                .set_align_items(align_items)
                .set_direction(layout_dir);
            let node_id: NodeId = view! {
                row {
                    style: row_style
                }
            };
            Some((node_id, node_id))
        }
        AiDynamicNode::Grid {
            columns,
            template,
            gap,
            dir,
            ..
        } => {
            let ctx: Context = Context::current();
            let bp_sig: Signal<Breakpoint> = ctx.get_breakpoint();
            let target_cols: u16 = (*columns).clamp(1, AI_DYNAMIC_MAX_GRID_COLS) as u16;
            let tpl_trimmed: String = template.trim().to_string();
            let layout_dir: LayoutDirection = parse_ai_dynamic_direction(dir);
            let safe_gap: f32 = if gap.is_finite() && *gap >= 0.0 {
                *gap
            } else {
                AI_DYNAMIC_DEFAULT_GAP
            };
            let grid_style = move || -> Style {
                let tracks: GridTracks = match bp_sig.get() {
                    Breakpoint::Compact => GridTracks::Count(1),
                    Breakpoint::Medium => GridTracks::Count(target_cols.min(2)),
                    Breakpoint::Expanded => {
                        if !tpl_trimmed.is_empty() {
                            GridTracks::template(&tpl_trimmed)
                        } else {
                            GridTracks::Count(target_cols)
                        }
                    }
                };
                let mut st: Style = style! {
                    Layout::GridColumns(tracks)
                    Width::Size(Length::Percent(100.0))
                    Width::Min(Length::Number(0.0))
                    Space::Gap(Length::Number(safe_gap))
                };
                let _: &mut LayoutStyle = st.get_mut_layout().set_direction(layout_dir);
                st
            };
            let node_id: NodeId = view! {
                grid {
                    bind_style: grid_style
                }
            };
            Some((node_id, node_id))
        }
        AiDynamicNode::Card {
            title, subtitle, ..
        } => {
            let st_now: AiDynamicStateMap = runtime.get_state().get_untracked();
            let resolved_title: String = interpolate_ai_dynamic_template(title, &st_now, &scope);
            let resolved_sub: String = interpolate_ai_dynamic_template(subtitle, &st_now, &scope);
            let inner_style: Style = style! {
                Width::Size(Length::Percent(100.0))
                Width::Min(Length::Number(0.0))
                Space::Gap(Length::Number(SPACE_SM))
            };
            let body: NodeId = view! {
                column {
                    style: inner_style
                }
            };
            let live_tok: ThemeTokens = live_tokens_untracked(base_tokens);
            let card: EuvCard = EuvCard::new(resolved_title, live_tok)
                .subtitle(resolved_sub)
                .child(body);
            Some((card.mount(), body))
        }
        AiDynamicNode::Scroll { max_height, .. } => {
            let safe_h: f32 = if max_height.is_finite() && *max_height > 40.0 {
                *max_height
            } else {
                AI_DYNAMIC_DEFAULT_SCROLL_MAX_H
            };
            let scroll_style: Style = style! {
                Width::Size(Length::Percent(100.0))
                Width::Min(Length::Number(0.0))
                Height::Max(Length::Number(safe_h))
                Space::Gap(Length::Number(SPACE_SM))
                Layout::Overflow(Overflow::Scroll)
            };
            let node_id: NodeId = view! {
                column {
                    style: scroll_style
                }
            };
            Some((node_id, node_id))
        }
        AiDynamicNode::Box {
            style: box_spec,
            style_expr,
            on_click,
            ..
        } => {
            let static_style: AiDynamicStyle = box_spec.clone();
            let expr_owned: String = style_expr.clone();
            let rt_st: AiDynamicRuntime = runtime.clone();
            let sc_st: AiDynamicEvalScope = scope.clone();
            let clickable: bool = !on_click.is_empty();
            let dynamic_style_fn = move || -> Style {
                let live: ThemeTokens = use_live_tokens(base_tokens);
                let mut compiled: Style = compile_ai_dynamic_style(&static_style, live);
                if !expr_owned.trim().is_empty() {
                    let st_map: AiDynamicStateMap = rt_st.get_state().get();
                    let eval_val: Value = eval_ai_dynamic_expr(&expr_owned, &st_map, &sc_st);
                    if let Ok(override_spec) = from_value::<AiDynamicStyle>(eval_val) {
                        let ov: Style = compile_ai_dynamic_style(&override_spec, live);
                        compiled = compiled.with_overrides(Some(ov));
                    }
                }
                if clickable && static_style.get_cursor().is_empty() {
                    compiled = compiled.apply(Interact::Cursor(CursorIcon::Pointer));
                }
                compiled
            };
            let box_node: NodeId = view! {
                column {
                    bind_style: dynamic_style_fn
                }
            };
            apply_ai_dynamic_style_scene_effects(&Context::current(), box_node, box_spec);
            if !on_click.is_empty() {
                let ops_owned: Vec<AiDynamicOp> = on_click.clone();
                let rt_clk: AiDynamicRuntime = runtime.clone();
                let sc_clk: AiDynamicEvalScope = scope.clone();
                let mut ctx: Context = Context::current();
                ctx.on_click(box_node, move |_: &Event| {
                    rt_clk.execute_ops(&ops_owned, &sc_clk);
                });
            }
            Some((box_node, box_node))
        }
        AiDynamicNode::Stack {
            style: stack_spec, ..
        } => {
            let static_style: AiDynamicStyle = stack_spec.clone();
            let stack_style_fn = move || -> Style {
                let live: ThemeTokens = use_live_tokens(base_tokens);
                let base: Style = style! {
                    Layout::Position(Position::Relative)
                    Width::Size(Length::Percent(100.0))
                };
                let custom: Style = compile_ai_dynamic_style(&static_style, live);
                base.with_overrides(Some(custom))
            };
            let stack_node: NodeId = view! {
                view {
                    bind_style: stack_style_fn
                }
            };
            apply_ai_dynamic_style_scene_effects(&Context::current(), stack_node, stack_spec);
            Some((stack_node, stack_node))
        }
        _ => None,
    }
}

/// Applies optional scene-level visual effects (`backdrop_blur` glassmorphism and declarative `transition_ms` entrance) declared on `spec` to `node_id`.
///
/// # Arguments
///
/// - `&Context` - Active UI mounting context.
/// - `NodeId` - Target mounted scene node.
/// - `&AiDynamicStyle` - Declarative dynamic style descriptor.
pub(crate) fn apply_ai_dynamic_style_scene_effects(
    ctx: &Context,
    node_id: NodeId,
    spec: &AiDynamicStyle,
) {
    if let Some(blur) = spec.get_backdrop_blur()
        && blur.is_finite()
        && blur > 0.0
    {
        ctx.get_scene().mutate(move |tree: &mut SceneTree| {
            tree.set_backdrop_blur(node_id, blur.clamp(0.0, 64.0));
        });
    }
    let spring_lower: String = spec.get_spring_preset().trim().to_ascii_lowercase();
    let spring_easing: Option<Easing> = match spring_lower.as_str() {
        AI_STYLE_SPRING_GENTLE => Some(Easing::SpringGentle),
        AI_STYLE_SPRING_SNAPPY => Some(Easing::SpringSnappy),
        AI_STYLE_SPRING_BOUNCY => Some(Easing::EaseOutBack),
        _ => None,
    };
    let effective_ms: u32 = spec
        .get_transition_ms()
        .unwrap_or(if spring_easing.is_some() { 260 } else { 0 });
    if effective_ms > 0 {
        let secs: f32 = (effective_ms.clamp(16, 2000) as f32) / 1000.0;
        let dur: f32 = motion_duration(secs);
        if dur > 0.0 {
            let chosen_easing: Easing = spring_easing.unwrap_or(MOTION_EASE_ENTER);
            let with_spring_rise: bool = spring_easing.is_some();
            ctx.get_scene().mutate(move |tree: &mut SceneTree| {
                let mut transition: NodeTransition = NodeTransition::for_node(node_id);
                let _: &mut NodeTransition = transition
                    .set_duration(dur.max(0.016))
                    .set_from_opacity(0.0)
                    .set_to_opacity(1.0);
                if with_spring_rise {
                    let _: &mut NodeTransition = transition
                        .set_from_tx(0.0)
                        .set_from_ty(10.0)
                        .set_to_tx(0.0)
                        .set_to_ty(0.0)
                        .set_from_scale(0.96)
                        .set_to_scale(1.0);
                }
                let _: &mut NodeTransition = transition.set_easing(chosen_easing);
                tree.start_transition(transition);
            });
        }
    }
}

/// Applies a smooth reduced-motion-aware streaming entrance transition onto a newly arrived scene node.
///
/// # Arguments
///
/// - `&Context` - Active UI mounting context.
/// - `NodeId` - Newly mounted streaming scene node.
pub(crate) fn start_ai_dynamic_stream_entrance(ctx: &Context, node_id: NodeId) {
    let dur: f32 = motion_duration(AI_DYNAMIC_STREAM_ENTER_SECS);
    if dur <= 0.0 {
        return;
    }
    ctx.get_scene().mutate(move |tree: &mut SceneTree| {
        let mut transition: NodeTransition = NodeTransition::for_node(node_id);
        let _: &mut NodeTransition = transition
            .set_duration(dur.max(0.016))
            .set_from_opacity(0.0)
            .set_to_opacity(1.0)
            .set_from_tx(0.0)
            .set_from_ty(AI_DYNAMIC_STREAM_ENTER_Y_OFFSET)
            .set_to_tx(0.0)
            .set_to_ty(0.0)
            .set_easing(MOTION_EASE_ENTER);
        tree.start_transition(transition);
    });
}

/// Disposes a mounted dynamic slot and all of its recursively owned child scopes.
///
/// # Arguments
///
/// - `AiDynamicMountedSlot` - Mounted slot to tear down.
pub(crate) fn dispose_ai_dynamic_slot(slot: AiDynamicMountedSlot) {
    for child in slot.child_slots {
        dispose_ai_dynamic_slot(child);
    }
    slot.scope.dispose();
}

/// Mounts a fresh [`AiDynamicMountedSlot`] with its own isolated reactive `Scope` and recursive keyed child slots.
///
/// # Arguments
///
/// - `&AiDynamicNode` - Declarative node specification.
/// - `String` - Stable reconciliation key.
/// - `AiDynamicRuntime` - Shared dynamic runtime context.
/// - `AiDynamicEvalScope` - Active loop evaluation scope.
/// - `usize` - 1-based recursion depth.
/// - `bool` - When `true`, attaches a smooth streaming entrance transition to the mounted node.
/// - `&mut AiDynamicReconcileStats` - Mutable reconciliation stats accumulator.
///
/// # Returns
///
/// - `AiDynamicMountedSlot` - Mounted recursive slot handle.
pub(crate) fn mount_ai_dynamic_slot(
    node: &AiDynamicNode,
    key: String,
    runtime: AiDynamicRuntime,
    scope: AiDynamicEvalScope,
    depth: usize,
    animate_entrance: bool,
    stats: &mut AiDynamicReconcileStats,
) -> AiDynamicMountedSlot {
    let ctx: Context = Context::current();
    let mounted_count: u64 = stats.get_mounted_nodes().saturating_add(1);
    let _: &mut AiDynamicReconcileStats = stats.set_mounted_nodes(mounted_count);
    if depth <= AI_DYNAMIC_MAX_DEPTH
        && let Some(children) = ai_dynamic_reconcilable_children(node)
    {
        let (slot_scope, shell_opt): (Scope, Option<(NodeId, NodeId)>) = Scope::run(|_: Scope| {
            mount_ai_dynamic_container_shell(node, runtime.clone(), scope.clone())
        });
        if let Some((outer_id, host_id)) = shell_opt {
            let mut child_slots: Vec<AiDynamicMountedSlot> = Vec::with_capacity(children.len());
            let mut child_ids: Vec<NodeId> = Vec::with_capacity(children.len());
            for (idx, child) in children.iter().enumerate() {
                let child_key: String = ai_dynamic_node_stable_key(child, idx);
                let mounted_child: AiDynamicMountedSlot = mount_ai_dynamic_slot(
                    child,
                    child_key,
                    runtime.clone(),
                    scope.clone(),
                    depth + 1,
                    false,
                    stats,
                );
                child_ids.push(mounted_child.node_id);
                child_slots.push(mounted_child);
            }
            if !child_ids.is_empty() {
                ctx.get_scene().mutate(move |tree: &mut SceneTree| {
                    tree.replace_children(host_id, &child_ids);
                });
            }
            if animate_entrance {
                start_ai_dynamic_stream_entrance(&ctx, outer_id);
            }
            return AiDynamicMountedSlot {
                key,
                spec: node.clone(),
                node_id: outer_id,
                children_host_id: Some(host_id),
                child_slots,
                scope: slot_scope,
            };
        }
        slot_scope.dispose();
    }
    let (slot_scope, node_id): (Scope, NodeId) =
        Scope::run(|_: Scope| mount_ai_dynamic_node(node, runtime, scope, depth));
    if animate_entrance {
        start_ai_dynamic_stream_entrance(&ctx, node_id);
    }
    AiDynamicMountedSlot {
        key,
        spec: node.clone(),
        node_id,
        children_host_id: None,
        child_slots: Vec::new(),
        scope: slot_scope,
    }
}

/// Reconciles an existing [`AiDynamicMountedSlot`] against `next_node` in place, preserving unchanged `NodeId`s, focus, scroll offsets, and live subtrees.
///
/// # Arguments
///
/// - `AiDynamicMountedSlot` - Previously mounted slot.
/// - `&AiDynamicNode` - Target updated node specification.
/// - `String` - Stable reconciliation key for `next_node`.
/// - `&AiDynamicReconcileCtx` - Shared reconciliation context and environment flags.
/// - `&mut AiDynamicReconcileStats` - Mutable reconciliation stats accumulator.
///
/// # Returns
///
/// - `AiDynamicMountedSlot` - Reconciled slot handle.
pub(crate) fn reconcile_ai_dynamic_slot(
    mut prev: AiDynamicMountedSlot,
    next_node: &AiDynamicNode,
    next_key: String,
    rctx: &AiDynamicReconcileCtx,
    stats: &mut AiDynamicReconcileStats,
) -> AiDynamicMountedSlot {
    if rctx.same_env && prev.spec == *next_node {
        let reused: u64 = stats.get_reused_nodes().saturating_add(1);
        let _: &mut AiDynamicReconcileStats = stats.set_reused_nodes(reused);
        prev.key = next_key;
        return prev;
    }
    if rctx.same_env
        && rctx.depth <= AI_DYNAMIC_MAX_DEPTH
        && ai_dynamic_container_shell_eq(&prev.spec, next_node)
        && let Some(host_id) = prev.children_host_id
        && let Some(next_children) = ai_dynamic_reconcilable_children(next_node)
    {
        let reused: u64 = stats.get_reused_nodes().saturating_add(1);
        let _: &mut AiDynamicReconcileStats = stats.set_reused_nodes(reused);
        let old_child_ids: Vec<NodeId> = prev
            .child_slots
            .iter()
            .map(|slot: &AiDynamicMountedSlot| slot.node_id)
            .collect();
        let mut old_by_key: HashMap<String, AiDynamicMountedSlot> =
            HashMap::with_capacity(prev.child_slots.len());
        for old_slot in prev.child_slots.drain(..) {
            let _: Option<AiDynamicMountedSlot> = old_by_key.insert(old_slot.key.clone(), old_slot);
        }
        let child_ctx: AiDynamicReconcileCtx = AiDynamicReconcileCtx {
            runtime: rctx.runtime.clone(),
            scope: rctx.scope.clone(),
            depth: rctx.depth + 1,
            same_env: rctx.same_env,
            animate_new: rctx.animate_new,
        };
        let mut next_slots: Vec<AiDynamicMountedSlot> = Vec::with_capacity(next_children.len());
        let mut next_ids: Vec<NodeId> = Vec::with_capacity(next_children.len());
        for (idx, child) in next_children.iter().enumerate() {
            let child_key: String = ai_dynamic_node_stable_key(child, idx);
            let reconciled_child: AiDynamicMountedSlot =
                if let Some(existing) = old_by_key.remove(&child_key) {
                    reconcile_ai_dynamic_slot(existing, child, child_key, &child_ctx, stats)
                } else {
                    mount_ai_dynamic_slot(
                        child,
                        child_key,
                        child_ctx.runtime.clone(),
                        child_ctx.scope.clone(),
                        child_ctx.depth,
                        child_ctx.animate_new,
                        stats,
                    )
                };
            next_ids.push(reconciled_child.node_id);
            next_slots.push(reconciled_child);
        }
        for (_, dropped) in old_by_key {
            let removed: u64 = stats.get_removed_nodes().saturating_add(1);
            let _: &mut AiDynamicReconcileStats = stats.set_removed_nodes(removed);
            dispose_ai_dynamic_slot(dropped);
        }
        if next_ids != old_child_ids {
            let ctx: Context = Context::current();
            ctx.get_scene().mutate(move |tree: &mut SceneTree| {
                tree.replace_children(host_id, &next_ids);
            });
        }
        prev.key = next_key;
        prev.spec = next_node.clone();
        prev.child_slots = next_slots;
        return prev;
    }
    let replaced: u64 = stats.get_replaced_nodes().saturating_add(1);
    let _: &mut AiDynamicReconcileStats = stats.set_replaced_nodes(replaced);
    dispose_ai_dynamic_slot(prev);
    mount_ai_dynamic_slot(
        next_node,
        next_key,
        rctx.runtime.clone(),
        rctx.scope.clone(),
        rctx.depth,
        rctx.animate_new,
        stats,
    )
}

/// Mounts a persistent reactive header, toast/webview hosts, and keyed-reconciled content container for live `SpecSignal`, `JsonSignal`, or `StreamSignal` dynamic surfaces.
///
/// # Arguments
///
/// - `Signal<AiDynamicStateMap>` - Shared reactive dynamic state map.
/// - `Rc<RefCell<AudioBus>>` - Shared audio bus.
/// - `Option<AiDynamicHostCallback>` - Optional host bridge callback.
/// - `ThemeTokens` - Base theme tokens.
/// - `(bool, bool, AiDynamicSandboxPolicy)` - `(hide_header, show_telemetry_hud, sandbox_policy)` options.
/// - `F` - Reactive resolver returning `None` (empty), `Some(Ok((spec, is_streaming)))`, or `Some(Err(err_msg))`.
///
/// # Returns
///
/// - `NodeId` - Mounted outer body container node.
pub(crate) fn mount_ai_dynamic_reconciled_host<F>(
    shared_state: Signal<AiDynamicStateMap>,
    shared_audio: Rc<RefCell<AudioBus>>,
    host_cb: Option<AiDynamicHostCallback>,
    base_tokens: ThemeTokens,
    (hide_header, show_telemetry_hud, sandbox_policy): (bool, bool, AiDynamicSandboxPolicy),
    mut resolve_spec: F,
) -> NodeId
where
    F: FnMut(ThemeTokens) -> Option<Result<(AiDynamicSpec, bool), String>> + 'static,
{
    let title_sig: Signal<String> = Signal::new(String::new());
    let subtitle_sig: Signal<String> = Signal::new(String::new());
    let streaming_sig: Signal<bool> = Signal::new(false);
    let mut base_runtime: AiDynamicRuntime = AiDynamicRuntime::create(
        shared_state,
        Rc::new(AiDynamicStateMap::new()),
        Rc::new(BTreeMap::new()),
        Rc::clone(&shared_audio),
        host_cb.clone(),
        base_tokens,
    );
    let _: &mut AiDynamicRuntime = base_runtime
        .set_sandbox_policy(sandbox_policy)
        .set_show_telemetry_hud(show_telemetry_hud);
    let mut top_nodes: Vec<NodeId> = Vec::new();
    if show_telemetry_hud {
        top_nodes.push(render_ai_dynamic_telemetry_hud(
            base_tokens,
            sandbox_policy,
            shared_state,
            base_runtime.get_diagnostic(),
        ));
    }
    if !hide_header {
        let header_slot = move || -> Vec<NodeId> {
            let title_tpl: String = title_sig.get();
            let sub_tpl: String = subtitle_sig.get();
            let is_streaming: bool = streaming_sig.get();
            if title_tpl.is_empty() && sub_tpl.is_empty() && !is_streaming {
                return Vec::new();
            }
            let rt_title: Signal<AiDynamicStateMap> = shared_state;
            let rt_sub: Signal<AiDynamicStateMap> = shared_state;
            let has_title_text: bool = !title_tpl.is_empty();
            let has_sub_text: bool = !sub_tpl.is_empty();
            let title_has_tpl: bool = title_tpl.contains("{{");
            let sub_has_tpl: bool = sub_tpl.contains("{{");
            let title_text = move || -> String {
                if !title_has_tpl {
                    return title_tpl.clone();
                }
                rt_title.with_ref(|st: &AiDynamicStateMap| {
                    interpolate_ai_dynamic_template(&title_tpl, st, &AiDynamicEvalScope::default())
                })
            };
            let sub_text = move || -> String {
                if !sub_has_tpl {
                    return sub_tpl.clone();
                }
                rt_sub.with_ref(|st: &AiDynamicStateMap| {
                    interpolate_ai_dynamic_template(&sub_tpl, st, &AiDynamicEvalScope::default())
                })
            };
            let head_row_style: Style = style! {
                Width::Size(Length::Percent(100.0))
                Flex::Wrap(FlexWrap::Wrap)
                Flex::AlignItems(AlignItems::Center)
                Flex::JustifyContent(JustifyContent::SpaceBetween)
                Space::Gap(Length::Number(SPACE_SM))
            };
            let head_col_style: Style = style! {
                Flex::Grow(FlexFactor::One)
                Width::Min(Length::Number(0.0))
                Space::Gap(Length::Number(SPACE_XS))
            };
            let title_style = move || -> Style {
                let live: ThemeTokens = use_live_tokens(base_tokens);
                style! {
                    Width::Size(Length::Percent(100.0))
                    Text::Size(Length::Number(live.get_geometry().get_font_heading()))
                    Text::Weight(FontWeight::SemiBold)
                    Text::Color(live.get_palette().get_foreground())
                }
            };
            let sub_style = move || -> Style {
                let live: ThemeTokens = use_live_tokens(base_tokens);
                style! {
                    Width::Size(Length::Percent(100.0))
                    Text::Size(Length::Number(12.5))
                    Text::Color(live.get_palette().get_muted_foreground())
                }
            };
            let mut head_items: Vec<NodeId> = Vec::new();
            if has_title_text {
                head_items.push(view! {
                    text {
                        bind_style: title_style
                        { title_text }
                    }
                });
            }
            if has_sub_text {
                head_items.push(view! {
                    text {
                        bind_style: sub_style
                        { sub_text }
                    }
                });
            }
            let left_col: NodeId = view! {
                column {
                    style: head_col_style
                    ..head_items
                }
            };
            let mut row_items: Vec<NodeId> = vec![left_col];
            if is_streaming {
                row_items.push(view! {
                    EuvBadge {
                        label: AI_DYNAMIC_STREAMING_BADGE.to_string()
                        tone: EuvTone::Primary
                        tokens: base_tokens
                    }
                });
            }
            vec![view! {
                row {
                    style: head_row_style
                    ..row_items
                }
            }]
        };
        let header_host_style: Style = style! {
            Width::Size(Length::Percent(100.0))
        };
        top_nodes.push(view! {
            column {
                style: header_host_style
                bind_children: header_slot
            }
        });
    }
    let rt_toast: AiDynamicRuntime = base_runtime.clone();
    let toast_slot = move || -> Vec<NodeId> {
        let Some(toast) = rt_toast.get_toast().get() else {
            return Vec::new();
        };
        let live: ThemeTokens = use_live_tokens(base_tokens);
        let role: SurfaceRole = map_ai_dynamic_surface_role(toast.get_tone());
        let surf: SurfaceColors = live.get_palette().surface(role);
        let toast_sig: Signal<Option<AiDynamicToastState>> = rt_toast.get_toast();
        let on_dismiss = move |_: &Event| {
            let _: bool = toast_sig.set(None);
        };
        let toast_box_style: Style = style! {
            Width::Size(Length::Percent(100.0))
            Flex::Wrap(FlexWrap::Wrap)
            Flex::AlignItems(AlignItems::Center)
            Flex::JustifyContent(JustifyContent::SpaceBetween)
            Space::Gap(Length::Number(SPACE_SM))
            Space::Padding(Edges::symmetric(SPACE_SM, SPACE_MD))
            Paint::Background(surf.get_bg())
            Paint::Border(Border::new(live.get_geometry().get_border_width(), surf.get_border()))
            Paint::Radius(Length::Number(live.get_geometry().get_radius_md()))
            Layout::Overflow(Overflow::Hidden)
        };
        let toast_msg_style: Style = style! {
            Flex::Grow(FlexFactor::One)
            Width::Min(Length::Number(0.0))
            Text::Size(Length::Number(12.5))
            Text::Weight(FontWeight::Medium)
            Text::Color(surf.get_fg())
        };
        let msg: String = toast.get_message().clone();
        vec![view! {
            row {
                style: toast_box_style
                text {
                    style: toast_msg_style
                    { msg }
                }
                EuvButton {
                    label: AI_DYNAMIC_DISMISS_LABEL.to_string()
                    tokens: live
                    outline()
                    small()
                    on_click: on_dismiss
                }
            }
        }]
    };
    let toast_host_style: Style = style! {
        Width::Size(Length::Percent(100.0))
    };
    top_nodes.push(view! {
        column {
            style: toast_host_style
            bind_children: toast_slot
        }
    });
    let rt_diag: AiDynamicRuntime = base_runtime.clone();
    let diag_slot = move || -> Vec<NodeId> {
        let Some(diag) = rt_diag.get_diagnostic().get() else {
            return Vec::new();
        };
        let live: ThemeTokens = use_live_tokens(base_tokens);
        vec![render_ai_dynamic_diagnostic_card(
            &diag,
            live,
            Some(rt_diag.get_diagnostic()),
        )]
    };
    let diag_host_style: Style = style! {
        Width::Size(Length::Percent(100.0))
    };
    top_nodes.push(view! {
        column {
            style: diag_host_style
            bind_children: diag_slot
        }
    });
    let rt_wv: AiDynamicRuntime = base_runtime.clone();
    let webview_slot = move || -> Vec<NodeId> {
        let Some((wv_title, wv_url)) = rt_wv.get_active_webview().get() else {
            return Vec::new();
        };
        let live: ThemeTokens = use_live_tokens(base_tokens);
        let pal: ThemePalette = live.get_palette();
        let geom: ThemeGeometry = live.get_geometry();
        let rt_close: AiDynamicRuntime = rt_wv.clone();
        let on_close = move |_: &Event| {
            rt_close.execute_ops(&[AiDynamicOp::CloseWebView], &AiDynamicEvalScope::default());
        };
        let bar_style: Style = style! {
            Width::Size(Length::Percent(100.0))
            Flex::Wrap(FlexWrap::Wrap)
            Flex::AlignItems(AlignItems::Center)
            Flex::JustifyContent(JustifyContent::SpaceBetween)
            Space::Gap(Length::Number(SPACE_SM))
            Space::Padding(Edges::symmetric(SPACE_SM, SPACE_MD))
            Paint::Background(pal.get_muted())
            Paint::Border(Border::new(geom.get_border_width(), pal.get_border()))
            Paint::Radius(Length::Number(geom.get_radius_md()))
            Layout::Overflow(Overflow::Hidden)
        };
        let info_col_style: Style = style! {
            Flex::Grow(FlexFactor::One)
            Width::Min(Length::Number(0.0))
            Space::Gap(Length::Number(2.0))
        };
        let title_st: Style = style! {
            Width::Size(Length::Percent(100.0))
            Text::Size(Length::Number(12.5))
            Text::Weight(FontWeight::SemiBold)
            Text::Color(pal.get_foreground())
        };
        let url_st: Style = style! {
            Width::Size(Length::Percent(100.0))
            Text::Size(Length::Number(11.5))
            Text::Family(FontFamily::Monospace)
            Text::Color(pal.get_muted_foreground())
        };
        vec![view! {
            row {
                style: bar_style
                column {
                    style: info_col_style
                    text {
                        style: title_st
                        { wv_title }
                    }
                    text {
                        style: url_st
                        { wv_url }
                    }
                }
                EuvButton {
                    label: AI_DYNAMIC_WEBVIEW_CLOSE_BTN.to_string()
                    tokens: live
                    outline()
                    small()
                    on_click: on_close
                }
            }
        }]
    };
    let webview_host_style: Style = style! {
        Width::Size(Length::Percent(100.0))
    };
    top_nodes.push(view! {
        column {
            style: webview_host_style
            bind_children: webview_slot
        }
    });
    let content_host_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Width::Min(Length::Number(0.0))
    };
    let content_host_id: NodeId = view! {
        column {
            style: content_host_style
        }
    };
    top_nodes.push(content_host_id);
    let ctx_capture: Context = Context::current();
    let reconcile_state: Rc<RefCell<AiDynamicReconcileState>> =
        Rc::new(RefCell::new(AiDynamicReconcileState {
            root_slot: None,
            fallback_scope: None,
            handlers: Rc::new(BTreeMap::new()),
            initial_state: Rc::new(AiDynamicStateMap::new()),
            tokens: None,
            stats: AiDynamicReconcileStats::default(),
        }));
    let mounted_on_complete: Rc<Cell<bool>> = Rc::new(Cell::new(false));
    let reconcile_state_eff: Rc<RefCell<AiDynamicReconcileState>> = Rc::clone(&reconcile_state);
    let body_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Width::Min(Length::Number(0.0))
        Space::Gap(Length::Number(SPACE_MD))
    };
    let body_id: NodeId = view! {
        column {
            style: body_style
            ..top_nodes
        }
    };
    let eff_ctx: Context = ctx_capture.clone();
    let (reconcile_scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
        Effect::new(move || {
            let live: ThemeTokens = use_live_tokens(base_tokens);
            let outcome: Option<Result<(AiDynamicSpec, bool), String>> = resolve_spec(live);
            Context::with(eff_ctx.clone(), || {
                let Some(taken_state): Option<AiDynamicReconcileState> =
                    reconcile_state_eff.try_borrow_mut().ok().map(
                        |mut guard: RefMut<'_, AiDynamicReconcileState>| AiDynamicReconcileState {
                            root_slot: guard.root_slot.take(),
                            fallback_scope: guard.fallback_scope.take(),
                            handlers: take(&mut guard.handlers),
                            initial_state: take(&mut guard.initial_state),
                            tokens: guard.tokens.take(),
                            stats: guard.stats,
                        },
                    )
                else {
                    return;
                };
                let AiDynamicReconcileState {
                    mut root_slot,
                    mut fallback_scope,
                    mut handlers,
                    mut initial_state,
                    mut tokens,
                    mut stats,
                } = taken_state;
                match outcome {
                    None => {
                        mounted_on_complete.set(false);
                        let _: bool = title_sig.set_if_changed(String::new());
                        let _: bool = subtitle_sig.set_if_changed(String::new());
                        let _: bool = streaming_sig.set_if_changed(false);
                        if let Some(prev_slot) = root_slot.take() {
                            dispose_ai_dynamic_slot(prev_slot);
                        }
                        if let Some(prev_fb) = fallback_scope.take() {
                            prev_fb.dispose();
                        }
                        let (fb_scope, empty_node): (Scope, NodeId) = Scope::run(|_: Scope| {
                            view! {
                                EuvEmpty {
                                    title: AI_DYNAMIC_EMPTY_SPEC_TITLE.to_string()
                                    description: AI_DYNAMIC_EMPTY_SPEC_DESC.to_string()
                                    tokens: live
                                }
                            }
                        });
                        fallback_scope = Some(fb_scope);
                        tokens = Some(live);
                        eff_ctx.get_scene().mutate(move |tree: &mut SceneTree| {
                            tree.replace_children(content_host_id, &[empty_node]);
                        });
                    }
                    Some(Err(err_msg)) => {
                        mounted_on_complete.set(false);
                        let _: bool = title_sig.set_if_changed(String::new());
                        let _: bool = subtitle_sig.set_if_changed(String::new());
                        let _: bool = streaming_sig.set_if_changed(false);
                        if let Some(prev_slot) = root_slot.take() {
                            dispose_ai_dynamic_slot(prev_slot);
                        }
                        if let Some(prev_fb) = fallback_scope.take() {
                            prev_fb.dispose();
                        }
                        let parse_diag: AiScriptDiagnostic = AiScriptDiagnostic::new(
                            AI_DYNAMIC_DIAG_CODE_PARSE.to_string(),
                            err_msg,
                            0,
                            0,
                            String::new(),
                        );
                        let (fb_scope, alert_node): (Scope, NodeId) = Scope::run(|_: Scope| {
                            render_ai_dynamic_diagnostic_card(&parse_diag, live, None)
                        });
                        fallback_scope = Some(fb_scope);
                        tokens = Some(live);
                        eff_ctx.get_scene().mutate(move |tree: &mut SceneTree| {
                            tree.replace_children(content_host_id, &[alert_node]);
                        });
                    }
                    Some(Ok((spec, is_streaming))) => {
                        let _: bool = title_sig.set_if_changed(spec.get_title().clone());
                        let _: bool = subtitle_sig.set_if_changed(spec.get_subtitle().clone());
                        let _: bool = streaming_sig.set_if_changed(is_streaming);
                        if let Some(prev_fb) = fallback_scope.take() {
                            prev_fb.dispose();
                        }
                        let needs_state_merge: bool =
                            shared_state.with_ref_untracked(|cur_map: &AiDynamicStateMap| {
                                spec.get_initial_state()
                                    .keys()
                                    .any(|key: &String| !cur_map.contains_key(key))
                            });
                        if needs_state_merge {
                            let merged_state: AiDynamicStateMap =
                                shared_state.with_ref_untracked(|cur_map: &AiDynamicStateMap| {
                                    let cur_snap: AiDynamicStateSnapshot =
                                        capture_ai_dynamic_state_snapshot(
                                            spec.get_version(),
                                            0,
                                            cur_map,
                                        );
                                    migrate_ai_dynamic_state_snapshot(
                                        &cur_snap,
                                        spec.get_initial_state(),
                                    )
                                });
                            let _: bool = shared_state.set(merged_state);
                        }
                        let same_handlers: bool = *handlers == *spec.get_handlers();
                        let handlers_rc: Rc<BTreeMap<String, Vec<AiDynamicOp>>> = if same_handlers {
                            Rc::clone(&handlers)
                        } else {
                            Rc::new(spec.get_handlers().clone())
                        };
                        let initial_rc: Rc<AiDynamicStateMap> =
                            if *initial_state == *spec.get_initial_state() {
                                Rc::clone(&initial_state)
                            } else {
                                Rc::new(spec.get_initial_state().clone())
                            };
                        let mut runtime: AiDynamicRuntime = base_runtime.clone();
                        let _: &mut AiDynamicRuntime = runtime
                            .set_initial_state(Rc::clone(&initial_rc))
                            .set_handlers(Rc::clone(&handlers_rc));
                        if !is_streaming {
                            if !spec.get_on_mount().is_empty() && !mounted_on_complete.get() {
                                mounted_on_complete.set(true);
                                runtime.execute_ops(
                                    spec.get_on_mount(),
                                    &AiDynamicEvalScope::default(),
                                );
                            }
                        } else {
                            mounted_on_complete.set(false);
                        }
                        let same_env: bool = same_handlers && tokens == Some(live);
                        let root_key: String = ai_dynamic_node_stable_key(spec.get_root(), 0);
                        let prev_root_id: Option<NodeId> = root_slot
                            .as_ref()
                            .map(|slot: &AiDynamicMountedSlot| slot.node_id);
                        let rctx: AiDynamicReconcileCtx = AiDynamicReconcileCtx {
                            runtime,
                            scope: AiDynamicEvalScope::default(),
                            depth: 1,
                            same_env,
                            animate_new: is_streaming,
                        };
                        let prev_slot_opt: Option<AiDynamicMountedSlot> = root_slot.take();
                        let next_slot: AiDynamicMountedSlot =
                            eff_ctx.get_scene().with_mount_batch(|| {
                                if let Some(prev_slot) = prev_slot_opt {
                                    reconcile_ai_dynamic_slot(
                                        prev_slot,
                                        spec.get_root(),
                                        root_key,
                                        &rctx,
                                        &mut stats,
                                    )
                                } else {
                                    mount_ai_dynamic_slot(
                                        spec.get_root(),
                                        root_key,
                                        rctx.runtime,
                                        rctx.scope,
                                        rctx.depth,
                                        rctx.animate_new,
                                        &mut stats,
                                    )
                                }
                            });
                        let next_root_id: NodeId = next_slot.node_id;
                        root_slot = Some(next_slot);
                        if !same_handlers {
                            handlers = handlers_rc;
                        }
                        initial_state = initial_rc;
                        tokens = Some(live);
                        if prev_root_id != Some(next_root_id) {
                            eff_ctx.get_scene().mutate(move |tree: &mut SceneTree| {
                                tree.replace_children(content_host_id, &[next_root_id]);
                            });
                        }
                    }
                }
                let displaced: (Option<AiDynamicMountedSlot>, Option<Scope>) =
                    if let Ok(mut guard) = reconcile_state_eff.try_borrow_mut() {
                        let old_slot: Option<AiDynamicMountedSlot> =
                            replace(&mut guard.root_slot, root_slot);
                        let old_fb: Option<Scope> =
                            replace(&mut guard.fallback_scope, fallback_scope);
                        guard.handlers = handlers;
                        guard.initial_state = initial_state;
                        guard.tokens = tokens;
                        guard.stats = stats;
                        (old_slot, old_fb)
                    } else {
                        (root_slot, fallback_scope)
                    };
                if let Some(old_slot) = displaced.0 {
                    dispose_ai_dynamic_slot(old_slot);
                }
                if let Some(old_fb) = displaced.1 {
                    old_fb.dispose();
                }
            });
        })
    });
    ctx_capture.get_scene().mutate(move |tree: &mut SceneTree| {
        tree.attach_scope(body_id, reconcile_scope);
    });
    body_id
}

/// Evaluates a sandboxed dynamic expression and coerces the result to a boolean truthiness verdict.
///
/// # Arguments
///
/// - `&str` - Sandboxed boolean expression.
/// - `&AiDynamicStateMap` - Active reactive state map.
/// - `&AiDynamicEvalScope` - Active loop scope.
///
/// # Returns
///
/// - `bool` - Truthiness result.
#[must_use]
pub(crate) fn eval_ai_dynamic_bool(
    expr: &str,
    state: &AiDynamicStateMap,
    scope: &AiDynamicEvalScope,
) -> bool {
    let val: Value = eval_ai_dynamic_expr(expr, state, scope);
    value_to_bool(&val)
}

/// Interpolates all `{{expr}}`, `{{state.key}}`, `{{item.field}}`, and `{{index}}` placeholders in `template`.
///
/// # Arguments
///
/// - `&str` - Template string with zero or more `{{...}}` placeholders.
/// - `&AiDynamicStateMap` - Active reactive state map.
/// - `&AiDynamicEvalScope` - Active loop scope.
///
/// # Returns
///
/// - `String` - Resolved display string.
#[must_use]
pub(crate) fn interpolate_ai_dynamic_template(
    template: &str,
    state: &AiDynamicStateMap,
    scope: &AiDynamicEvalScope,
) -> String {
    if !template.contains(AI_DYNAMIC_TEMPLATE_OPEN) {
        return template.to_string();
    }
    let mut out: String = String::with_capacity(template.len());
    let mut rest: &str = template;
    while let Some(open_idx) = rest.find(AI_DYNAMIC_TEMPLATE_OPEN) {
        out.push_str(&rest[..open_idx]);
        let after_open: &str = &rest[open_idx + AI_DYNAMIC_TEMPLATE_OPEN.len()..];
        if let Some(close_idx) = after_open.find(AI_DYNAMIC_TEMPLATE_CLOSE) {
            let inner: &str = after_open[..close_idx].trim();
            let val: Value = eval_ai_dynamic_expr(inner, state, scope);
            out.push_str(&value_to_display_string(&val));
            rest = &after_open[close_idx + AI_DYNAMIC_TEMPLATE_CLOSE.len()..];
        } else {
            out.push_str(AI_DYNAMIC_TEMPLATE_OPEN);
            rest = after_open;
            break;
        }
    }
    out.push_str(rest);
    out
}

/// Evaluates an expression or plain template string to text (supporting both `'literal'` expressions and plain template strings like `"Added {{state.draft}}"`).
///
/// # Arguments
///
/// - `&str` - Expression or template string.
/// - `&AiDynamicStateMap` - Active reactive state map.
/// - `&AiDynamicEvalScope` - Active loop scope.
///
/// # Returns
///
/// - `String` - Resolved text output.
pub(crate) fn eval_ai_dynamic_text(
    expr_or_template: &str,
    state: &AiDynamicStateMap,
    scope: &AiDynamicEvalScope,
) -> String {
    let trimmed: &str = expr_or_template.trim();
    if trimmed.is_empty() {
        return String::new();
    }
    if trimmed.contains(AI_DYNAMIC_TEMPLATE_OPEN) && trimmed.contains(AI_DYNAMIC_TEMPLATE_CLOSE) {
        return interpolate_ai_dynamic_template(trimmed, state, scope);
    }
    if trimmed.starts_with(AI_DYNAMIC_URL_HTTP) || trimmed.starts_with(AI_DYNAMIC_URL_HTTPS) {
        return trimmed.to_string();
    }
    let val: Value = eval_ai_dynamic_expr(trimmed, state, scope);
    if val.is_null() {
        trimmed.to_string()
    } else {
        value_to_display_string(&val)
    }
}

/// Executes a sequence of deterministic sandboxed `AiDynamicOp` mutations against `state` and returns any emitted toast and host events.
///
/// # Arguments
///
/// - `&[AiDynamicOp]` - Ordered operations to execute.
/// - `&mut AiDynamicStateMap` - Mutable reactive state map.
/// - `&AiDynamicStateMap` - Immutable initial state snapshot used by `ResetState`.
/// - `&AiDynamicEvalScope` - Active loop evaluation scope.
///
/// # Returns
///
/// - `(Option<AiDynamicToastState>, Vec<AiDynamicHostEvent>)` - Latest toast banner and all emitted host events.
pub(crate) fn execute_ai_dynamic_ops(
    ops: &[AiDynamicOp],
    state: &mut AiDynamicStateMap,
    initial_state: &AiDynamicStateMap,
    scope: &AiDynamicEvalScope,
) -> (Option<AiDynamicToastState>, Vec<AiDynamicHostEvent>) {
    let empty_handlers: BTreeMap<String, Vec<AiDynamicOp>> = BTreeMap::new();
    let empty_event: BTreeMap<String, Value> = BTreeMap::new();
    execute_ai_dynamic_ops_with_context(
        ops,
        state,
        initial_state,
        &empty_handlers,
        scope,
        &empty_event,
        (AI_C2D_DEFAULT_WIDTH_PX, AI_C2D_DEFAULT_HEIGHT_PX),
    )
}

/// Returns `true` when any operation in `ops` (or a referenced named handler) can mutate reactive state.
///
/// # Arguments
///
/// - `&[AiDynamicOp]` - Operations to classify.
/// - `&BTreeMap<String, Vec<AiDynamicOp>>` - Named handler pipelines.
/// - `usize` - Current recursion depth.
///
/// # Returns
///
/// - `bool` - `false` when the pipeline is strictly read-only and eligible for the zero-clone dispatch fast path.
#[must_use]
pub(crate) fn ops_can_mutate_state(
    ops: &[AiDynamicOp],
    handlers: &BTreeMap<String, Vec<AiDynamicOp>>,
    depth: usize,
) -> bool {
    if depth >= AI_DYNAMIC_OP_CLASSIFY_MAX_DEPTH {
        return true;
    }
    for op in ops {
        match op {
            AiDynamicOp::Toast { .. }
            | AiDynamicOp::CopyText { .. }
            | AiDynamicOp::OpenWebView { .. }
            | AiDynamicOp::CloseWebView
            | AiDynamicOp::EmitAction { .. }
            | AiDynamicOp::PlaySound { .. }
            | AiDynamicOp::PlayTone { .. }
            | AiDynamicOp::SendPrompt { .. }
            | AiDynamicOp::EmitBus { .. }
            | AiDynamicOp::SendNotification { .. }
            | AiDynamicOp::Haptic { .. }
            | AiDynamicOp::RequestPermission { .. } => {}
            AiDynamicOp::If {
                then_ops, else_ops, ..
            } => {
                if ops_can_mutate_state(then_ops, handlers, depth + 1)
                    || ops_can_mutate_state(else_ops, handlers, depth + 1)
                {
                    return true;
                }
            }
            AiDynamicOp::CallHandler { handler_id, .. } => {
                if let Some(target) = handlers.get(handler_id)
                    && ops_can_mutate_state(target, handlers, depth + 1)
                {
                    return true;
                }
            }
            _ => return true,
        }
    }
    false
}

/// Returns `true` when `ops` can invoke a fallible `RunScript` step requiring a transactional rollback snapshot.
///
/// # Arguments
///
/// - `&[AiDynamicOp]` - Operations to classify.
/// - `&BTreeMap<String, Vec<AiDynamicOp>>` - Named handler pipelines.
/// - `usize` - Current recursion depth.
///
/// # Returns
///
/// - `bool` - `true` when a rollback snapshot must be captured before execution.
#[must_use]
pub(crate) fn ops_need_rollback(
    ops: &[AiDynamicOp],
    handlers: &BTreeMap<String, Vec<AiDynamicOp>>,
    depth: usize,
) -> bool {
    if depth >= AI_DYNAMIC_OP_CLASSIFY_MAX_DEPTH {
        return true;
    }
    for op in ops {
        match op {
            AiDynamicOp::RunScript { .. } => return true,
            AiDynamicOp::If {
                then_ops, else_ops, ..
            } => {
                if ops_need_rollback(then_ops, handlers, depth + 1)
                    || ops_need_rollback(else_ops, handlers, depth + 1)
                {
                    return true;
                }
            }
            AiDynamicOp::ForEach { ops: body_ops, .. }
            | AiDynamicOp::While { ops: body_ops, .. } => {
                if ops_need_rollback(body_ops, handlers, depth + 1) {
                    return true;
                }
            }
            AiDynamicOp::CallHandler { handler_id, .. } => {
                if let Some(target) = handlers.get(handler_id)
                    && ops_need_rollback(target, handlers, depth + 1)
                {
                    return true;
                }
            }
            _ => {}
        }
    }
    false
}

/// Executes a strictly read-only operation slice directly against a borrowed `AiDynamicStateMap` without cloning state.
///
/// # Arguments
///
/// - `&[AiDynamicOp]` - Read-only operations to execute.
/// - `&AiDynamicStateMap` - Borrowed immutable reactive state map.
/// - `&BTreeMap<String, Vec<AiDynamicOp>>` - Named handler pipelines.
/// - `&AiDynamicEvalScope` - Active loop evaluation scope.
/// - `&BTreeMap<String, Value>` - Active event payload map.
/// - `(f32, f32)` - Active viewport dimensions.
///
/// # Returns
///
/// - `(Option<AiDynamicToastState>, Vec<AiDynamicHostEvent>)` - Latest toast banner and emitted host events.
pub(crate) fn execute_ai_dynamic_readonly_ops(
    ops: &[AiDynamicOp],
    state: &AiDynamicStateMap,
    handlers: &BTreeMap<String, Vec<AiDynamicOp>>,
    scope: &AiDynamicEvalScope,
    event_map: &BTreeMap<String, Value>,
    viewport_dims: (f32, f32),
) -> (Option<AiDynamicToastState>, Vec<AiDynamicHostEvent>) {
    let mut toast_out: Option<AiDynamicToastState> = None;
    let mut events_out: Vec<AiDynamicHostEvent> = Vec::new();
    let mut budget: usize = AI_DYNAMIC_MAX_OPS_PER_HANDLER.saturating_mul(16);
    run_ai_dynamic_readonly_ops_inner(
        ops,
        state,
        handlers,
        (scope, event_map, viewport_dims),
        &mut budget,
        &mut toast_out,
        &mut events_out,
    );
    (toast_out, events_out)
}

/// Recursive bounded zero-clone execution kernel for read-only `AiDynamicOp` pipelines.
///
/// # Arguments
///
/// - `&[AiDynamicOp]` - Read-only operations to execute.
/// - `&AiDynamicStateMap` - Borrowed immutable reactive state map.
/// - `&BTreeMap<String, Vec<AiDynamicOp>>` - Named handler pipelines.
/// - `(&AiDynamicEvalScope, &BTreeMap<String, Value>, (f32, f32))` - Active loop scope, event payload map, and viewport dimensions.
/// - `&mut usize` - Remaining step budget.
/// - `&mut Option<AiDynamicToastState>` - Output toast slot.
/// - `&mut Vec<AiDynamicHostEvent>` - Output host event buffer.
fn run_ai_dynamic_readonly_ops_inner(
    ops: &[AiDynamicOp],
    state: &AiDynamicStateMap,
    handlers: &BTreeMap<String, Vec<AiDynamicOp>>,
    (scope, event_map, viewport_dims): (&AiDynamicEvalScope, &BTreeMap<String, Value>, (f32, f32)),
    budget: &mut usize,
    toast_out: &mut Option<AiDynamicToastState>,
    events_out: &mut Vec<AiDynamicHostEvent>,
) {
    for op in ops {
        if *budget == 0 {
            break;
        }
        *budget -= 1;
        match op {
            AiDynamicOp::If {
                condition_expr,
                then_ops,
                else_ops,
            } => {
                let branch: &[AiDynamicOp] =
                    if AiDynamicSpec::eval_bool(condition_expr, state, scope) {
                        then_ops
                    } else {
                        else_ops
                    };
                run_ai_dynamic_readonly_ops_inner(
                    branch,
                    state,
                    handlers,
                    (scope, event_map, viewport_dims),
                    budget,
                    toast_out,
                    events_out,
                );
            }
            AiDynamicOp::CallHandler { handler_id, args } => {
                if let Some(target_ops) = handlers.get(handler_id) {
                    let mut child_ev: BTreeMap<String, Value> = event_map.clone();
                    for (k, expr_str) in args.iter() {
                        let v: Value = eval_ai_dynamic_expr(expr_str, state, scope);
                        let _: Option<Value> = child_ev.insert(k.clone(), v);
                    }
                    run_ai_dynamic_readonly_ops_inner(
                        target_ops,
                        state,
                        handlers,
                        (scope, &child_ev, viewport_dims),
                        budget,
                        toast_out,
                        events_out,
                    );
                }
            }
            AiDynamicOp::Toast { message_expr, tone } => {
                let msg: String = eval_ai_dynamic_text(message_expr, state, scope);
                if !msg.is_empty() {
                    *toast_out = Some(AiDynamicToastState::new(msg, *tone, 0));
                }
            }
            AiDynamicOp::CopyText { text_expr } => {
                let text: String = eval_ai_dynamic_text(text_expr, state, scope);
                events_out.push(AiDynamicHostEvent::CopyText { text: text.clone() });
                *toast_out = Some(AiDynamicToastState::new(
                    format!("{AI_DYNAMIC_COPIED_PREFIX} {text}"),
                    AiDynamicTone::Success,
                    0,
                ));
            }
            AiDynamicOp::OpenWebView {
                url_expr,
                title_expr,
            } => {
                let url: String = eval_ai_dynamic_text(url_expr, state, scope);
                let title_raw: String = eval_ai_dynamic_text(title_expr, state, scope);
                let title: String = if title_raw.is_empty() {
                    AI_DYNAMIC_WEBVIEW_DEFAULT_TITLE.to_string()
                } else {
                    title_raw
                };
                if is_valid_webview_url(&url, false) {
                    events_out.push(AiDynamicHostEvent::OpenWebView {
                        url: url.clone(),
                        title: title.clone(),
                    });
                    *toast_out = Some(AiDynamicToastState::new(
                        format!("{AI_DYNAMIC_WEBVIEW_OPENED_PREFIX} {title} ({url})"),
                        AiDynamicTone::Primary,
                        0,
                    ));
                } else {
                    *toast_out = Some(AiDynamicToastState::new(
                        AI_DYNAMIC_ERR_INVALID_URL.to_string(),
                        AiDynamicTone::Destructive,
                        0,
                    ));
                }
            }
            AiDynamicOp::CloseWebView => {
                events_out.push(AiDynamicHostEvent::CloseWebView);
                *toast_out = Some(AiDynamicToastState::new(
                    AI_DYNAMIC_WEBVIEW_CLOSED_MSG.to_string(),
                    AiDynamicTone::Neutral,
                    0,
                ));
            }
            AiDynamicOp::EmitAction {
                action,
                payload_expr,
            } => {
                let payload: Value = if payload_expr.trim().is_empty() {
                    Value::Null
                } else {
                    eval_ai_dynamic_expr(payload_expr, state, scope)
                };
                events_out.push(AiDynamicHostEvent::EmitAction {
                    action: action.clone(),
                    payload,
                });
            }
            AiDynamicOp::PlaySound {
                cue,
                volume,
                pan,
                pitch,
            } => {
                events_out.push(AiDynamicHostEvent::PlaySound {
                    cue: cue.clone(),
                    volume: volume.clamp(0.0, 1.0),
                    pan: pan.clamp(-1.0, 1.0),
                    pitch: pitch.clamp(0.25, 4.0),
                });
            }
            AiDynamicOp::PlayTone {
                freq_hz,
                duration_ms,
                wave,
                volume,
            } => {
                events_out.push(AiDynamicHostEvent::PlayTone {
                    freq_hz: freq_hz.clamp(40.0, 8000.0),
                    duration_ms: (*duration_ms).clamp(10, 2000),
                    wave: wave.clone(),
                    volume: volume.clamp(0.0, 1.0),
                });
            }
            AiDynamicOp::SendPrompt { prompt_expr } => {
                let prompt: String = eval_ai_dynamic_text(prompt_expr, state, scope);
                if !prompt.is_empty() {
                    events_out.push(AiDynamicHostEvent::SendPrompt { prompt });
                }
            }
            AiDynamicOp::EmitBus {
                topic,
                payload_expr,
            } => {
                let payload: Value = if payload_expr.trim().is_empty() {
                    Value::Null
                } else {
                    eval_ai_dynamic_expr(payload_expr, state, scope)
                };
                let _: u64 = AiDynamicScriptVm::publish_bus_event(topic, payload);
            }
            AiDynamicOp::SendNotification {
                title_expr,
                body_expr,
            } => {
                let title: String = eval_ai_dynamic_text(title_expr, state, scope);
                let body: String = eval_ai_dynamic_text(body_expr, state, scope);
                if !title.is_empty() {
                    events_out.push(AiDynamicHostEvent::SendNotification { title, body });
                }
            }
            AiDynamicOp::Haptic { style } => {
                events_out.push(AiDynamicHostEvent::Haptic {
                    style: style.clone(),
                });
            }
            AiDynamicOp::RequestPermission {
                permission,
                rationale,
            } => {
                let reason: String = eval_ai_dynamic_text(rationale, state, scope);
                events_out.push(AiDynamicHostEvent::RequestPermission {
                    permission: permission.clone(),
                    rationale: reason,
                });
            }
            _ => {}
        }
    }
}

/// Scans `ops` and nested handler references against `policy`, returning the first policy denial message if any capability is forbidden.
///
/// # Arguments
///
/// - `&[AiDynamicOp]` - Operations to inspect.
/// - `&BTreeMap<String, Vec<AiDynamicOp>>` - Named reusable handlers map.
/// - `AiDynamicSandboxPolicy` - Active capability policy.
/// - `usize` - Current recursion depth.
///
/// # Returns
///
/// - `Option<&'static str>` - Policy denial error message or `None` when allowed.
#[must_use]
pub(crate) fn find_ai_dynamic_policy_violation(
    ops: &[AiDynamicOp],
    handlers: &BTreeMap<String, Vec<AiDynamicOp>>,
    policy: AiDynamicSandboxPolicy,
    depth: usize,
) -> Option<&'static str> {
    if depth >= AI_DYNAMIC_OP_CLASSIFY_MAX_DEPTH {
        return None;
    }
    for op in ops {
        match op {
            AiDynamicOp::RunScript { .. } if !policy.get_allow_script() => {
                return Some(AI_SCRIPT_ERR_POLICY_SCRIPT);
            }
            AiDynamicOp::PlaySound { .. } | AiDynamicOp::PlayTone { .. }
                if !policy.get_allow_audio() =>
            {
                return Some(AI_SCRIPT_ERR_POLICY_AUDIO);
            }
            AiDynamicOp::OpenWebView { .. } | AiDynamicOp::CloseWebView
                if !policy.get_allow_webview() =>
            {
                return Some(AI_SCRIPT_ERR_POLICY_WEBVIEW);
            }
            AiDynamicOp::EmitAction { .. }
            | AiDynamicOp::CopyText { .. }
            | AiDynamicOp::SendPrompt { .. }
            | AiDynamicOp::SendNotification { .. }
            | AiDynamicOp::Haptic { .. }
            | AiDynamicOp::RequestPermission { .. }
            | AiDynamicOp::HttpFetch { .. }
                if !policy.get_allow_host_actions() =>
            {
                return Some(AI_SCRIPT_ERR_POLICY_HOST);
            }
            AiDynamicOp::EmitBus { .. } if !policy.get_allow_event_bus() => {
                return Some(AI_SCRIPT_ERR_POLICY_BUS);
            }
            AiDynamicOp::If {
                then_ops, else_ops, ..
            } => {
                if let Some(err) =
                    find_ai_dynamic_policy_violation(then_ops, handlers, policy, depth + 1)
                {
                    return Some(err);
                }
                if let Some(err) =
                    find_ai_dynamic_policy_violation(else_ops, handlers, policy, depth + 1)
                {
                    return Some(err);
                }
            }
            AiDynamicOp::ForEach { ops: body_ops, .. }
            | AiDynamicOp::While { ops: body_ops, .. } => {
                if let Some(err) =
                    find_ai_dynamic_policy_violation(body_ops, handlers, policy, depth + 1)
                {
                    return Some(err);
                }
            }
            AiDynamicOp::CallHandler { handler_id, .. } => {
                if let Some(target) = handlers.get(handler_id)
                    && let Some(err) =
                        find_ai_dynamic_policy_violation(target, handlers, policy, depth + 1)
                {
                    return Some(err);
                }
            }
            _ => {}
        }
    }
    None
}

/// Executes `ops` against `state` under an explicit [`AiDynamicSandboxPolicy`], skipping rollback snapshots for non-script ops.
///
/// # Arguments
///
/// - `&[AiDynamicOp]` - Operations to execute.
/// - `&mut AiDynamicStateMap` - Mutable reactive state map.
/// - `&AiDynamicStateMap` - Immutable initial state snapshot for `ResetState`.
/// - `&BTreeMap<String, Vec<AiDynamicOp>>` - Named reusable handlers.
/// - `&AiDynamicEvalScope` - Active loop evaluation scope.
/// - `&BTreeMap<String, Value>` - Active event payload map (`event.*`) exposed to `RunScript`.
/// - `((f32, f32), AiDynamicSandboxPolicy)` - Active viewport dimensions `(width, height)` and capability/resource quota policy.
///
/// # Returns
///
/// - `AiDynamicTrackedExecOutcome` - `(state_mutated, latest_toast, host_events, script_diagnostic)`.
pub(crate) fn execute_ai_dynamic_ops_tracked_with_policy(
    ops: &[AiDynamicOp],
    state: &mut AiDynamicStateMap,
    initial_state: &AiDynamicStateMap,
    handlers: &BTreeMap<String, Vec<AiDynamicOp>>,
    scope: &AiDynamicEvalScope,
    event_map: &BTreeMap<String, Value>,
    (viewport_dims, policy): ((f32, f32), AiDynamicSandboxPolicy),
) -> AiDynamicTrackedExecOutcome {
    if let Some(policy_err) = find_ai_dynamic_policy_violation(ops, handlers, policy, 0) {
        let diag: AiScriptDiagnostic = AiScriptDiagnostic::new(
            AI_SCRIPT_DIAG_POLICY.to_string(),
            policy_err.to_string(),
            0,
            0,
            String::new(),
        );
        let toast: AiDynamicToastState =
            AiDynamicToastState::new(diag.to_string(), AiDynamicTone::Warning, 0);
        return (false, Some(toast), Vec::new(), Some(diag));
    }
    let rollback_state: Option<AiDynamicStateMap> = if ops_need_rollback(ops, handlers, 0) {
        Some(state.clone())
    } else {
        None
    };
    let mut toast_out: Option<AiDynamicToastState> = None;
    let mut events_out: Vec<AiDynamicHostEvent> = Vec::new();
    let mut diag_out: Option<AiScriptDiagnostic> = None;
    let mut mutated: bool = false;
    let mut budget: usize = AI_DYNAMIC_MAX_OPS_PER_HANDLER.saturating_mul(16);
    if let Err(diag) = run_ai_dynamic_ops_inner(
        ops,
        state,
        (initial_state, handlers, policy),
        (scope, event_map, viewport_dims),
        (&mut budget, &mut mutated),
        &mut toast_out,
        &mut events_out,
    ) {
        if let Some(prev) = rollback_state {
            *state = prev;
        }
        mutated = false;
        events_out.clear();
        let tone: AiDynamicTone = if diag.get_code() == AI_SCRIPT_DIAG_POLICY {
            AiDynamicTone::Warning
        } else {
            AiDynamicTone::Destructive
        };
        toast_out = Some(AiDynamicToastState::new(diag.to_string(), tone, 0));
        diag_out = Some(diag);
    }
    (mutated, toast_out, events_out, diag_out)
}

/// Executes `ops` against `state` under [`AiDynamicSandboxPolicy::default`], skipping rollback snapshots for non-script ops.
///
/// # Arguments
///
/// - `&[AiDynamicOp]` - Operations to execute.
/// - `&mut AiDynamicStateMap` - Mutable reactive state map.
/// - `&AiDynamicStateMap` - Immutable initial state snapshot for `ResetState`.
/// - `&BTreeMap<String, Vec<AiDynamicOp>>` - Named reusable handlers.
/// - `&AiDynamicEvalScope` - Active loop evaluation scope.
/// - `&BTreeMap<String, Value>` - Active event payload map (`event.*`) exposed to `RunScript`.
/// - `(f32, f32)` - Active viewport dimensions `(width, height)`.
///
/// # Returns
///
/// - `AiDynamicTrackedExecOutcome` - `(state_mutated, latest_toast, host_events, script_diagnostic)`.
pub(crate) fn execute_ai_dynamic_ops_tracked(
    ops: &[AiDynamicOp],
    state: &mut AiDynamicStateMap,
    initial_state: &AiDynamicStateMap,
    handlers: &BTreeMap<String, Vec<AiDynamicOp>>,
    scope: &AiDynamicEvalScope,
    event_map: &BTreeMap<String, Value>,
    viewport_dims: (f32, f32),
) -> AiDynamicTrackedExecOutcome {
    execute_ai_dynamic_ops_tracked_with_policy(
        ops,
        state,
        initial_state,
        handlers,
        scope,
        event_map,
        (viewport_dims, AiDynamicSandboxPolicy::default()),
    )
}

/// Executes `ops` against `state` with full named handler, script VM, and event payload context.
///
/// # Arguments
///
/// - `&[AiDynamicOp]` - Operations to execute.
/// - `&mut AiDynamicStateMap` - Mutable reactive state map.
/// - `&AiDynamicStateMap` - Immutable initial state snapshot for `ResetState`.
/// - `&BTreeMap<String, Vec<AiDynamicOp>>` - Named reusable handlers.
/// - `&AiDynamicEvalScope` - Active loop evaluation scope.
/// - `&BTreeMap<String, Value>` - Active event payload map (`event.*`) exposed to `RunScript`.
/// - `(f32, f32)` - Active viewport dimensions `(width, height)`.
///
/// # Returns
///
/// - `(Option<AiDynamicToastState>, Vec<AiDynamicHostEvent>)` - Latest toast banner and all emitted host events.
pub(crate) fn execute_ai_dynamic_ops_with_context(
    ops: &[AiDynamicOp],
    state: &mut AiDynamicStateMap,
    initial_state: &AiDynamicStateMap,
    handlers: &BTreeMap<String, Vec<AiDynamicOp>>,
    scope: &AiDynamicEvalScope,
    event_map: &BTreeMap<String, Value>,
    viewport_dims: (f32, f32),
) -> (Option<AiDynamicToastState>, Vec<AiDynamicHostEvent>) {
    let (_, toast_out, events_out, _): (
        bool,
        Option<AiDynamicToastState>,
        Vec<AiDynamicHostEvent>,
        Option<AiScriptDiagnostic>,
    ) = execute_ai_dynamic_ops_tracked(
        ops,
        state,
        initial_state,
        handlers,
        scope,
        event_map,
        viewport_dims,
    );
    (toast_out, events_out)
}

/// Recursive bounded execution kernel for `execute_ai_dynamic_ops_with_context`.
///
/// # Arguments
///
/// - `&[AiDynamicOp]` - Operations to execute.
/// - `&mut AiDynamicStateMap` - Mutable reactive state map.
/// - `AiDynamicOpsEnv<'_>` - Immutable initial state snapshot, named handlers map, and active sandbox policy.
/// - `(&AiDynamicEvalScope, &BTreeMap<String, Value>, (f32, f32))` - Active loop scope, event payload map, and viewport dimensions.
/// - `(&mut usize, &mut bool)` - Remaining execution step budget and state-mutation dirty flag.
/// - `&mut Option<AiDynamicToastState>` - Output toast slot.
/// - `&mut Vec<AiDynamicHostEvent>` - Output host event buffer.
///
/// # Returns
///
/// - `Result<(), AiScriptDiagnostic>` - `Ok(())` when all operations completed cleanly, or `Err` triggering transactional rollback.
pub(crate) fn run_ai_dynamic_ops_inner(
    ops: &[AiDynamicOp],
    state: &mut AiDynamicStateMap,
    (initial_state, handlers, policy): AiDynamicOpsEnv<'_>,
    (scope, event_map, viewport_dims): (&AiDynamicEvalScope, &BTreeMap<String, Value>, (f32, f32)),
    (budget, mutated): (&mut usize, &mut bool),
    toast_out: &mut Option<AiDynamicToastState>,
    events_out: &mut Vec<AiDynamicHostEvent>,
) -> Result<(), AiScriptDiagnostic> {
    for op in ops {
        if *budget == 0 {
            break;
        }
        *budget -= 1;
        match op {
            AiDynamicOp::SetState { key, value } => {
                if !key.is_empty() && state.get(key) != Some(value) {
                    let _: Option<Value> = state.insert(key.clone(), value.clone());
                    *mutated = true;
                }
            }
            AiDynamicOp::ToggleState { key } => {
                if !key.is_empty() {
                    let current: bool = state.get(key).map(value_to_bool).unwrap_or(false);
                    let _: Option<Value> = state.insert(key.clone(), Value::Bool(!current));
                    *mutated = true;
                }
            }
            AiDynamicOp::Increment { key, delta } => {
                if !key.is_empty() {
                    let current: f64 = state.get(key).map(value_to_f64).unwrap_or(0.0);
                    let next: f64 = current + *delta;
                    let next_val: Value = f64_to_json_value(next);
                    if state.get(key) != Some(&next_val) {
                        let _: Option<Value> = state.insert(key.clone(), next_val);
                        *mutated = true;
                    }
                }
            }
            AiDynamicOp::EvalExpr { key, expr } => {
                if !key.is_empty() {
                    let evaluated: Value = eval_ai_dynamic_expr(expr, state, scope);
                    if state.get(key) != Some(&evaluated) {
                        let _: Option<Value> = state.insert(key.clone(), evaluated);
                        *mutated = true;
                    }
                }
            }
            AiDynamicOp::AppendItem { key, value_expr } => {
                if !key.is_empty() {
                    let next_item: Value = eval_ai_dynamic_expr(value_expr, state, scope);
                    let entry: &mut Value = state
                        .entry(key.clone())
                        .or_insert_with(|| Value::Array(Vec::new()));
                    if let Some(arr) = entry.as_array_mut() {
                        if arr.len() < AI_DYNAMIC_MAX_REPEAT_ITEMS {
                            arr.push(next_item);
                            *mutated = true;
                        }
                    } else {
                        *entry = Value::Array(vec![next_item]);
                        *mutated = true;
                    }
                }
            }
            AiDynamicOp::RemoveItem { key, index_expr } => {
                if !key.is_empty() {
                    let raw_idx: f64 =
                        value_to_f64(&eval_ai_dynamic_expr(index_expr, state, scope));
                    if raw_idx >= 0.0
                        && let Some(arr) = state.get_mut(key).and_then(Value::as_array_mut)
                    {
                        let idx: usize = raw_idx.round() as usize;
                        if idx < arr.len() {
                            let _: Value = arr.remove(idx);
                            *mutated = true;
                        }
                    }
                }
            }
            AiDynamicOp::UpdateItemField {
                key,
                index_expr,
                field,
                value_expr,
            } => {
                if !key.is_empty() && !field.is_empty() {
                    let raw_idx: f64 =
                        value_to_f64(&eval_ai_dynamic_expr(index_expr, state, scope));
                    let next_val: Value = eval_ai_dynamic_expr(value_expr, state, scope);
                    if raw_idx >= 0.0
                        && let Some(arr) = state.get_mut(key).and_then(Value::as_array_mut)
                    {
                        let idx: usize = raw_idx.round() as usize;
                        if let Some(obj) = arr.get_mut(idx).and_then(Value::as_object_mut) {
                            let _: Option<Value> = obj.insert(field.clone(), next_val);
                            *mutated = true;
                        }
                    }
                }
            }
            AiDynamicOp::ToggleItemField {
                key,
                index_expr,
                field,
            } => {
                if !key.is_empty() && !field.is_empty() {
                    let raw_idx: f64 =
                        value_to_f64(&eval_ai_dynamic_expr(index_expr, state, scope));
                    if raw_idx >= 0.0
                        && let Some(arr) = state.get_mut(key).and_then(Value::as_array_mut)
                    {
                        let idx: usize = raw_idx.round() as usize;
                        if let Some(obj) = arr.get_mut(idx).and_then(Value::as_object_mut) {
                            let cur: bool = obj.get(field).map(value_to_bool).unwrap_or(false);
                            let _: Option<Value> = obj.insert(field.clone(), Value::Bool(!cur));
                            *mutated = true;
                        }
                    }
                }
            }
            AiDynamicOp::FilterItems {
                key,
                predicate_expr,
            } => {
                if !key.is_empty()
                    && let Some(existing) = state.get(key).and_then(Value::as_array).cloned()
                {
                    let mut filtered: Vec<Value> = Vec::with_capacity(existing.len());
                    for (idx, item) in existing.into_iter().enumerate() {
                        let item_scope: AiDynamicEvalScope = AiDynamicEvalScope::with_item(
                            AI_DYNAMIC_DEFAULT_ITEM_VAR.to_string(),
                            item.clone(),
                            AI_DYNAMIC_DEFAULT_INDEX_VAR.to_string(),
                            idx,
                        );
                        if AiDynamicSpec::eval_bool(predicate_expr, state, &item_scope) {
                            filtered.push(item);
                        }
                    }
                    let _: Option<Value> = state.insert(key.clone(), Value::Array(filtered));
                    *mutated = true;
                }
            }
            AiDynamicOp::ResetState => {
                if state != initial_state {
                    *state = initial_state.clone();
                    *mutated = true;
                }
            }
            AiDynamicOp::If {
                condition_expr,
                then_ops,
                else_ops,
            } => {
                let branch: &[AiDynamicOp] =
                    if AiDynamicSpec::eval_bool(condition_expr, state, scope) {
                        then_ops
                    } else {
                        else_ops
                    };
                run_ai_dynamic_ops_inner(
                    branch,
                    state,
                    (initial_state, handlers, policy),
                    (scope, event_map, viewport_dims),
                    (budget, mutated),
                    toast_out,
                    events_out,
                )?;
            }
            AiDynamicOp::Toast { message_expr, tone } => {
                let msg: String = eval_ai_dynamic_text(message_expr, state, scope);
                if !msg.is_empty() {
                    *toast_out = Some(AiDynamicToastState::new(msg, *tone, 0));
                }
            }
            AiDynamicOp::CopyText { text_expr } => {
                let text: String = eval_ai_dynamic_text(text_expr, state, scope);
                events_out.push(AiDynamicHostEvent::CopyText { text: text.clone() });
                *toast_out = Some(AiDynamicToastState::new(
                    format!("{AI_DYNAMIC_COPIED_PREFIX} {text}"),
                    AiDynamicTone::Success,
                    0,
                ));
            }
            AiDynamicOp::OpenWebView {
                url_expr,
                title_expr,
            } => {
                let url: String = eval_ai_dynamic_text(url_expr, state, scope);
                let title_raw: String = eval_ai_dynamic_text(title_expr, state, scope);
                let title: String = if title_raw.is_empty() {
                    AI_DYNAMIC_WEBVIEW_DEFAULT_TITLE.to_string()
                } else {
                    title_raw
                };
                if is_valid_webview_url(&url, false) {
                    events_out.push(AiDynamicHostEvent::OpenWebView {
                        url: url.clone(),
                        title: title.clone(),
                    });
                    *toast_out = Some(AiDynamicToastState::new(
                        format!("{AI_DYNAMIC_WEBVIEW_OPENED_PREFIX} {title} ({url})"),
                        AiDynamicTone::Primary,
                        0,
                    ));
                } else {
                    *toast_out = Some(AiDynamicToastState::new(
                        AI_DYNAMIC_ERR_INVALID_URL.to_string(),
                        AiDynamicTone::Destructive,
                        0,
                    ));
                }
            }
            AiDynamicOp::CloseWebView => {
                events_out.push(AiDynamicHostEvent::CloseWebView);
                *toast_out = Some(AiDynamicToastState::new(
                    AI_DYNAMIC_WEBVIEW_CLOSED_MSG.to_string(),
                    AiDynamicTone::Neutral,
                    0,
                ));
            }
            AiDynamicOp::EmitAction {
                action,
                payload_expr,
            } => {
                let payload: Value = if payload_expr.trim().is_empty() {
                    Value::Null
                } else {
                    eval_ai_dynamic_expr(payload_expr, state, scope)
                };
                events_out.push(AiDynamicHostEvent::EmitAction {
                    action: action.clone(),
                    payload,
                });
            }
            AiDynamicOp::RunScript { code } => {
                let exec: AiScriptExecResult = AiDynamicScriptVm::execute_with_policy(
                    code,
                    state,
                    event_map,
                    viewport_dims,
                    policy,
                )?;
                for audio_cmd in exec.get_audio_commands().iter() {
                    match audio_cmd {
                        AiScriptAudioCmd::Cue {
                            cue,
                            volume,
                            pan,
                            pitch,
                        } => {
                            events_out.push(AiDynamicHostEvent::PlaySound {
                                cue: cue.clone(),
                                volume: *volume,
                                pan: *pan,
                                pitch: *pitch,
                            });
                        }
                        AiScriptAudioCmd::Tone {
                            freq_hz,
                            duration_ms,
                            wave,
                            volume,
                        } => {
                            events_out.push(AiDynamicHostEvent::PlayTone {
                                freq_hz: *freq_hz,
                                duration_ms: *duration_ms,
                                wave: wave.clone(),
                                volume: *volume,
                            });
                        }
                    }
                }
                for host_cmd in exec.get_host_commands().iter() {
                    match host_cmd {
                        AiScriptHostCmd::Toast { message, tone } => {
                            let mapped_tone: AiDynamicTone =
                                match tone.trim().to_ascii_lowercase().as_str() {
                                    AI_TOK_PRIMARY => AiDynamicTone::Primary,
                                    AI_TOK_SUCCESS => AiDynamicTone::Success,
                                    AI_TOK_WARNING => AiDynamicTone::Warning,
                                    AI_TOK_DESTRUCTIVE => AiDynamicTone::Destructive,
                                    _ => AiDynamicTone::Neutral,
                                };
                            if !message.is_empty() {
                                *toast_out =
                                    Some(AiDynamicToastState::new(message.clone(), mapped_tone, 0));
                            }
                        }
                        AiScriptHostCmd::CopyText { text } => {
                            events_out.push(AiDynamicHostEvent::CopyText { text: text.clone() });
                        }
                        AiScriptHostCmd::EmitAction { action, payload } => {
                            events_out.push(AiDynamicHostEvent::EmitAction {
                                action: action.clone(),
                                payload: payload.clone(),
                            });
                        }
                        AiScriptHostCmd::OpenWebView { url, title } => {
                            if is_valid_webview_url(url, false) {
                                events_out.push(AiDynamicHostEvent::OpenWebView {
                                    url: url.clone(),
                                    title: title.clone(),
                                });
                            }
                        }
                        AiScriptHostCmd::CloseWebView => {
                            events_out.push(AiDynamicHostEvent::CloseWebView);
                        }
                        AiScriptHostCmd::SendPrompt { prompt } => {
                            events_out.push(AiDynamicHostEvent::SendPrompt {
                                prompt: prompt.clone(),
                            });
                        }
                    }
                }
                if let Some(next_state) = exec.into_mutated_state() {
                    *state = next_state;
                    *mutated = true;
                }
            }
            AiDynamicOp::CallHandler { handler_id, args } => {
                if let Some(target_ops) = handlers.get(handler_id) {
                    let mut child_ev: BTreeMap<String, Value> = event_map.clone();
                    for (k, expr_str) in args.iter() {
                        let v: Value = eval_ai_dynamic_expr(expr_str, state, scope);
                        let _: Option<Value> = child_ev.insert(k.clone(), v);
                    }
                    run_ai_dynamic_ops_inner(
                        target_ops,
                        state,
                        (initial_state, handlers, policy),
                        (scope, &child_ev, viewport_dims),
                        (budget, mutated),
                        toast_out,
                        events_out,
                    )?;
                }
            }
            AiDynamicOp::SetPath { path, value_expr } => {
                let raw_segs: Vec<&str> = path
                    .trim()
                    .strip_prefix("state.")
                    .unwrap_or(path.trim())
                    .split('.')
                    .filter(|s: &&str| !s.is_empty())
                    .collect();
                if let Some((first_key, rest)) = raw_segs.split_first() {
                    let next_val: Value = eval_ai_dynamic_expr(value_expr, state, scope);
                    let path_vals: Vec<Value> = rest
                        .iter()
                        .map(|seg: &&str| {
                            if let Ok(idx) = seg.parse::<u64>() {
                                Value::from(idx)
                            } else {
                                Value::String((*seg).to_string())
                            }
                        })
                        .collect();
                    let entry: &mut Value =
                        state.entry((*first_key).to_string()).or_insert(Value::Null);
                    let _: Result<(), String> = mutate_ai_script_nested_value(
                        entry,
                        &path_vals,
                        AiScriptAssignOp::Set,
                        next_val,
                    );
                    *mutated = true;
                }
            }
            AiDynamicOp::ForEach {
                items_expr,
                item_var,
                index_var,
                ops: body_ops,
            } => {
                let evaluated: Value = eval_ai_dynamic_expr(items_expr, state, scope);
                if let Value::Array(items) = evaluated {
                    for (idx, item) in items
                        .into_iter()
                        .take(AI_DYNAMIC_MAX_REPEAT_ITEMS)
                        .enumerate()
                    {
                        if *budget == 0 {
                            break;
                        }
                        let loop_scope: AiDynamicEvalScope = AiDynamicEvalScope::with_item(
                            item_var.clone(),
                            item,
                            index_var.clone(),
                            idx,
                        );
                        run_ai_dynamic_ops_inner(
                            body_ops,
                            state,
                            (initial_state, handlers, policy),
                            (&loop_scope, event_map, viewport_dims),
                            (budget, mutated),
                            toast_out,
                            events_out,
                        )?;
                    }
                }
            }
            AiDynamicOp::While {
                condition_expr,
                max_iterations,
                ops: body_ops,
            } => {
                let limit: usize = (*max_iterations).clamp(1, AI_DYNAMIC_DEFAULT_WHILE_MAX);
                for _ in 0..limit {
                    if *budget == 0 || !AiDynamicSpec::eval_bool(condition_expr, state, scope) {
                        break;
                    }
                    run_ai_dynamic_ops_inner(
                        body_ops,
                        state,
                        (initial_state, handlers, policy),
                        (scope, event_map, viewport_dims),
                        (budget, mutated),
                        toast_out,
                        events_out,
                    )?;
                }
            }
            AiDynamicOp::MapItems {
                source_key,
                target_key,
                item_var,
                index_var,
                value_expr,
            } => {
                if !source_key.is_empty()
                    && !target_key.is_empty()
                    && let Some(existing) = state.get(source_key).and_then(Value::as_array).cloned()
                {
                    let mut mapped: Vec<Value> = Vec::with_capacity(existing.len());
                    for (idx, item) in existing
                        .into_iter()
                        .take(AI_DYNAMIC_MAX_REPEAT_ITEMS)
                        .enumerate()
                    {
                        let loop_scope: AiDynamicEvalScope = AiDynamicEvalScope::with_item(
                            item_var.clone(),
                            item,
                            index_var.clone(),
                            idx,
                        );
                        mapped.push(eval_ai_dynamic_expr(value_expr, state, &loop_scope));
                    }
                    let _: Option<Value> = state.insert(target_key.clone(), Value::Array(mapped));
                    *mutated = true;
                }
            }
            AiDynamicOp::SortItems {
                key,
                by_field,
                descending,
            } => {
                if !key.is_empty()
                    && let Some(arr) = state.get_mut(key).and_then(Value::as_array_mut)
                {
                    arr.sort_by(|a: &Value, b: &Value| {
                        let va: &Value = if by_field.is_empty() {
                            a
                        } else {
                            a.get(by_field).unwrap_or(&Value::Null)
                        };
                        let vb: &Value = if by_field.is_empty() {
                            b
                        } else {
                            b.get(by_field).unwrap_or(&Value::Null)
                        };
                        let ord: Ordering = ai_script_cmp_values(va, vb);
                        if *descending { ord.reverse() } else { ord }
                    });
                    *mutated = true;
                }
            }
            AiDynamicOp::PlaySound {
                cue,
                volume,
                pan,
                pitch,
            } => {
                events_out.push(AiDynamicHostEvent::PlaySound {
                    cue: cue.clone(),
                    volume: volume.clamp(0.0, 1.0),
                    pan: pan.clamp(-1.0, 1.0),
                    pitch: pitch.clamp(0.25, 4.0),
                });
            }
            AiDynamicOp::PlayTone {
                freq_hz,
                duration_ms,
                wave,
                volume,
            } => {
                events_out.push(AiDynamicHostEvent::PlayTone {
                    freq_hz: freq_hz.clamp(40.0, 8000.0),
                    duration_ms: (*duration_ms).clamp(10, 2000),
                    wave: wave.clone(),
                    volume: volume.clamp(0.0, 1.0),
                });
            }
            AiDynamicOp::SendPrompt { prompt_expr } => {
                let prompt: String = eval_ai_dynamic_text(prompt_expr, state, scope);
                if !prompt.is_empty() {
                    events_out.push(AiDynamicHostEvent::SendPrompt { prompt });
                }
            }
            AiDynamicOp::Navigate { route } => {
                let resolved: String = eval_ai_dynamic_text(route, state, scope);
                let next_val: Value = Value::String(resolved);
                if state.get(AI_DYNAMIC_ROUTE_STATE_KEY) != Some(&next_val) {
                    let _: Option<Value> =
                        state.insert(AI_DYNAMIC_ROUTE_STATE_KEY.to_string(), next_val);
                    *mutated = true;
                }
            }
            AiDynamicOp::EmitBus {
                topic,
                payload_expr,
            } => {
                let payload: Value = if payload_expr.trim().is_empty() {
                    Value::Null
                } else {
                    eval_ai_dynamic_expr(payload_expr, state, scope)
                };
                let _: u64 = AiDynamicScriptVm::publish_bus_event(topic, payload);
            }
            AiDynamicOp::SendNotification {
                title_expr,
                body_expr,
            } => {
                let title: String = eval_ai_dynamic_text(title_expr, state, scope);
                let body: String = eval_ai_dynamic_text(body_expr, state, scope);
                if !title.is_empty() {
                    events_out.push(AiDynamicHostEvent::SendNotification { title, body });
                }
            }
            AiDynamicOp::Haptic { style } => {
                events_out.push(AiDynamicHostEvent::Haptic {
                    style: style.clone(),
                });
            }
            AiDynamicOp::RequestPermission {
                permission,
                rationale,
            } => {
                let reason: String = eval_ai_dynamic_text(rationale, state, scope);
                events_out.push(AiDynamicHostEvent::RequestPermission {
                    permission: permission.clone(),
                    rationale: reason,
                });
            }
            AiDynamicOp::HttpFetch {
                url_expr,
                method,
                body_expr,
                headers,
                target_key,
                error_key,
                loading_key,
            } => {
                let url: String = eval_ai_dynamic_text(url_expr, state, scope)
                    .trim()
                    .to_string();
                let norm_method: String = if method.trim().is_empty() {
                    AI_DYNAMIC_HTTP_METHOD_GET.to_string()
                } else {
                    method.trim().to_ascii_uppercase()
                };
                if !is_valid_webview_url(&url, false) {
                    if !error_key.is_empty() {
                        let _: Option<Value> = state.insert(
                            error_key.clone(),
                            Value::String(AI_DYNAMIC_ERR_INVALID_URL.to_string()),
                        );
                        *mutated = true;
                    }
                    if !loading_key.is_empty() {
                        let _: Option<Value> =
                            state.insert(loading_key.clone(), Value::Bool(false));
                        *mutated = true;
                    }
                    *toast_out = Some(AiDynamicToastState::new(
                        AI_DYNAMIC_ERR_INVALID_URL.to_string(),
                        AiDynamicTone::Destructive,
                        0,
                    ));
                } else if !HttpFetchClient::is_supported_method(&norm_method) {
                    if !error_key.is_empty() {
                        let _: Option<Value> = state.insert(
                            error_key.clone(),
                            Value::String(AI_DYNAMIC_ERR_HTTP_METHOD.to_string()),
                        );
                        *mutated = true;
                    }
                    if !loading_key.is_empty() {
                        let _: Option<Value> =
                            state.insert(loading_key.clone(), Value::Bool(false));
                        *mutated = true;
                    }
                    *toast_out = Some(AiDynamicToastState::new(
                        AI_DYNAMIC_ERR_HTTP_METHOD.to_string(),
                        AiDynamicTone::Destructive,
                        0,
                    ));
                } else {
                    let body: Option<String> = if body_expr.trim().is_empty() {
                        None
                    } else {
                        match eval_ai_dynamic_expr(body_expr, state, scope) {
                            Value::Null => None,
                            Value::String(s) => Some(s),
                            other => Some(other.to_string()),
                        }
                    };
                    let mut eval_headers: BTreeMap<String, String> = BTreeMap::new();
                    for (hk, hv) in headers.iter() {
                        let resolved_v: String = eval_ai_dynamic_text(hv, state, scope);
                        let _: Option<String> = eval_headers.insert(hk.clone(), resolved_v);
                    }
                    if !loading_key.is_empty() {
                        let _: Option<Value> = state.insert(loading_key.clone(), Value::Bool(true));
                        *mutated = true;
                    }
                    if !error_key.is_empty() {
                        let _: Option<Value> =
                            state.insert(error_key.clone(), Value::String(String::new()));
                        *mutated = true;
                    }
                    events_out.push(AiDynamicHostEvent::HttpFetch {
                        url,
                        method: norm_method,
                        body,
                        headers: eval_headers,
                        target_key: target_key.clone(),
                        error_key: error_key.clone(),
                        loading_key: loading_key.clone(),
                    });
                }
            }
        }
    }
    Ok(())
}

/// Maps an `AiDynamicTone` to the canonical `euv-ui` `EuvTone`.
///
/// # Arguments
///
/// - `AiDynamicTone` - Source dynamic UI tone.
///
/// # Returns
///
/// - `EuvTone` - Canonical UI tone.
pub(crate) fn map_ai_dynamic_tone(tone: AiDynamicTone) -> EuvTone {
    match tone {
        AiDynamicTone::Neutral => EuvTone::Neutral,
        AiDynamicTone::Primary => EuvTone::Primary,
        AiDynamicTone::Success => EuvTone::Success,
        AiDynamicTone::Warning => EuvTone::Warning,
        AiDynamicTone::Destructive => EuvTone::Destructive,
        AiDynamicTone::Custom(rgb) => {
            let bg: Color = Color::hex(rgb);
            let fg: Color = if contrast_ratio(COLOR_WHITE, bg) >= contrast_ratio(COLOR_BLACK, bg) {
                COLOR_WHITE
            } else {
                COLOR_BLACK
            };
            EuvTone::Custom(SurfaceColors::new(bg, fg, bg))
        }
    }
}

/// Maps an `AiDynamicTone` to its corresponding `SurfaceRole` in `ThemePalette`.
///
/// # Arguments
///
/// - `AiDynamicTone` - Source dynamic UI tone.
///
/// # Returns
///
/// - `SurfaceRole` - Theme surface role.
pub(crate) fn map_ai_dynamic_surface_role(tone: AiDynamicTone) -> SurfaceRole {
    match tone {
        AiDynamicTone::Neutral => SurfaceRole::Muted,
        AiDynamicTone::Primary => SurfaceRole::Primary,
        AiDynamicTone::Success => SurfaceRole::Success,
        AiDynamicTone::Warning => SurfaceRole::Warning,
        AiDynamicTone::Destructive => SurfaceRole::Destructive,
        AiDynamicTone::Custom(rgb) => {
            let bg: Color = Color::hex(rgb);
            let fg: Color = if contrast_ratio(COLOR_WHITE, bg) >= contrast_ratio(COLOR_BLACK, bg) {
                COLOR_WHITE
            } else {
                COLOR_BLACK
            };
            SurfaceRole::Custom(SurfaceColors::new(bg, fg, bg))
        }
    }
}

/// Maps an `AiDynamicButtonVariant` to the canonical `EuvButtonVariant`.
///
/// # Arguments
///
/// - `AiDynamicButtonVariant` - Dynamic button variant.
///
/// # Returns
///
/// - `EuvButtonVariant` - Native `EuvButton` variant.
pub(crate) fn map_ai_dynamic_button_variant(variant: AiDynamicButtonVariant) -> EuvButtonVariant {
    match variant {
        AiDynamicButtonVariant::Primary => EuvButtonVariant::Primary,
        AiDynamicButtonVariant::Secondary => EuvButtonVariant::Secondary,
        AiDynamicButtonVariant::Outline => EuvButtonVariant::Outline,
        AiDynamicButtonVariant::Ghost => EuvButtonVariant::Ghost,
        AiDynamicButtonVariant::Destructive => EuvButtonVariant::Destructive,
        AiDynamicButtonVariant::Custom(rgb) => {
            let bg: Color = Color::hex(rgb);
            let fg: Color = if contrast_ratio(COLOR_WHITE, bg) >= contrast_ratio(COLOR_BLACK, bg) {
                COLOR_WHITE
            } else {
                COLOR_BLACK
            };
            let surf: SurfaceColors = SurfaceColors::new(bg, fg, bg);
            EuvButtonVariant::Custom(CustomInteractionColors::uniform(surf))
        }
    }
}

/// Maps an `AiDynamicAlign` to its layout `AlignItems` counterpart.
///
/// # Arguments
///
/// - `AiDynamicAlign` - Cross-axis alignment preset.
///
/// # Returns
///
/// - `AlignItems` - Layout alignment enum.
pub(crate) fn map_ai_dynamic_align(align: AiDynamicAlign) -> AlignItems {
    match align {
        AiDynamicAlign::Start => AlignItems::Start,
        AiDynamicAlign::Center => AlignItems::Center,
        AiDynamicAlign::End => AlignItems::End,
        AiDynamicAlign::Stretch => AlignItems::Stretch,
        AiDynamicAlign::Baseline => AlignItems::Baseline,
    }
}

/// Converts a git status tag string into a `VscodeGitStatus`.
///
/// # Arguments
///
/// - `&str` - Case-insensitive status tag.
///
/// # Returns
///
/// - `VscodeGitStatus` - Resolved VS Code Git decoration status.
pub(crate) fn parse_ai_dynamic_git_status(tag: &str) -> VscodeGitStatus {
    match tag.trim().to_ascii_lowercase().as_str() {
        AI_DYNAMIC_GIT_MODIFIED | "m" => VscodeGitStatus::Modified,
        AI_DYNAMIC_GIT_STAGED => VscodeGitStatus::StagedModified,
        AI_DYNAMIC_GIT_ADDED | "a" => VscodeGitStatus::Added,
        AI_DYNAMIC_GIT_UNTRACKED | "u" => VscodeGitStatus::Untracked,
        AI_DYNAMIC_GIT_DELETED | "d" => VscodeGitStatus::Deleted,
        AI_DYNAMIC_GIT_RENAMED | "r" => VscodeGitStatus::Renamed,
        AI_DYNAMIC_GIT_IGNORED => VscodeGitStatus::Ignored,
        AI_DYNAMIC_GIT_CONFLICT | "!" => VscodeGitStatus::Conflicting,
        _ => VscodeGitStatus::Clean,
    }
}

/// Recursively converts `AiDynamicFileNode` items into `EuvFileTreeNode` nodes for `EuvFileExplorer`.
///
/// # Arguments
///
/// - `&[AiDynamicFileNode]` - Source declarative file tree nodes.
///
/// # Returns
///
/// - `Vec<EuvFileTreeNode>` - Native `EuvFileExplorer` tree nodes.
pub(crate) fn convert_ai_dynamic_file_nodes(nodes: &[AiDynamicFileNode]) -> Vec<EuvFileTreeNode> {
    nodes
        .iter()
        .map(|node: &AiDynamicFileNode| {
            let status: VscodeGitStatus = parse_ai_dynamic_git_status(node.get_git_status());
            if node.get_is_dir() {
                let children: Vec<EuvFileTreeNode> =
                    convert_ai_dynamic_file_nodes(node.get_children());
                let mut dir_node: EuvFileTreeNode = EuvFileTreeNode::dir(
                    node.get_path().clone(),
                    node.get_name().clone(),
                    children,
                );
                let _: &mut EuvFileTreeNode = dir_node.set_git_status(status);
                dir_node
            } else {
                let mut file_node: EuvFileTreeNode =
                    EuvFileTreeNode::file(node.get_path().clone(), node.get_name().clone());
                let _: &mut EuvFileTreeNode = file_node.set_git_status(status);
                file_node
            }
        })
        .collect()
}

/// Converts a JSON array value from `state[rows_key]` into string rows aligned to `columns`.
///
/// # Arguments
///
/// - `Option<&Value>` - Reactive state entry at `rows_key`.
/// - `&[String]` - Ordered table column labels.
///
/// # Returns
///
/// - `Vec<Vec<String>>` - Formatted string row matrix.
pub(crate) fn extract_dynamic_table_rows(
    val: Option<&Value>,
    columns: &[String],
) -> Vec<Vec<String>> {
    let Some(arr) = val.and_then(Value::as_array) else {
        return Vec::new();
    };
    arr.iter()
        .take(AI_DYNAMIC_MAX_REPEAT_ITEMS)
        .map(|row_val: &Value| match row_val {
            Value::Array(cells) => cells.iter().map(value_to_display_string).collect(),
            Value::Object(map) => columns
                .iter()
                .map(|col: &String| {
                    let lower: String = col.to_ascii_lowercase();
                    map.get(col)
                        .or_else(|| map.get(&lower))
                        .map(value_to_display_string)
                        .unwrap_or_default()
                })
                .collect(),
            other => vec![value_to_display_string(other)],
        })
        .collect()
}

/// Builds a native `EuvChartOption` from `AiDynamicNode::Chart` metadata and live reactive state.
///
/// # Arguments
///
/// - `&str` - Chart title text.
/// - `AiDynamicChartKind` - Visualization style (`Bar`, `Line`, or `Area`).
/// - `&[AiDynamicChartDatum]` - Data point descriptors.
/// - `&AiDynamicStateMap` - Active reactive state map.
/// - `&AiDynamicEvalScope` - Active loop evaluation scope.
///
/// # Returns
///
/// - `EuvChartOption` - Complete chart option ready for `EuvEChart`.
pub(crate) fn build_ai_dynamic_chart_option(
    title: &str,
    kind: AiDynamicChartKind,
    data: &[AiDynamicChartDatum],
    state: &AiDynamicStateMap,
    scope: &AiDynamicEvalScope,
) -> EuvChartOption {
    let resolved_title: String = interpolate_ai_dynamic_template(title, state, scope);
    let categories: Vec<String> = data
        .iter()
        .map(|d: &AiDynamicChartDatum| interpolate_ai_dynamic_template(d.get_label(), state, scope))
        .collect();
    let values: Vec<f32> = data
        .iter()
        .map(|d: &AiDynamicChartDatum| {
            let raw: f32 = if d.get_value_expr().trim().is_empty() {
                d.get_value()
            } else {
                value_to_f64(&eval_ai_dynamic_expr(d.get_value_expr(), state, scope)) as f32
            };
            if raw.is_finite() { raw } else { 0.0 }
        })
        .collect();
    let series_name: String = if resolved_title.is_empty() {
        AI_DYNAMIC_CHART_DEFAULT_SERIES.to_string()
    } else {
        resolved_title.clone()
    };
    let series_data: EuvChartSeriesData = match kind {
        AiDynamicChartKind::Bar => {
            EuvChartSeriesData::Bar(EuvChartBarSeries::from_values(values).bar_radius(4.0))
        }
        AiDynamicChartKind::Line => {
            EuvChartSeriesData::Line(EuvChartLineSeries::from_values(values).smooth(true))
        }
        AiDynamicChartKind::Area => EuvChartSeriesData::Line(
            EuvChartLineSeries::from_values(values)
                .smooth(true)
                .area(0.28),
        ),
        AiDynamicChartKind::Custom {
            smooth,
            area_opacity_pct,
        } => {
            let mut series: EuvChartLineSeries =
                EuvChartLineSeries::from_values(values).smooth(smooth);
            if area_opacity_pct > 0 {
                series = series.area((area_opacity_pct.min(100) as f32) / 100.0);
            }
            EuvChartSeriesData::Line(series)
        }
    };
    let mut opt: EuvChartOption = EuvChartOption::default()
        .x_axis(EuvChartAxis::category(categories))
        .y_axis(EuvChartAxis::default())
        .add_series(EuvChartSeries::new(series_name, series_data));
    if !resolved_title.is_empty() {
        opt = opt.title(EuvChartTitle::new(resolved_title));
    }
    opt
}

/// Renders a compact single-row live observability telemetry and sandbox policy HUD strip.
///
/// # Arguments
///
/// - `ThemeTokens` - Base theme tokens resolved reactively.
/// - `AiDynamicSandboxPolicy` - Active sandbox capability policy.
/// - `Signal<AiDynamicStateMap>` - Reactive state signal triggering live HUD metric refresh.
/// - `Signal<Option<AiScriptDiagnostic>>` - Reactive diagnostic signal triggering live fault refresh.
///
/// # Returns
///
/// - `NodeId` - Mounted telemetry HUD container node.
pub(crate) fn render_ai_dynamic_telemetry_hud(
    base_tokens: ThemeTokens,
    policy: AiDynamicSandboxPolicy,
    state_sig: Signal<AiDynamicStateMap>,
    diag_sig: Signal<Option<AiScriptDiagnostic>>,
) -> NodeId {
    let policy_label: &'static str = if policy.get_allow_script() {
        AI_DYNAMIC_HUD_POLICY_SANDBOX
    } else {
        AI_DYNAMIC_HUD_POLICY_STRICT
    };
    let policy_tone: EuvTone = if policy.get_allow_script() {
        EuvTone::Primary
    } else {
        EuvTone::Warning
    };
    let hud_slot = move || -> Vec<NodeId> {
        let _: AiDynamicStateMap = state_sig.get();
        let _: Option<AiScriptDiagnostic> = diag_sig.get();
        let live: ThemeTokens = use_live_tokens(base_tokens);
        let pal: ThemePalette = live.get_palette();
        let geom: ThemeGeometry = live.get_geometry();
        let snap: AiDynamicTelemetrySnapshot = AiDynamicScriptVm::telemetry_snapshot();
        let bar_style: Style = style! {
            Width::Size(Length::Percent(100.0))
            Flex::Direction(FlexDirection::Row)
            Flex::AlignItems(AlignItems::Center)
            Flex::JustifyContent(JustifyContent::SpaceBetween)
            Space::Gap(Length::Number(SPACE_SM))
            Space::Padding(Edges::symmetric(SPACE_XS, SPACE_SM))
            Paint::Background(pal.get_muted())
            Paint::Border(Border::new(geom.get_border_width(), pal.get_border()))
            Paint::Radius(Length::Number(geom.get_radius_sm()))
            Layout::Overflow(Overflow::Hidden)
        };
        let metric_style: Style = style! {
            Text::Size(Length::Number(11.0))
            Text::Family(FontFamily::Monospace)
            Text::Color(pal.get_muted_foreground())
        };
        let heap_kb: usize = snap.get_peak_heap_bytes().div_ceil(1024);
        let stats_text: String = format!(
            "execs={} · peak_steps={} · peak_heap={}KB · peak={}us",
            snap.get_total_executions(),
            snap.get_peak_steps(),
            heap_kb,
            snap.get_peak_elapsed_us()
        );
        let fault_label: String = if snap.get_total_faults() > 0 {
            format!("{} faults", snap.get_total_faults())
        } else {
            AI_DYNAMIC_HUD_ZERO_FAULTS.to_string()
        };
        let fault_tone: EuvTone = if snap.get_total_faults() > 0 {
            EuvTone::Destructive
        } else {
            EuvTone::Success
        };
        vec![view! {
            row {
                style: bar_style
                EuvBadge {
                    label: policy_label.to_string()
                    tone: policy_tone
                    tokens: live
                }
                text {
                    style: metric_style
                    { stats_text }
                }
                EuvBadge {
                    label: fault_label
                    tone: fault_tone
                    tokens: live
                }
            }
        }]
    };
    let host_style: Style = style! {
        Width::Size(Length::Percent(100.0))
    };
    view! {
        column {
            style: host_style
            bind_children: hud_slot
        }
    }
}

/// Renders a polished diagnostic or sandbox fault-isolation card with error code, optional line/column badge, recovery hint, and monospace source snippet.
///
/// # Arguments
///
/// - `&AiScriptDiagnostic` - Structured diagnostic details to display.
/// - `ThemeTokens` - Live resolved theme tokens.
/// - `Option<Signal<Option<AiScriptDiagnostic>>>` - Optional reactive signal cleared when the user dismisses the card.
///
/// # Returns
///
/// - `NodeId` - Mounted diagnostic card node.
pub(crate) fn render_ai_dynamic_diagnostic_card(
    diag: &AiScriptDiagnostic,
    live: ThemeTokens,
    dismiss_sig: Option<Signal<Option<AiScriptDiagnostic>>>,
) -> NodeId {
    let pal: ThemePalette = live.get_palette();
    let geom: ThemeGeometry = live.get_geometry();
    let is_policy: bool = diag.get_code() == AI_SCRIPT_DIAG_POLICY;
    let is_quota: bool = diag.get_code() == AI_SCRIPT_DIAG_MEMORY
        || diag.get_code() == AI_SCRIPT_DIAG_BUDGET
        || diag.get_code() == AI_SCRIPT_DIAG_FUEL;
    let role: SurfaceRole = if is_policy {
        SurfaceRole::Warning
    } else {
        SurfaceRole::Destructive
    };
    let badge_tone: EuvTone = if is_policy {
        EuvTone::Warning
    } else {
        EuvTone::Destructive
    };
    let surf: SurfaceColors = pal.surface(role);
    let card_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Space::Padding(Edges::symmetric(SPACE_SM, SPACE_MD))
        Space::Gap(Length::Number(SPACE_XS))
        Paint::Background(surf.get_bg())
        Paint::Border(Border::new(geom.get_border_width(), surf.get_border()))
        Paint::Radius(Length::Number(geom.get_radius_md()))
        Layout::Overflow(Overflow::Hidden)
    };
    let head_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Flex::AlignItems(AlignItems::Center)
        Flex::JustifyContent(JustifyContent::SpaceBetween)
        Space::Gap(Length::Number(SPACE_SM))
    };
    let left_meta_style: Style = style! {
        Flex::AlignItems(AlignItems::Center)
        Space::Gap(Length::Number(SPACE_XS))
    };
    let loc_style: Style = style! {
        Text::Size(Length::Number(11.5))
        Text::Family(FontFamily::Monospace)
        Text::Weight(FontWeight::SemiBold)
        Text::Color(surf.get_fg())
    };
    let msg_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Text::Size(Length::Number(12.5))
        Text::Weight(FontWeight::Medium)
        Text::Color(surf.get_fg())
    };
    let mut left_items: Vec<NodeId> = vec![view! {
        EuvBadge {
            label: diag.get_code().clone()
            tone: badge_tone
            tokens: live
        }
    }];
    if diag.get_line() > 0 {
        let loc_text: String = format!(
            "{AI_DYNAMIC_DIAG_LINE_PREFIX} {}:{}",
            diag.get_line(),
            diag.get_column()
        );
        left_items.push(view! {
            text {
                style: loc_style
                { loc_text }
            }
        });
    }
    let left_group: NodeId = view! {
        row {
            style: left_meta_style
            ..left_items
        }
    };
    let mut head_items: Vec<NodeId> = vec![left_group];
    if let Some(sig) = dismiss_sig {
        let on_dismiss = move |_: &Event| {
            let _: bool = sig.set(None);
        };
        head_items.push(view! {
            EuvButton {
                label: AI_DYNAMIC_DISMISS_LABEL.to_string()
                tokens: live
                outline()
                small()
                on_click: on_dismiss
            }
        });
    }
    let header_row: NodeId = view! {
        row {
            style: head_style
            ..head_items
        }
    };
    let msg_text: String = diag.get_message().clone();
    let mut card_children: Vec<NodeId> = vec![
        header_row,
        view! {
            text {
                style: msg_style
                { msg_text }
            }
        },
    ];
    if is_policy || is_quota {
        let hint_text: &'static str = if is_policy {
            AI_DYNAMIC_DIAG_HINT_POLICY
        } else {
            AI_DYNAMIC_DIAG_HINT_QUOTA
        };
        let hint_style: Style = style! {
            Width::Size(Length::Percent(100.0))
            Text::Size(Length::Number(11.5))
            Text::Color(pal.get_muted_foreground())
        };
        card_children.push(view! {
            text {
                style: hint_style
                { hint_text }
            }
        });
    }
    if !diag.get_snippet().is_empty() {
        let snippet_box_style: Style = style! {
            Width::Size(Length::Percent(100.0))
            Space::Padding(Edges::symmetric(SPACE_XS, SPACE_SM))
            Paint::Background(pal.get_card())
            Paint::Border(Border::new(geom.get_border_width(), surf.get_border()))
            Paint::Radius(Length::Number(geom.get_radius_sm()))
            Layout::Overflow(Overflow::Hidden)
        };
        let snippet_text_style: Style = style! {
            Width::Size(Length::Percent(100.0))
            Text::Size(Length::Number(11.5))
            Text::Family(FontFamily::Monospace)
            Text::Color(pal.get_foreground())
        };
        let snippet_str: String = diag.get_snippet().clone();
        card_children.push(view! {
            column {
                style: snippet_box_style
                text {
                    style: snippet_text_style
                    { snippet_str }
                }
            }
        });
    }
    view! {
        column {
            style: card_style
            ..card_children
        }
    }
}

/// Mounts the complete body of an `AiDynamicSpec` (optional header, live toast banner, inline diagnostic card, inline WebView strip, and root tree).
///
/// # Arguments
///
/// - `&AiDynamicSpec` - Specification to render.
/// - `AiDynamicRuntime` - Shared reactive runtime context.
/// - `bool` - When `true`, hides the built-in title/subtitle header.
/// - `bool` - When `true`, renders the live streaming badge indicator.
///
/// # Returns
///
/// - `NodeId` - Mounted specification root container node.
pub(crate) fn mount_ai_dynamic_spec_body(
    spec: &AiDynamicSpec,
    runtime: AiDynamicRuntime,
    hide_header: bool,
    streaming_badge: bool,
) -> NodeId {
    let base_tokens: ThemeTokens = runtime.get_tokens();
    let empty_scope: AiDynamicEvalScope = AiDynamicEvalScope::default();
    let mut top_nodes: Vec<NodeId> = Vec::new();
    if runtime.get_show_telemetry_hud() {
        top_nodes.push(render_ai_dynamic_telemetry_hud(
            base_tokens,
            runtime.get_sandbox_policy(),
            runtime.get_state(),
            runtime.get_diagnostic(),
        ));
    }
    let has_title: bool = !spec.get_title().is_empty() || !spec.get_subtitle().is_empty();
    if !hide_header && (has_title || streaming_badge) {
        let title_tpl: String = spec.get_title().clone();
        let sub_tpl: String = spec.get_subtitle().clone();
        let rt_title: AiDynamicRuntime = runtime.clone();
        let rt_sub: AiDynamicRuntime = runtime.clone();
        let title_text = move || -> String {
            let st: AiDynamicStateMap = rt_title.get_state().get();
            interpolate_ai_dynamic_template(&title_tpl, &st, &AiDynamicEvalScope::default())
        };
        let sub_text = move || -> String {
            let st: AiDynamicStateMap = rt_sub.get_state().get();
            interpolate_ai_dynamic_template(&sub_tpl, &st, &AiDynamicEvalScope::default())
        };
        let head_row_style: Style = style! {
            Width::Size(Length::Percent(100.0))
            Flex::Wrap(FlexWrap::Wrap)
            Flex::AlignItems(AlignItems::Center)
            Flex::JustifyContent(JustifyContent::SpaceBetween)
            Space::Gap(Length::Number(SPACE_SM))
        };
        let head_col_style: Style = style! {
            Flex::Grow(FlexFactor::One)
            Width::Min(Length::Number(0.0))
            Space::Gap(Length::Number(SPACE_XS))
        };
        let title_style = move || -> Style {
            let live: ThemeTokens = use_live_tokens(base_tokens);
            style! {
                Width::Size(Length::Percent(100.0))
                Text::Size(Length::Number(live.get_geometry().get_font_heading()))
                Text::Weight(FontWeight::SemiBold)
                Text::Color(live.get_palette().get_foreground())
            }
        };
        let sub_style = move || -> Style {
            let live: ThemeTokens = use_live_tokens(base_tokens);
            style! {
                Width::Size(Length::Percent(100.0))
                Text::Size(Length::Number(12.5))
                Text::Color(live.get_palette().get_muted_foreground())
            }
        };
        let mut head_items: Vec<NodeId> = Vec::new();
        if !spec.get_title().is_empty() {
            head_items.push(view! {
                text {
                    bind_style: title_style
                    { title_text }
                }
            });
        }
        if !spec.get_subtitle().is_empty() {
            head_items.push(view! {
                text {
                    bind_style: sub_style
                    { sub_text }
                }
            });
        }
        let left_col: NodeId = view! {
            column {
                style: head_col_style
                ..head_items
            }
        };
        let mut row_items: Vec<NodeId> = vec![left_col];
        if streaming_badge {
            row_items.push(view! {
                EuvBadge {
                    label: AI_DYNAMIC_STREAMING_BADGE.to_string()
                    tone: EuvTone::Primary
                    tokens: base_tokens
                }
            });
        }
        top_nodes.push(view! {
            row {
                style: head_row_style
                ..row_items
            }
        });
    }
    let rt_toast: AiDynamicRuntime = runtime.clone();
    let toast_slot = move || -> Vec<NodeId> {
        let Some(toast) = rt_toast.get_toast().get() else {
            return Vec::new();
        };
        let live: ThemeTokens = use_live_tokens(base_tokens);
        let role: SurfaceRole = map_ai_dynamic_surface_role(toast.get_tone());
        let surf: SurfaceColors = live.get_palette().surface(role);
        let toast_sig: Signal<Option<AiDynamicToastState>> = rt_toast.get_toast();
        let on_dismiss = move |_: &Event| {
            let _: bool = toast_sig.set(None);
        };
        let toast_box_style: Style = style! {
            Width::Size(Length::Percent(100.0))
            Flex::Wrap(FlexWrap::Wrap)
            Flex::AlignItems(AlignItems::Center)
            Flex::JustifyContent(JustifyContent::SpaceBetween)
            Space::Gap(Length::Number(SPACE_SM))
            Space::Padding(Edges::symmetric(SPACE_SM, SPACE_MD))
            Paint::Background(surf.get_bg())
            Paint::Border(Border::new(live.get_geometry().get_border_width(), surf.get_border()))
            Paint::Radius(Length::Number(live.get_geometry().get_radius_md()))
            Layout::Overflow(Overflow::Hidden)
        };
        let toast_msg_style: Style = style! {
            Flex::Grow(FlexFactor::One)
            Width::Min(Length::Number(0.0))
            Text::Size(Length::Number(12.5))
            Text::Weight(FontWeight::Medium)
            Text::Color(surf.get_fg())
        };
        let msg: String = toast.get_message().clone();
        vec![view! {
            row {
                style: toast_box_style
                text {
                    style: toast_msg_style
                    { msg }
                }
                EuvButton {
                    label: AI_DYNAMIC_DISMISS_LABEL.to_string()
                    tokens: live
                    outline()
                    small()
                    on_click: on_dismiss
                }
            }
        }]
    };
    let toast_host_style: Style = style! {
        Width::Size(Length::Percent(100.0))
    };
    top_nodes.push(view! {
        column {
            style: toast_host_style
            bind_children: toast_slot
        }
    });
    let rt_diag: AiDynamicRuntime = runtime.clone();
    let diag_slot = move || -> Vec<NodeId> {
        let Some(diag) = rt_diag.get_diagnostic().get() else {
            return Vec::new();
        };
        let live: ThemeTokens = use_live_tokens(base_tokens);
        vec![render_ai_dynamic_diagnostic_card(
            &diag,
            live,
            Some(rt_diag.get_diagnostic()),
        )]
    };
    let diag_host_style: Style = style! {
        Width::Size(Length::Percent(100.0))
    };
    top_nodes.push(view! {
        column {
            style: diag_host_style
            bind_children: diag_slot
        }
    });
    let rt_wv: AiDynamicRuntime = runtime.clone();
    let webview_slot = move || -> Vec<NodeId> {
        let Some((wv_title, wv_url)) = rt_wv.get_active_webview().get() else {
            return Vec::new();
        };
        let live: ThemeTokens = use_live_tokens(base_tokens);
        let pal: ThemePalette = live.get_palette();
        let geom: ThemeGeometry = live.get_geometry();
        let rt_close: AiDynamicRuntime = rt_wv.clone();
        let on_close = move |_: &Event| {
            rt_close.execute_ops(&[AiDynamicOp::CloseWebView], &AiDynamicEvalScope::default());
        };
        let bar_style: Style = style! {
            Width::Size(Length::Percent(100.0))
            Flex::Wrap(FlexWrap::Wrap)
            Flex::AlignItems(AlignItems::Center)
            Flex::JustifyContent(JustifyContent::SpaceBetween)
            Space::Gap(Length::Number(SPACE_SM))
            Space::Padding(Edges::symmetric(SPACE_SM, SPACE_MD))
            Paint::Background(pal.get_muted())
            Paint::Border(Border::new(geom.get_border_width(), pal.get_border()))
            Paint::Radius(Length::Number(geom.get_radius_md()))
            Layout::Overflow(Overflow::Hidden)
        };
        let info_col_style: Style = style! {
            Flex::Grow(FlexFactor::One)
            Width::Min(Length::Number(0.0))
            Space::Gap(Length::Number(2.0))
        };
        let title_st: Style = style! {
            Width::Size(Length::Percent(100.0))
            Text::Size(Length::Number(12.5))
            Text::Weight(FontWeight::SemiBold)
            Text::Color(pal.get_foreground())
        };
        let url_st: Style = style! {
            Width::Size(Length::Percent(100.0))
            Text::Size(Length::Number(11.5))
            Text::Family(FontFamily::Monospace)
            Text::Color(pal.get_muted_foreground())
        };
        vec![view! {
            row {
                style: bar_style
                column {
                    style: info_col_style
                    text {
                        style: title_st
                        { wv_title }
                    }
                    text {
                        style: url_st
                        { wv_url }
                    }
                }
                EuvButton {
                    label: AI_DYNAMIC_WEBVIEW_CLOSE_BTN.to_string()
                    tokens: live
                    outline()
                    small()
                    on_click: on_close
                }
            }
        }]
    };
    let webview_host_style: Style = style! {
        Width::Size(Length::Percent(100.0))
    };
    top_nodes.push(view! {
        column {
            style: webview_host_style
            bind_children: webview_slot
        }
    });
    let root_node: NodeId = mount_ai_dynamic_node(spec.get_root(), runtime, empty_scope, 1);
    top_nodes.push(root_node);
    let body_style: Style = style! {
        Width::Size(Length::Percent(100.0))
        Width::Min(Length::Number(0.0))
        Space::Gap(Length::Number(SPACE_MD))
    };
    view! {
        column {
            style: body_style
            ..top_nodes
        }
    }
}

/// Recursively mounts a single `AiDynamicNode` into native `euv-ui` scene nodes with live theme and state reactivity.
///
/// # Arguments
///
/// - `&AiDynamicNode` - Declarative node descriptor.
/// - `AiDynamicRuntime` - Shared reactive runtime context.
/// - `AiDynamicEvalScope` - Active loop scope carrying `Repeat` bindings.
/// - `usize` - Current 1-based recursion depth.
///
/// # Returns
///
/// - `NodeId` - Mounted native scene node handle.
pub(crate) fn mount_ai_dynamic_node(
    node: &AiDynamicNode,
    runtime: AiDynamicRuntime,
    scope: AiDynamicEvalScope,
    depth: usize,
) -> NodeId {
    if depth > AI_DYNAMIC_MAX_DEPTH {
        return view! {
            column {}
        };
    }
    let base_tokens: ThemeTokens = runtime.get_tokens();
    match node {
        AiDynamicNode::Column {
            gap,
            padding,
            align,
            children,
        } => {
            let safe_gap: f32 = if gap.is_finite() && *gap >= 0.0 {
                *gap
            } else {
                AI_DYNAMIC_DEFAULT_GAP
            };
            let safe_pad: f32 = if padding.is_finite() && *padding >= 0.0 {
                *padding
            } else {
                0.0
            };
            let align_items: AlignItems = map_ai_dynamic_align(*align);
            let mut col_style: Style = style! {
                Width::Size(Length::Percent(100.0))
                Width::Min(Length::Number(0.0))
                Space::Gap(Length::Number(safe_gap))
                Space::Padding(Edges::all(safe_pad))
            };
            let _: &mut LayoutStyle = col_style.get_mut_layout().set_align_items(align_items);
            let mounted: Vec<NodeId> = children
                .iter()
                .map(|c: &AiDynamicNode| {
                    mount_ai_dynamic_node(c, runtime.clone(), scope.clone(), depth + 1)
                })
                .collect();
            view! {
                column {
                    style: col_style
                    ..mounted
                }
            }
        }
        AiDynamicNode::Row {
            gap,
            wrap,
            align,
            dir,
            children,
        } => {
            let safe_gap: f32 = if gap.is_finite() && *gap >= 0.0 {
                *gap
            } else {
                AI_DYNAMIC_DEFAULT_GAP
            };
            let align_items: AlignItems = map_ai_dynamic_align(*align);
            let wrap_mode: FlexWrap = if *wrap {
                FlexWrap::Wrap
            } else {
                FlexWrap::NoWrap
            };
            let layout_dir: LayoutDirection = parse_ai_dynamic_direction(dir);
            let mut row_style: Style = style! {
                Width::Size(Length::Percent(100.0))
                Width::Min(Length::Number(0.0))
                Space::Gap(Length::Number(safe_gap))
            };
            let _: &mut LayoutStyle = row_style
                .get_mut_layout()
                .set_flex_wrap(wrap_mode)
                .set_align_items(align_items)
                .set_direction(layout_dir);
            let mounted: Vec<NodeId> = children
                .iter()
                .map(|c: &AiDynamicNode| {
                    mount_ai_dynamic_node(c, runtime.clone(), scope.clone(), depth + 1)
                })
                .collect();
            view! {
                row {
                    style: row_style
                    ..mounted
                }
            }
        }
        AiDynamicNode::Grid {
            columns,
            template,
            gap,
            dir,
            children,
        } => {
            let ctx: Context = Context::current();
            let bp_sig: Signal<Breakpoint> = ctx.get_breakpoint();
            let target_cols: u16 = (*columns).clamp(1, AI_DYNAMIC_MAX_GRID_COLS) as u16;
            let tpl_trimmed: String = template.trim().to_string();
            let layout_dir: LayoutDirection = parse_ai_dynamic_direction(dir);
            let safe_gap: f32 = if gap.is_finite() && *gap >= 0.0 {
                *gap
            } else {
                AI_DYNAMIC_DEFAULT_GAP
            };
            let grid_style = move || -> Style {
                let tracks: GridTracks = match bp_sig.get() {
                    Breakpoint::Compact => GridTracks::Count(1),
                    Breakpoint::Medium => GridTracks::Count(target_cols.min(2)),
                    Breakpoint::Expanded => {
                        if !tpl_trimmed.is_empty() {
                            GridTracks::template(&tpl_trimmed)
                        } else {
                            GridTracks::Count(target_cols)
                        }
                    }
                };
                let mut st: Style = style! {
                    Layout::GridColumns(tracks)
                    Width::Size(Length::Percent(100.0))
                    Width::Min(Length::Number(0.0))
                    Space::Gap(Length::Number(safe_gap))
                };
                let _: &mut LayoutStyle = st.get_mut_layout().set_direction(layout_dir);
                st
            };
            let mounted: Vec<NodeId> = children
                .iter()
                .map(|c: &AiDynamicNode| {
                    mount_ai_dynamic_node(c, runtime.clone(), scope.clone(), depth + 1)
                })
                .collect();
            view! {
                grid {
                    bind_style: grid_style
                    ..mounted
                }
            }
        }
        AiDynamicNode::Card {
            title,
            subtitle,
            children,
        } => {
            let st_now: AiDynamicStateMap = runtime.get_state().get_untracked();
            let resolved_title: String = interpolate_ai_dynamic_template(title, &st_now, &scope);
            let resolved_sub: String = interpolate_ai_dynamic_template(subtitle, &st_now, &scope);
            let mounted: Vec<NodeId> = children
                .iter()
                .map(|c: &AiDynamicNode| {
                    mount_ai_dynamic_node(c, runtime.clone(), scope.clone(), depth + 1)
                })
                .collect();
            let inner_style: Style = style! {
                Width::Size(Length::Percent(100.0))
                Width::Min(Length::Number(0.0))
                Space::Gap(Length::Number(SPACE_SM))
            };
            let body: NodeId = view! {
                column {
                    style: inner_style
                    ..mounted
                }
            };
            let live_tok: ThemeTokens = live_tokens_untracked(base_tokens);
            let card: EuvCard = EuvCard::new(resolved_title, live_tok)
                .subtitle(resolved_sub)
                .child(body);
            card.mount()
        }
        AiDynamicNode::Tabs { state_key, tabs } => {
            if tabs.is_empty() {
                return view! {
                    column {}
                };
            }
            let labels: Vec<String> = tabs
                .iter()
                .map(|t: &AiDynamicTabPane| t.get_label().clone())
                .collect();
            let init_idx: usize = if !state_key.is_empty() {
                let st_now: AiDynamicStateMap = runtime.get_state().get_untracked();
                st_now
                    .get(state_key)
                    .map(|v: &Value| (value_to_f64(v).max(0.0) as usize).min(tabs.len() - 1))
                    .unwrap_or(0)
            } else {
                0
            };
            let active_sig: Signal<usize> = Signal::new(init_idx);
            if !state_key.is_empty() {
                let key_owned: String = state_key.clone();
                let st_sig: Signal<AiDynamicStateMap> = runtime.get_state();
                let max_idx: usize = tabs.len() - 1;
                let (sync_scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
                    Effect::new(move || {
                        let idx: usize = active_sig.get().min(max_idx);
                        let mut cur_map: AiDynamicStateMap = st_sig.get_untracked();
                        let cur_val: usize = cur_map
                            .get(&key_owned)
                            .map(|v: &Value| value_to_f64(v).max(0.0) as usize)
                            .unwrap_or(usize::MAX);
                        if cur_val != idx {
                            let _: Option<Value> =
                                cur_map.insert(key_owned.clone(), Value::from(idx as u64));
                            let _: bool = st_sig.set(cur_map);
                        }
                    })
                });
                let _keep: Scope = sync_scope;
                let key_ext: String = state_key.clone();
                let (ext_scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
                    Effect::new(move || {
                        let map: AiDynamicStateMap = st_sig.get();
                        if let Some(val) = map.get(&key_ext) {
                            let ext_idx: usize = (value_to_f64(val).max(0.0) as usize).min(max_idx);
                            let _: bool = active_sig.set_if_changed(ext_idx);
                        }
                    })
                });
                let ctx: Context = Context::current();
                let tabs_owned: Vec<AiDynamicTabPane> = tabs.clone();
                let rt_pane: AiDynamicRuntime = runtime.clone();
                let scope_pane: AiDynamicEvalScope = scope.clone();
                let pane_children = move || -> Vec<NodeId> {
                    let active_i: usize = active_sig.get().min(tabs_owned.len().saturating_sub(1));
                    let Some(pane) = tabs_owned.get(active_i) else {
                        return Vec::new();
                    };
                    pane.get_children()
                        .iter()
                        .map(|c: &AiDynamicNode| {
                            mount_ai_dynamic_node(c, rt_pane.clone(), scope_pane.clone(), depth + 1)
                        })
                        .collect()
                };
                let wrap_style: Style = style! {
                    Width::Size(Length::Percent(100.0))
                    Width::Min(Length::Number(0.0))
                    Space::Gap(Length::Number(SPACE_SM))
                };
                let pane_style: Style = style! {
                    Width::Size(Length::Percent(100.0))
                    Width::Min(Length::Number(0.0))
                    Space::Gap(Length::Number(SPACE_SM))
                };
                let root: NodeId = view! {
                    column {
                        style: wrap_style
                        EuvTabs {
                            labels: labels
                            active: active_sig
                            tokens: base_tokens
                        }
                        column {
                            style: pane_style
                            bind_children: pane_children
                        }
                    }
                };
                ctx.get_scene().mutate(move |tree: &mut SceneTree| {
                    tree.attach_scope(root, _keep);
                    tree.attach_scope(root, ext_scope);
                });
                return root;
            }
            let tabs_owned: Vec<AiDynamicTabPane> = tabs.clone();
            let rt_pane: AiDynamicRuntime = runtime.clone();
            let scope_pane: AiDynamicEvalScope = scope.clone();
            let pane_children = move || -> Vec<NodeId> {
                let active_i: usize = active_sig.get().min(tabs_owned.len().saturating_sub(1));
                let Some(pane) = tabs_owned.get(active_i) else {
                    return Vec::new();
                };
                pane.get_children()
                    .iter()
                    .map(|c: &AiDynamicNode| {
                        mount_ai_dynamic_node(c, rt_pane.clone(), scope_pane.clone(), depth + 1)
                    })
                    .collect()
            };
            let wrap_style: Style = style! {
                Width::Size(Length::Percent(100.0))
                Width::Min(Length::Number(0.0))
                Space::Gap(Length::Number(SPACE_SM))
            };
            let pane_style: Style = style! {
                Width::Size(Length::Percent(100.0))
                Width::Min(Length::Number(0.0))
                Space::Gap(Length::Number(SPACE_SM))
            };
            view! {
                column {
                    style: wrap_style
                    EuvTabs {
                        labels: labels
                        active: active_sig
                        tokens: base_tokens
                    }
                    column {
                        style: pane_style
                        bind_children: pane_children
                    }
                }
            }
        }
        AiDynamicNode::Collapsible {
            title,
            default_open,
            state_key,
            children,
        } => {
            let st_now: AiDynamicStateMap = runtime.get_state().get_untracked();
            let init_open: bool = if !state_key.is_empty() {
                st_now
                    .get(state_key)
                    .map(value_to_bool)
                    .unwrap_or(*default_open)
            } else {
                *default_open
            };
            let open_sig: Signal<bool> = Signal::new(init_open);
            let resolved_title: String = interpolate_ai_dynamic_template(title, &st_now, &scope);
            let children_owned: Vec<AiDynamicNode> = children.clone();
            let rt_col: AiDynamicRuntime = runtime.clone();
            let scope_col: AiDynamicEvalScope = scope.clone();
            let body_children = move || -> Vec<NodeId> {
                if !open_sig.get() {
                    return Vec::new();
                }
                children_owned
                    .iter()
                    .map(|c: &AiDynamicNode| {
                        mount_ai_dynamic_node(c, rt_col.clone(), scope_col.clone(), depth + 1)
                    })
                    .collect()
            };
            let inner_style: Style = style! {
                Width::Size(Length::Percent(100.0))
                Width::Min(Length::Number(0.0))
                Space::Gap(Length::Number(SPACE_SM))
            };
            let body: NodeId = view! {
                column {
                    style: inner_style
                    bind_children: body_children
                }
            };
            let root: NodeId = view! {
                EuvCollapsible {
                    open: open_sig
                    title: resolved_title
                    content: body
                    tokens: base_tokens
                }
            };
            if !state_key.is_empty() {
                let key_owned: String = state_key.clone();
                let st_sig: Signal<AiDynamicStateMap> = runtime.get_state();
                let (sync_scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
                    Effect::new(move || {
                        let is_open: bool = open_sig.get();
                        let mut cur_map: AiDynamicStateMap = st_sig.get_untracked();
                        let cur_b: bool = cur_map
                            .get(&key_owned)
                            .map(value_to_bool)
                            .unwrap_or(!is_open);
                        if cur_b != is_open {
                            let _: Option<Value> =
                                cur_map.insert(key_owned.clone(), Value::Bool(is_open));
                            let _: bool = st_sig.set(cur_map);
                        }
                    })
                });
                let ctx: Context = Context::current();
                ctx.get_scene().mutate(move |tree: &mut SceneTree| {
                    tree.attach_scope(root, sync_scope);
                });
            }
            root
        }
        AiDynamicNode::Scroll {
            max_height,
            children,
        } => {
            let safe_h: f32 = if max_height.is_finite() && *max_height > 40.0 {
                *max_height
            } else {
                AI_DYNAMIC_DEFAULT_SCROLL_MAX_H
            };
            let scroll_style: Style = style! {
                Width::Size(Length::Percent(100.0))
                Width::Min(Length::Number(0.0))
                Height::Max(Length::Number(safe_h))
                Space::Gap(Length::Number(SPACE_SM))
                Layout::Overflow(Overflow::Scroll)
            };
            let mounted: Vec<NodeId> = children
                .iter()
                .map(|c: &AiDynamicNode| {
                    mount_ai_dynamic_node(c, runtime.clone(), scope.clone(), depth + 1)
                })
                .collect();
            view! {
                column {
                    style: scroll_style
                    ..mounted
                }
            }
        }
        AiDynamicNode::Divider { vertical } => {
            let div: EuvDivider = EuvDivider::new(*vertical, base_tokens);
            div.mount()
        }
        AiDynamicNode::Spacer { size } => {
            let safe_sz: f32 = if size.is_finite() && *size >= 0.0 {
                *size
            } else {
                AI_DYNAMIC_DEFAULT_SPACER_PX
            };
            let sp_style: Style = style! {
                Width::Size(Length::Number(safe_sz))
                Height::Size(Length::Number(safe_sz))
                Flex::Shrink(FlexFactor::None)
            };
            view! {
                view {
                    style: sp_style
                }
            }
        }
        AiDynamicNode::Heading { level, text } => {
            let clamped: u8 = (*level).clamp(1, 4);
            let font_px: f32 = match clamped {
                1 => 22.0,
                2 => 18.0,
                3 => 15.5,
                _ => 14.0,
            };
            let tpl: String = text.clone();
            let rt_h: AiDynamicRuntime = runtime.clone();
            let sc_h: AiDynamicEvalScope = scope.clone();
            let heading_text = move || -> String {
                let st: AiDynamicStateMap = rt_h.get_state().get();
                interpolate_ai_dynamic_template(&tpl, &st, &sc_h)
            };
            let heading_style = move || -> Style {
                let live_pal: ThemePalette = use_live_tokens(base_tokens).get_palette();
                style! {
                    Width::Size(Length::Percent(100.0))
                    Text::Size(Length::Number(font_px))
                    Text::Weight(FontWeight::SemiBold)
                    Text::Color(live_pal.get_foreground())
                }
            };
            view! {
                text {
                    bind_style: heading_style
                    { heading_text }
                }
            }
        }
        AiDynamicNode::Text {
            text,
            style: text_variant,
            tone,
        } => {
            let tpl: String = text.clone();
            let rt_t: AiDynamicRuntime = runtime.clone();
            let sc_t: AiDynamicEvalScope = scope.clone();
            let variant_copy: AiDynamicTextStyle = *text_variant;
            let tone_copy: AiDynamicTone = *tone;
            let resolved_text = move || -> String {
                let st: AiDynamicStateMap = rt_t.get_state().get();
                interpolate_ai_dynamic_template(&tpl, &st, &sc_t)
            };
            let text_style = move || -> Style {
                let live: ThemeTokens = use_live_tokens(base_tokens);
                let pal: ThemePalette = live.get_palette();
                let geom: ThemeGeometry = live.get_geometry();
                let color: Color = match tone_copy {
                    AiDynamicTone::Neutral => match variant_copy {
                        AiDynamicTextStyle::Muted => pal.get_muted_foreground(),
                        _ => pal.get_foreground(),
                    },
                    other => pal.surface(map_ai_dynamic_surface_role(other)).get_bg(),
                };
                match variant_copy {
                    AiDynamicTextStyle::Body => style! {
                        Text::Size(Length::Number(13.5))
                        Text::Color(color)
                    },
                    AiDynamicTextStyle::Muted => style! {
                        Text::Size(Length::Number(12.5))
                        Text::Color(color)
                    },
                    AiDynamicTextStyle::Bold => style! {
                        Text::Size(Length::Number(13.5))
                        Text::Weight(FontWeight::SemiBold)
                        Text::Color(color)
                    },
                    AiDynamicTextStyle::Mono => style! {
                        Text::Size(Length::Number(12.5))
                        Text::Family(FontFamily::Monospace)
                        Text::Color(color)
                    },
                    AiDynamicTextStyle::Code => style! {
                        Text::Size(Length::Number(12.0))
                        Text::Family(FontFamily::Monospace)
                        Space::Padding(Edges::symmetric(2.0, 6.0))
                        Paint::Background(pal.get_muted())
                        Paint::Radius(Length::Number(geom.get_radius_sm()))
                        Text::Color(pal.get_foreground())
                    },
                    AiDynamicTextStyle::Custom {
                        size_px,
                        bold,
                        mono,
                    } => style! {
                        Text::Size(Length::Number((size_px.max(8)) as f32))
                        Text::Weight(if bold { FontWeight::SemiBold } else { FontWeight::Normal })
                        Text::Family(if mono { FontFamily::Monospace } else { FontFamily::default() })
                        Text::Color(color)
                    },
                }
            };
            view! {
                text {
                    bind_style: text_style
                    { resolved_text }
                }
            }
        }
        AiDynamicNode::Badge { label, tone } => {
            let tpl: String = label.clone();
            let tone_copy: AiDynamicTone = *tone;
            let rt_b: AiDynamicRuntime = runtime.clone();
            let sc_b: AiDynamicEvalScope = scope.clone();
            let build_badge = move || -> Vec<NodeId> {
                let live: ThemeTokens = use_live_tokens(base_tokens);
                let st: AiDynamicStateMap = rt_b.get_state().get();
                let resolved: String = interpolate_ai_dynamic_template(&tpl, &st, &sc_b);
                vec![view! {
                    EuvBadge {
                        label: resolved
                        tone: map_ai_dynamic_tone(tone_copy)
                        tokens: live
                    }
                }]
            };
            let host_style: Style = style! {
                Width::Size(Length::FitContent)
                Flex::AlignItems(AlignItems::Center)
            };
            view! {
                row {
                    style: host_style
                    bind_children: build_badge
                }
            }
        }
        AiDynamicNode::Alert {
            title,
            description,
            tone,
        } => {
            let title_tpl: String = title.clone();
            let desc_tpl: String = description.clone();
            let tone_copy: AiDynamicTone = *tone;
            let rt_a: AiDynamicRuntime = runtime.clone();
            let sc_a: AiDynamicEvalScope = scope.clone();
            let build_alert = move || -> Vec<NodeId> {
                let live: ThemeTokens = use_live_tokens(base_tokens);
                let st: AiDynamicStateMap = rt_a.get_state().get();
                let t_str: String = interpolate_ai_dynamic_template(&title_tpl, &st, &sc_a);
                let d_str: String = interpolate_ai_dynamic_template(&desc_tpl, &st, &sc_a);
                vec![view! {
                    EuvAlert {
                        title: t_str
                        description: d_str
                        tone: map_ai_dynamic_tone(tone_copy)
                        tokens: live
                    }
                }]
            };
            let host_style: Style = style! {
                Width::Size(Length::Percent(100.0))
            };
            view! {
                column {
                    style: host_style
                    bind_children: build_alert
                }
            }
        }
        AiDynamicNode::Stat {
            label,
            value,
            delta,
            tone,
        } => {
            let label_tpl: String = label.clone();
            let value_tpl: String = value.clone();
            let delta_tpl: String = delta.clone();
            let tone_copy: AiDynamicTone = *tone;
            let rt_lbl: AiDynamicRuntime = runtime.clone();
            let sc_lbl: AiDynamicEvalScope = scope.clone();
            let rt_val: AiDynamicRuntime = runtime.clone();
            let sc_val: AiDynamicEvalScope = scope.clone();
            let rt_del: AiDynamicRuntime = runtime.clone();
            let sc_del: AiDynamicEvalScope = scope.clone();
            let label_fn = move || -> String {
                let st: AiDynamicStateMap = rt_lbl.get_state().get();
                interpolate_ai_dynamic_template(&label_tpl, &st, &sc_lbl)
            };
            let val_fn = move || -> String {
                let st: AiDynamicStateMap = rt_val.get_state().get();
                interpolate_ai_dynamic_template(&value_tpl, &st, &sc_val)
            };
            let delta_fn = move || -> String {
                let st: AiDynamicStateMap = rt_del.get_state().get();
                interpolate_ai_dynamic_template(&delta_tpl, &st, &sc_del)
            };
            let card_style = move || -> Style {
                let live: ThemeTokens = use_live_tokens(base_tokens);
                let pal: ThemePalette = live.get_palette();
                let geom: ThemeGeometry = live.get_geometry();
                style! {
                    Width::Size(Length::Percent(100.0))
                    Width::Min(Length::Number(0.0))
                    Space::Padding(Edges::all(SPACE_MD))
                    Space::Gap(Length::Number(SPACE_XS))
                    Paint::Background(pal.get_card())
                    Paint::Border(Border::new(geom.get_border_width(), pal.get_border()))
                    Paint::Radius(Length::Number(geom.get_radius_md()))
                    Layout::Overflow(Overflow::Hidden)
                }
            };
            let lbl_style = move || -> Style {
                let pal: ThemePalette = use_live_tokens(base_tokens).get_palette();
                style! {
                    Width::Size(Length::Percent(100.0))
                    Text::Size(Length::Number(12.0))
                    Text::Weight(FontWeight::Medium)
                    Text::Color(pal.get_muted_foreground())
                }
            };
            let val_style = move || -> Style {
                let pal: ThemePalette = use_live_tokens(base_tokens).get_palette();
                style! {
                    Width::Size(Length::Percent(100.0))
                    Text::Size(Length::Number(22.0))
                    Text::Weight(FontWeight::Bold)
                    Text::Color(pal.get_foreground())
                }
            };
            let del_style = move || -> Style {
                let pal: ThemePalette = use_live_tokens(base_tokens).get_palette();
                let fg: Color = match tone_copy {
                    AiDynamicTone::Neutral => pal.get_muted_foreground(),
                    other => pal.surface(map_ai_dynamic_surface_role(other)).get_bg(),
                };
                style! {
                    Width::Size(Length::Percent(100.0))
                    Text::Size(Length::Number(12.0))
                    Text::Weight(FontWeight::Medium)
                    Text::Color(fg)
                }
            };
            let mut items: Vec<NodeId> = vec![
                view! {
                    text {
                        bind_style: lbl_style
                        { label_fn }
                    }
                },
                view! {
                    text {
                        bind_style: val_style
                        { val_fn }
                    }
                },
            ];
            if !delta.is_empty() {
                items.push(view! {
                    text {
                        bind_style: del_style
                        { delta_fn }
                    }
                });
            }
            view! {
                column {
                    bind_style: card_style
                    ..items
                }
            }
        }
        AiDynamicNode::Progress {
            label,
            value_expr,
            show_percent,
        } => {
            let lbl_tpl: String = label.clone();
            let expr_owned: String = value_expr.clone();
            let show_pct: bool = *show_percent;
            let rt_p: AiDynamicRuntime = runtime.clone();
            let sc_p: AiDynamicEvalScope = scope.clone();
            let build_progress = move || -> Vec<NodeId> {
                let live: ThemeTokens = use_live_tokens(base_tokens);
                let pal: ThemePalette = live.get_palette();
                let st: AiDynamicStateMap = rt_p.get_state().get();
                let raw: f64 = value_to_f64(&eval_ai_dynamic_expr(&expr_owned, &st, &sc_p));
                let frac: f32 = (raw as f32).clamp(0.0, 1.0);
                let pct: u32 = (frac * 100.0).round() as u32;
                let mut rows: Vec<NodeId> = Vec::new();
                if !lbl_tpl.is_empty() || show_pct {
                    let resolved_lbl: String =
                        interpolate_ai_dynamic_template(&lbl_tpl, &st, &sc_p);
                    let pct_str: String = format!("{pct}%");
                    let head_st: Style = style! {
                        Width::Size(Length::Percent(100.0))
                        Flex::JustifyContent(JustifyContent::SpaceBetween)
                        Flex::AlignItems(AlignItems::Center)
                        Space::Gap(Length::Number(SPACE_SM))
                    };
                    let lbl_st: Style = style! {
                        Text::Size(Length::Number(12.5))
                        Text::Weight(FontWeight::Medium)
                        Text::Color(pal.get_foreground())
                    };
                    let pct_st: Style = style! {
                        Text::Size(Length::Number(12.0))
                        Text::Family(FontFamily::Monospace)
                        Text::Color(pal.get_muted_foreground())
                    };
                    let mut h_items: Vec<NodeId> = Vec::new();
                    if !resolved_lbl.is_empty() {
                        h_items.push(view! {
                            text {
                                style: lbl_st
                                { resolved_lbl }
                            }
                        });
                    }
                    if show_pct {
                        h_items.push(view! {
                            text {
                                style: pct_st
                                { pct_str }
                            }
                        });
                    }
                    rows.push(view! {
                        row {
                            style: head_st
                            ..h_items
                        }
                    });
                }
                rows.push(view! {
                    EuvProgress {
                        value: frac
                        tokens: live
                    }
                });
                rows
            };
            let wrap_st: Style = style! {
                Width::Size(Length::Percent(100.0))
                Space::Gap(Length::Number(SPACE_XS))
            };
            view! {
                column {
                    style: wrap_st
                    bind_children: build_progress
                }
            }
        }
        AiDynamicNode::KeyValue { items } => {
            let items_owned: Vec<AiDynamicKeyValue> = items.clone();
            let rt_kv: AiDynamicRuntime = runtime.clone();
            let sc_kv: AiDynamicEvalScope = scope.clone();
            let build_kv = move || -> Vec<NodeId> {
                let live: ThemeTokens = use_live_tokens(base_tokens);
                let pal: ThemePalette = live.get_palette();
                let geom: ThemeGeometry = live.get_geometry();
                let st: AiDynamicStateMap = rt_kv.get_state().get();
                items_owned
                    .iter()
                    .map(|kv: &AiDynamicKeyValue| {
                        let k_str: String =
                            interpolate_ai_dynamic_template(kv.get_key(), &st, &sc_kv);
                        let v_str: String =
                            interpolate_ai_dynamic_template(kv.get_value(), &st, &sc_kv);
                        let row_st: Style = style! {
                            Width::Size(Length::Percent(100.0))
                            Flex::Wrap(FlexWrap::Wrap)
                            Flex::JustifyContent(JustifyContent::SpaceBetween)
                            Flex::AlignItems(AlignItems::Center)
                            Space::Gap(Length::Number(SPACE_SM))
                            Space::Padding(Edges::symmetric(SPACE_XS, SPACE_SM))
                            Paint::Background(pal.get_muted())
                            Paint::Radius(Length::Number(geom.get_radius_sm()))
                        };
                        let k_st: Style = style! {
                            Text::Size(Length::Number(12.0))
                            Text::Weight(FontWeight::Medium)
                            Text::Color(pal.get_muted_foreground())
                        };
                        let v_st: Style = style! {
                            Text::Size(Length::Number(12.5))
                            Text::Weight(FontWeight::SemiBold)
                            Text::Color(pal.get_foreground())
                        };
                        view! {
                            row {
                                style: row_st
                                text {
                                    style: k_st
                                    { k_str }
                                }
                                text {
                                    style: v_st
                                    { v_str }
                                }
                            }
                        }
                    })
                    .collect()
            };
            let col_st: Style = style! {
                Width::Size(Length::Percent(100.0))
                Space::Gap(Length::Number(SPACE_XS))
            };
            view! {
                column {
                    style: col_st
                    bind_children: build_kv
                }
            }
        }
        AiDynamicNode::Steps {
            labels,
            active_expr,
        } => {
            let safe_labels: Vec<String> = if labels.is_empty() {
                vec![AI_DYNAMIC_STEP_FALLBACK.to_string()]
            } else {
                labels.clone()
            };
            let max_step: usize = safe_labels.len().saturating_sub(1);
            let active_sig: Signal<usize> = Signal::new(0);
            let expr_owned: String = active_expr.clone();
            let st_sig: Signal<AiDynamicStateMap> = runtime.get_state();
            let sc_step: AiDynamicEvalScope = scope.clone();
            let (sync_scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
                Effect::new(move || {
                    let st: AiDynamicStateMap = st_sig.get();
                    let raw: f64 = if expr_owned.trim().is_empty() {
                        0.0
                    } else {
                        value_to_f64(&eval_ai_dynamic_expr(&expr_owned, &st, &sc_step))
                    };
                    let idx: usize = (raw.max(0.0).round() as usize).min(max_step);
                    let _: bool = active_sig.set_if_changed(idx);
                })
            });
            let root: NodeId = view! {
                EuvSteps {
                    labels: safe_labels
                    active: active_sig
                    tokens: base_tokens
                }
            };
            let ctx: Context = Context::current();
            ctx.get_scene().mutate(move |tree: &mut SceneTree| {
                tree.attach_scope(root, sync_scope);
            });
            root
        }
        AiDynamicNode::Table {
            columns,
            rows,
            rows_key,
            page_size,
        } => {
            let cols_owned: Vec<String> = columns.clone();
            let static_rows: Vec<Vec<String>> = rows.clone();
            let rows_key_owned: String = rows_key.clone();
            let p_size: usize = (*page_size).max(1);
            let rt_tbl: AiDynamicRuntime = runtime.clone();
            let build_table = move || -> Vec<NodeId> {
                let live: ThemeTokens = use_live_tokens(base_tokens);
                let resolved_rows: Vec<Vec<String>> = if !rows_key_owned.is_empty() {
                    let st: AiDynamicStateMap = rt_tbl.get_state().get();
                    extract_dynamic_table_rows(st.get(&rows_key_owned), &cols_owned)
                } else {
                    static_rows.clone()
                };
                let grid_cols: Vec<EuvDataGridColumn> = cols_owned
                    .iter()
                    .enumerate()
                    .map(|(idx, title): (usize, &String)| {
                        EuvDataGridColumn::new(
                            format!("{AI_DYNAMIC_TABLE_COL_PREFIX}{idx}"),
                            title.clone(),
                        )
                    })
                    .collect();
                let grid: EuvDataGrid = EuvDataGrid::new(grid_cols, resolved_rows, live)
                    .page_size(p_size)
                    .selectable(false)
                    .searchable(true);
                vec![grid.mount()]
            };
            let host_st: Style = style! {
                Width::Size(Length::Percent(100.0))
                Width::Min(Length::Number(0.0))
            };
            view! {
                column {
                    style: host_st
                    bind_children: build_table
                }
            }
        }
        AiDynamicNode::Empty { title, description } => {
            let t_tpl: String = title.clone();
            let d_tpl: String = description.clone();
            let rt_e: AiDynamicRuntime = runtime.clone();
            let sc_e: AiDynamicEvalScope = scope.clone();
            let build_empty = move || -> Vec<NodeId> {
                let live: ThemeTokens = use_live_tokens(base_tokens);
                let st: AiDynamicStateMap = rt_e.get_state().get();
                let t_str: String = interpolate_ai_dynamic_template(&t_tpl, &st, &sc_e);
                let d_str: String = interpolate_ai_dynamic_template(&d_tpl, &st, &sc_e);
                vec![view! {
                    EuvEmpty {
                        title: t_str
                        description: d_str
                        tokens: live
                    }
                }]
            };
            let host_st: Style = style! {
                Width::Size(Length::Percent(100.0))
            };
            view! {
                column {
                    style: host_st
                    bind_children: build_empty
                }
            }
        }
        AiDynamicNode::Markdown { source } => {
            let src_tpl: String = source.clone();
            let rt_md: AiDynamicRuntime = runtime.clone();
            let sc_md: AiDynamicEvalScope = scope.clone();
            let build_md = move || -> Vec<NodeId> {
                let live: ThemeTokens = use_live_tokens(base_tokens);
                let st: AiDynamicStateMap = rt_md.get_state().get();
                let resolved: String = interpolate_ai_dynamic_template(&src_tpl, &st, &sc_md);
                vec![view! {
                    EuvMarkdown {
                        source: resolved
                        tokens: live
                    }
                }]
            };
            let host_st: Style = style! {
                Width::Size(Length::Percent(100.0))
                Width::Min(Length::Number(0.0))
            };
            view! {
                column {
                    style: host_st
                    bind_children: build_md
                }
            }
        }
        AiDynamicNode::CodeBlock {
            code,
            language,
            filename,
        } => {
            let code_tpl: String = code.clone();
            let lang_owned: String = language.clone();
            let file_owned: String = filename.clone();
            let rt_cb: AiDynamicRuntime = runtime.clone();
            let sc_cb: AiDynamicEvalScope = scope.clone();
            let build_code = move || -> Vec<NodeId> {
                let live: ThemeTokens = use_live_tokens(base_tokens);
                let st: AiDynamicStateMap = rt_cb.get_state().get();
                let resolved: String = interpolate_ai_dynamic_template(&code_tpl, &st, &sc_cb);
                let mut cb: EuvCodeBlock = EuvCodeBlock::new(resolved, live);
                if !lang_owned.is_empty() {
                    cb = cb.language(lang_owned.clone());
                }
                if !file_owned.is_empty() {
                    cb = cb.filename(file_owned.clone());
                }
                vec![cb.mount()]
            };
            let host_st: Style = style! {
                Width::Size(Length::Percent(100.0))
                Width::Min(Length::Number(0.0))
            };
            view! {
                column {
                    style: host_st
                    bind_children: build_code
                }
            }
        }
        AiDynamicNode::Mermaid { source } => {
            let src_tpl: String = source.clone();
            let rt_m: AiDynamicRuntime = runtime.clone();
            let sc_m: AiDynamicEvalScope = scope.clone();
            let build_mermaid = move || -> Vec<NodeId> {
                let live: ThemeTokens = use_live_tokens(base_tokens);
                let st: AiDynamicStateMap = rt_m.get_state().get();
                let resolved: String = interpolate_ai_dynamic_template(&src_tpl, &st, &sc_m);
                vec![view! {
                    EuvMermaid {
                        source: resolved
                        tokens: live
                    }
                }]
            };
            let host_st: Style = style! {
                Width::Size(Length::Percent(100.0))
                Width::Min(Length::Number(0.0))
            };
            view! {
                column {
                    style: host_st
                    bind_children: build_mermaid
                }
            }
        }
        AiDynamicNode::Chart {
            title,
            kind,
            data,
            height,
        } => {
            let safe_h: f32 = if height.is_finite() && *height >= 140.0 {
                *height
            } else {
                AI_DYNAMIC_DEFAULT_CHART_H
            };
            let init_st: AiDynamicStateMap = runtime.get_state().get_untracked();
            let init_opt: EuvChartOption =
                build_ai_dynamic_chart_option(title, *kind, data, &init_st, &scope);
            let opt_sig: Signal<EuvChartOption> = Signal::new(init_opt.clone());
            let title_owned: String = title.clone();
            let kind_copy: AiDynamicChartKind = *kind;
            let data_owned: Vec<AiDynamicChartDatum> = data.clone();
            let st_sig: Signal<AiDynamicStateMap> = runtime.get_state();
            let sc_chart: AiDynamicEvalScope = scope.clone();
            let (sync_scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
                Effect::new(move || {
                    let st: AiDynamicStateMap = st_sig.get();
                    let next_opt: EuvChartOption = build_ai_dynamic_chart_option(
                        &title_owned,
                        kind_copy,
                        &data_owned,
                        &st,
                        &sc_chart,
                    );
                    let _: bool = opt_sig.set(next_opt);
                })
            });
            let chart_style: Style = style! {
                Width::Size(Length::Percent(100.0))
                Height::Size(Length::Number(safe_h))
            };
            let chart: EuvEChart = EuvEChart::new(init_opt, base_tokens)
                .option_signal(opt_sig)
                .style(chart_style);
            let root: NodeId = chart.mount();
            let ctx: Context = Context::current();
            ctx.get_scene().mutate(move |tree: &mut SceneTree| {
                tree.attach_scope(root, sync_scope);
            });
            root
        }
        AiDynamicNode::FileExplorer {
            title,
            nodes,
            height,
            state_key,
            on_select,
        } => {
            let safe_h: f32 = if height.is_finite() && *height >= 120.0 {
                *height
            } else {
                AI_DYNAMIC_DEFAULT_EXPLORER_H
            };
            let tree_nodes: Vec<EuvFileTreeNode> = convert_ai_dynamic_file_nodes(nodes);
            let resolved_title: String = if title.is_empty() {
                AI_DYNAMIC_EXPLORER_DEFAULT_TITLE.to_string()
            } else {
                title.clone()
            };
            let key_owned: String = state_key.clone();
            let ops_owned: Vec<AiDynamicOp> = on_select.clone();
            let rt_exp: AiDynamicRuntime = runtime.clone();
            let sc_exp: AiDynamicEvalScope = scope.clone();
            let explorer: EuvFileExplorer = EuvFileExplorer::new(tree_nodes, base_tokens)
                .title(resolved_title)
                .max_height(safe_h)
                .on_select(move |clicked_path: &str| {
                    if !key_owned.is_empty() {
                        let st_sig: Signal<AiDynamicStateMap> = rt_exp.get_state();
                        let mut map: AiDynamicStateMap = st_sig.get_untracked();
                        let _: Option<Value> =
                            map.insert(key_owned.clone(), Value::String(clicked_path.to_string()));
                        let _: bool = st_sig.set(map);
                    }
                    if !ops_owned.is_empty() {
                        let select_scope: AiDynamicEvalScope = AiDynamicEvalScope::with_item(
                            AI_DYNAMIC_DEFAULT_ITEM_VAR.to_string(),
                            Value::String(clicked_path.to_string()),
                            sc_exp.get_index_var().clone(),
                            sc_exp.get_index_val().unwrap_or(0),
                        );
                        rt_exp.execute_ops(&ops_owned, &select_scope);
                    }
                });
            explorer.mount()
        }
        AiDynamicNode::WebView {
            title,
            url,
            description,
        } => {
            let title_tpl: String = if title.is_empty() {
                AI_DYNAMIC_WEBVIEW_DEFAULT_TITLE.to_string()
            } else {
                title.clone()
            };
            let url_tpl: String = url.clone();
            let desc_tpl: String = description.clone();
            let rt_wv: AiDynamicRuntime = runtime.clone();
            let sc_wv: AiDynamicEvalScope = scope.clone();
            let build_wv = move || -> Vec<NodeId> {
                let live: ThemeTokens = use_live_tokens(base_tokens);
                let pal: ThemePalette = live.get_palette();
                let geom: ThemeGeometry = live.get_geometry();
                let st: AiDynamicStateMap = rt_wv.get_state().get();
                let resolved_title: String =
                    interpolate_ai_dynamic_template(&title_tpl, &st, &sc_wv);
                let resolved_url: String = interpolate_ai_dynamic_template(&url_tpl, &st, &sc_wv);
                let resolved_desc: String = interpolate_ai_dynamic_template(&desc_tpl, &st, &sc_wv);
                let open_url: String = resolved_url.clone();
                let open_title: String = resolved_title.clone();
                let rt_click: AiDynamicRuntime = rt_wv.clone();
                let sc_click: AiDynamicEvalScope = sc_wv.clone();
                let on_open = move |_: &Event| {
                    rt_click.execute_ops(
                        &[AiDynamicOp::OpenWebView {
                            url_expr: open_url.clone(),
                            title_expr: open_title.clone(),
                        }],
                        &sc_click,
                    );
                };
                let box_st: Style = style! {
                    Width::Size(Length::Percent(100.0))
                    Space::Padding(Edges::all(SPACE_MD))
                    Space::Gap(Length::Number(SPACE_SM))
                    Paint::Background(pal.get_card())
                    Paint::Border(Border::new(geom.get_border_width(), pal.get_border()))
                    Paint::Radius(Length::Number(geom.get_radius_md()))
                    Layout::Overflow(Overflow::Hidden)
                };
                let top_row_st: Style = style! {
                    Width::Size(Length::Percent(100.0))
                    Flex::Wrap(FlexWrap::Wrap)
                    Flex::JustifyContent(JustifyContent::SpaceBetween)
                    Flex::AlignItems(AlignItems::Center)
                    Space::Gap(Length::Number(SPACE_SM))
                };
                let text_col_st: Style = style! {
                    Flex::Grow(FlexFactor::One)
                    Width::Min(Length::Number(0.0))
                    Space::Gap(Length::Number(2.0))
                };
                let title_st: Style = style! {
                    Width::Size(Length::Percent(100.0))
                    Text::Size(Length::Number(14.0))
                    Text::Weight(FontWeight::SemiBold)
                    Text::Color(pal.get_foreground())
                };
                let url_st: Style = style! {
                    Width::Size(Length::Percent(100.0))
                    Text::Size(Length::Number(12.0))
                    Text::Family(FontFamily::Monospace)
                    Text::Color(pal.get_muted_foreground())
                };
                let desc_st: Style = style! {
                    Width::Size(Length::Percent(100.0))
                    Text::Size(Length::Number(12.5))
                    Text::Color(pal.get_muted_foreground())
                };
                let mut rows: Vec<NodeId> = vec![view! {
                    row {
                        style: top_row_st
                        column {
                            style: text_col_st
                            text {
                                style: title_st
                                { resolved_title }
                            }
                            text {
                                style: url_st
                                { resolved_url }
                            }
                        }
                        EuvButton {
                            label: AI_DYNAMIC_WEBVIEW_OPEN_BTN.to_string()
                            tokens: live
                            small()
                            on_click: on_open
                        }
                    }
                }];
                if !resolved_desc.is_empty() {
                    rows.push(view! {
                        text {
                            style: desc_st
                            { resolved_desc }
                        }
                    });
                }
                vec![view! {
                    column {
                        style: box_st
                        ..rows
                    }
                }]
            };
            let host_st: Style = style! {
                Width::Size(Length::Percent(100.0))
            };
            view! {
                column {
                    style: host_st
                    bind_children: build_wv
                }
            }
        }
        AiDynamicNode::Button {
            label,
            variant,
            full_width,
            disabled_expr,
            on_click,
        } => {
            let lbl_tpl: String = label.clone();
            let variant_copy: AiDynamicButtonVariant = *variant;
            let fill_w: bool = *full_width;
            let dis_expr: String = disabled_expr.clone();
            let ops_owned: Vec<AiDynamicOp> = on_click.clone();
            let rt_btn: AiDynamicRuntime = runtime.clone();
            let sc_btn: AiDynamicEvalScope = scope.clone();
            let build_btn = move || -> Vec<NodeId> {
                let live: ThemeTokens = use_live_tokens(base_tokens);
                let st: AiDynamicStateMap = rt_btn.get_state().get();
                let resolved_lbl: String = interpolate_ai_dynamic_template(&lbl_tpl, &st, &sc_btn);
                let is_disabled: bool = !dis_expr.trim().is_empty()
                    && AiDynamicSpec::eval_bool(&dis_expr, &st, &sc_btn);
                let ops_click: Vec<AiDynamicOp> = ops_owned.clone();
                let rt_click: AiDynamicRuntime = rt_btn.clone();
                let sc_click: AiDynamicEvalScope = sc_btn.clone();
                let mut btn: EuvButton = EuvButton::new(resolved_lbl, live)
                    .variant(map_ai_dynamic_button_variant(variant_copy))
                    .disabled(is_disabled)
                    .on_click(move |_: &Event| {
                        rt_click.execute_ops(&ops_click, &sc_click);
                    });
                if fill_w {
                    btn = btn.fill(true);
                }
                vec![btn.mount()]
            };
            let host_st: Style = if fill_w {
                style! {
                    Width::Size(Length::Percent(100.0))
                    Width::Min(Length::Number(0.0))
                }
            } else {
                style! {
                    Width::Size(Length::FitContent)
                }
            };
            view! {
                row {
                    style: host_st
                    bind_children: build_btn
                }
            }
        }
        AiDynamicNode::Input {
            state_key,
            placeholder,
            password,
            on_change,
            on_submit,
        } => {
            let st_now: AiDynamicStateMap = runtime.get_state().get_untracked();
            let init_val: String = st_now
                .get(state_key)
                .map(value_to_display_string)
                .unwrap_or_default();
            let local_sig: Signal<String> = Signal::new(init_val);
            let key_w: String = state_key.clone();
            let st_sig_w: Signal<AiDynamicStateMap> = runtime.get_state();
            let rt_chg: AiDynamicRuntime = runtime.clone();
            let sc_chg: AiDynamicEvalScope = scope.clone();
            let chg_ops: Vec<AiDynamicOp> = on_change.clone();
            let mounted_flag: Rc<Cell<bool>> = Rc::new(Cell::new(false));
            let mounted_w: Rc<Cell<bool>> = Rc::clone(&mounted_flag);
            let (write_scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
                Effect::new(move || {
                    let typed: String = local_sig.get();
                    if !mounted_w.get() {
                        mounted_w.set(true);
                        return;
                    }
                    let mut map: AiDynamicStateMap = st_sig_w.get_untracked();
                    let prev: String = map
                        .get(&key_w)
                        .map(value_to_display_string)
                        .unwrap_or_default();
                    if prev != typed {
                        let _: Option<Value> = map.insert(key_w.clone(), Value::String(typed));
                        let _: bool = st_sig_w.set(map);
                        if !chg_ops.is_empty() {
                            rt_chg.execute_ops(&chg_ops, &sc_chg);
                        }
                    }
                })
            });
            let key_r: String = state_key.clone();
            let st_sig_r: Signal<AiDynamicStateMap> = runtime.get_state();
            let (read_scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
                Effect::new(move || {
                    let map: AiDynamicStateMap = st_sig_r.get();
                    let ext: String = map
                        .get(&key_r)
                        .map(value_to_display_string)
                        .unwrap_or_default();
                    let _: bool = local_sig.set_if_changed(ext);
                })
            });
            let inp: EuvInput =
                EuvInput::new(local_sig, placeholder.clone(), base_tokens).password(*password);
            let inp_node: NodeId = inp.mount();
            let root: NodeId = if !on_submit.is_empty() {
                let sub_ops: Vec<AiDynamicOp> = on_submit.clone();
                let rt_sub: AiDynamicRuntime = runtime.clone();
                let sc_sub: AiDynamicEvalScope = scope.clone();
                let on_key = move |ev: &Event| {
                    if let EventKind::KeyDown(KeyCode::Enter, _) = ev.get_kind() {
                        rt_sub.execute_ops(&sub_ops, &sc_sub);
                    }
                };
                let wrap_st: Style = style! {
                    Flex::Grow(FlexFactor::One)
                    Flex::Shrink(FlexFactor::One)
                    Width::Min(Length::Number(0.0))
                    Width::Max(Length::Percent(100.0))
                };
                view! {
                    column {
                        style: wrap_st
                        on_key: on_key
                        { inp_node }
                    }
                }
            } else {
                let wrap_st: Style = style! {
                    Flex::Grow(FlexFactor::One)
                    Flex::Shrink(FlexFactor::One)
                    Width::Min(Length::Number(0.0))
                    Width::Max(Length::Percent(100.0))
                };
                view! {
                    column {
                        style: wrap_st
                        { inp_node }
                    }
                }
            };
            let ctx: Context = Context::current();
            ctx.get_scene().mutate(move |tree: &mut SceneTree| {
                tree.attach_scope(root, write_scope);
                tree.attach_scope(root, read_scope);
            });
            root
        }
        AiDynamicNode::Switch {
            state_key,
            label,
            on_change,
        } => {
            let st_now: AiDynamicStateMap = runtime.get_state().get_untracked();
            let init_val: bool = st_now.get(state_key).map(value_to_bool).unwrap_or(false);
            let local_sig: Signal<bool> = Signal::new(init_val);
            let resolved_lbl: String = interpolate_ai_dynamic_template(label, &st_now, &scope);
            let key_w: String = state_key.clone();
            let st_sig_w: Signal<AiDynamicStateMap> = runtime.get_state();
            let rt_chg: AiDynamicRuntime = runtime.clone();
            let sc_chg: AiDynamicEvalScope = scope.clone();
            let chg_ops: Vec<AiDynamicOp> = on_change.clone();
            let mounted_w: Rc<Cell<bool>> = Rc::new(Cell::new(false));
            let (write_scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
                Effect::new(move || {
                    let val: bool = local_sig.get();
                    if !mounted_w.get() {
                        mounted_w.set(true);
                        return;
                    }
                    let mut map: AiDynamicStateMap = st_sig_w.get_untracked();
                    let prev: bool = map.get(&key_w).map(value_to_bool).unwrap_or(false);
                    if prev != val {
                        let _: Option<Value> = map.insert(key_w.clone(), Value::Bool(val));
                        let _: bool = st_sig_w.set(map);
                        if !chg_ops.is_empty() {
                            rt_chg.execute_ops(&chg_ops, &sc_chg);
                        }
                    }
                })
            });
            let key_r: String = state_key.clone();
            let st_sig_r: Signal<AiDynamicStateMap> = runtime.get_state();
            let (read_scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
                Effect::new(move || {
                    let map: AiDynamicStateMap = st_sig_r.get();
                    let ext: bool = map.get(&key_r).map(value_to_bool).unwrap_or(false);
                    let _: bool = local_sig.set_if_changed(ext);
                })
            });
            let root: NodeId = view! {
                EuvSwitch {
                    checked: local_sig
                    label: resolved_lbl
                    tokens: base_tokens
                }
            };
            let ctx: Context = Context::current();
            ctx.get_scene().mutate(move |tree: &mut SceneTree| {
                tree.attach_scope(root, write_scope);
                tree.attach_scope(root, read_scope);
            });
            root
        }
        AiDynamicNode::Checkbox {
            state_key,
            checked_expr,
            label,
            on_change,
        } => {
            let st_now: AiDynamicStateMap = runtime.get_state().get_untracked();
            let init_val: bool = if !checked_expr.trim().is_empty() {
                AiDynamicSpec::eval_bool(checked_expr, &st_now, &scope)
            } else if !state_key.is_empty() {
                st_now.get(state_key).map(value_to_bool).unwrap_or(false)
            } else {
                false
            };
            let local_sig: Signal<bool> = Signal::new(init_val);
            let resolved_lbl: String = interpolate_ai_dynamic_template(label, &st_now, &scope);
            let key_w: String = state_key.clone();
            let st_sig_w: Signal<AiDynamicStateMap> = runtime.get_state();
            let rt_chg: AiDynamicRuntime = runtime.clone();
            let sc_chg: AiDynamicEvalScope = scope.clone();
            let chg_ops: Vec<AiDynamicOp> = on_change.clone();
            let mounted_w: Rc<Cell<bool>> = Rc::new(Cell::new(false));
            let last_seen: Rc<Cell<bool>> = Rc::new(Cell::new(init_val));
            let last_seen_w: Rc<Cell<bool>> = Rc::clone(&last_seen);
            let (write_scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
                Effect::new(move || {
                    let val: bool = local_sig.get();
                    if !mounted_w.get() {
                        mounted_w.set(true);
                        return;
                    }
                    if last_seen_w.get() == val {
                        return;
                    }
                    last_seen_w.set(val);
                    if !key_w.is_empty() {
                        let mut map: AiDynamicStateMap = st_sig_w.get_untracked();
                        let _: Option<Value> = map.insert(key_w.clone(), Value::Bool(val));
                        let _: bool = st_sig_w.set(map);
                    }
                    if !chg_ops.is_empty() {
                        rt_chg.execute_ops(&chg_ops, &sc_chg);
                    }
                })
            });
            let key_r: String = state_key.clone();
            let expr_r: String = checked_expr.clone();
            let st_sig_r: Signal<AiDynamicStateMap> = runtime.get_state();
            let sc_r: AiDynamicEvalScope = scope.clone();
            let last_seen_r: Rc<Cell<bool>> = Rc::clone(&last_seen);
            let (read_scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
                Effect::new(move || {
                    let map: AiDynamicStateMap = st_sig_r.get();
                    let ext: bool = if !expr_r.trim().is_empty() {
                        AiDynamicSpec::eval_bool(&expr_r, &map, &sc_r)
                    } else if !key_r.is_empty() {
                        map.get(&key_r).map(value_to_bool).unwrap_or(false)
                    } else {
                        return;
                    };
                    last_seen_r.set(ext);
                    let _: bool = local_sig.set_if_changed(ext);
                })
            });
            let root: NodeId = view! {
                EuvCheckbox {
                    checked: local_sig
                    label: resolved_lbl
                    tokens: base_tokens
                }
            };
            let ctx: Context = Context::current();
            ctx.get_scene().mutate(move |tree: &mut SceneTree| {
                tree.attach_scope(root, write_scope);
                tree.attach_scope(root, read_scope);
            });
            root
        }
        AiDynamicNode::Slider {
            state_key,
            label,
            min,
            max,
            step,
            on_change,
        } => {
            let safe_min: f32 = if min.is_finite() { *min } else { 0.0 };
            let safe_max: f32 = if max.is_finite() && *max > safe_min {
                *max
            } else {
                safe_min + AI_DYNAMIC_DEFAULT_SLIDER_MAX
            };
            let safe_step: f32 = if step.is_finite() && *step > 0.0 {
                *step
            } else {
                AI_DYNAMIC_DEFAULT_SLIDER_STEP
            };
            let st_now: AiDynamicStateMap = runtime.get_state().get_untracked();
            let init_val: f32 = st_now
                .get(state_key)
                .map(|v: &Value| (value_to_f64(v) as f32).clamp(safe_min, safe_max))
                .unwrap_or(safe_min);
            let local_sig: Signal<f32> = Signal::new(init_val);
            let key_w: String = state_key.clone();
            let st_sig_w: Signal<AiDynamicStateMap> = runtime.get_state();
            let rt_chg: AiDynamicRuntime = runtime.clone();
            let sc_chg: AiDynamicEvalScope = scope.clone();
            let chg_ops: Vec<AiDynamicOp> = on_change.clone();
            let mounted_w: Rc<Cell<bool>> = Rc::new(Cell::new(false));
            let (write_scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
                Effect::new(move || {
                    let raw: f32 = local_sig.get();
                    if !mounted_w.get() {
                        mounted_w.set(true);
                        return;
                    }
                    let snapped: f32 = (((raw - safe_min) / safe_step).round() * safe_step
                        + safe_min)
                        .clamp(safe_min, safe_max);
                    let mut map: AiDynamicStateMap = st_sig_w.get_untracked();
                    let prev: f64 = map.get(&key_w).map(value_to_f64).unwrap_or(f64::NAN);
                    if (prev - (snapped as f64)).abs() > 1e-4 {
                        let _: Option<Value> =
                            map.insert(key_w.clone(), f64_to_json_value(snapped as f64));
                        let _: bool = st_sig_w.set(map);
                        if !chg_ops.is_empty() {
                            rt_chg.execute_ops(&chg_ops, &sc_chg);
                        }
                    }
                })
            });
            let key_r: String = state_key.clone();
            let st_sig_r: Signal<AiDynamicStateMap> = runtime.get_state();
            let (read_scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
                Effect::new(move || {
                    let map: AiDynamicStateMap = st_sig_r.get();
                    if let Some(val) = map.get(&key_r) {
                        let ext: f32 = (value_to_f64(val) as f32).clamp(safe_min, safe_max);
                        let cur: f32 = local_sig.get_untracked();
                        if (cur - ext).abs() > 1e-3 {
                            let _: bool = local_sig.set(ext);
                        }
                    }
                })
            });
            let lbl_tpl: String = label.clone();
            let sc_lbl: AiDynamicEvalScope = scope.clone();
            let st_sig_lbl: Signal<AiDynamicStateMap> = runtime.get_state();
            let readout_fn = move || -> String {
                let cur: f32 = local_sig.get();
                let snapped: f32 = (((cur - safe_min) / safe_step).round() * safe_step + safe_min)
                    .clamp(safe_min, safe_max);
                let num_txt: String = value_to_display_string(&f64_to_json_value(snapped as f64));
                if lbl_tpl.is_empty() {
                    num_txt
                } else {
                    let map: AiDynamicStateMap = st_sig_lbl.get();
                    let prefix: String = interpolate_ai_dynamic_template(&lbl_tpl, &map, &sc_lbl);
                    format!("{prefix}: {num_txt}")
                }
            };
            let wrap_st: Style = style! {
                Width::Size(Length::Percent(100.0))
                Space::Gap(Length::Number(SPACE_XS))
            };
            let lbl_st = move || -> Style {
                let pal: ThemePalette = use_live_tokens(base_tokens).get_palette();
                style! {
                    Width::Size(Length::Percent(100.0))
                    Text::Size(Length::Number(12.5))
                    Text::Weight(FontWeight::Medium)
                    Text::Color(pal.get_foreground())
                }
            };
            let root: NodeId = view! {
                column {
                    style: wrap_st
                    text {
                        bind_style: lbl_st
                        { readout_fn }
                    }
                    EuvSlider {
                        value: local_sig
                        min: safe_min
                        max: safe_max
                        tokens: base_tokens
                    }
                }
            };
            let ctx: Context = Context::current();
            ctx.get_scene().mutate(move |tree: &mut SceneTree| {
                tree.attach_scope(root, write_scope);
                tree.attach_scope(root, read_scope);
            });
            root
        }
        AiDynamicNode::Select {
            state_key,
            label,
            options,
            on_change,
        } => {
            if options.is_empty() {
                return view! {
                    column {}
                };
            }
            let st_now: AiDynamicStateMap = runtime.get_state().get_untracked();
            let init_idx: usize = resolve_option_index(st_now.get(state_key), options);
            let sel_sig: Signal<usize> = Signal::new(init_idx);
            let open_sig: Signal<bool> = Signal::new(false);
            let opts_w: Vec<String> = options.clone();
            let key_w: String = state_key.clone();
            let st_sig_w: Signal<AiDynamicStateMap> = runtime.get_state();
            let rt_chg: AiDynamicRuntime = runtime.clone();
            let sc_chg: AiDynamicEvalScope = scope.clone();
            let chg_ops: Vec<AiDynamicOp> = on_change.clone();
            let mounted_w: Rc<Cell<bool>> = Rc::new(Cell::new(false));
            let (write_scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
                Effect::new(move || {
                    let idx: usize = sel_sig.get().min(opts_w.len().saturating_sub(1));
                    if !mounted_w.get() {
                        mounted_w.set(true);
                        return;
                    }
                    let chosen: String = opts_w[idx].clone();
                    let mut map: AiDynamicStateMap = st_sig_w.get_untracked();
                    let prev_idx: usize = resolve_option_index(map.get(&key_w), &opts_w);
                    if prev_idx != idx {
                        let _: Option<Value> = map.insert(key_w.clone(), Value::String(chosen));
                        let _: bool = st_sig_w.set(map);
                        if !chg_ops.is_empty() {
                            rt_chg.execute_ops(&chg_ops, &sc_chg);
                        }
                    }
                })
            });
            let opts_r: Vec<String> = options.clone();
            let key_r: String = state_key.clone();
            let st_sig_r: Signal<AiDynamicStateMap> = runtime.get_state();
            let (read_scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
                Effect::new(move || {
                    let map: AiDynamicStateMap = st_sig_r.get();
                    let ext_idx: usize = resolve_option_index(map.get(&key_r), &opts_r);
                    let _: bool = sel_sig.set_if_changed(ext_idx);
                })
            });
            let mut items: Vec<NodeId> = Vec::new();
            if !label.is_empty() {
                let resolved_lbl: String = interpolate_ai_dynamic_template(label, &st_now, &scope);
                let lbl_st = move || -> Style {
                    let pal: ThemePalette = use_live_tokens(base_tokens).get_palette();
                    style! {
                        Width::Size(Length::Percent(100.0))
                        Text::Size(Length::Number(12.5))
                        Text::Weight(FontWeight::Medium)
                        Text::Color(pal.get_foreground())
                    }
                };
                items.push(view! {
                    text {
                        bind_style: lbl_st
                        { resolved_lbl }
                    }
                });
            }
            items.push(view! {
                EuvSelect {
                    options: options.clone()
                    selected: sel_sig
                    open: open_sig
                    tokens: base_tokens
                }
            });
            let wrap_st: Style = style! {
                Width::Size(Length::Percent(100.0))
                Space::Gap(Length::Number(SPACE_XS))
            };
            let root: NodeId = view! {
                column {
                    style: wrap_st
                    ..items
                }
            };
            let ctx: Context = Context::current();
            ctx.get_scene().mutate(move |tree: &mut SceneTree| {
                tree.attach_scope(root, write_scope);
                tree.attach_scope(root, read_scope);
            });
            root
        }
        AiDynamicNode::Segmented {
            state_key,
            options,
            on_change,
        } => {
            if options.is_empty() {
                return view! {
                    column {}
                };
            }
            let st_now: AiDynamicStateMap = runtime.get_state().get_untracked();
            let init_idx: usize = resolve_option_index(st_now.get(state_key), options);
            let sel_sig: Signal<usize> = Signal::new(init_idx);
            let opts_w: Vec<String> = options.clone();
            let key_w: String = state_key.clone();
            let st_sig_w: Signal<AiDynamicStateMap> = runtime.get_state();
            let rt_chg: AiDynamicRuntime = runtime.clone();
            let sc_chg: AiDynamicEvalScope = scope.clone();
            let chg_ops: Vec<AiDynamicOp> = on_change.clone();
            let mounted_w: Rc<Cell<bool>> = Rc::new(Cell::new(false));
            let (write_scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
                Effect::new(move || {
                    let idx: usize = sel_sig.get().min(opts_w.len().saturating_sub(1));
                    if !mounted_w.get() {
                        mounted_w.set(true);
                        return;
                    }
                    let chosen: String = opts_w[idx].clone();
                    let mut map: AiDynamicStateMap = st_sig_w.get_untracked();
                    let prev_idx: usize = resolve_option_index(map.get(&key_w), &opts_w);
                    if prev_idx != idx {
                        let _: Option<Value> = map.insert(key_w.clone(), Value::String(chosen));
                        let _: bool = st_sig_w.set(map);
                        if !chg_ops.is_empty() {
                            rt_chg.execute_ops(&chg_ops, &sc_chg);
                        }
                    }
                })
            });
            let opts_r: Vec<String> = options.clone();
            let key_r: String = state_key.clone();
            let st_sig_r: Signal<AiDynamicStateMap> = runtime.get_state();
            let (read_scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
                Effect::new(move || {
                    let map: AiDynamicStateMap = st_sig_r.get();
                    let ext_idx: usize = resolve_option_index(map.get(&key_r), &opts_r);
                    let _: bool = sel_sig.set_if_changed(ext_idx);
                })
            });
            let root: NodeId = view! {
                EuvSegmented {
                    options: options.clone()
                    selected: sel_sig
                    tokens: base_tokens
                }
            };
            let ctx: Context = Context::current();
            ctx.get_scene().mutate(move |tree: &mut SceneTree| {
                tree.attach_scope(root, write_scope);
                tree.attach_scope(root, read_scope);
            });
            root
        }
        AiDynamicNode::Conditional {
            when_expr,
            then_nodes,
            else_nodes,
        } => {
            let expr_owned: String = when_expr.clone();
            let then_owned: Vec<AiDynamicNode> = then_nodes.clone();
            let else_owned: Vec<AiDynamicNode> = else_nodes.clone();
            let rt_cond: AiDynamicRuntime = runtime.clone();
            let sc_cond: AiDynamicEvalScope = scope.clone();
            let build_branch = move || -> Vec<NodeId> {
                let st: AiDynamicStateMap = rt_cond.get_state().get();
                let active_nodes: &[AiDynamicNode] =
                    if AiDynamicSpec::eval_bool(&expr_owned, &st, &sc_cond) {
                        &then_owned
                    } else {
                        &else_owned
                    };
                active_nodes
                    .iter()
                    .map(|c: &AiDynamicNode| {
                        mount_ai_dynamic_node(c, rt_cond.clone(), sc_cond.clone(), depth + 1)
                    })
                    .collect()
            };
            let host_st: Style = style! {
                Width::Size(Length::Percent(100.0))
                Width::Min(Length::Number(0.0))
                Space::Gap(Length::Number(SPACE_SM))
            };
            view! {
                column {
                    style: host_st
                    bind_children: build_branch
                }
            }
        }
        AiDynamicNode::Repeat {
            items_key,
            item_var,
            index_var,
            template,
            empty_text,
        } => {
            let key_owned: String = items_key.clone();
            let item_v: String = if item_var.is_empty() {
                AI_DYNAMIC_DEFAULT_ITEM_VAR.to_string()
            } else {
                item_var.clone()
            };
            let index_v: String = if index_var.is_empty() {
                AI_DYNAMIC_DEFAULT_INDEX_VAR.to_string()
            } else {
                index_var.clone()
            };
            let tpl_owned: Vec<AiDynamicNode> = template.clone();
            let empty_owned: String = empty_text.clone();
            let rt_rep: AiDynamicRuntime = runtime.clone();
            let build_list = move || -> Vec<NodeId> {
                let live: ThemeTokens = use_live_tokens(base_tokens);
                let pal: ThemePalette = live.get_palette();
                let st: AiDynamicStateMap = rt_rep.get_state().get();
                let items: Vec<Value> = st
                    .get(&key_owned)
                    .and_then(Value::as_array)
                    .cloned()
                    .unwrap_or_default();
                if items.is_empty() {
                    if empty_owned.is_empty() {
                        return Vec::new();
                    }
                    let resolved_empty: String = interpolate_ai_dynamic_template(
                        &empty_owned,
                        &st,
                        &AiDynamicEvalScope::default(),
                    );
                    let empty_st: Style = style! {
                        Width::Size(Length::Percent(100.0))
                        Space::Padding(Edges::symmetric(SPACE_SM, SPACE_MD))
                        Text::Size(Length::Number(12.5))
                        Text::Color(pal.get_muted_foreground())
                    };
                    return vec![view! {
                        text {
                            style: empty_st
                            { resolved_empty }
                        }
                    }];
                }
                let mut rows: Vec<NodeId> = Vec::new();
                for (idx, item) in items
                    .into_iter()
                    .take(AI_DYNAMIC_MAX_REPEAT_ITEMS)
                    .enumerate()
                {
                    let row_scope: AiDynamicEvalScope =
                        AiDynamicEvalScope::with_item(item_v.clone(), item, index_v.clone(), idx);
                    for tpl_node in &tpl_owned {
                        rows.push(mount_ai_dynamic_node(
                            tpl_node,
                            rt_rep.clone(),
                            row_scope.clone(),
                            depth + 1,
                        ));
                    }
                }
                rows
            };
            let host_st: Style = style! {
                Width::Size(Length::Percent(100.0))
                Width::Min(Length::Number(0.0))
                Space::Gap(Length::Number(SPACE_SM))
            };
            view! {
                column {
                    style: host_st
                    bind_children: build_list
                }
            }
        }
        AiDynamicNode::Box {
            style: box_spec,
            style_expr,
            on_click,
            children,
        } => {
            let static_style: AiDynamicStyle = box_spec.clone();
            let expr_owned: String = style_expr.clone();
            let rt_st: AiDynamicRuntime = runtime.clone();
            let sc_st: AiDynamicEvalScope = scope.clone();
            let clickable: bool = !on_click.is_empty();
            let dynamic_style_fn = move || -> Style {
                let live: ThemeTokens = use_live_tokens(base_tokens);
                let mut compiled: Style = compile_ai_dynamic_style(&static_style, live);
                if !expr_owned.trim().is_empty() {
                    let st_map: AiDynamicStateMap = rt_st.get_state().get();
                    let eval_val: Value = eval_ai_dynamic_expr(&expr_owned, &st_map, &sc_st);
                    if let Ok(override_spec) = from_value::<AiDynamicStyle>(eval_val) {
                        let ov: Style = compile_ai_dynamic_style(&override_spec, live);
                        compiled = compiled.with_overrides(Some(ov));
                    }
                }
                if clickable && static_style.get_cursor().is_empty() {
                    compiled = compiled.apply(Interact::Cursor(CursorIcon::Pointer));
                }
                compiled
            };
            let mounted_children: Vec<NodeId> = children
                .iter()
                .map(|c: &AiDynamicNode| {
                    mount_ai_dynamic_node(c, runtime.clone(), scope.clone(), depth + 1)
                })
                .collect();
            let box_node: NodeId = view! {
                column {
                    bind_style: dynamic_style_fn
                    ..mounted_children
                }
            };
            apply_ai_dynamic_style_scene_effects(&Context::current(), box_node, box_spec);
            if !on_click.is_empty() {
                let ops_owned: Vec<AiDynamicOp> = on_click.clone();
                let rt_clk: AiDynamicRuntime = runtime.clone();
                let sc_clk: AiDynamicEvalScope = scope.clone();
                let mut ctx: Context = Context::current();
                ctx.on_click(box_node, move |_: &Event| {
                    rt_clk.execute_ops(&ops_owned, &sc_clk);
                });
            }
            box_node
        }
        AiDynamicNode::Stack {
            style: stack_spec,
            children,
        } => {
            let static_style: AiDynamicStyle = stack_spec.clone();
            let stack_style_fn = move || -> Style {
                let live: ThemeTokens = use_live_tokens(base_tokens);
                let base: Style = style! {
                    Layout::Position(Position::Relative)
                    Width::Size(Length::Percent(100.0))
                };
                let custom: Style = compile_ai_dynamic_style(&static_style, live);
                base.with_overrides(Some(custom))
            };
            let mounted_children: Vec<NodeId> = children
                .iter()
                .map(|c: &AiDynamicNode| {
                    mount_ai_dynamic_node(c, runtime.clone(), scope.clone(), depth + 1)
                })
                .collect();
            let stack_node: NodeId = view! {
                view {
                    bind_style: stack_style_fn
                    ..mounted_children
                }
            };
            apply_ai_dynamic_style_scene_effects(&Context::current(), stack_node, stack_spec);
            stack_node
        }
        AiDynamicNode::Canvas2d { .. } => mount_ai_dynamic_canvas2d(node, runtime),
        AiDynamicNode::Viewport3d { .. } => mount_ai_dynamic_viewport3d(node, runtime),
        AiDynamicNode::Modal {
            title,
            state_key,
            open_expr,
            children,
        } => {
            let open_sig: Signal<bool> = Signal::new(false);
            let key_owned: String = state_key.clone();
            let expr_owned: String = open_expr.clone();
            let rt_open: AiDynamicRuntime = runtime.clone();
            let sc_open: AiDynamicEvalScope = scope.clone();
            let (sync_scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
                let _: Effect = Effect::new(move || {
                    let st_map: AiDynamicStateMap = rt_open.get_state().get();
                    let is_open: bool = if !expr_owned.trim().is_empty() {
                        eval_ai_dynamic_bool(&expr_owned, &st_map, &sc_open)
                    } else if !key_owned.is_empty() {
                        st_map.get(&key_owned).map(value_to_bool).unwrap_or(false)
                    } else {
                        false
                    };
                    let _: bool = open_sig.set_if_changed(is_open);
                });
                let key_back: String = state_key.clone();
                let rt_back: AiDynamicRuntime = runtime.clone();
                Effect::new(move || {
                    let cur: bool = open_sig.get();
                    if !key_back.is_empty() {
                        let mut st_map: AiDynamicStateMap = rt_back.get_state().get_untracked();
                        let prev: bool = st_map.get(&key_back).map(value_to_bool).unwrap_or(false);
                        if prev != cur {
                            let _: Option<Value> =
                                st_map.insert(key_back.clone(), Value::Bool(cur));
                            let _: bool = rt_back.get_state().set(st_map);
                        }
                    }
                })
            });
            let init_st: AiDynamicStateMap = runtime.get_state().get_untracked();
            let resolved_title: String = interpolate_ai_dynamic_template(title, &init_st, &scope);
            let modal_title: String = if resolved_title.trim().is_empty() {
                AI_DYNAMIC_DEFAULT_MODAL_TITLE.to_string()
            } else {
                resolved_title
            };
            let body_items: Vec<NodeId> = children
                .iter()
                .map(|c: &AiDynamicNode| {
                    mount_ai_dynamic_node(c, runtime.clone(), scope.clone(), depth + 1)
                })
                .collect();
            let body_st: Style = style! {
                Width::Size(Length::Percent(100.0))
                Flex::Direction(FlexDirection::Column)
                Space::Gap(Length::Number(SPACE_SM))
            };
            let body_node: NodeId = view! {
                column {
                    style: body_st
                    ..body_items
                }
            };
            let modal_node: NodeId = view! {
                EuvModal {
                    open: open_sig
                    title: modal_title
                    body: body_node
                    tokens: base_tokens
                }
            };
            let ctx: Context = Context::current();
            ctx.get_scene().with_write(
                |tree: &mut SceneTree| {
                    tree.attach_scope(modal_node, sync_scope);
                },
                (),
            );
            modal_node
        }
        AiDynamicNode::Textarea {
            state_key,
            placeholder,
            height,
            on_change,
        } => {
            let init_val: String = runtime
                .get_state()
                .get_untracked()
                .get(state_key)
                .map(value_to_display_string)
                .unwrap_or_default();
            let text_sig: Signal<String> = Signal::new(init_val);
            let key_in: String = state_key.clone();
            let key_out: String = state_key.clone();
            let rt_in: AiDynamicRuntime = runtime.clone();
            let rt_out: AiDynamicRuntime = runtime.clone();
            let ops_owned: Vec<AiDynamicOp> = on_change.clone();
            let sc_chg: AiDynamicEvalScope = scope.clone();
            let (sync_scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
                let _: Effect = Effect::new(move || {
                    let next: String = rt_in
                        .get_state()
                        .get()
                        .get(&key_in)
                        .map(value_to_display_string)
                        .unwrap_or_default();
                    let _: bool = text_sig.set_if_changed(next);
                });
                Effect::new(move || {
                    let cur: String = text_sig.get();
                    let mut st_map: AiDynamicStateMap = rt_out.get_state().get_untracked();
                    let prev: String = st_map
                        .get(&key_out)
                        .map(value_to_display_string)
                        .unwrap_or_default();
                    if prev != cur {
                        let _: Option<Value> = st_map.insert(key_out.clone(), Value::String(cur));
                        let _: bool = rt_out.get_state().set(st_map);
                        rt_out.execute_ops(&ops_owned, &sc_chg);
                    }
                })
            });
            let area_st: Style = style! {
                Width::Size(Length::Percent(100.0))
                Height::Size(Length::Number(height.clamp(48.0, 480.0)))
            };
            let ta_node: NodeId = view! {
                EuvTextarea {
                    value: text_sig
                    placeholder: placeholder.clone()
                    tokens: base_tokens
                    style: area_st
                }
            };
            let ctx: Context = Context::current();
            ctx.get_scene().with_write(
                |tree: &mut SceneTree| {
                    tree.attach_scope(ta_node, sync_scope);
                },
                (),
            );
            ta_node
        }
        AiDynamicNode::RadioGroup {
            state_key,
            label,
            options,
            on_change,
        } => {
            let init_idx: usize =
                resolve_option_index(runtime.get_state().get_untracked().get(state_key), options);
            let sel_sig: Signal<usize> = Signal::new(init_idx);
            let opts_in: Vec<String> = options.clone();
            let opts_out: Vec<String> = options.clone();
            let key_in: String = state_key.clone();
            let key_out: String = state_key.clone();
            let rt_in: AiDynamicRuntime = runtime.clone();
            let rt_out: AiDynamicRuntime = runtime.clone();
            let ops_owned: Vec<AiDynamicOp> = on_change.clone();
            let sc_chg: AiDynamicEvalScope = scope.clone();
            let (sync_scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
                let _: Effect = Effect::new(move || {
                    let st_map: AiDynamicStateMap = rt_in.get_state().get();
                    let idx: usize = resolve_option_index(st_map.get(&key_in), &opts_in);
                    let _: bool = sel_sig.set_if_changed(idx);
                });
                Effect::new(move || {
                    let idx: usize = sel_sig.get();
                    let next_val: Value = opts_out
                        .get(idx)
                        .cloned()
                        .map(Value::String)
                        .unwrap_or_else(|| Value::from(idx as u64));
                    let mut st_map: AiDynamicStateMap = rt_out.get_state().get_untracked();
                    if st_map.get(&key_out) != Some(&next_val) {
                        let _: Option<Value> = st_map.insert(key_out.clone(), next_val);
                        let _: bool = rt_out.get_state().set(st_map);
                        rt_out.execute_ops(&ops_owned, &sc_chg);
                    }
                })
            });
            let radio_node: NodeId = view! {
                EuvRadioGroup {
                    options: options.clone()
                    selected: sel_sig
                    tokens: base_tokens
                }
            };
            let wrap_node: NodeId = if label.trim().is_empty() {
                radio_node
            } else {
                let lbl_tpl: String = label.clone();
                let rt_l: AiDynamicRuntime = runtime.clone();
                let sc_l: AiDynamicEvalScope = scope.clone();
                let lbl_text = move || -> String {
                    let st: AiDynamicStateMap = rt_l.get_state().get();
                    interpolate_ai_dynamic_template(&lbl_tpl, &st, &sc_l)
                };
                let lbl_st = move || -> Style {
                    let live: ThemeTokens = use_live_tokens(base_tokens);
                    style! {
                        Text::Size(Length::Number(12.5))
                        Text::Weight(FontWeight::Medium)
                        Text::Color(live.get_palette().get_foreground())
                    }
                };
                let col_st: Style = style! {
                    Width::Size(Length::Percent(100.0))
                    Space::Gap(Length::Number(SPACE_XS))
                };
                view! {
                    column {
                        style: col_st
                        text {
                            bind_style: lbl_st
                            { lbl_text }
                        }
                        { radio_node }
                    }
                }
            };
            let ctx: Context = Context::current();
            ctx.get_scene().with_write(
                |tree: &mut SceneTree| {
                    tree.attach_scope(wrap_node, sync_scope);
                },
                (),
            );
            wrap_node
        }
        AiDynamicNode::DiffViewer {
            old_title,
            new_title,
            old_text,
            new_text,
            side_by_side,
        } => {
            let st: AiDynamicStateMap = runtime.get_state().get_untracked();
            let resolved_old: String = interpolate_ai_dynamic_template(old_text, &st, &scope);
            let resolved_new: String = interpolate_ai_dynamic_template(new_text, &st, &scope);
            let o_title: String = if old_title.trim().is_empty() {
                AI_DYNAMIC_DEFAULT_OLD_TITLE.to_string()
            } else {
                interpolate_ai_dynamic_template(old_title, &st, &scope)
            };
            let n_title: String = if new_title.trim().is_empty() {
                AI_DYNAMIC_DEFAULT_NEW_TITLE.to_string()
            } else {
                interpolate_ai_dynamic_template(new_title, &st, &scope)
            };
            let mode: DiffViewMode = if *side_by_side {
                DiffViewMode::SideBySide
            } else {
                DiffViewMode::Unified
            };
            view! {
                EuvDiffViewer {
                    old_text: resolved_old
                    new_text: resolved_new
                    tokens: base_tokens
                    old_title: o_title
                    new_title: n_title
                    mode: mode
                }
            }
        }
        AiDynamicNode::JsonTree { title, source } => {
            let st: AiDynamicStateMap = runtime.get_state().get_untracked();
            let resolved_src: String = interpolate_ai_dynamic_template(source, &st, &scope);
            let resolved_title: String = interpolate_ai_dynamic_template(title, &st, &scope);
            view! {
                EuvJsonTree {
                    source: resolved_src
                    tokens: base_tokens
                    title: resolved_title
                }
            }
        }
        AiDynamicNode::Avatar { initials, size } => {
            let st: AiDynamicStateMap = runtime.get_state().get_untracked();
            let resolved: String = interpolate_ai_dynamic_template(initials, &st, &scope);
            view! {
                EuvAvatar {
                    initials: resolved
                    size: size.clamp(20.0, 96.0)
                    tokens: base_tokens
                }
            }
        }
        AiDynamicNode::Spinner { size, label } => {
            let spin: NodeId = view! {
                EuvSpinner {
                    size: size.clamp(14.0, 64.0)
                    tokens: base_tokens
                }
            };
            if label.trim().is_empty() {
                spin
            } else {
                let lbl_tpl: String = label.clone();
                let rt_l: AiDynamicRuntime = runtime.clone();
                let sc_l: AiDynamicEvalScope = scope.clone();
                let lbl_text = move || -> String {
                    let st: AiDynamicStateMap = rt_l.get_state().get();
                    interpolate_ai_dynamic_template(&lbl_tpl, &st, &sc_l)
                };
                let row_st: Style = style! {
                    Flex::Direction(FlexDirection::Row)
                    Flex::AlignItems(AlignItems::Center)
                    Space::Gap(Length::Number(SPACE_XS))
                };
                let lbl_st = move || -> Style {
                    let live: ThemeTokens = use_live_tokens(base_tokens);
                    style! {
                        Text::Size(Length::Number(12.5))
                        Text::Color(live.get_palette().get_muted_foreground())
                    }
                };
                view! {
                    row {
                        style: row_st
                        { spin }
                        text {
                            bind_style: lbl_st
                            { lbl_text }
                        }
                    }
                }
            }
        }
        AiDynamicNode::Accordion { items, state_key } => {
            let st_now: AiDynamicStateMap = runtime.get_state().get_untracked();
            let resolved_items: Vec<EuvAccordionItem> = items
                .iter()
                .map(|item: &AiDynamicAccordionItem| {
                    let t: String =
                        interpolate_ai_dynamic_template(item.get_title(), &st_now, &scope);
                    let c: String =
                        interpolate_ai_dynamic_template(item.get_content(), &st_now, &scope);
                    EuvAccordionItem::new(t, c)
                })
                .collect();
            let init_open: Option<usize> = if state_key.is_empty() {
                None
            } else {
                st_now
                    .get(state_key)
                    .and_then(Value::as_i64)
                    .filter(|v: &i64| *v >= 0)
                    .map(|v: i64| v as usize)
            };
            let open_sig: Signal<Option<usize>> = Signal::new(init_open);
            let node: NodeId = view! {
                EuvAccordion {
                    items: resolved_items
                    open_index: open_sig
                    tokens: base_tokens
                }
            };
            if !state_key.is_empty() {
                let key_owned: String = state_key.clone();
                let rt_acc: AiDynamicRuntime = runtime.clone();
                let (sync_scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
                    Effect::new(move || {
                        let cur: Option<usize> = open_sig.get();
                        let val: Value = match cur {
                            Some(idx) => Value::from(idx as i64),
                            None => Value::from(-1_i64),
                        };
                        let mut st_map: AiDynamicStateMap = rt_acc.get_state().get_untracked();
                        if st_map.get(&key_owned) != Some(&val) {
                            let _: Option<Value> = st_map.insert(key_owned.clone(), val);
                            let _: bool = rt_acc.get_state().set(st_map);
                        }
                    })
                });
                let ctx: Context = Context::current();
                ctx.get_scene().with_write(
                    |tree: &mut SceneTree| {
                        tree.attach_scope(node, sync_scope);
                    },
                    (),
                );
            }
            node
        }
        AiDynamicNode::Timeline { items } => {
            let st_now: AiDynamicStateMap = runtime.get_state().get_untracked();
            let resolved_items: Vec<EuvTimelineItem> = items
                .iter()
                .map(|item: &AiDynamicTimelineItem| {
                    let t: String =
                        interpolate_ai_dynamic_template(item.get_title(), &st_now, &scope);
                    let ts: String =
                        interpolate_ai_dynamic_template(item.get_timestamp(), &st_now, &scope);
                    let d: String =
                        interpolate_ai_dynamic_template(item.get_detail(), &st_now, &scope);
                    EuvTimelineItem::new(t, ts, d)
                })
                .collect();
            view! {
                EuvTimeline {
                    items: resolved_items
                    tokens: base_tokens
                }
            }
        }
        AiDynamicNode::Breadcrumb {
            items,
            state_key,
            on_select,
        } => {
            let st_now: AiDynamicStateMap = runtime.get_state().get_untracked();
            let segments: Vec<String> = items
                .iter()
                .map(|seg: &String| interpolate_ai_dynamic_template(seg, &st_now, &scope))
                .collect();
            let init_idx: usize = if state_key.is_empty() {
                segments.len().saturating_sub(1)
            } else {
                resolve_option_index(st_now.get(state_key), &segments)
            };
            let active_sig: Signal<usize> = Signal::new(init_idx);
            let node: NodeId = view! {
                EuvBreadcrumb {
                    segments: segments
                    tokens: base_tokens
                    active: active_sig
                }
            };
            if !state_key.is_empty() || !on_select.is_empty() {
                let key_owned: String = state_key.clone();
                let ops_owned: Vec<AiDynamicOp> = on_select.clone();
                let rt_bc: AiDynamicRuntime = runtime.clone();
                let sc_bc: AiDynamicEvalScope = scope.clone();
                let first_run: Cell<bool> = Cell::new(true);
                let (sync_scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
                    Effect::new(move || {
                        let idx: usize = active_sig.get();
                        if first_run.replace(false) {
                            return;
                        }
                        if !key_owned.is_empty() {
                            let val: Value = Value::from(idx as u64);
                            let mut st_map: AiDynamicStateMap = rt_bc.get_state().get_untracked();
                            if st_map.get(&key_owned) != Some(&val) {
                                let _: Option<Value> = st_map.insert(key_owned.clone(), val);
                                let _: bool = rt_bc.get_state().set(st_map);
                            }
                        }
                        if !ops_owned.is_empty() {
                            rt_bc.execute_ops(&ops_owned, &sc_bc);
                        }
                    })
                });
                let ctx: Context = Context::current();
                ctx.get_scene().with_write(
                    |tree: &mut SceneTree| {
                        tree.attach_scope(node, sync_scope);
                    },
                    (),
                );
            }
            node
        }
        AiDynamicNode::StreamingMarkdown { text, streaming } => {
            let tpl: String = text.clone();
            let rt_md: AiDynamicRuntime = runtime.clone();
            let sc_md: AiDynamicEvalScope = scope.clone();
            let init_st: AiDynamicStateMap = runtime.get_state().get_untracked();
            let content_sig: Signal<String> =
                Signal::new(interpolate_ai_dynamic_template(&tpl, &init_st, &scope));
            let streaming_sig: Signal<bool> = Signal::new(*streaming);
            let node: NodeId = view! {
                EuvStreamingMarkdown {
                    content: content_sig
                    is_streaming: streaming_sig
                    tokens: base_tokens
                }
            };
            let (sync_scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
                Effect::new(move || {
                    let st_map: AiDynamicStateMap = rt_md.get_state().get();
                    let next_md: String = interpolate_ai_dynamic_template(&tpl, &st_map, &sc_md);
                    let _: bool = content_sig.set_if_changed(next_md);
                })
            });
            let ctx: Context = Context::current();
            ctx.get_scene().with_write(
                |tree: &mut SceneTree| {
                    tree.attach_scope(node, sync_scope);
                },
                (),
            );
            node
        }
        AiDynamicNode::PermissionPrompt {
            permission,
            title,
            rationale,
            status_expr,
            allow_label,
            deny_label,
            on_allow,
            on_deny,
        } => {
            let st_now: AiDynamicStateMap = runtime.get_state().get_untracked();
            let resolved_title: String = interpolate_ai_dynamic_template(title, &st_now, &scope);
            let resolved_reason: String =
                interpolate_ai_dynamic_template(rationale, &st_now, &scope);
            let resolved_status_str: String =
                interpolate_ai_dynamic_template(status_expr, &st_now, &scope);
            let resolved_allow: String =
                interpolate_ai_dynamic_template(allow_label, &st_now, &scope);
            let resolved_deny: String =
                interpolate_ai_dynamic_template(deny_label, &st_now, &scope);
            let perm: SystemPermission = EuvPermissionPrompt::parse_permission(permission);
            let status: PermissionStatus = EuvPermissionPrompt::parse_status(&resolved_status_str);
            let mut prompt: EuvPermissionPrompt =
                EuvPermissionPrompt::new(perm, resolved_reason, base_tokens);
            let _: &mut EuvPermissionPrompt = prompt
                .set_title(resolved_title)
                .set_status(status)
                .set_allow_label(resolved_allow)
                .set_deny_label(resolved_deny);
            if !on_allow.is_empty() {
                let ops_allow: Vec<AiDynamicOp> = on_allow.clone();
                let rt_allow: AiDynamicRuntime = runtime.clone();
                let sc_allow: AiDynamicEvalScope = scope.clone();
                prompt = prompt.on_allow(move |_: &Event| {
                    rt_allow.execute_ops(&ops_allow, &sc_allow);
                });
            }
            if !on_deny.is_empty() {
                let ops_deny: Vec<AiDynamicOp> = on_deny.clone();
                let rt_deny: AiDynamicRuntime = runtime.clone();
                let sc_deny: AiDynamicEvalScope = scope.clone();
                prompt = prompt.on_deny(move |_: &Event| {
                    rt_deny.execute_ops(&ops_deny, &sc_deny);
                });
            }
            prompt.render()
        }
    }
}

/// Resolves a dynamic UI `dir` attribute (`"rtl"`, `"ltr"`, or a BCP-47 locale tag) into `LayoutDirection`.
///
/// # Arguments
///
/// - `&str` - Direction attribute or BCP-47 locale tag.
///
/// # Returns
///
/// - `LayoutDirection` - `Rtl` or `Ltr`.
#[must_use]
pub(crate) fn parse_ai_dynamic_direction(raw: &str) -> LayoutDirection {
    let trimmed: &str = raw.trim();
    if trimmed.is_empty() || trimmed.eq_ignore_ascii_case("ltr") {
        LayoutDirection::Ltr
    } else if trimmed.eq_ignore_ascii_case("rtl") {
        LayoutDirection::Rtl
    } else {
        I18nBundle::layout_direction(trimmed)
    }
}

/// Resolves a JSON state entry (string label or numeric index) into a clamped 0-based index in `options`.
///
/// # Arguments
///
/// - `Option<&Value>` - Reactive state value.
/// - `&[String]` - Available option labels.
///
/// # Returns
///
/// - `usize` - Clamped option index.
pub(crate) fn resolve_option_index(val: Option<&Value>, options: &[String]) -> usize {
    if options.is_empty() {
        return 0;
    }
    let Some(v) = val else {
        return 0;
    };
    if let Some(text) = v.as_str()
        && let Some(pos) = options.iter().position(|opt: &String| opt == text)
    {
        return pos;
    }
    let num: f64 = value_to_f64(v);
    (num.max(0.0).round() as usize).min(options.len() - 1)
}
