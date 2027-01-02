use super::*;

/// Returns `true` when `raw` looks like a line-oriented OpenUI-Lang program (`ident = Component(...)`) rather than JSON.
///
/// # Arguments
///
/// - `&str` - Raw payload text (optionally wrapped in Markdown fences).
///
/// # Returns
///
/// - `bool` - `true` when the first meaningful line is an OpenUI-Lang assignment statement.
#[must_use]
pub(crate) fn looks_like_ai_openui(raw: &str) -> bool {
    let body: String = strip_openui_fence(raw);
    for line in body.lines() {
        let trimmed: &str = line.trim();
        if trimmed.is_empty() || trimmed.starts_with("//") || trimmed.starts_with('#') {
            continue;
        }
        if trimmed.starts_with('{') || trimmed.starts_with('[') {
            return false;
        }
        if let Some((lhs, rhs)) = trimmed.split_once('=') {
            let lhs_trim: &str = lhs.trim();
            let rhs_trim: &str = rhs.trim();
            let valid_ident: bool = !lhs_trim.is_empty()
                && lhs_trim
                    .chars()
                    .enumerate()
                    .all(|(idx, ch): (usize, char)| {
                        if idx == 0 {
                            ch.is_ascii_alphabetic() || ch == '_'
                        } else {
                            ch.is_ascii_alphanumeric() || ch == '_'
                        }
                    });
            return valid_ident && !rhs_trim.is_empty();
        }
        return false;
    }
    false
}

/// Strips an optional outer Markdown code fence (for example ` ```euv-ui ... ``` `) from an OpenUI-Lang buffer.
///
/// # Arguments
///
/// - `&str` - Raw LLM output text.
///
/// # Returns
///
/// - `String` - Unfenced OpenUI-Lang source text.
#[must_use]
pub(crate) fn strip_openui_fence(raw: &str) -> String {
    let trimmed: &str = raw.trim();
    if let Some(pos) = trimmed.find(AI_DYNAMIC_FENCE_PREFIX) {
        let after: &str = &trimmed[pos + AI_DYNAMIC_FENCE_PREFIX.len()..];
        let body: &str = match after.find('\n') {
            Some(nl) => &after[nl + 1..],
            None => return String::new(),
        };
        let inner: &str = match body.find(AI_DYNAMIC_FENCE_PREFIX) {
            Some(close) => &body[..close],
            None => body,
        };
        return inner.trim().to_string();
    }
    trimmed.to_string()
}

/// Tokenizes one balanced OpenUI-Lang statement into [`AiOpenUiToken`] items.
///
/// # Arguments
///
/// - `&str` - Balanced OpenUI-Lang statement source.
///
/// # Returns
///
/// - `Result<Vec<AiOpenUiToken>, String>` - Token stream or syntax diagnostic.
pub(crate) fn tokenize_ai_openui_statement(input: &str) -> Result<Vec<AiOpenUiToken>, String> {
    let bytes: &[u8] = input.as_bytes();
    let len: usize = bytes.len();
    let mut i: usize = 0;
    let mut out: Vec<AiOpenUiToken> = Vec::new();
    while i < len {
        let b: u8 = bytes[i];
        if b.is_ascii_whitespace() {
            i += 1;
            continue;
        }
        if b == b'/' && i + 1 < len && bytes[i + 1] == b'/' {
            break;
        }
        match b {
            b'=' => {
                out.push(AiOpenUiToken::Equals);
                i += 1;
            }
            b'(' => {
                out.push(AiOpenUiToken::LParen);
                i += 1;
            }
            b')' => {
                out.push(AiOpenUiToken::RParen);
                i += 1;
            }
            b'[' => {
                out.push(AiOpenUiToken::LBracket);
                i += 1;
            }
            b']' => {
                out.push(AiOpenUiToken::RBracket);
                i += 1;
            }
            b'{' => {
                out.push(AiOpenUiToken::LBrace);
                i += 1;
            }
            b'}' => {
                out.push(AiOpenUiToken::RBrace);
                i += 1;
            }
            b',' => {
                out.push(AiOpenUiToken::Comma);
                i += 1;
            }
            b':' => {
                out.push(AiOpenUiToken::Colon);
                i += 1;
            }
            b'"' | b'\'' => {
                let quote: u8 = b;
                if bytes[i..].starts_with(AI_OPENUI_TRIPLE_QUOTE) {
                    i += 3;
                    let mut buf: String = String::new();
                    let mut closed: bool = false;
                    while i < len {
                        if bytes[i..].starts_with(AI_OPENUI_TRIPLE_QUOTE) {
                            closed = true;
                            i += 3;
                            break;
                        }
                        let Some(ch) = input[i..].chars().next() else {
                            break;
                        };
                        buf.push(ch);
                        i += ch.len_utf8();
                    }
                    if !closed {
                        return Err(AI_OPENUI_ERR_TRIPLE_STR.to_string());
                    }
                    out.push(AiOpenUiToken::String(buf));
                    continue;
                }
                i += 1;
                let mut buf: String = String::new();
                let mut closed: bool = false;
                while i < len {
                    let ch_b: u8 = bytes[i];
                    if ch_b == b'\\' && i + 1 < len {
                        i += 1;
                        match bytes[i] {
                            b'n' => {
                                buf.push('\n');
                                i += 1;
                            }
                            b'r' => {
                                buf.push('\r');
                                i += 1;
                            }
                            b't' => {
                                buf.push('\t');
                                i += 1;
                            }
                            b'\\' => {
                                buf.push('\\');
                                i += 1;
                            }
                            b'"' => {
                                buf.push('"');
                                i += 1;
                            }
                            b'\'' => {
                                buf.push('\'');
                                i += 1;
                            }
                            _ => {
                                let Some(escaped_ch) = input[i..].chars().next() else {
                                    break;
                                };
                                buf.push(escaped_ch);
                                i += escaped_ch.len_utf8();
                            }
                        }
                        continue;
                    }
                    if ch_b == quote {
                        closed = true;
                        i += 1;
                        break;
                    }
                    let Some(ch) = input[i..].chars().next() else {
                        break;
                    };
                    buf.push(ch);
                    i += ch.len_utf8();
                }
                if !closed {
                    return Err(AI_OPENUI_ERR_STR.to_string());
                }
                out.push(AiOpenUiToken::String(buf));
            }
            b'@' => {
                i += 1;
                let start: usize = i;
                while i < len
                    && (bytes[i].is_ascii_alphanumeric() || bytes[i] == b'_' || bytes[i] == b'-')
                {
                    i += 1;
                }
                let action_name: &str = &input[start..i];
                if action_name.is_empty() {
                    return Err(AI_OPENUI_ERR_ACTION.to_string());
                }
                out.push(AiOpenUiToken::Action(action_name.to_string()));
            }
            b'-' | b'0'..=b'9' => {
                let start: usize = i;
                if b == b'-' {
                    i += 1;
                }
                let mut saw_digit: bool = false;
                while i < len && bytes[i].is_ascii_digit() {
                    saw_digit = true;
                    i += 1;
                }
                if i < len && bytes[i] == b'.' {
                    i += 1;
                    while i < len && bytes[i].is_ascii_digit() {
                        saw_digit = true;
                        i += 1;
                    }
                }
                if !saw_digit {
                    return Err(AI_OPENUI_ERR_NUM.to_string());
                }
                let val: f64 = input[start..i]
                    .parse::<f64>()
                    .map_err(|_| AI_OPENUI_ERR_NUM.to_string())?;
                out.push(AiOpenUiToken::Number(val));
            }
            c if c.is_ascii_alphabetic() || c == b'_' => {
                let start: usize = i;
                while i < len
                    && (bytes[i].is_ascii_alphanumeric() || bytes[i] == b'_' || bytes[i] == b'-')
                {
                    i += 1;
                }
                let ident: &str = &input[start..i];
                match ident {
                    AI_OPENUI_KW_TRUE => out.push(AiOpenUiToken::Bool(true)),
                    AI_OPENUI_KW_FALSE => out.push(AiOpenUiToken::Bool(false)),
                    AI_OPENUI_KW_NULL => out.push(AiOpenUiToken::Null),
                    _ => out.push(AiOpenUiToken::Ident(ident.to_string())),
                }
            }
            other => {
                return Err(format!("unexpected character `{}`", other as char));
            }
        }
    }
    Ok(out)
}

/// Salvages completed elements inside an unclosed in-flight OpenUI-Lang statement for progressive streaming.
///
/// # Arguments
///
/// - `&str` - Unclosed OpenUI-Lang statement buffer.
///
/// # Returns
///
/// - `Option<String>` - Balanced statement suitable for progressive rendering, or `None`.
#[must_use]
pub(crate) fn salvage_streaming_ai_openui_stmt(raw: &str) -> Option<String> {
    let bytes: &[u8] = raw.as_bytes();
    let mut stack: Vec<(char, usize)> = Vec::new();
    let mut in_triple: bool = false;
    let mut in_quote: Option<u8> = None;
    let mut escaped: bool = false;
    let mut last_safe_comma: Option<(usize, Vec<char>)> = None;
    let mut i: usize = 0;
    while i < bytes.len() {
        let b: u8 = bytes[i];
        if in_triple {
            if bytes[i..].starts_with(AI_OPENUI_TRIPLE_QUOTE) {
                in_triple = false;
                i += 3;
                continue;
            }
            i += 1;
            continue;
        }
        if let Some(q) = in_quote {
            if escaped {
                escaped = false;
            } else if b == b'\\' {
                escaped = true;
            } else if b == q {
                in_quote = None;
            }
            i += 1;
            continue;
        }
        if bytes[i..].starts_with(AI_OPENUI_TRIPLE_QUOTE) {
            in_triple = true;
            i += 3;
            continue;
        }
        match b {
            b'"' | b'\'' => in_quote = Some(b),
            b'(' => stack.push((')', i)),
            b'[' => stack.push((']', i)),
            b'{' => stack.push(('}', i)),
            b')' | b']' | b'}' => {
                let _: Option<(char, usize)> = stack.pop();
            }
            b',' if !stack.is_empty() => {
                let closers: Vec<char> = stack.iter().map(|(c, _): &(char, usize)| *c).collect();
                last_safe_comma = Some((i, closers));
            }
            _ => {}
        }
        i += 1;
    }
    if let Some((comma_idx, closers)) = last_safe_comma {
        let mut out: String = raw[..comma_idx].trim_end().to_string();
        for closer in closers.into_iter().rev() {
            out.push(closer);
        }
        return Some(out);
    }
    if !in_triple && in_quote.is_none() && !stack.is_empty() {
        let mut out: String = raw.trim_end().to_string();
        while out.ends_with(',') || out.ends_with(':') {
            let _: Option<char> = out.pop();
            out = out.trim_end().to_string();
        }
        for (closer, _) in stack.into_iter().rev() {
            out.push(closer);
        }
        return Some(out);
    }
    None
}

/// Feeds one OpenUI-Lang source line into a running statement scanner, returning a completed balanced statement when delimiter depth returns to zero.
///
/// # Arguments
///
/// - `&str` - Single source line without trailing newline.
/// - `&mut String` - Running statement accumulator.
/// - `&mut Vec<char>` - Running open delimiter stack.
/// - `&mut bool` - Running triple-quoted literal state.
/// - `&mut Option<char>` - Running single/double quote state.
/// - `&mut bool` - Running backslash escape state.
///
/// # Returns
///
/// - `Option<String>` - Completed balanced statement when ready.
pub(crate) fn feed_ai_openui_line(
    line: &str,
    cur: &mut String,
    delim_stack: &mut Vec<char>,
    in_triple: &mut bool,
    in_quote: &mut Option<char>,
    escaped: &mut bool,
) -> Option<String> {
    let trimmed: &str = line.trim();
    if !*in_triple
        && cur.is_empty()
        && (trimmed.is_empty() || trimmed.starts_with("//") || trimmed.starts_with('#'))
    {
        return None;
    }
    if !cur.is_empty() {
        if *in_triple {
            cur.push('\n');
        } else {
            cur.push(' ');
        }
    }
    let slice: &str = if *in_triple { line } else { trimmed };
    cur.push_str(slice);
    let bytes: &[u8] = slice.as_bytes();
    let mut idx: usize = 0;
    while idx < bytes.len() {
        let b: u8 = bytes[idx];
        if *in_triple {
            if bytes[idx..].starts_with(AI_OPENUI_TRIPLE_QUOTE) {
                *in_triple = false;
                idx += 3;
                continue;
            }
            idx += 1;
            continue;
        }
        if let Some(q) = *in_quote {
            if *escaped {
                *escaped = false;
            } else if b == b'\\' {
                *escaped = true;
            } else if b == q as u8 {
                *in_quote = None;
            }
            idx += 1;
            continue;
        }
        if b == b'/' && idx + 1 < bytes.len() && bytes[idx + 1] == b'/' {
            break;
        }
        if bytes[idx..].starts_with(AI_OPENUI_TRIPLE_QUOTE) {
            *in_triple = true;
            idx += 3;
            continue;
        }
        match b {
            b'"' | b'\'' => *in_quote = Some(b as char),
            b'(' => delim_stack.push(')'),
            b'[' => delim_stack.push(']'),
            b'{' => delim_stack.push('}'),
            b')' | b']' | b'}' => {
                let _: Option<char> = delim_stack.pop();
            }
            _ => {}
        }
        idx += 1;
    }
    if !*in_triple && in_quote.is_none() && delim_stack.is_empty() {
        let stmt: String = cur.trim().to_string();
        cur.clear();
        if !stmt.is_empty() {
            return Some(stmt);
        }
    }
    None
}

/// Splits raw OpenUI-Lang text into balanced logical statements, preserving multiline triple-quoted scripts.
///
/// # Arguments
///
/// - `&str` - Raw OpenUI-Lang source text.
/// - `bool` - When `true`, salvages partial trailing statements for live streaming.
///
/// # Returns
///
/// - `Vec<String>` - Balanced logical statements.
pub(crate) fn split_ai_openui_statements(raw: &str, streaming: bool) -> Vec<String> {
    let mut statements: Vec<String> = Vec::new();
    let mut cur: String = String::new();
    let mut delim_stack: Vec<char> = Vec::new();
    let mut in_triple: bool = false;
    let mut in_quote: Option<char> = None;
    let mut escaped: bool = false;
    for line in raw.lines() {
        if let Some(stmt) = feed_ai_openui_line(
            line,
            &mut cur,
            &mut delim_stack,
            &mut in_triple,
            &mut in_quote,
            &mut escaped,
        ) {
            statements.push(stmt);
        }
    }
    if streaming
        && !cur.trim().is_empty()
        && let Some(salvaged) = salvage_streaming_ai_openui_stmt(&cur)
    {
        statements.push(salvaged);
    }
    statements
}

/// Parses one balanced OpenUI-Lang statement and merges its hoisted binding or script into `prog`.
///
/// # Arguments
///
/// - `&mut AiOpenUiProgram` - Target hoisted program updated in place.
/// - `&str` - Balanced OpenUI-Lang statement text.
/// - `bool` - Suppresses non-fatal parse diagnostics when `true`.
pub(crate) fn parse_and_insert_ai_openui_statement(
    prog: &mut AiOpenUiProgram,
    stmt: &str,
    streaming: bool,
) {
    let tokens: Vec<AiOpenUiToken> = match tokenize_ai_openui_statement(stmt) {
        Ok(toks) => toks,
        Err(err) => {
            if !streaming {
                prog.problems.push(err);
            }
            return;
        }
    };
    if tokens.len() < 3 {
        return;
    }
    let AiOpenUiToken::Ident(lhs_name) = &tokens[0] else {
        return;
    };
    if tokens[1] != AiOpenUiToken::Equals {
        return;
    }
    let mut cursor: AiOpenUiCursor<'_> = AiOpenUiCursor {
        tokens: &tokens[2..],
        pos: 0,
    };
    match cursor.parse_expr() {
        Ok(expr) => {
            let name: String = lhs_name.clone();
            if let AiOpenUiExpr::Call {
                name: call_name,
                args,
            } = &expr
                && call_name.eq_ignore_ascii_case(AI_OPENUI_KW_SCRIPT)
                && let Some(AiOpenUiExpr::String(code)) = args.first()
            {
                let _: Option<String> = prog.scripts.insert(name.clone(), code.clone());
            } else {
                let is_meta: bool = name.eq_ignore_ascii_case(AI_OPENUI_KW_STATE)
                    || name.eq_ignore_ascii_case(AI_OPENUI_KW_TITLE)
                    || name.eq_ignore_ascii_case(AI_OPENUI_KW_SUBTITLE)
                    || name.eq_ignore_ascii_case(AI_OPENUI_KW_ON_MOUNT);
                if !is_meta && (prog.entry_ident.is_empty() || name == AI_OPENUI_ROOT_IDENT) {
                    prog.entry_ident = name.clone();
                }
                let _: Option<AiOpenUiExpr> = prog.bindings.insert(name, expr);
            }
        }
        Err(err) => {
            if !streaming {
                prog.problems.push(err);
            }
        }
    }
}

/// Parses an OpenUI-Lang source string into a hoisted [`AiOpenUiProgram`].
///
/// # Arguments
///
/// - `&str` - Raw or fenced OpenUI-Lang source.
/// - `bool` - Enables progressive streaming tolerance when `true`.
///
/// # Returns
///
/// - `AiOpenUiProgram` - Hoisted AST bindings and diagnostics.
#[must_use]
pub(crate) fn parse_ai_openui_program(raw: &str, streaming: bool) -> AiOpenUiProgram {
    let body: String = strip_openui_fence(raw);
    let mut prog: AiOpenUiProgram = AiOpenUiProgram::default();
    let statements: Vec<String> = split_ai_openui_statements(&body, streaming);
    for stmt in statements {
        parse_and_insert_ai_openui_statement(&mut prog, &stmt, streaming);
    }
    prog
}

/// Lowers an already-parsed [`AiOpenUiProgram`] into a validated [`AiDynamicSpec`].
///
/// # Arguments
///
/// - `&AiOpenUiProgram` - Hoisted OpenUI-Lang AST program.
///
/// # Returns
///
/// - `Result<AiDynamicSpec, AiDynamicParseError>` - Validated native specification or parse error.
pub(crate) fn compile_ai_openui_program_to_spec(
    prog: &AiOpenUiProgram,
) -> Result<AiDynamicSpec, AiDynamicParseError> {
    if prog.entry_ident.is_empty() {
        return Err(AiDynamicParseError::InvalidSpec(
            AI_OPENUI_ERR_EMPTY.to_string(),
        ));
    }
    let mut ctx: AiOpenUiCompileCtx = AiOpenUiCompileCtx {
        bindings: prog.bindings.clone(),
        scripts: prog.scripts.clone(),
        handlers: BTreeMap::new(),
        next_handler_id: 1,
    };
    let mut initial_state: AiDynamicStateMap = AiDynamicStateMap::new();
    if let Some(state_expr) = ctx.bindings.get(AI_OPENUI_KW_STATE).cloned()
        && let Value::Object(map) = ctx.expr_to_json(&state_expr, 0)
    {
        for (k, v) in map {
            let _: Option<Value> = initial_state.insert(k, v);
        }
    }
    let title: String = ctx
        .bindings
        .get(AI_OPENUI_KW_TITLE)
        .cloned()
        .and_then(|e: AiOpenUiExpr| ctx.resolve_string(&e, 0))
        .unwrap_or_default();
    let subtitle: String = ctx
        .bindings
        .get(AI_OPENUI_KW_SUBTITLE)
        .cloned()
        .and_then(|e: AiOpenUiExpr| ctx.resolve_string(&e, 0))
        .unwrap_or_default();
    let mut on_mount: Vec<AiDynamicOp> = Vec::new();
    if let Some(mount_code) = ctx.scripts.get(AI_OPENUI_KW_ON_MOUNT).cloned() {
        on_mount.push(AiDynamicOp::RunScript { code: mount_code });
    } else if let Some(mount_expr) = ctx.bindings.get(AI_OPENUI_KW_ON_MOUNT).cloned()
        && let Some(op) = ctx.compile_action_op(&mount_expr, 0)
    {
        on_mount.push(op);
    }
    for (script_name, script_code) in ctx.scripts.clone().into_iter() {
        let _: Option<Vec<AiDynamicOp>> = ctx.handlers.insert(
            script_name,
            vec![AiDynamicOp::RunScript { code: script_code }],
        );
    }
    let Some(entry_expr) = ctx.bindings.get(&prog.entry_ident).cloned() else {
        return Err(AiDynamicParseError::InvalidSpec(
            AI_OPENUI_ERR_EMPTY.to_string(),
        ));
    };
    let Some(root) = ctx.compile_node(&entry_expr, 0) else {
        return Err(AiDynamicParseError::InvalidSpec(
            AI_OPENUI_ERR_EMPTY.to_string(),
        ));
    };
    let mut spec: AiDynamicSpec = AiDynamicSpec::new(
        AI_DYNAMIC_SCHEMA_VERSION,
        title,
        subtitle,
        initial_state,
        root,
    );
    let _: &mut AiDynamicSpec = spec.set_handlers(ctx.handlers).set_on_mount(on_mount);
    let mut partition_nodes: usize = 0;
    let mut total_nodes: usize = 0;
    validate_ai_dynamic_node(spec.get_root(), 1, &mut partition_nodes, &mut total_nodes)?;
    Ok(spec)
}

/// Compiles a zero-JSON OpenUI-Lang program into a validated [`AiDynamicSpec`].
///
/// # Arguments
///
/// - `&str` - Raw or fenced OpenUI-Lang source.
/// - `bool` - Enables progressive streaming tolerance when `true`.
///
/// # Returns
///
/// - `Result<AiDynamicSpec, AiDynamicParseError>` - Validated native specification or parse error.
pub(crate) fn compile_ai_openui_to_spec(
    raw: &str,
    streaming: bool,
) -> Result<AiDynamicSpec, AiDynamicParseError> {
    let prog: AiOpenUiProgram = parse_ai_openui_program(raw, streaming);
    compile_ai_openui_program_to_spec(&prog)
}

/// Returns `true` when `raw` contains a structurally balanced JSON root object with closed strings and braces.
///
/// # Arguments
///
/// - `&str` - Raw or fenced JSON candidate text.
///
/// # Returns
///
/// - `bool` - `true` when root braces are closed and no string literal remains open.
#[must_use]
pub(crate) fn is_json_structurally_balanced(raw: &str) -> bool {
    let trimmed: &str = raw.trim();
    let body: &str = if let Some(pos) = trimmed.find(AI_DYNAMIC_FENCE_PREFIX) {
        let after: &str = &trimmed[pos + AI_DYNAMIC_FENCE_PREFIX.len()..];
        let Some(nl) = after.find('\n') else {
            return false;
        };
        let rest: &str = &after[nl + 1..];
        match rest.find(AI_DYNAMIC_FENCE_PREFIX) {
            Some(close) => rest[..close].trim(),
            None => rest.trim(),
        }
    } else {
        trimmed
    };
    let Some(first_brace) = body.find('{') else {
        return false;
    };
    let mut depth: usize = 0;
    let mut in_string: bool = false;
    let mut escaped: bool = false;
    let mut closed_root: bool = false;
    for b in body[first_brace..].bytes() {
        if in_string {
            if escaped {
                escaped = false;
            } else if b == b'\\' {
                escaped = true;
            } else if b == b'"' {
                in_string = false;
            }
            continue;
        }
        match b {
            b'"' => in_string = true,
            b'{' => depth += 1,
            b'}' => {
                if depth == 0 {
                    return false;
                }
                depth -= 1;
                if depth == 0 {
                    closed_root = true;
                    break;
                }
            }
            _ => {}
        }
    }
    closed_root && !in_string && depth == 0
}
