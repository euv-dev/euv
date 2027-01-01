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

/// Serde default helper returning `0.45` PBR surface roughness.
///
/// # Returns
///
/// - `f32` - Default PBR roughness factor.
pub(crate) fn default_ai_vm_roughness() -> f32 {
    0.45
}

/// Serde default helper returning `8.0` world units for point light falloff radius.
///
/// # Returns
///
/// - `f32` - Default point light radius.
pub(crate) fn default_ai_vm_point_radius() -> f32 {
    8.0
}

/// Serde default helper returning `6.0` world units for atmospheric fog start distance.
///
/// # Returns
///
/// - `f32` - Default fog near plane.
pub(crate) fn default_ai_vm_fog_near() -> f32 {
    6.0
}

/// Serde default helper returning `24.0` world units for atmospheric fog end distance.
///
/// # Returns
///
/// - `f32` - Default fog far plane.
pub(crate) fn default_ai_vm_fog_far() -> f32 {
    24.0
}

/// Serde default helper returning `0.38` default contact shadow opacity.
///
/// # Returns
///
/// - `f32` - Default planar shadow opacity.
pub(crate) fn default_ai_vm_shadow_opacity() -> f32 {
    0.38
}

/// Serde default helper returning `0.5` normalized gradient center/radius.
///
/// # Returns
///
/// - `f32` - Default normalized center or radius (`0.5`).
pub(crate) fn default_ai_vm_half() -> f32 {
    0.5
}

/// Serde default helper returning `6.0` logical pixels for dash length.
///
/// # Returns
///
/// - `f32` - Default dash segment length.
pub(crate) fn default_ai_vm_dash() -> f32 {
    6.0
}

/// Serde default helper returning `4.0` logical pixels for dash gap length.
///
/// # Returns
///
/// - `f32` - Default dash gap length.
pub(crate) fn default_ai_vm_gap() -> f32 {
    4.0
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
pub(crate) fn apply_ai_script_assign(slot: &mut Value, op: AiScriptAssignOp, rhs: Value) {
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
    } else if message == AI_SCRIPT_ERR_MEMORY_LIMIT {
        AI_SCRIPT_DIAG_MEMORY
    } else if message == AI_SCRIPT_ERR_BUDGET_LIMIT {
        AI_SCRIPT_DIAG_BUDGET
    } else if message == AI_SCRIPT_ERR_POLICY_SCRIPT
        || message == AI_SCRIPT_ERR_POLICY_AUDIO
        || message == AI_SCRIPT_ERR_POLICY_WEBVIEW
        || message == AI_SCRIPT_ERR_POLICY_HOST
        || message == AI_SCRIPT_ERR_POLICY_BUS
    {
        AI_SCRIPT_DIAG_POLICY
    } else if message == AI_SCRIPT_ERR_COLLECTION_LIMIT || message == AI_SCRIPT_ERR_SIZE_LIMIT {
        AI_SCRIPT_DIAG_LIMIT
    } else if message.starts_with(AI_SCRIPT_ERR_UNCAUGHT_PREFIX) {
        AI_SCRIPT_DIAG_THROW
    } else {
        AI_SCRIPT_DIAG_RUNTIME
    };
    AiScriptDiagnostic::new(code.to_string(), message, 0, 0, String::new())
}

/// Estimates shallow heap bytes occupied by a dynamic VM JSON value in `O(1)` time.
///
/// # Arguments
///
/// - `&Value` - Value to estimate.
///
/// # Returns
///
/// - `usize` - Conservative estimated heap byte cost.
#[must_use]
pub(crate) fn ai_script_estimate_val_bytes(val: &Value) -> usize {
    match val {
        Value::Null | Value::Bool(_) | Value::Number(_) => 16,
        Value::String(s) => 24_usize.saturating_add(s.len()),
        Value::Array(arr) => 32_usize.saturating_add(arr.len().saturating_mul(24)),
        Value::Object(map) => 48_usize.saturating_add(map.len().saturating_mul(48)),
    }
}

/// Records one execution or sandbox policy event into the bounded per-thread telemetry ring buffer.
///
/// # Arguments
///
/// - `&str` - Telemetry category (`"script"` or `"policy"`).
/// - `usize` - Interpreter fuel steps consumed.
/// - `usize` - Estimated heap bytes accounted.
/// - `u64` - Measured execution duration in microseconds.
/// - `&str` - Diagnostic code (`""` on success).
/// - `bool` - `true` when this record represents a sandbox policy denial.
pub(crate) fn record_ai_dynamic_telemetry(
    kind: &str,
    steps_used: usize,
    heap_bytes: usize,
    elapsed_us: u64,
    diagnostic_code: &str,
    is_policy_denial: bool,
) {
    let _: Result<(), _> =
        AI_DYNAMIC_TELEMETRY.try_with(|cell: &RefCell<AiDynamicTelemetryRing>| {
            let Ok(mut ring) = cell.try_borrow_mut() else {
                return;
            };
            let ok: bool = diagnostic_code.is_empty();
            if kind == AI_TELEMETRY_KIND_SCRIPT {
                ring.total_executions = ring.total_executions.saturating_add(1);
            }
            if !ok {
                ring.total_faults = ring.total_faults.saturating_add(1);
            }
            if is_policy_denial {
                ring.policy_denials = ring.policy_denials.saturating_add(1);
            }
            ring.peak_steps = ring.peak_steps.max(steps_used);
            ring.peak_heap_bytes = ring.peak_heap_bytes.max(heap_bytes);
            ring.peak_elapsed_us = ring.peak_elapsed_us.max(elapsed_us);
            ring.seq = ring.seq.saturating_add(1);
            let seq: u64 = ring.seq;
            if ring.recent.len() >= AI_DYNAMIC_TELEMETRY_CAPACITY {
                let _: Option<AiDynamicTelemetryEntry> = ring.recent.pop_front();
            }
            ring.recent.push_back(AiDynamicTelemetryEntry::new(
                kind.to_string(),
                steps_used,
                heap_bytes,
                elapsed_us,
                ok,
                diagnostic_code.to_string(),
                seq,
            ));
        });
}

/// Returns a cloned snapshot of the per-thread dynamic UI telemetry ring buffer.
///
/// # Returns
///
/// - `AiDynamicTelemetrySnapshot` - Aggregated counts, high-water marks, and recent execution entries.
#[must_use]
pub(crate) fn snapshot_ai_dynamic_telemetry() -> AiDynamicTelemetrySnapshot {
    AI_DYNAMIC_TELEMETRY
        .try_with(|cell: &RefCell<AiDynamicTelemetryRing>| {
            let Ok(ring) = cell.try_borrow() else {
                return AiDynamicTelemetrySnapshot::default();
            };
            AiDynamicTelemetrySnapshot::new(
                ring.total_executions,
                ring.total_faults,
                ring.policy_denials,
                ring.peak_steps,
                ring.peak_heap_bytes,
                ring.peak_elapsed_us,
                ring.recent.iter().cloned().collect(),
            )
        })
        .unwrap_or_default()
}

/// Clears all counters and recent entries in the per-thread dynamic UI telemetry ring buffer.
pub(crate) fn reset_ai_dynamic_telemetry() {
    let _: Result<(), _> =
        AI_DYNAMIC_TELEMETRY.try_with(|cell: &RefCell<AiDynamicTelemetryRing>| {
            if let Ok(mut ring) = cell.try_borrow_mut() {
                *ring = AiDynamicTelemetryRing::default();
            }
        });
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
                        b'n' => {
                            buf.push('\n');
                            i += 1;
                            col += 1;
                        }
                        b'r' => {
                            buf.push('\r');
                            i += 1;
                            col += 1;
                        }
                        b't' => {
                            buf.push('\t');
                            i += 1;
                            col += 1;
                        }
                        b'\\' => {
                            buf.push('\\');
                            i += 1;
                            col += 1;
                        }
                        b'"' => {
                            buf.push('"');
                            i += 1;
                            col += 1;
                        }
                        b'\'' => {
                            buf.push('\'');
                            i += 1;
                            col += 1;
                        }
                        _ => {
                            let Some(escaped_ch) = code[i..].chars().next() else {
                                break;
                            };
                            if escaped_ch == '\n' {
                                line += 1;
                                col = 1;
                            } else {
                                col += 1;
                            }
                            buf.push(escaped_ch);
                            i += escaped_ch.len_utf8();
                        }
                    }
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

/// Advances a Xorshift64* PRNG seed and returns a uniform pseudo-random value in `[0.0, 1.0)`.
///
/// # Arguments
///
/// - `&mut u64` - Mutable PRNG state seed.
///
/// # Returns
///
/// - `f64` - Uniform pseudo-random scalar in `[0.0, 1.0)`.
fn ai_script_next_unit_f64(seed: &mut u64) -> f64 {
    let mut x: u64 = if *seed == 0 {
        AI_SCRIPT_DEFAULT_RNG_SEED
    } else {
        *seed
    };
    x ^= x >> 12;
    x ^= x << 25;
    x ^= x >> 27;
    *seed = x;
    let mixed: u64 = x.wrapping_mul(0x2545_F491_4F6C_DD1D);
    ((mixed >> 11) as f64) / ((1_u64 << 53) as f64)
}

/// Computes an analytical 3D ray-vs-sphere intersection returning `{ hit, t, x, y, z, nx, ny, nz }`.
///
/// # Arguments
///
/// - `[f32; 3]` - Ray origin `[ox, oy, oz]`.
/// - `[f32; 3]` - Ray direction `[dx, dy, dz]` (normalized internally).
/// - `[f32; 3]` - Sphere center `[cx, cy, cz]`.
/// - `f32` - Sphere radius (must be positive).
///
/// # Returns
///
/// - `Value` - Structured JSON object describing the hit outcome and surface normal.
#[must_use]
pub(crate) fn ai_script_ray_sphere_hit(
    origin: [f32; 3],
    dir: [f32; 3],
    center: [f32; 3],
    radius: f32,
) -> Value {
    let d_len: f32 = (dir[0] * dir[0] + dir[1] * dir[1] + dir[2] * dir[2]).sqrt();
    if d_len <= 1e-6 || radius <= 0.0 || !radius.is_finite() {
        return json!({ "hit": false, "t": 0.0, "x": 0.0, "y": 0.0, "z": 0.0, "nx": 0.0, "ny": 1.0, "nz": 0.0 });
    }
    let dn: [f32; 3] = [dir[0] / d_len, dir[1] / d_len, dir[2] / d_len];
    let oc: [f32; 3] = [
        origin[0] - center[0],
        origin[1] - center[1],
        origin[2] - center[2],
    ];
    let b: f32 = oc[0] * dn[0] + oc[1] * dn[1] + oc[2] * dn[2];
    let c: f32 = oc[0] * oc[0] + oc[1] * oc[1] + oc[2] * oc[2] - radius * radius;
    let disc: f32 = b * b - c;
    if disc < 0.0 {
        return json!({ "hit": false, "t": 0.0, "x": 0.0, "y": 0.0, "z": 0.0, "nx": 0.0, "ny": 1.0, "nz": 0.0 });
    }
    let sqrt_d: f32 = disc.sqrt();
    let t0: f32 = -b - sqrt_d;
    let t1: f32 = -b + sqrt_d;
    let t: f32 = if t0 >= 0.0 {
        t0
    } else if t1 >= 0.0 {
        t1
    } else {
        return json!({ "hit": false, "t": 0.0, "x": 0.0, "y": 0.0, "z": 0.0, "nx": 0.0, "ny": 1.0, "nz": 0.0 });
    };
    let hx: f32 = origin[0] + dn[0] * t;
    let hy: f32 = origin[1] + dn[1] * t;
    let hz: f32 = origin[2] + dn[2] * t;
    let inv_r: f32 = 1.0 / radius;
    json!({
        "hit": true,
        "t": t,
        "x": hx,
        "y": hy,
        "z": hz,
        "nx": (hx - center[0]) * inv_r,
        "ny": (hy - center[1]) * inv_r,
        "nz": (hz - center[2]) * inv_r,
    })
}

/// Computes a slab-method 3D ray-vs-AABB intersection returning `{ hit, t, x, y, z }`.
///
/// # Arguments
///
/// - `[f32; 3]` - Ray origin `[ox, oy, oz]`.
/// - `[f32; 3]` - Ray direction `[dx, dy, dz]` (normalized internally).
/// - `[f32; 3]` - Axis-aligned box minimum corner `[min_x, min_y, min_z]`.
/// - `[f32; 3]` - Axis-aligned box maximum corner `[max_x, max_y, max_z]`.
///
/// # Returns
///
/// - `Value` - Structured JSON object describing the hit distance and world intersection point.
#[must_use]
pub(crate) fn ai_script_ray_aabb_hit(
    origin: [f32; 3],
    dir: [f32; 3],
    bmin: [f32; 3],
    bmax: [f32; 3],
) -> Value {
    let d_len: f32 = (dir[0] * dir[0] + dir[1] * dir[1] + dir[2] * dir[2]).sqrt();
    if d_len <= 1e-6 {
        return json!({ "hit": false, "t": 0.0, "x": 0.0, "y": 0.0, "z": 0.0 });
    }
    let dn: [f32; 3] = [dir[0] / d_len, dir[1] / d_len, dir[2] / d_len];
    let mut tmin: f32 = f32::NEG_INFINITY;
    let mut tmax: f32 = f32::INFINITY;
    for axis in 0..3 {
        let lo: f32 = bmin[axis].min(bmax[axis]);
        let hi: f32 = bmin[axis].max(bmax[axis]);
        if dn[axis].abs() < 1e-7 {
            if origin[axis] < lo || origin[axis] > hi {
                return json!({ "hit": false, "t": 0.0, "x": 0.0, "y": 0.0, "z": 0.0 });
            }
        } else {
            let inv: f32 = 1.0 / dn[axis];
            let t1: f32 = (lo - origin[axis]) * inv;
            let t2: f32 = (hi - origin[axis]) * inv;
            tmin = tmin.max(t1.min(t2));
            tmax = tmax.min(t1.max(t2));
            if tmin > tmax {
                return json!({ "hit": false, "t": 0.0, "x": 0.0, "y": 0.0, "z": 0.0 });
            }
        }
    }
    let t: f32 = if tmin >= 0.0 {
        tmin
    } else if tmax >= 0.0 {
        tmax
    } else {
        return json!({ "hit": false, "t": 0.0, "x": 0.0, "y": 0.0, "z": 0.0 });
    };
    json!({
        "hit": true,
        "t": t,
        "x": origin[0] + dn[0] * t,
        "y": origin[1] + dn[1] * t,
        "z": origin[2] + dn[2] * t,
    })
}

/// Resolves an equal-mass 2D elastic circle-circle collision with positional separation and impulse response.
///
/// # Arguments
///
/// - `(f64, f64, f64, f64, f64)` - First circle `(ax, ay, avx, avy, ar)`.
/// - `(f64, f64, f64, f64, f64)` - Second circle `(bx, by, bvx, bvy, br)`.
/// - `f64` - Restitution coefficient in `0.0..=1.0`.
///
/// # Returns
///
/// - `Value` - Structured JSON object containing `hit`, `overlap`, updated positions, and updated velocities.
#[must_use]
pub(crate) fn ai_script_resolve_circle_collision(
    a: (f64, f64, f64, f64, f64),
    b: (f64, f64, f64, f64, f64),
    restitution: f64,
) -> Value {
    let (ax, ay, avx, avy, ar): (f64, f64, f64, f64, f64) = a;
    let (bx, by, bvx, bvy, br): (f64, f64, f64, f64, f64) = b;
    let r_sum: f64 = ar.max(0.0) + br.max(0.0);
    let dx: f64 = bx - ax;
    let dy: f64 = by - ay;
    let dist_sq: f64 = dx * dx + dy * dy;
    let mut out: Map<String, Value> = Map::with_capacity(10);
    if dist_sq >= r_sum * r_sum || r_sum <= 0.0 {
        let _: Option<Value> = out.insert("hit".to_string(), Value::Bool(false));
        let _: Option<Value> =
            out.insert(AI_SCRIPT_KEY_OVERLAP.to_string(), ai_script_num_to_val(0.0));
        let _: Option<Value> = out.insert("ax".to_string(), ai_script_num_to_val(ax));
        let _: Option<Value> = out.insert("ay".to_string(), ai_script_num_to_val(ay));
        let _: Option<Value> = out.insert("avx".to_string(), ai_script_num_to_val(avx));
        let _: Option<Value> = out.insert("avy".to_string(), ai_script_num_to_val(avy));
        let _: Option<Value> = out.insert("bx".to_string(), ai_script_num_to_val(bx));
        let _: Option<Value> = out.insert("by".to_string(), ai_script_num_to_val(by));
        let _: Option<Value> = out.insert("bvx".to_string(), ai_script_num_to_val(bvx));
        let _: Option<Value> = out.insert("bvy".to_string(), ai_script_num_to_val(bvy));
        return Value::Object(out);
    }
    let dist: f64 = dist_sq.sqrt();
    let (nx, ny): (f64, f64) = if dist > 1e-6 {
        (dx / dist, dy / dist)
    } else {
        (1.0, 0.0)
    };
    let overlap: f64 = r_sum - dist;
    let half_sep: f64 = overlap * 0.5;
    let next_ax: f64 = ax - nx * half_sep;
    let next_ay: f64 = ay - ny * half_sep;
    let next_bx: f64 = bx + nx * half_sep;
    let next_by: f64 = by + ny * half_sep;
    let rvx: f64 = bvx - avx;
    let rvy: f64 = bvy - avy;
    let vel_along_normal: f64 = rvx * nx + rvy * ny;
    let (next_avx, next_avy, next_bvx, next_bvy): (f64, f64, f64, f64) = if vel_along_normal < 0.0 {
        let e: f64 = restitution.clamp(0.0, 1.0);
        let j: f64 = -0.5 * (1.0 + e) * vel_along_normal;
        (avx - j * nx, avy - j * ny, bvx + j * nx, bvy + j * ny)
    } else {
        (avx, avy, bvx, bvy)
    };
    let _: Option<Value> = out.insert("hit".to_string(), Value::Bool(true));
    let _: Option<Value> = out.insert(
        AI_SCRIPT_KEY_OVERLAP.to_string(),
        ai_script_num_to_val(overlap),
    );
    let _: Option<Value> = out.insert("ax".to_string(), ai_script_num_to_val(next_ax));
    let _: Option<Value> = out.insert("ay".to_string(), ai_script_num_to_val(next_ay));
    let _: Option<Value> = out.insert("avx".to_string(), ai_script_num_to_val(next_avx));
    let _: Option<Value> = out.insert("avy".to_string(), ai_script_num_to_val(next_avy));
    let _: Option<Value> = out.insert("bx".to_string(), ai_script_num_to_val(next_bx));
    let _: Option<Value> = out.insert("by".to_string(), ai_script_num_to_val(next_by));
    let _: Option<Value> = out.insert("bvx".to_string(), ai_script_num_to_val(next_bvx));
    let _: Option<Value> = out.insert("bvy".to_string(), ai_script_num_to_val(next_bvy));
    Value::Object(out)
}

/// Emits a deterministic radial burst of 2D particle objects bounded by `AI_SCRIPT_MAX_PARTICLES`.
///
/// # Arguments
///
/// - `&mut u64` - Mutable script PRNG seed.
/// - `(f64, f64)` - Emitter origin `(x, y)`.
/// - `usize` - Requested particle count.
/// - `(f64, f64, f64)` - Tuple of `(speed, life_secs, radius_px)`.
/// - `String` - Hex color string for emitted particles.
///
/// # Returns
///
/// - `Value` - JSON array of structured particle objects.
#[must_use]
pub(crate) fn ai_script_particle_burst(
    rng: &mut u64,
    origin: (f64, f64),
    count: usize,
    params: (f64, f64, f64),
    color: String,
) -> Value {
    let clamped: usize = count.min(AI_SCRIPT_MAX_PARTICLES);
    let (speed, life, size): (f64, f64, f64) = (
        params.0.clamp(1.0, 2000.0),
        params.1.clamp(0.05, 12.0),
        params.2.clamp(1.0, 32.0),
    );
    let col: String = if color.trim().is_empty() {
        AI_SCRIPT_DEFAULT_PARTICLE_COLOR.to_string()
    } else {
        color
    };
    let mut list: Vec<Value> = Vec::with_capacity(clamped);
    for idx in 0..clamped {
        let frac: f64 = if clamped > 0 {
            (idx as f64) / (clamped as f64)
        } else {
            0.0
        };
        let jitter: f64 = ai_script_next_unit_f64(rng);
        let speed_scale: f64 = 0.55 + 0.7 * ai_script_next_unit_f64(rng);
        let angle: f64 = (frac + jitter * 0.12) * (TAU as f64);
        let vx: f64 = angle.cos() * speed * speed_scale;
        let vy: f64 = angle.sin() * speed * speed_scale;
        let p_life: f64 = life * (0.7 + 0.5 * ai_script_next_unit_f64(rng));
        let mut obj: Map<String, Value> = Map::with_capacity(8);
        let _: Option<Value> = obj.insert("x".to_string(), ai_script_num_to_val(origin.0));
        let _: Option<Value> = obj.insert("y".to_string(), ai_script_num_to_val(origin.1));
        let _: Option<Value> = obj.insert("vx".to_string(), ai_script_num_to_val(vx));
        let _: Option<Value> = obj.insert("vy".to_string(), ai_script_num_to_val(vy));
        let _: Option<Value> =
            obj.insert(AI_SCRIPT_KEY_LIFE.to_string(), ai_script_num_to_val(p_life));
        let _: Option<Value> = obj.insert(
            AI_SCRIPT_KEY_MAX_LIFE.to_string(),
            ai_script_num_to_val(p_life),
        );
        let _: Option<Value> =
            obj.insert(AI_SCRIPT_KEY_SIZE.to_string(), ai_script_num_to_val(size));
        let _: Option<Value> =
            obj.insert(AI_SCRIPT_KEY_COLOR.to_string(), Value::String(col.clone()));
        list.push(Value::Object(obj));
    }
    Value::Array(list)
}

/// Integrates a particle array by `dt` seconds with gravity and linear velocity drag, pruning expired particles.
///
/// # Arguments
///
/// - `&[Value]` - Existing particle JSON array slice.
/// - `f64` - Timestep delta in seconds.
/// - `f64` - Vertical gravitational acceleration in logical pixels/sec^2.
/// - `f64` - Per-step damping multiplier in `0.0..=1.0`.
///
/// # Returns
///
/// - `Value` - Filtered and integrated JSON array of surviving particles.
#[must_use]
pub(crate) fn ai_script_step_particles(
    particles: &[Value],
    dt: f64,
    gravity: f64,
    drag: f64,
) -> Value {
    let step: f64 = dt.clamp(0.0, 0.25);
    let damp: f64 = drag.clamp(0.0, 1.0);
    let mut alive: Vec<Value> = Vec::with_capacity(particles.len().min(AI_SCRIPT_MAX_PARTICLES));
    for item in particles.iter().take(AI_SCRIPT_MAX_PARTICLES) {
        let Some(obj) = item.as_object() else {
            continue;
        };
        let life: f64 = obj
            .get(AI_SCRIPT_KEY_LIFE)
            .map(ai_script_val_as_f64)
            .unwrap_or(0.0)
            - step;
        if life <= 0.0 {
            continue;
        }
        let max_life: f64 = obj
            .get(AI_SCRIPT_KEY_MAX_LIFE)
            .map(ai_script_val_as_f64)
            .unwrap_or(life)
            .max(1e-4);
        let vx: f64 = obj.get("vx").map(ai_script_val_as_f64).unwrap_or(0.0) * damp;
        let vy: f64 =
            (obj.get("vy").map(ai_script_val_as_f64).unwrap_or(0.0) + gravity * step) * damp;
        let x: f64 = obj.get("x").map(ai_script_val_as_f64).unwrap_or(0.0) + vx * step;
        let y: f64 = obj.get("y").map(ai_script_val_as_f64).unwrap_or(0.0) + vy * step;
        let size: f64 = obj
            .get(AI_SCRIPT_KEY_SIZE)
            .map(ai_script_val_as_f64)
            .unwrap_or(3.0);
        let col: String = obj
            .get(AI_SCRIPT_KEY_COLOR)
            .and_then(Value::as_str)
            .unwrap_or(AI_SCRIPT_DEFAULT_PARTICLE_COLOR)
            .to_string();
        let mut next: Map<String, Value> = Map::with_capacity(8);
        let _: Option<Value> = next.insert("x".to_string(), ai_script_num_to_val(x));
        let _: Option<Value> = next.insert("y".to_string(), ai_script_num_to_val(y));
        let _: Option<Value> = next.insert("vx".to_string(), ai_script_num_to_val(vx));
        let _: Option<Value> = next.insert("vy".to_string(), ai_script_num_to_val(vy));
        let _: Option<Value> =
            next.insert(AI_SCRIPT_KEY_LIFE.to_string(), ai_script_num_to_val(life));
        let _: Option<Value> = next.insert(
            AI_SCRIPT_KEY_MAX_LIFE.to_string(),
            ai_script_num_to_val(max_life),
        );
        let _: Option<Value> =
            next.insert(AI_SCRIPT_KEY_SIZE.to_string(), ai_script_num_to_val(size));
        let _: Option<Value> = next.insert(AI_SCRIPT_KEY_COLOR.to_string(), Value::String(col));
        alive.push(Value::Object(next));
    }
    Value::Array(alive)
}

/// Emits tapered soft-fading `AiCanvasDrawCmd::Circle` primitives for a particle array.
///
/// # Arguments
///
/// - `&[Value]` - Active particle JSON array slice.
/// - `&mut Vec<AiCanvasDrawCmd>` - Target frame draw command list.
pub(crate) fn ai_script_draw_particles(particles: &[Value], out: &mut Vec<AiCanvasDrawCmd>) {
    for item in particles.iter().take(AI_SCRIPT_MAX_PARTICLES) {
        if out.len() >= AI_SCRIPT_MAX_DRAW_CMDS {
            break;
        }
        let Some(obj) = item.as_object() else {
            continue;
        };
        let life: f64 = obj
            .get(AI_SCRIPT_KEY_LIFE)
            .map(ai_script_val_as_f64)
            .unwrap_or(0.0);
        if life <= 0.0 {
            continue;
        }
        let max_life: f64 = obj
            .get(AI_SCRIPT_KEY_MAX_LIFE)
            .map(ai_script_val_as_f64)
            .unwrap_or(1.0)
            .max(1e-4);
        let ratio: f32 = (life / max_life).clamp(0.0, 1.0) as f32;
        let x: f32 = obj.get("x").map(ai_script_val_as_f64).unwrap_or(0.0) as f32;
        let y: f32 = obj.get("y").map(ai_script_val_as_f64).unwrap_or(0.0) as f32;
        let base_r: f32 = obj
            .get(AI_SCRIPT_KEY_SIZE)
            .map(ai_script_val_as_f64)
            .unwrap_or(3.0) as f32;
        let r: f32 = (base_r * (0.35 + 0.65 * ratio)).clamp(0.75, 32.0);
        let raw_col: &str = obj
            .get(AI_SCRIPT_KEY_COLOR)
            .and_then(Value::as_str)
            .unwrap_or(AI_SCRIPT_DEFAULT_PARTICLE_COLOR)
            .trim();
        let alpha_u8: u8 = (ratio * 240.0).clamp(24.0, 255.0) as u8;
        let tinted: String = if raw_col.starts_with('#') && raw_col.len() == 7 {
            format!("{raw_col}{alpha_u8:02x}")
        } else {
            raw_col.to_string()
        };
        out.push(AiCanvasDrawCmd::Circle {
            cx: x,
            cy: y,
            r,
            color: tinted,
            filled: true,
            stroke_width: 1.0,
        });
    }
}
