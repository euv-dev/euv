use super::*;

/// Serde default helper returning `true`.
///
/// # Returns
///
/// - `bool` - Always `true`.
pub(crate) fn default_ai_vm_true() -> bool {
    true
}

/// Serde default helper returning `AI_SCRIPT_DEFAULT_STROKE_W`.
///
/// # Returns
///
/// - `f32` - Default stroke thickness in logical pixels.
pub(crate) fn default_ai_vm_stroke() -> f32 {
    AI_SCRIPT_DEFAULT_STROKE_W
}

/// Serde default helper returning `1.0` hairline stroke width.
///
/// # Returns
///
/// - `f32` - Default hairline stroke thickness.
pub(crate) fn default_ai_vm_hairline() -> f32 {
    1.0
}

/// Serde default helper returning `12.0` default shadow blur radius.
///
/// # Returns
///
/// - `f32` - Default blur radius in logical pixels.
pub(crate) fn default_ai_vm_blur() -> f32 {
    12.0
}

/// Serde default helper returning `AI_SCRIPT_DEFAULT_TEXT_SIZE`.
///
/// # Returns
///
/// - `f32` - Default text size in logical pixels.
pub(crate) fn default_ai_vm_text_size() -> f32 {
    AI_SCRIPT_DEFAULT_TEXT_SIZE
}

/// Serde default helper returning `50.0` degrees vertical FOV.
///
/// # Returns
///
/// - `f32` - Default vertical FOV in degrees.
pub(crate) fn default_ai_vm_fov() -> f32 {
    50.0
}

/// Serde default helper returning `1.0`.
///
/// # Returns
///
/// - `f32` - Unit multiplier `1.0`.
pub(crate) fn default_ai_vm_one() -> f32 {
    1.0
}

/// Serde default helper returning `[1.0, 1.0, 1.0]`.
///
/// # Returns
///
/// - `[f32; 3]` - Unit 3D scale vector.
pub(crate) fn default_ai_vm_scale3() -> [f32; 3] {
    [1.0, 1.0, 1.0]
}

/// Parses a 3D mesh shape name string into an [`AiScene3dShape`].
///
/// # Arguments
///
/// - `&str` - Raw shape name string.
///
/// # Returns
///
/// - `AiScene3dShape` - Resolved 3D primitive shape (defaults to `Cube`).
#[must_use]
pub(crate) fn parse_ai_scene3d_shape(raw: &str) -> AiScene3dShape {
    match raw.trim().to_ascii_lowercase().as_str() {
        "sphere" | "ball" => AiScene3dShape::Sphere,
        "cylinder" | "cyl" => AiScene3dShape::Cylinder,
        "cone" => AiScene3dShape::Cone,
        "pyramid" => AiScene3dShape::Pyramid,
        "torus" | "ring" => AiScene3dShape::Torus,
        "octahedron" | "diamond" => AiScene3dShape::Octahedron,
        "plane" | "quad" | "floor" => AiScene3dShape::Plane,
        _ => AiScene3dShape::Cube,
    }
}

/// Parses a canvas text alignment name string into an [`AiCanvasTextAlign`].
///
/// # Arguments
///
/// - `&str` - Raw alignment string.
///
/// # Returns
///
/// - `AiCanvasTextAlign` - Resolved horizontal alignment.
#[must_use]
pub(crate) fn parse_ai_canvas_text_align(raw: &str) -> AiCanvasTextAlign {
    match raw.trim().to_ascii_lowercase().as_str() {
        AI_SCRIPT_ALIGN_CENTER => AiCanvasTextAlign::Center,
        AI_SCRIPT_ALIGN_RIGHT => AiCanvasTextAlign::Right,
        _ => AiCanvasTextAlign::Left,
    }
}

/// Evaluates truthiness of a JSON value inside the sandboxed dynamic script VM.
///
/// # Arguments
///
/// - `&Value` - Value to inspect.
///
/// # Returns
///
/// - `bool` - Truthiness verdict.
#[must_use]
pub(crate) fn ai_script_val_is_truthy(val: &Value) -> bool {
    match val {
        Value::Null => false,
        Value::Bool(b) => *b,
        Value::Number(n) => n.as_f64().is_some_and(|f: f64| f != 0.0 && f.is_finite()),
        Value::String(s) => !s.is_empty(),
        Value::Array(a) => !a.is_empty(),
        Value::Object(m) => !m.is_empty(),
    }
}

/// Coerces a JSON value to a finite `f64` inside the sandboxed dynamic script VM.
///
/// # Arguments
///
/// - `&Value` - Value to convert.
///
/// # Returns
///
/// - `f64` - Finite numeric value (`0.0` when non-numeric).
#[must_use]
pub(crate) fn ai_script_val_as_f64(val: &Value) -> f64 {
    match val {
        Value::Number(n) => n.as_f64().filter(|f: &f64| f.is_finite()).unwrap_or(0.0),
        Value::Bool(b) => {
            if *b {
                1.0
            } else {
                0.0
            }
        }
        Value::String(s) => s
            .trim()
            .parse::<f64>()
            .ok()
            .filter(|f: &f64| f.is_finite())
            .unwrap_or(0.0),
        _ => 0.0,
    }
}

/// Converts a finite `f64` into a compact JSON number (preserving exact integers when integral).
///
/// # Arguments
///
/// - `f64` - Numeric value.
///
/// # Returns
///
/// - `Value` - JSON numeric value (`0` for non-finite inputs).
#[must_use]
pub(crate) fn ai_script_num_to_val(num: f64) -> Value {
    if !num.is_finite() {
        return Value::from(0);
    }
    if (num - num.trunc()).abs() < 1.0e-9 && num >= (i64::MIN as f64) && num <= (i64::MAX as f64) {
        Value::from(num as i64)
    } else {
        Number::from_f64(num)
            .map(Value::Number)
            .unwrap_or_else(|| Value::from(0))
    }
}

/// Converts a JSON value to a display string inside the sandboxed dynamic script VM.
///
/// # Arguments
///
/// - `&Value` - Value to format.
///
/// # Returns
///
/// - `String` - Formatted UTF-8 string.
#[must_use]
pub(crate) fn ai_script_val_to_string(val: &Value) -> String {
    match val {
        Value::Null => String::new(),
        Value::Bool(b) => b.to_string(),
        Value::Number(n) => n.to_string(),
        Value::String(s) => s.clone(),
        other => other.to_string(),
    }
}

/// Converts a `BTreeMap<String, Value>` into a `Value::Object`.
///
/// # Arguments
///
/// - `&BTreeMap<String, Value>` - Source map.
///
/// # Returns
///
/// - `Value` - JSON object clone.
#[must_use]
pub(crate) fn ai_script_btree_to_obj(map: &BTreeMap<String, Value>) -> Value {
    let mut out: Map<String, Value> = Map::with_capacity(map.len());
    for (k, v) in map.iter() {
        let _: Option<Value> = out.insert(k.clone(), v.clone());
    }
    Value::Object(out)
}

/// Compares two JSON values for deterministic sorting inside the script VM.
///
/// # Arguments
///
/// - `&Value` - Left value.
/// - `&Value` - Right value.
///
/// # Returns
///
/// - `Ordering` - Deterministic total ordering.
#[must_use]
pub(crate) fn ai_script_cmp_values(a: &Value, b: &Value) -> Ordering {
    if a.is_number() && b.is_number() {
        let fa: f64 = ai_script_val_as_f64(a);
        let fb: f64 = ai_script_val_as_f64(b);
        return fa.partial_cmp(&fb).unwrap_or(Ordering::Equal);
    }
    ai_script_val_to_string(a).cmp(&ai_script_val_to_string(b))
}

/// Computes deterministic smooth 2D value noise in `0.0..=1.0` for procedural terrain and games.
///
/// # Arguments
///
/// - `f64` - X coordinate.
/// - `f64` - Y coordinate.
///
/// # Returns
///
/// - `f64` - Smooth interpolated noise value in `[0.0, 1.0]`.
#[must_use]
pub(crate) fn ai_script_noise2d(x: f64, y: f64) -> f64 {
    let hash_pt: fn(i64, i64) -> f64 = |ix: i64, iy: i64| -> f64 {
        let mut h: u64 = (ix as u64)
            .wrapping_mul(0x9E37_79B9_7F4A_7C15)
            .wrapping_add((iy as u64).wrapping_mul(0xBF58_476D_1CE4_E5B9));
        h ^= h >> 30;
        h = h.wrapping_mul(0xBF58_476D_1CE4_E5B9);
        h ^= h >> 27;
        h = h.wrapping_mul(0x94D0_49BB_1331_11EB);
        h ^= h >> 31;
        ((h >> 11) as f64) * (1.0 / ((1u64 << 53) as f64))
    };
    let ix: i64 = x.floor() as i64;
    let iy: i64 = y.floor() as i64;
    let fx: f64 = x - (ix as f64);
    let fy: f64 = y - (iy as f64);
    let ux: f64 = fx * fx * (3.0 - 2.0 * fx);
    let uy: f64 = fy * fy * (3.0 - 2.0 * fy);
    let a: f64 = hash_pt(ix, iy);
    let b: f64 = hash_pt(ix + 1, iy);
    let c: f64 = hash_pt(ix, iy + 1);
    let d: f64 = hash_pt(ix + 1, iy + 1);
    let ab: f64 = a + (b - a) * ux;
    let cd: f64 = c + (d - c) * ux;
    ab + (cd - ab) * uy
}

/// Evaluates a binary operator on two evaluated JSON values.
///
/// # Arguments
///
/// - `AiScriptBinOp` - Binary operator kind.
/// - `Value` - Left operand.
/// - `Value` - Right operand.
///
/// # Returns
///
/// - `Result<Value, String>` - Computed value or error.
pub(crate) fn eval_ai_script_binary_op(
    op: AiScriptBinOp,
    lhs: Value,
    rhs: Value,
) -> Result<Value, String> {
    match op {
        AiScriptBinOp::Add => {
            if lhs.is_string() || rhs.is_string() {
                Ok(Value::String(format!(
                    "{}{}",
                    ai_script_val_to_string(&lhs),
                    ai_script_val_to_string(&rhs)
                )))
            } else {
                Ok(ai_script_num_to_val(
                    ai_script_val_as_f64(&lhs) + ai_script_val_as_f64(&rhs),
                ))
            }
        }
        AiScriptBinOp::Sub => Ok(ai_script_num_to_val(
            ai_script_val_as_f64(&lhs) - ai_script_val_as_f64(&rhs),
        )),
        AiScriptBinOp::Mul => Ok(ai_script_num_to_val(
            ai_script_val_as_f64(&lhs) * ai_script_val_as_f64(&rhs),
        )),
        AiScriptBinOp::Div => {
            let denom: f64 = ai_script_val_as_f64(&rhs);
            if denom.abs() < 1.0e-12 {
                Ok(Value::from(0))
            } else {
                Ok(ai_script_num_to_val(ai_script_val_as_f64(&lhs) / denom))
            }
        }
        AiScriptBinOp::Rem => {
            let denom: f64 = ai_script_val_as_f64(&rhs);
            if denom.abs() < 1.0e-12 {
                Ok(Value::from(0))
            } else {
                Ok(ai_script_num_to_val(ai_script_val_as_f64(&lhs) % denom))
            }
        }
        AiScriptBinOp::Eq => {
            let equal: bool = if lhs.is_number() && rhs.is_number() {
                (ai_script_val_as_f64(&lhs) - ai_script_val_as_f64(&rhs)).abs() < 1.0e-9
            } else {
                lhs == rhs
            };
            Ok(Value::Bool(equal))
        }
        AiScriptBinOp::Ne => {
            let equal: bool = if lhs.is_number() && rhs.is_number() {
                (ai_script_val_as_f64(&lhs) - ai_script_val_as_f64(&rhs)).abs() < 1.0e-9
            } else {
                lhs == rhs
            };
            Ok(Value::Bool(!equal))
        }
        AiScriptBinOp::Lt => Ok(Value::Bool(
            ai_script_val_as_f64(&lhs) < ai_script_val_as_f64(&rhs),
        )),
        AiScriptBinOp::Le => Ok(Value::Bool(
            ai_script_val_as_f64(&lhs) <= ai_script_val_as_f64(&rhs),
        )),
        AiScriptBinOp::Gt => Ok(Value::Bool(
            ai_script_val_as_f64(&lhs) > ai_script_val_as_f64(&rhs),
        )),
        AiScriptBinOp::Ge => Ok(Value::Bool(
            ai_script_val_as_f64(&lhs) >= ai_script_val_as_f64(&rhs),
        )),
        AiScriptBinOp::And => Ok(Value::Bool(
            ai_script_val_is_truthy(&lhs) && ai_script_val_is_truthy(&rhs),
        )),
        AiScriptBinOp::Or => Ok(Value::Bool(
            ai_script_val_is_truthy(&lhs) || ai_script_val_is_truthy(&rhs),
        )),
        AiScriptBinOp::NullCoalesce => {
            if lhs.is_null() {
                Ok(rhs)
            } else {
                Ok(lhs)
            }
        }
        AiScriptBinOp::BitAnd => {
            let a: i64 = ai_script_val_as_f64(&lhs) as i64;
            let b: i64 = ai_script_val_as_f64(&rhs) as i64;
            Ok(Value::from(a & b))
        }
        AiScriptBinOp::BitOr => {
            let a: i64 = ai_script_val_as_f64(&lhs) as i64;
            let b: i64 = ai_script_val_as_f64(&rhs) as i64;
            Ok(Value::from(a | b))
        }
        AiScriptBinOp::BitXor => {
            let a: i64 = ai_script_val_as_f64(&lhs) as i64;
            let b: i64 = ai_script_val_as_f64(&rhs) as i64;
            Ok(Value::from(a ^ b))
        }
        AiScriptBinOp::Shl => {
            let a: i64 = ai_script_val_as_f64(&lhs) as i64;
            let b: u32 = (ai_script_val_as_f64(&rhs) as i64).clamp(0, 63) as u32;
            Ok(Value::from(a.wrapping_shl(b)))
        }
        AiScriptBinOp::Shr => {
            let a: i64 = ai_script_val_as_f64(&lhs) as i64;
            let b: u32 = (ai_script_val_as_f64(&rhs) as i64).clamp(0, 63) as u32;
            Ok(Value::from(a.wrapping_shr(b)))
        }
    }
}

/// Applies an assignment operator onto a target JSON value slot.
///
/// # Arguments
///
/// - `&mut Value` - Mutable target slot.
/// - `AiScriptAssignOp` - Assignment operator.
/// - `Value` - Right-hand operand.
fn apply_ai_script_assign(slot: &mut Value, op: AiScriptAssignOp, rhs: Value) {
    match op {
        AiScriptAssignOp::Set => {
            *slot = rhs;
        }
        AiScriptAssignOp::Add => {
            if slot.is_string() || rhs.is_string() {
                *slot = Value::String(format!(
                    "{}{}",
                    ai_script_val_to_string(slot),
                    ai_script_val_to_string(&rhs)
                ));
            } else {
                *slot =
                    ai_script_num_to_val(ai_script_val_as_f64(slot) + ai_script_val_as_f64(&rhs));
            }
        }
        AiScriptAssignOp::Sub => {
            *slot = ai_script_num_to_val(ai_script_val_as_f64(slot) - ai_script_val_as_f64(&rhs));
        }
        AiScriptAssignOp::Mul => {
            *slot = ai_script_num_to_val(ai_script_val_as_f64(slot) * ai_script_val_as_f64(&rhs));
        }
        AiScriptAssignOp::Div => {
            let denom: f64 = ai_script_val_as_f64(&rhs);
            *slot = if denom.abs() < 1.0e-12 {
                Value::from(0)
            } else {
                ai_script_num_to_val(ai_script_val_as_f64(slot) / denom)
            };
        }
        AiScriptAssignOp::Rem => {
            let denom: f64 = ai_script_val_as_f64(&rhs);
            *slot = if denom.abs() < 1.0e-12 {
                Value::from(0)
            } else {
                ai_script_num_to_val(ai_script_val_as_f64(slot) % denom)
            };
        }
    }
}

/// Recursively traverses and mutates a nested JSON object/array path with collection size guards.
///
/// # Arguments
///
/// - `&mut Value` - Current JSON value node.
/// - `&[Value]` - Remaining path segments.
/// - `AiScriptAssignOp` - Assignment operator.
/// - `Value` - Right-hand operand.
///
/// # Returns
///
/// - `Result<(), String>` - Unit on success or sandbox error.
pub(crate) fn mutate_ai_script_nested_value(
    slot: &mut Value,
    segs: &[Value],
    op: AiScriptAssignOp,
    rhs: Value,
) -> Result<(), String> {
    let Some((first, rest)) = segs.split_first() else {
        apply_ai_script_assign(slot, op, rhs);
        return Ok(());
    };
    if first.is_number() {
        let idx_raw: i64 = ai_script_val_as_f64(first) as i64;
        if idx_raw < 0 || (idx_raw as usize) >= AI_SCRIPT_MAX_COLLECTION_LEN {
            return Err(AI_SCRIPT_ERR_COLLECTION_LIMIT.to_string());
        }
        let idx: usize = idx_raw as usize;
        if !slot.is_array() {
            *slot = Value::Array(Vec::new());
        }
        if let Value::Array(arr) = slot {
            while arr.len() <= idx {
                arr.push(Value::Null);
            }
            return mutate_ai_script_nested_value(&mut arr[idx], rest, op, rhs);
        }
        return Ok(());
    }
    let key: String = ai_script_val_to_string(first);
    if !slot.is_object() {
        *slot = Value::Object(Map::new());
    }
    if let Value::Object(map) = slot {
        if !map.contains_key(&key) && map.len() >= AI_SCRIPT_MAX_COLLECTION_LEN {
            return Err(AI_SCRIPT_ERR_COLLECTION_LIMIT.to_string());
        }
        let child: &mut Value = map.entry(key).or_insert(Value::Null);
        return mutate_ai_script_nested_value(child, rest, op, rhs);
    }
    Ok(())
}

/// Extracts an array of `[f32; 2]` points from a JSON array of `[x, y]` pairs or `{x, y}` objects.
///
/// # Arguments
///
/// - `&Value` - Candidate JSON point array.
///
/// # Returns
///
/// - `Vec<[f32; 2]>` - Parsed 2D vertex list capped at `AI_SCRIPT_MAX_COLLECTION_LEN`.
#[must_use]
pub(crate) fn extract_ai_script_points2d(val: &Value) -> Vec<[f32; 2]> {
    let Some(items) = val.as_array() else {
        return Vec::new();
    };
    let mut pts: Vec<[f32; 2]> = Vec::with_capacity(items.len().min(AI_SCRIPT_MAX_COLLECTION_LEN));
    for item in items.iter().take(AI_SCRIPT_MAX_COLLECTION_LEN) {
        if let Some(pair) = item.as_array()
            && pair.len() >= 2
        {
            pts.push([
                ai_script_val_as_f64(&pair[0]) as f32,
                ai_script_val_as_f64(&pair[1]) as f32,
            ]);
        } else if let Some(obj) = item.as_object() {
            let px: f32 = obj.get("x").map(ai_script_val_as_f64).unwrap_or(0.0) as f32;
            let py: f32 = obj.get("y").map(ai_script_val_as_f64).unwrap_or(0.0) as f32;
            pts.push([px, py]);
        }
    }
    pts
}

/// Builds a structured [`AiScriptDiagnostic`] with a trimmed source-line caret snippet.
///
/// # Arguments
///
/// - `&str` - Machine-readable diagnostic code.
/// - `String` - Human-readable diagnostic message.
/// - `&str` - Original script source text.
/// - `u32` - 1-based line number (`0` when unknown).
/// - `u32` - 1-based column number (`0` when unknown).
///
/// # Returns
///
/// - `AiScriptDiagnostic` - Populated diagnostic record.
#[must_use]
pub(crate) fn build_ai_script_diagnostic(
    code: &str,
    message: String,
    source: &str,
    line: u32,
    column: u32,
) -> AiScriptDiagnostic {
    let snippet: String = if line > 0 {
        source
            .lines()
            .nth(line.saturating_sub(1) as usize)
            .map(|raw_line: &str| {
                let clean: &str = raw_line.trim_end_matches('\r');
                let caret_pad: usize = column.saturating_sub(1).min(clean.len() as u32) as usize;
                let spaces: String = " ".repeat(caret_pad);
                format!("{clean}\n{spaces}^")
            })
            .unwrap_or_default()
    } else {
        String::new()
    };
    AiScriptDiagnostic::new(code.to_string(), message, line, column, snippet)
}

/// Maps a runtime error string into a structured [`AiScriptDiagnostic`] with an exact error code.
///
/// # Arguments
///
/// - `String` - Runtime error message.
///
/// # Returns
///
/// - `AiScriptDiagnostic` - Classified diagnostic record.
#[must_use]
pub(crate) fn classify_ai_script_runtime_diagnostic(message: String) -> AiScriptDiagnostic {
    let code: &str = if message == AI_SCRIPT_ERR_STEP_LIMIT {
        AI_SCRIPT_DIAG_FUEL
    } else if message == AI_SCRIPT_ERR_DEPTH_LIMIT {
        AI_SCRIPT_DIAG_DEPTH
    } else if message == AI_SCRIPT_ERR_COLLECTION_LIMIT || message == AI_SCRIPT_ERR_SIZE_LIMIT {
        AI_SCRIPT_DIAG_LIMIT
    } else if message.starts_with(AI_SCRIPT_ERR_UNCAUGHT_PREFIX) {
        AI_SCRIPT_DIAG_THROW
    } else {
        AI_SCRIPT_DIAG_RUNTIME
    };
    AiScriptDiagnostic::new(code.to_string(), message, 0, 0, String::new())
}

/// Compiles `code` through the bounded per-thread AST cache, avoiding repeated lexing and parsing on hot frames.
///
/// # Arguments
///
/// - `&str` - Sandboxed script source text.
///
/// # Returns
///
/// - `Result<Rc<CompiledDynamicScript>, AiScriptDiagnostic>` - Shared compiled AST or structured syntax diagnostic.
pub(crate) fn compile_ai_script_cached(
    code: &str,
) -> Result<Rc<CompiledDynamicScript>, AiScriptDiagnostic> {
    let cached: Option<Rc<CompiledDynamicScript>> = AI_SCRIPT_AST_CACHE
        .try_with(|cell: &RefCell<AiScriptAstCache>| {
            let Ok(mut cache) = cell.try_borrow_mut() else {
                return None;
            };
            if let Some(hit) = cache.entries.get(code).cloned() {
                cache.hits = cache.hits.saturating_add(1);
                return Some(hit);
            }
            cache.misses = cache.misses.saturating_add(1);
            None
        })
        .unwrap_or(None);
    if let Some(hit) = cached {
        return Ok(hit);
    }
    let compiled: Rc<CompiledDynamicScript> = Rc::new(AiDynamicScriptVm::compile_diagnostic(code)?);
    let _: Result<(), _> = AI_SCRIPT_AST_CACHE.try_with(|cell: &RefCell<AiScriptAstCache>| {
        if let Ok(mut cache) = cell.try_borrow_mut() {
            if cache.entries.len() >= AI_SCRIPT_AST_CACHE_CAPACITY
                && let Some(oldest) = cache.order.pop_front()
            {
                let _: Option<Rc<CompiledDynamicScript>> = cache.entries.remove(&oldest);
            }
            if !cache.entries.contains_key(code) {
                cache.order.push_back(code.to_string());
            }
            let _: Option<Rc<CompiledDynamicScript>> =
                cache.entries.insert(code.to_string(), Rc::clone(&compiled));
        }
    });
    Ok(compiled)
}

/// Returns cumulative `(hits, misses)` for the thread-local compiled dynamic script AST cache.
///
/// # Returns
///
/// - `(u64, u64)` - `(cache_hits, cache_misses)`.
#[must_use]
pub(crate) fn ai_script_ast_cache_stats() -> (u64, u64) {
    AI_SCRIPT_AST_CACHE
        .try_with(|cell: &RefCell<AiScriptAstCache>| {
            cell.try_borrow()
                .map(|c: Ref<'_, AiScriptAstCache>| (c.hits, c.misses))
                .unwrap_or((0, 0))
        })
        .unwrap_or((0, 0))
}

/// Clears the thread-local compiled dynamic script AST cache and resets its counters.
pub(crate) fn clear_ai_script_ast_cache() {
    let _: Result<(), _> = AI_SCRIPT_AST_CACHE.try_with(|cell: &RefCell<AiScriptAstCache>| {
        if let Ok(mut cache) = cell.try_borrow_mut() {
            cache.entries.clear();
            cache.order.clear();
            cache.hits = 0;
            cache.misses = 0;
        }
    });
}

/// Publishes `payload` onto `topic` in the thread-local dynamic UI event bus and returns the assigned monotonic sequence number.
///
/// # Arguments
///
/// - `&str` - Non-empty topic identifier.
/// - `Value` - Arbitrary JSON payload.
///
/// # Returns
///
/// - `u64` - Assigned sequence number (`0` when `topic` is empty).
pub(crate) fn publish_ai_dynamic_bus_event(topic: &str, payload: Value) -> u64 {
    let clean: &str = topic.trim();
    if clean.is_empty() {
        return 0;
    }
    AI_DYNAMIC_EVENT_BUS
        .try_with(|cell: &RefCell<AiDynamicEventBusState>| {
            let Ok(mut bus) = cell.try_borrow_mut() else {
                return 0;
            };
            if !bus.entries.contains_key(clean) {
                if bus.entries.len() >= AI_SCRIPT_EVENT_BUS_CAPACITY
                    && let Some(oldest) = bus.order.pop_front()
                {
                    let _: Option<Value> = bus.entries.remove(&oldest);
                }
                bus.order.push_back(clean.to_string());
            }
            let _: Option<Value> = bus.entries.insert(clean.to_string(), payload);
            bus.seq = bus.seq.saturating_add(1);
            bus.seq
        })
        .unwrap_or(0)
}

/// Reads the most recently published payload for `topic` from the thread-local dynamic UI event bus.
///
/// # Arguments
///
/// - `&str` - Topic identifier.
///
/// # Returns
///
/// - `Option<Value>` - Latest payload if the topic has been published.
#[must_use]
pub(crate) fn latest_ai_dynamic_bus_event(topic: &str) -> Option<Value> {
    let clean: &str = topic.trim();
    if clean.is_empty() {
        return None;
    }
    AI_DYNAMIC_EVENT_BUS
        .try_with(|cell: &RefCell<AiDynamicEventBusState>| {
            cell.try_borrow()
                .ok()
                .and_then(|bus: Ref<'_, AiDynamicEventBusState>| bus.entries.get(clean).cloned())
        })
        .unwrap_or(None)
}

/// Returns a sorted list of active topics in the thread-local dynamic UI event bus.
///
/// # Returns
///
/// - `Vec<String>` - Active topic names.
#[must_use]
pub(crate) fn list_ai_dynamic_bus_topics() -> Vec<String> {
    AI_DYNAMIC_EVENT_BUS
        .try_with(|cell: &RefCell<AiDynamicEventBusState>| {
            let Ok(bus) = cell.try_borrow() else {
                return Vec::new();
            };
            let mut topics: Vec<String> = bus.entries.keys().cloned().collect();
            topics.sort();
            topics
        })
        .unwrap_or_default()
}

/// Clears all retained topics and resets the sequence counter on the thread-local dynamic UI event bus.
pub(crate) fn clear_ai_dynamic_bus() {
    let _: Result<(), _> =
        AI_DYNAMIC_EVENT_BUS.try_with(|cell: &RefCell<AiDynamicEventBusState>| {
            if let Ok(mut bus) = cell.try_borrow_mut() {
                bus.entries.clear();
                bus.order.clear();
                bus.seq = 0;
            }
        });
}

/// Tokenizes sandboxed dynamic script source into spanned [`AiScriptSpannedToken`] items with 1-based line and column coordinates.
///
/// # Arguments
///
/// - `&str` - Raw dynamic script source text.
///
/// # Returns
///
/// - `Result<Vec<AiScriptSpannedToken>, AiScriptDiagnostic>` - Spanned token stream or structured syntax diagnostic.
pub(crate) fn lex_ai_script_source(
    code: &str,
) -> Result<Vec<AiScriptSpannedToken>, AiScriptDiagnostic> {
    if code.len() > AI_SCRIPT_MAX_BYTES {
        return Err(build_ai_script_diagnostic(
            AI_SCRIPT_DIAG_LIMIT,
            AI_SCRIPT_ERR_SIZE_LIMIT.to_string(),
            code,
            1,
            1,
        ));
    }
    let bytes: &[u8] = code.as_bytes();
    let len: usize = bytes.len();
    let mut i: usize = 0;
    let mut line: u32 = 1;
    let mut col: u32 = 1;
    let mut out: Vec<AiScriptSpannedToken> = Vec::new();
    while i < len {
        let b: u8 = bytes[i];
        if b.is_ascii_whitespace() {
            if b == b'\n' {
                line += 1;
                col = 1;
            } else {
                col += 1;
            }
            i += 1;
            continue;
        }
        if b == b'/' && i + 1 < len && bytes[i + 1] == b'/' {
            i += 2;
            col += 2;
            while i < len && bytes[i] != b'\n' {
                i += 1;
                col += 1;
            }
            continue;
        }
        if b == b'/' && i + 1 < len && bytes[i + 1] == b'*' {
            i += 2;
            col += 2;
            while i + 1 < len && !(bytes[i] == b'*' && bytes[i + 1] == b'/') {
                if bytes[i] == b'\n' {
                    line += 1;
                    col = 1;
                } else {
                    col += 1;
                }
                i += 1;
            }
            let adv: usize = (i + 2).min(len) - i;
            i += adv;
            col += adv as u32;
            continue;
        }
        let tok_line: u32 = line;
        let tok_col: u32 = col;
        if b == b'"' || b == b'\'' {
            let quote: u8 = b;
            i += 1;
            col += 1;
            let mut buf: String = String::new();
            let mut closed: bool = false;
            while i < len {
                let c: u8 = bytes[i];
                if c == b'\\' && i + 1 < len {
                    i += 1;
                    col += 1;
                    match bytes[i] {
                        b'n' => buf.push('\n'),
                        b'r' => buf.push('\r'),
                        b't' => buf.push('\t'),
                        b'\\' => buf.push('\\'),
                        b'"' => buf.push('"'),
                        b'\'' => buf.push('\''),
                        other => buf.push(other as char),
                    }
                    i += 1;
                    col += 1;
                    continue;
                }
                if c == quote {
                    closed = true;
                    i += 1;
                    col += 1;
                    break;
                }
                let Some(ch) = code[i..].chars().next() else {
                    break;
                };
                if ch == '\n' {
                    line += 1;
                    col = 1;
                } else {
                    col += 1;
                }
                buf.push(ch);
                i += ch.len_utf8();
            }
            if !closed {
                return Err(build_ai_script_diagnostic(
                    AI_SCRIPT_DIAG_SYNTAX,
                    AI_SCRIPT_ERR_STRING.to_string(),
                    code,
                    tok_line,
                    tok_col,
                ));
            }
            out.push(AiScriptSpannedToken {
                token: AiScriptToken::String(buf),
                line: tok_line,
                column: tok_col,
            });
            continue;
        }
        if b.is_ascii_digit() {
            let start: usize = i;
            while i < len && bytes[i].is_ascii_digit() {
                i += 1;
                col += 1;
            }
            if i < len && bytes[i] == b'.' && !(i + 1 < len && bytes[i + 1] == b'.') {
                i += 1;
                col += 1;
                while i < len && bytes[i].is_ascii_digit() {
                    i += 1;
                    col += 1;
                }
            }
            let raw_num: &str = &code[start..i];
            let parsed: f64 = raw_num.parse::<f64>().map_err(|_| {
                build_ai_script_diagnostic(
                    AI_SCRIPT_DIAG_SYNTAX,
                    AI_SCRIPT_ERR_NUMBER.to_string(),
                    code,
                    tok_line,
                    tok_col,
                )
            })?;
            out.push(AiScriptSpannedToken {
                token: AiScriptToken::Number(parsed),
                line: tok_line,
                column: tok_col,
            });
            continue;
        }
        if b.is_ascii_alphabetic() || b == b'_' || b == b'$' {
            let start: usize = i;
            while i < len
                && (bytes[i].is_ascii_alphanumeric() || bytes[i] == b'_' || bytes[i] == b'$')
            {
                i += 1;
                col += 1;
            }
            let ident: &str = &code[start..i];
            let token: AiScriptToken = match ident {
                AI_SCRIPT_KW_TRUE => AiScriptToken::Bool(true),
                AI_SCRIPT_KW_FALSE => AiScriptToken::Bool(false),
                AI_SCRIPT_KW_NULL => AiScriptToken::Null,
                _ => AiScriptToken::Ident(ident.to_string()),
            };
            out.push(AiScriptSpannedToken {
                token,
                line: tok_line,
                column: tok_col,
            });
            continue;
        }
        let next_b: u8 = if i + 1 < len { bytes[i + 1] } else { 0 };
        let two_char: Option<AiScriptToken> = match (b, next_b) {
            (b'.', b'.') => Some(AiScriptToken::DotDot),
            (b'?', b'?') => Some(AiScriptToken::NullCoalesce),
            (b'=', b'=') => Some(AiScriptToken::Eq),
            (b'=', b'>') => Some(AiScriptToken::FatArrow),
            (b'!', b'=') => Some(AiScriptToken::Ne),
            (b'<', b'=') => Some(AiScriptToken::Le),
            (b'>', b'=') => Some(AiScriptToken::Ge),
            (b'<', b'<') => Some(AiScriptToken::Shl),
            (b'>', b'>') => Some(AiScriptToken::Shr),
            (b'&', b'&') => Some(AiScriptToken::And),
            (b'|', b'|') => Some(AiScriptToken::Or),
            (b'+', b'=') => Some(AiScriptToken::PlusAssign),
            (b'-', b'=') => Some(AiScriptToken::MinusAssign),
            (b'*', b'=') => Some(AiScriptToken::StarAssign),
            (b'/', b'=') => Some(AiScriptToken::SlashAssign),
            (b'%', b'=') => Some(AiScriptToken::RemAssign),
            _ => None,
        };
        if let Some(token) = two_char {
            out.push(AiScriptSpannedToken {
                token,
                line: tok_line,
                column: tok_col,
            });
            i += 2;
            col += 2;
            continue;
        }
        let token: AiScriptToken = match b {
            b'(' => AiScriptToken::LParen,
            b')' => AiScriptToken::RParen,
            b'[' => AiScriptToken::LBracket,
            b']' => AiScriptToken::RBracket,
            b'{' => AiScriptToken::LBrace,
            b'}' => AiScriptToken::RBrace,
            b',' => AiScriptToken::Comma,
            b':' => AiScriptToken::Colon,
            b';' => AiScriptToken::Semi,
            b'.' => AiScriptToken::Dot,
            b'?' => AiScriptToken::Question,
            b'=' => AiScriptToken::Assign,
            b'+' => AiScriptToken::Plus,
            b'-' => AiScriptToken::Minus,
            b'*' => AiScriptToken::Star,
            b'/' => AiScriptToken::Slash,
            b'%' => AiScriptToken::Percent,
            b'<' => AiScriptToken::Lt,
            b'>' => AiScriptToken::Gt,
            b'!' => AiScriptToken::Not,
            b'&' => AiScriptToken::BitAnd,
            b'|' => AiScriptToken::BitOr,
            b'^' => AiScriptToken::BitXor,
            other => {
                return Err(build_ai_script_diagnostic(
                    AI_SCRIPT_DIAG_SYNTAX,
                    format!("unexpected character `{}`", other as char),
                    code,
                    tok_line,
                    tok_col,
                ));
            }
        };
        out.push(AiScriptSpannedToken {
            token,
            line: tok_line,
            column: tok_col,
        });
        i += 1;
        col += 1;
    }
    Ok(out)
}

/// Decodes a 3-element JSON array `[x, y, z]` into `[f32; 3]`, falling back to `fallback` per missing component.
///
/// # Arguments
///
/// - `Option<&Value>` - Optional JSON array value.
/// - `[f32; 3]` - Default `[x, y, z]` components.
///
/// # Returns
///
/// - `[f32; 3]` - Parsed 3D vector.
#[must_use]
pub(crate) fn ai_script_val_vec3(val: Option<&Value>, fallback: [f32; 3]) -> [f32; 3] {
    let Some(Value::Array(arr)) = val else {
        return fallback;
    };
    [
        arr.first()
            .map(ai_script_val_as_f64)
            .map(|v: f64| v as f32)
            .unwrap_or(fallback[0]),
        arr.get(1)
            .map(ai_script_val_as_f64)
            .map(|v: f64| v as f32)
            .unwrap_or(fallback[1]),
        arr.get(2)
            .map(ai_script_val_as_f64)
            .map(|v: f64| v as f32)
            .unwrap_or(fallback[2]),
    ]
}
