use super::*;

/// Skips ASCII whitespace characters in `chars` starting at `*pos`.
///
/// # Arguments
///
/// - `&[char]` - Source character slice.
/// - `&mut usize` - Mutable cursor position.
fn skip_math_ws(chars: &[char], pos: &mut usize) {
    while *pos < chars.len() && chars[*pos].is_whitespace() {
        *pos += 1;
    }
}

/// Reads an alphabetic LaTeX command name following a backslash.
///
/// # Arguments
///
/// - `&[char]` - Source character slice.
/// - `&mut usize` - Cursor positioned immediately after `\\`.
///
/// # Returns
///
/// - `String` - Parsed command identifier (or single escaped non-letter character).
fn read_latex_command(chars: &[char], pos: &mut usize) -> String {
    let mut name: String = String::new();
    if *pos < chars.len() && !chars[*pos].is_ascii_alphabetic() {
        name.push(chars[*pos]);
        *pos += 1;
        return name;
    }
    while *pos < chars.len() && chars[*pos].is_ascii_alphabetic() {
        name.push(chars[*pos]);
        *pos += 1;
    }
    name
}

/// Reads the raw text content inside `{...}` braces without interpreting math commands.
///
/// # Arguments
///
/// - `&[char]` - Source character slice.
/// - `&mut usize` - Mutable cursor positioned at or before `{`.
///
/// # Returns
///
/// - `String` - Extracted raw text inside braces (empty when missing).
fn read_raw_brace_text(chars: &[char], pos: &mut usize) -> String {
    skip_math_ws(chars, pos);
    if *pos >= chars.len() || chars[*pos] != '{' {
        return String::new();
    }
    *pos += 1;
    let mut depth: usize = 1;
    let mut out: String = String::new();
    while *pos < chars.len() && depth > 0 {
        let ch: char = chars[*pos];
        *pos += 1;
        if ch == '{' {
            depth += 1;
            out.push(ch);
        } else if ch == '}' {
            depth -= 1;
            if depth > 0 {
                out.push(ch);
            }
        } else {
            out.push(ch);
        }
    }
    out
}

/// Maps a LaTeX bracket token string to `MathBracketKind`.
///
/// # Arguments
///
/// - `&str` - Bracket token (e.g. `"("`, `"["`, `"{"`, `"|"`, `"\\|"`, `"."`).
///
/// # Returns
///
/// - `MathBracketKind` - Matching vector delimiter kind.
fn bracket_from_token(tok: &str) -> MathBracketKind {
    match tok {
        "(" | ")" => MathBracketKind::Paren,
        "[" | "]" => MathBracketKind::Bracket,
        "{" | "}" => MathBracketKind::Brace,
        "|" => MathBracketKind::Pipe,
        "||" => MathBracketKind::DoublePipe,
        _ => MathBracketKind::Plain,
    }
}

/// Reads a single delimiter token following `\left` or `\right`.
///
/// # Arguments
///
/// - `&[char]` - Source character slice.
/// - `&mut usize` - Mutable cursor position.
///
/// # Returns
///
/// - `MathBracketKind` - Parsed delimiter style.
fn parse_delimiter_token(chars: &[char], pos: &mut usize) -> MathBracketKind {
    skip_math_ws(chars, pos);
    if *pos >= chars.len() {
        return MathBracketKind::Plain;
    }
    if chars[*pos] == '\\' {
        *pos += 1;
        let cmd: String = read_latex_command(chars, pos);
        if cmd == "{" || cmd == "}" {
            return MathBracketKind::Brace;
        }
        if cmd == "|" {
            return MathBracketKind::DoublePipe;
        }
        return MathBracketKind::Plain;
    }
    let ch: char = chars[*pos];
    *pos += 1;
    let mut buf: [u8; 4] = [0; 4];
    let slice: &str = ch.encode_utf8(&mut buf);
    bracket_from_token(slice)
}

/// Maps a LaTeX matrix/cases environment name to `(left_bracket, optional_right_bracket)`.
///
/// # Arguments
///
/// - `&str` - Environment identifier inside `\begin{...}`.
///
/// # Returns
///
/// - `(MathBracketKind, Option<MathBracketKind>)` - Left bracket and optional asymmetric right bracket.
fn matrix_brackets_for_env(env: &str) -> (MathBracketKind, Option<MathBracketKind>) {
    if env == MATH_ENV_PMATRIX {
        (MathBracketKind::Paren, None)
    } else if env == MATH_ENV_BMATRIX {
        (MathBracketKind::Bracket, None)
    } else if env == MATH_ENV_BRACE_MATRIX {
        (MathBracketKind::Brace, None)
    } else if env == MATH_ENV_VMATRIX {
        (MathBracketKind::Pipe, None)
    } else if env == MATH_ENV_DOUBLE_VMATRIX {
        (MathBracketKind::DoublePipe, None)
    } else if env == MATH_ENV_CASES {
        (MathBracketKind::Brace, Some(MathBracketKind::Plain))
    } else {
        (MathBracketKind::Plain, None)
    }
}

/// Splits raw matrix environment body into `\\`-delimited rows and `&`-delimited cell ASTs.
///
/// # Arguments
///
/// - `&str` - Raw inner body between `\begin{env}` and `\end{env}`.
///
/// # Returns
///
/// - `Vec<Vec<MathNode>>` - Parsed 2D grid of cell math nodes.
fn parse_matrix_rows(body: &str) -> Vec<Vec<MathNode>> {
    let chars: Vec<char> = body.chars().collect();
    let mut rows: Vec<Vec<MathNode>> = Vec::new();
    let mut cur_row: Vec<MathNode> = Vec::new();
    let mut cell_buf: String = String::new();
    let mut brace_depth: usize = 0;
    let mut idx: usize = 0;
    while idx < chars.len() {
        let ch: char = chars[idx];
        if ch == '{' {
            brace_depth += 1;
            cell_buf.push(ch);
            idx += 1;
            continue;
        }
        if ch == '}' {
            brace_depth = brace_depth.saturating_sub(1);
            cell_buf.push(ch);
            idx += 1;
            continue;
        }
        if brace_depth == 0 && ch == '&' {
            cur_row.push(parse_latex_math(cell_buf.trim()));
            cell_buf.clear();
            idx += 1;
            continue;
        }
        if brace_depth == 0 && ch == '\\' && idx + 1 < chars.len() && chars[idx + 1] == '\\' {
            cur_row.push(parse_latex_math(cell_buf.trim()));
            cell_buf.clear();
            rows.push(cur_row);
            cur_row = Vec::new();
            idx += 2;
            continue;
        }
        cell_buf.push(ch);
        idx += 1;
    }
    if !cell_buf.trim().is_empty() || !cur_row.is_empty() {
        cur_row.push(parse_latex_math(cell_buf.trim()));
        rows.push(cur_row);
    }
    if rows.is_empty() {
        rows.push(vec![MathNode::Text(String::new())]);
    }
    rows
}

/// Reads raw environment contents up to the matching `\end{env_name}` (depth-balanced).
///
/// # Arguments
///
/// - `&[char]` - Source character slice.
/// - `&mut usize` - Mutable cursor positioned immediately after `\begin{env}`.
/// - `&str` - Opened environment name.
///
/// # Returns
///
/// - `String` - Raw environment inner body.
fn read_environment_body(chars: &[char], pos: &mut usize, env_name: &str) -> String {
    let mut depth: usize = 1;
    let mut body: String = String::new();
    while *pos < chars.len() && depth > 0 {
        if chars[*pos] == '\\' {
            let save: usize = *pos;
            *pos += 1;
            let cmd: String = read_latex_command(chars, pos);
            if cmd == MATH_CMD_BEGIN {
                let inner_env: String = read_raw_brace_text(chars, pos);
                if inner_env == env_name {
                    depth += 1;
                }
                let slice: String = chars[save..*pos].iter().collect();
                body.push_str(slice.as_str());
                continue;
            }
            if cmd == MATH_CMD_END {
                let inner_env: String = read_raw_brace_text(chars, pos);
                if inner_env == env_name {
                    depth -= 1;
                    if depth == 0 {
                        break;
                    }
                }
                let slice: String = chars[save..*pos].iter().collect();
                body.push_str(slice.as_str());
                continue;
            }
            let slice: String = chars[save..*pos].iter().collect();
            body.push_str(slice.as_str());
            continue;
        }
        body.push(chars[*pos]);
        *pos += 1;
    }
    body
}

/// Parses a single required brace group or single atom argument for `\frac`, `\sqrt`, `^`, or `_`.
///
/// # Arguments
///
/// - `&[char]` - Source character slice.
/// - `&mut usize` - Mutable cursor position.
///
/// # Returns
///
/// - `MathNode` - Parsed argument node.
fn parse_math_arg(chars: &[char], pos: &mut usize) -> MathNode {
    skip_math_ws(chars, pos);
    if *pos >= chars.len() {
        return MathNode::Group(Vec::new());
    }
    if chars[*pos] == '{' {
        *pos += 1;
        let inner: MathNode = parse_math_sequence(chars, pos, Some('}'), false);
        if *pos < chars.len() && chars[*pos] == '}' {
            *pos += 1;
        }
        return inner;
    }
    parse_math_atom(chars, pos)
}

/// Parses an optional `[...]` bracket argument (used by `\sqrt[n]{x}`).
///
/// # Arguments
///
/// - `&[char]` - Source character slice.
/// - `&mut usize` - Mutable cursor position.
///
/// # Returns
///
/// - `Option<MathNode>` - Parsed optional bracket argument if present.
fn parse_optional_bracket_arg(chars: &[char], pos: &mut usize) -> Option<MathNode> {
    skip_math_ws(chars, pos);
    if *pos >= chars.len() || chars[*pos] != '[' {
        return None;
    }
    *pos += 1;
    let inner: MathNode = parse_math_sequence(chars, pos, Some(']'), false);
    if *pos < chars.len() && chars[*pos] == ']' {
        *pos += 1;
    }
    Some(inner)
}

/// Maps a LaTeX operator command name to `MathOperatorKind` when applicable.
///
/// # Arguments
///
/// - `&str` - LaTeX command name without leading backslash.
///
/// # Returns
///
/// - `Option<MathOperatorKind>` - Matching large operator kind.
fn operator_kind_for_cmd(cmd: &str) -> Option<MathOperatorKind> {
    if cmd == MATH_CMD_SUM {
        Some(MathOperatorKind::Sum)
    } else if cmd == MATH_CMD_INT {
        Some(MathOperatorKind::Integral)
    } else if cmd == MATH_CMD_IINT {
        Some(MathOperatorKind::DoubleIntegral)
    } else if cmd == MATH_CMD_OINT {
        Some(MathOperatorKind::ContourIntegral)
    } else if cmd == MATH_CMD_PROD {
        Some(MathOperatorKind::Product)
    } else if cmd == MATH_CMD_LIM {
        Some(MathOperatorKind::Limit)
    } else {
        None
    }
}

/// Resolves a LaTeX command name into a Unicode symbol string from `MATH_SYMBOL_TABLE`.
///
/// # Arguments
///
/// - `&str` - LaTeX command name without leading backslash.
///
/// # Returns
///
/// - `Option<&'static str>` - Matching Unicode symbol string.
fn lookup_math_symbol(cmd: &str) -> Option<&'static str> {
    for (key, glyph) in MATH_SYMBOL_TABLE.iter() {
        if *key == cmd {
            return Some(*glyph);
        }
    }
    None
}

/// Resolves a blackboard bold uppercase character (`R`, `N`, `Z`, `Q`, `C`, `E`, `P`).
///
/// # Arguments
///
/// - `&str` - Raw argument inside `\mathbb{...}`.
///
/// # Returns
///
/// - `String` - Mapped Unicode blackboard symbol or fallback text.
fn resolve_blackboard_symbol(raw: &str) -> String {
    let trimmed: &str = raw.trim();
    for (key, glyph) in MATH_BLACKBOARD_TABLE.iter() {
        if *key == trimmed {
            return (*glyph).to_string();
        }
    }
    trimmed.to_string()
}

/// Parses a single primary math atom (group, command, number, identifier, or symbol) without trailing scripts.
///
/// # Arguments
///
/// - `&[char]` - Source character slice.
/// - `&mut usize` - Mutable cursor position.
///
/// # Returns
///
/// - `MathNode` - Parsed base math atom.
fn parse_math_atom(chars: &[char], pos: &mut usize) -> MathNode {
    skip_math_ws(chars, pos);
    if *pos >= chars.len() {
        return MathNode::Group(Vec::new());
    }
    let ch: char = chars[*pos];
    if ch == '{' {
        *pos += 1;
        let inner: MathNode = parse_math_sequence(chars, pos, Some('}'), false);
        if *pos < chars.len() && chars[*pos] == '}' {
            *pos += 1;
        }
        return inner;
    }
    if ch == '\\' {
        *pos += 1;
        let cmd: String = read_latex_command(chars, pos);
        if cmd == MATH_CMD_FRAC || cmd == MATH_CMD_DFRAC || cmd == MATH_CMD_TFRAC {
            let num: MathNode = parse_math_arg(chars, pos);
            let den: MathNode = parse_math_arg(chars, pos);
            return MathNode::Fraction {
                numerator: Box::new(num),
                denominator: Box::new(den),
            };
        }
        if cmd == MATH_CMD_SQRT {
            let idx_arg: Option<MathNode> = parse_optional_bracket_arg(chars, pos);
            let rad: MathNode = parse_math_arg(chars, pos);
            return MathNode::Sqrt {
                index: idx_arg.map(Box::new),
                radicand: Box::new(rad),
            };
        }
        if cmd == MATH_CMD_BEGIN {
            let env_name: String = read_raw_brace_text(chars, pos);
            let body: String = read_environment_body(chars, pos, env_name.as_str());
            let (left_b, right_b): (MathBracketKind, Option<MathBracketKind>) =
                matrix_brackets_for_env(env_name.as_str());
            let rows: Vec<Vec<MathNode>> = parse_matrix_rows(body.as_str());
            return MathNode::Matrix {
                bracket: left_b,
                right_bracket: right_b,
                rows,
            };
        }
        if cmd == MATH_CMD_LEFT {
            let left_b: MathBracketKind = parse_delimiter_token(chars, pos);
            let inner: MathNode = parse_math_sequence(chars, pos, None, true);
            let right_b: MathBracketKind = parse_delimiter_token(chars, pos);
            return MathNode::Delimiter {
                left: left_b,
                right: right_b,
                inner: Box::new(inner),
            };
        }
        if cmd == MATH_CMD_TEXT
            || cmd == MATH_CMD_MATHRM
            || cmd == MATH_CMD_MATHBF
            || cmd == MATH_CMD_OPERATORNAME
        {
            let text_val: String = read_raw_brace_text(chars, pos);
            return MathNode::Text(text_val);
        }
        if cmd == MATH_CMD_MATHBB {
            let raw: String = read_raw_brace_text(chars, pos);
            return MathNode::Symbol(resolve_blackboard_symbol(raw.as_str()));
        }
        if let Some(op_kind) = operator_kind_for_cmd(cmd.as_str()) {
            return MathNode::Operator {
                kind: op_kind,
                lower: None,
                upper: None,
            };
        }
        if let Some(glyph) = lookup_math_symbol(cmd.as_str()) {
            return MathNode::Symbol(glyph.to_string());
        }
        if MATH_NAMED_FUNCS.contains(&cmd.as_str()) {
            return MathNode::Text(cmd);
        }
        if cmd == "," || cmd == ";" || cmd == ":" || cmd == " " || cmd == "!" {
            return MathNode::Text(" ".to_string());
        }
        return MathNode::Symbol(cmd);
    }
    if ch.is_ascii_digit() {
        let mut num: String = String::new();
        while *pos < chars.len() && (chars[*pos].is_ascii_digit() || chars[*pos] == '.') {
            num.push(chars[*pos]);
            *pos += 1;
        }
        return MathNode::Number(num);
    }
    if ch.is_ascii_alphabetic() {
        *pos += 1;
        return MathNode::Ident(ch.to_string());
    }
    *pos += 1;
    MathNode::Symbol(ch.to_string())
}

/// Parses an atom together with any attached `^` superscript and `_` subscript modifiers.
///
/// # Arguments
///
/// - `&[char]` - Source character slice.
/// - `&mut usize` - Mutable cursor position.
///
/// # Returns
///
/// - `MathNode` - Atom or structured `SupSub`/`Operator` node with scripts attached.
fn parse_math_atom_with_scripts(chars: &[char], pos: &mut usize) -> MathNode {
    let base: MathNode = parse_math_atom(chars, pos);
    let mut sup: Option<Box<MathNode>> = None;
    let mut sub: Option<Box<MathNode>> = None;
    loop {
        skip_math_ws(chars, pos);
        if *pos >= chars.len() {
            break;
        }
        if chars[*pos] == '^' && sup.is_none() {
            *pos += 1;
            sup = Some(Box::new(parse_math_arg(chars, pos)));
            continue;
        }
        if chars[*pos] == '_' && sub.is_none() {
            *pos += 1;
            sub = Some(Box::new(parse_math_arg(chars, pos)));
            continue;
        }
        break;
    }
    if sup.is_none() && sub.is_none() {
        return base;
    }
    if let MathNode::Operator { kind, .. } = base {
        return MathNode::Operator {
            kind,
            lower: sub,
            upper: sup,
        };
    }
    MathNode::SupSub {
        base: Box::new(base),
        sup,
        sub,
    }
}

/// Checks whether the cursor sits immediately at `\right` and consumes `\right` when matched.
///
/// # Arguments
///
/// - `&[char]` - Source character slice.
/// - `&mut usize` - Mutable cursor position.
///
/// # Returns
///
/// - `bool` - `true` if `\right` was consumed.
fn try_consume_right_cmd(chars: &[char], pos: &mut usize) -> bool {
    if *pos >= chars.len() || chars[*pos] != '\\' {
        return false;
    }
    let save: usize = *pos;
    *pos += 1;
    let cmd: String = read_latex_command(chars, pos);
    if cmd == MATH_CMD_RIGHT {
        true
    } else {
        *pos = save;
        false
    }
}

/// Parses a sequence of math terms until EOF, `stop_char`, or `\right`.
///
/// # Arguments
///
/// - `&[char]` - Source character slice.
/// - `&mut usize` - Mutable cursor position.
/// - `Option<char>` - Optional closing delimiter character (`}` or `]`).
/// - `bool` - When `true`, terminates and consumes `\right`.
///
/// # Returns
///
/// - `MathNode` - Single node or `MathNode::Group`.
fn parse_math_sequence(
    chars: &[char],
    pos: &mut usize,
    stop_char: Option<char>,
    stop_at_right: bool,
) -> MathNode {
    let mut items: Vec<MathNode> = Vec::new();
    loop {
        skip_math_ws(chars, pos);
        if *pos >= chars.len() {
            break;
        }
        if let Some(stop) = stop_char
            && chars[*pos] == stop
        {
            break;
        }
        if stop_at_right && try_consume_right_cmd(chars, pos) {
            break;
        }
        if chars[*pos] == '}' || chars[*pos] == ']' {
            if stop_char.is_none() {
                let ch: char = chars[*pos];
                *pos += 1;
                items.push(MathNode::Symbol(ch.to_string()));
                continue;
            }
            break;
        }
        let item: MathNode = parse_math_atom_with_scripts(chars, pos);
        items.push(item);
    }
    if items.len() == 1 {
        items.pop().unwrap_or(MathNode::Group(Vec::new()))
    } else {
        MathNode::Group(items)
    }
}

/// Parses a LaTeX mathematical expression into a structured `MathNode` AST without panicking on partial or malformed syntax.
///
/// # Arguments
///
/// - `&str` - Raw LaTeX expression (without surrounding `$` or `$$` delimiters).
///
/// # Returns
///
/// - `MathNode` - Structured mathematical AST ready for recursive measurement and vector rendering.
#[must_use]
pub(crate) fn parse_latex_math(input: &str) -> MathNode {
    let trimmed: &str = input.trim();
    if trimmed.is_empty() {
        return MathNode::Group(Vec::new());
    }
    let chars: Vec<char> = trimmed.chars().collect();
    let mut pos: usize = 0;
    parse_math_sequence(&chars, &mut pos, None, false)
}

/// Returns the rendered Unicode glyph label for a `MathOperatorKind`.
///
/// # Arguments
///
/// - `MathOperatorKind` - Operator classification.
///
/// # Returns
///
/// - `&'static str` - Rendered symbol string.
fn operator_glyph(kind: MathOperatorKind) -> &'static str {
    match kind {
        MathOperatorKind::Sum => MATH_GLYPH_SUM,
        MathOperatorKind::Integral => MATH_GLYPH_INT,
        MathOperatorKind::DoubleIntegral => MATH_GLYPH_IINT,
        MathOperatorKind::ContourIntegral => MATH_GLYPH_OINT,
        MathOperatorKind::Product => MATH_GLYPH_PROD,
        MathOperatorKind::Limit => MATH_GLYPH_LIM,
    }
}

/// Computes deterministic horizontal advance width for a math text run.
///
/// # Arguments
///
/// - `&str` - Text string to measure.
/// - `f32` - Logical font size in pixels.
///
/// # Returns
///
/// - `f32` - Estimated advance width (`> 0.0` for non-empty strings).
fn measure_text_advance(text: &str, font_size: f32) -> f32 {
    let mut width: f32 = 0.0;
    for ch in text.chars() {
        let ratio: f32 = if ch.is_ascii() {
            if ch == ' ' {
                0.35
            } else if ch == '.'
                || ch == ','
                || ch == ':'
                || ch == '!'
                || ch == '|'
                || ch == 'i'
                || ch == 'l'
            {
                0.38
            } else {
                MATH_CHAR_WIDTH_RATIO
            }
        } else {
            MATH_WIDE_CHAR_WIDTH_RATIO
        };
        width += font_size * ratio;
    }
    width.max(font_size * 0.35)
}

/// Recursively computes exact `(width, ascent, descent)` bounding metrics for `node` at `font_size`.
///
/// # Arguments
///
/// - `&MathNode` - Structured LaTeX AST node.
/// - `f32` - Logical font size in pixels.
///
/// # Returns
///
/// - `MathBoxMetrics` - Strictly finite baseline-relative bounding metrics.
#[must_use]
pub(crate) fn measure_math_node(node: &MathNode, font_size: f32) -> MathBoxMetrics {
    let safe_font: f32 = font_size.max(MATH_MIN_FONT_SIZE);
    let base_ascent: f32 = safe_font * MATH_ASCENT_RATIO;
    let base_descent: f32 = safe_font * MATH_DESCENT_RATIO;
    let axis: f32 = safe_font * MATH_AXIS_RATIO;
    match node {
        MathNode::Number(val)
        | MathNode::Ident(val)
        | MathNode::Text(val)
        | MathNode::Symbol(val) => {
            if val.is_empty() {
                return MathBoxMetrics::new(0.0, base_ascent, base_descent);
            }
            let width: f32 = measure_text_advance(val.as_str(), safe_font);
            MathBoxMetrics::new(width, base_ascent, base_descent)
        }
        MathNode::Fraction {
            numerator,
            denominator,
        } => {
            let child_font: f32 = (safe_font * MATH_FRAC_SCALE).max(MATH_MIN_FONT_SIZE);
            let num_m: MathBoxMetrics = measure_math_node(numerator, child_font);
            let den_m: MathBoxMetrics = measure_math_node(denominator, child_font);
            let width: f32 = num_m.get_width().max(den_m.get_width()) + MATH_FRAC_PAD_X * 2.0;
            let ascent: f32 = axis + MATH_FRAC_GAP_Y + num_m.total_height();
            let descent: f32 = (MATH_FRAC_GAP_Y + den_m.total_height() - axis).max(base_descent);
            MathBoxMetrics::new(width, ascent, descent)
        }
        MathNode::Sqrt { index, radicand } => {
            let rad_m: MathBoxMetrics = measure_math_node(radicand, safe_font);
            let idx_extra_w: f32 = if let Some(idx_node) = index {
                let idx_font: f32 = (safe_font * MATH_SCRIPT_SCALE).max(MATH_MIN_FONT_SIZE);
                let idx_m: MathBoxMetrics = measure_math_node(idx_node, idx_font);
                (idx_m.get_width() - MATH_SQRT_HOOK_WIDTH * 0.35).max(0.0)
            } else {
                0.0
            };
            let width: f32 =
                idx_extra_w + MATH_SQRT_HOOK_WIDTH + rad_m.get_width() + MATH_SQRT_END_PAD;
            let ascent: f32 = rad_m.get_ascent() + MATH_SQRT_TOP_GAP + MATH_RULE_THICKNESS;
            let descent: f32 = rad_m.get_descent() + 1.0;
            MathBoxMetrics::new(width, ascent, descent)
        }
        MathNode::SupSub { base, sup, sub } => {
            let base_m: MathBoxMetrics = measure_math_node(base, safe_font);
            let script_font: f32 = (safe_font * MATH_SCRIPT_SCALE).max(MATH_MIN_FONT_SIZE);
            let sup_m: Option<MathBoxMetrics> = sup
                .as_deref()
                .map(|node_item: &MathNode| measure_math_node(node_item, script_font));
            let sub_m: Option<MathBoxMetrics> = sub
                .as_deref()
                .map(|node_item: &MathNode| measure_math_node(node_item, script_font));
            let script_w: f32 = sup_m
                .map_or(0.0, |m: MathBoxMetrics| m.get_width())
                .max(sub_m.map_or(0.0, |m: MathBoxMetrics| m.get_width()));
            let mid_shift: f32 = safe_font * 0.32;
            let mut ascent: f32 = base_m.get_ascent();
            let mut descent: f32 = base_m.get_descent();
            let sup_bottom_above_base: f32 = if let Some(sm) = sup_m {
                let sup_base_shift: f32 = (base_m.get_ascent() * 0.65)
                    .max(mid_shift + MATH_SCRIPT_GAP_Y * 0.5 + sm.get_descent());
                ascent = ascent.max(sup_base_shift + sm.get_ascent());
                sup_base_shift - sm.get_descent()
            } else {
                0.0
            };
            if let Some(sub_metrics) = sub_m {
                let min_sub_top_below: f32 = if sup_m.is_some() {
                    MATH_SCRIPT_GAP_Y - sup_bottom_above_base
                } else {
                    base_m.get_descent() * 0.35 - sub_metrics.get_ascent() * 0.4
                };
                let sub_base_shift: f32 = (base_m.get_descent() * 0.5
                    + sub_metrics.get_ascent() * 0.5)
                    .max(min_sub_top_below + sub_metrics.get_ascent());
                descent = descent.max(sub_base_shift + sub_metrics.get_descent());
            }
            let width: f32 = base_m.get_width() + MATH_SCRIPT_GAP_X + script_w;
            MathBoxMetrics::new(width, ascent, descent)
        }
        MathNode::Operator { kind, lower, upper } => {
            let op_font: f32 = if *kind == MathOperatorKind::Limit {
                safe_font
            } else {
                safe_font * MATH_BIG_OP_SCALE
            };
            let op_text: &str = operator_glyph(*kind);
            let op_w: f32 = measure_text_advance(op_text, op_font);
            let op_h: f32 = op_font * (MATH_ASCENT_RATIO + MATH_DESCENT_RATIO);
            let lim_font: f32 = (safe_font * MATH_SCRIPT_SCALE).max(MATH_MIN_FONT_SIZE);
            let upper_m: Option<MathBoxMetrics> = upper
                .as_deref()
                .map(|node_item: &MathNode| measure_math_node(node_item, lim_font));
            let lower_m: Option<MathBoxMetrics> = lower
                .as_deref()
                .map(|node_item: &MathNode| measure_math_node(node_item, lim_font));
            let width: f32 = op_w
                .max(upper_m.map_or(0.0, |m: MathBoxMetrics| m.get_width()))
                .max(lower_m.map_or(0.0, |m: MathBoxMetrics| m.get_width()))
                + 4.0;
            let op_half: f32 = op_h * 0.5;
            let upper_h: f32 =
                upper_m.map_or(0.0, |m: MathBoxMetrics| m.total_height() + MATH_FRAC_GAP_Y);
            let lower_h: f32 =
                lower_m.map_or(0.0, |m: MathBoxMetrics| m.total_height() + MATH_FRAC_GAP_Y);
            let ascent: f32 = axis + op_half + upper_h;
            let descent: f32 = (op_half + lower_h - axis).max(base_descent);
            MathBoxMetrics::new(width, ascent, descent)
        }
        MathNode::Matrix {
            bracket,
            right_bracket,
            rows,
        } => {
            let cell_font: f32 = (safe_font * MATH_FRAC_SCALE).max(MATH_MIN_FONT_SIZE);
            let (col_widths, row_metrics): (Vec<f32>, Vec<(f32, f32)>) =
                measure_matrix_grid(rows.as_slice(), cell_font);
            let inner_w: f32 = col_widths.iter().copied().sum::<f32>()
                + (col_widths.len().saturating_sub(1) as f32) * MATH_MATRIX_COL_GAP;
            let inner_h: f32 = row_metrics
                .iter()
                .map(|(asc, desc): &(f32, f32)| *asc + *desc)
                .sum::<f32>()
                + (row_metrics.len().saturating_sub(1) as f32) * MATH_MATRIX_ROW_GAP;
            let rb: MathBracketKind = right_bracket.unwrap_or(*bracket);
            let left_w: f32 = if *bracket == MathBracketKind::Plain {
                2.0
            } else {
                MATH_BRACKET_WIDTH
            };
            let right_w: f32 = if rb == MathBracketKind::Plain {
                2.0
            } else {
                MATH_BRACKET_WIDTH
            };
            let total_w: f32 = left_w + inner_w + right_w + 4.0;
            let half_h: f32 = (inner_h * 0.5 + 3.0).max(base_ascent);
            MathBoxMetrics::new(total_w, axis + half_h, (half_h - axis).max(base_descent))
        }
        MathNode::Delimiter { left, right, inner } => {
            let inner_m: MathBoxMetrics = measure_math_node(inner, safe_font);
            let lw: f32 = if *left == MathBracketKind::Plain {
                0.0
            } else {
                MATH_BRACKET_WIDTH
            };
            let rw: f32 = if *right == MathBracketKind::Plain {
                0.0
            } else {
                MATH_BRACKET_WIDTH
            };
            MathBoxMetrics::new(
                lw + inner_m.get_width() + rw + 2.0,
                inner_m.get_ascent() + 1.0,
                inner_m.get_descent() + 1.0,
            )
        }
        MathNode::Group(items) => {
            if items.is_empty() {
                return MathBoxMetrics::new(0.0, base_ascent, base_descent);
            }
            let mut total_w: f32 = 0.0;
            let mut max_asc: f32 = base_ascent;
            let mut max_desc: f32 = base_descent;
            for (idx, item) in items.iter().enumerate() {
                let m: MathBoxMetrics = measure_math_node(item, safe_font);
                if idx > 0 {
                    total_w += MATH_GROUP_GAP;
                }
                total_w += m.get_width();
                max_asc = max_asc.max(m.get_ascent());
                max_desc = max_desc.max(m.get_descent());
            }
            MathBoxMetrics::new(total_w, max_asc, max_desc)
        }
    }
}

/// Computes per-column max widths and per-row `(ascent, descent)` metrics for a matrix grid.
///
/// # Arguments
///
/// - `&[Vec<MathNode>]` - Matrix rows.
/// - `f32` - Cell logical font size.
///
/// # Returns
///
/// - `(Vec<f32>, Vec<(f32, f32)>)` - `(col_widths, row_asc_desc)`.
fn measure_matrix_grid(rows: &[Vec<MathNode>], cell_font: f32) -> (Vec<f32>, Vec<(f32, f32)>) {
    let max_cols: usize = rows.iter().map(Vec::len).max().unwrap_or(1).max(1);
    let mut col_widths: Vec<f32> = vec![cell_font * 0.6; max_cols];
    let mut row_metrics: Vec<(f32, f32)> = Vec::with_capacity(rows.len());
    for row in rows.iter() {
        let mut r_asc: f32 = cell_font * MATH_ASCENT_RATIO;
        let mut r_desc: f32 = cell_font * MATH_DESCENT_RATIO;
        for (col_idx, cell) in row.iter().enumerate() {
            let m: MathBoxMetrics = measure_math_node(cell, cell_font);
            if m.get_width() > col_widths[col_idx] {
                col_widths[col_idx] = m.get_width();
            }
            r_asc = r_asc.max(m.get_ascent());
            r_desc = r_desc.max(m.get_descent());
        }
        row_metrics.push((r_asc, r_desc));
    }
    (col_widths, row_metrics)
}

/// Pushes a vector line segment to an optional `DisplayList` and optional box list.
///
/// # Arguments
///
/// - `Point` - Segment start point.
/// - `Point` - Segment end point.
/// - `Color` - Stroke color.
/// - `f32` - Stroke thickness.
/// - `&mut Option<&mut DisplayList>` - Optional target display list.
/// - `&mut Option<&mut Vec<MathPaintBox>>` - Optional target bounding box collector.
fn emit_math_line(
    from: Point,
    to: Point,
    color: Color,
    width: f32,
    dl: &mut Option<&mut DisplayList>,
    boxes: &mut Option<&mut Vec<MathPaintBox>>,
) {
    if let Some(target_dl) = dl.as_deref_mut() {
        target_dl.push(DrawCommand::Line {
            from,
            to,
            color,
            width,
        });
    }
    if let Some(target_boxes) = boxes.as_deref_mut() {
        let min_x: f32 = from.get_x().min(to.get_x());
        let min_y: f32 = from.get_y().min(to.get_y());
        let span_w: f32 = (from.get_x() - to.get_x()).abs().max(width);
        let span_h: f32 = (from.get_y() - to.get_y()).abs().max(width);
        target_boxes.push(MathPaintBox::new(
            Rect::new(min_x, min_y, span_w, span_h),
            true,
        ));
    }
}

/// Draws a scaled vector left or right delimiter bracket between `top_y` and `bot_y`.
///
/// # Arguments
///
/// - `MathBracketKind` - Bracket geometry style.
/// - `bool` - `true` for opening (left) bracket, `false` for closing (right) bracket.
/// - `(f32, f32, f32)` - Bracket geometry `(box_x, top_y, bot_y)`.
/// - `Color` - Stroke color.
/// - `&mut Option<&mut DisplayList>` - Optional display list.
/// - `&mut Option<&mut Vec<MathPaintBox>>` - Optional box collector.
fn emit_bracket_inner(
    kind: MathBracketKind,
    is_left: bool,
    span: (f32, f32, f32),
    color: Color,
    dl: &mut Option<&mut DisplayList>,
    boxes: &mut Option<&mut Vec<MathPaintBox>>,
) {
    let (box_x, top_y, bot_y): (f32, f32, f32) = span;
    let mid_y: f32 = (top_y + bot_y) * 0.5;
    let bracket_w: f32 = MATH_BRACKET_WIDTH;
    match kind {
        MathBracketKind::Plain => {}
        MathBracketKind::Bracket => {
            let spine_x: f32 = if is_left {
                box_x + 2.0
            } else {
                box_x + bracket_w - 2.0
            };
            let tip_x: f32 = if is_left {
                box_x + bracket_w - 1.5
            } else {
                box_x + 1.5
            };
            emit_math_line(
                Point::new(spine_x, top_y),
                Point::new(spine_x, bot_y),
                color,
                MATH_RULE_THICKNESS,
                dl,
                boxes,
            );
            emit_math_line(
                Point::new(spine_x, top_y),
                Point::new(tip_x, top_y),
                color,
                MATH_RULE_THICKNESS,
                dl,
                boxes,
            );
            emit_math_line(
                Point::new(spine_x, bot_y),
                Point::new(tip_x, bot_y),
                color,
                MATH_RULE_THICKNESS,
                dl,
                boxes,
            );
        }
        MathBracketKind::Pipe => {
            let bar_x: f32 = box_x + bracket_w * 0.5;
            emit_math_line(
                Point::new(bar_x, top_y),
                Point::new(bar_x, bot_y),
                color,
                MATH_RULE_THICKNESS,
                dl,
                boxes,
            );
        }
        MathBracketKind::DoublePipe => {
            let x1: f32 = box_x + bracket_w * 0.35;
            let x2: f32 = box_x + bracket_w * 0.7;
            emit_math_line(
                Point::new(x1, top_y),
                Point::new(x1, bot_y),
                color,
                MATH_RULE_THICKNESS,
                dl,
                boxes,
            );
            emit_math_line(
                Point::new(x2, top_y),
                Point::new(x2, bot_y),
                color,
                MATH_RULE_THICKNESS,
                dl,
                boxes,
            );
        }
        MathBracketKind::Paren => {
            let outer_x: f32 = if is_left {
                box_x + 1.5
            } else {
                box_x + bracket_w - 1.5
            };
            let inner_x: f32 = if is_left {
                box_x + bracket_w - 1.5
            } else {
                box_x + 1.5
            };
            let q1_y: f32 = top_y + (bot_y - top_y) * 0.25;
            let q3_y: f32 = top_y + (bot_y - top_y) * 0.75;
            emit_math_line(
                Point::new(inner_x, top_y),
                Point::new(outer_x, q1_y),
                color,
                MATH_RULE_THICKNESS,
                dl,
                boxes,
            );
            emit_math_line(
                Point::new(outer_x, q1_y),
                Point::new(outer_x, q3_y),
                color,
                MATH_RULE_THICKNESS,
                dl,
                boxes,
            );
            emit_math_line(
                Point::new(outer_x, q3_y),
                Point::new(inner_x, bot_y),
                color,
                MATH_RULE_THICKNESS,
                dl,
                boxes,
            );
        }
        MathBracketKind::Brace => {
            let tip_x: f32 = if is_left {
                box_x + 1.0
            } else {
                box_x + bracket_w - 1.0
            };
            let mid_x: f32 = box_x + bracket_w * 0.5;
            let inner_x: f32 = if is_left {
                box_x + bracket_w - 1.5
            } else {
                box_x + 1.5
            };
            let notch: f32 = ((bot_y - top_y) * 0.12).clamp(2.0, 6.0);
            emit_math_line(
                Point::new(inner_x, top_y),
                Point::new(mid_x, top_y + notch),
                color,
                MATH_RULE_THICKNESS,
                dl,
                boxes,
            );
            emit_math_line(
                Point::new(mid_x, top_y + notch),
                Point::new(mid_x, mid_y - notch),
                color,
                MATH_RULE_THICKNESS,
                dl,
                boxes,
            );
            emit_math_line(
                Point::new(mid_x, mid_y - notch),
                Point::new(tip_x, mid_y),
                color,
                MATH_RULE_THICKNESS,
                dl,
                boxes,
            );
            emit_math_line(
                Point::new(tip_x, mid_y),
                Point::new(mid_x, mid_y + notch),
                color,
                MATH_RULE_THICKNESS,
                dl,
                boxes,
            );
            emit_math_line(
                Point::new(mid_x, mid_y + notch),
                Point::new(mid_x, bot_y - notch),
                color,
                MATH_RULE_THICKNESS,
                dl,
                boxes,
            );
            emit_math_line(
                Point::new(mid_x, bot_y - notch),
                Point::new(inner_x, bot_y),
                color,
                MATH_RULE_THICKNESS,
                dl,
                boxes,
            );
        }
    }
}

/// Emits a text glyph run into optional `DisplayList` and `MathPaintBox` collector.
///
/// # Arguments
///
/// - `&str` - Text string to render.
/// - `Rect` - Bounding rectangle.
/// - `f32` - Logical font size.
/// - `bool` - Whether italic serif math style is enabled.
/// - `Color` - Foreground text color.
/// - `&mut Option<&mut DisplayList>` - Optional target display list.
/// - `&mut Option<&mut Vec<MathPaintBox>>` - Optional box collector.
fn emit_math_text(
    text: &str,
    rect: Rect,
    font_size: f32,
    italic: bool,
    color: Color,
    dl: &mut Option<&mut DisplayList>,
    boxes: &mut Option<&mut Vec<MathPaintBox>>,
) {
    if text.is_empty() {
        return;
    }
    if let Some(target_dl) = dl.as_deref_mut() {
        let mut st: TextStyle = TextStyle::default();
        let _: &mut TextStyle = st
            .set_family(FontFamily::Serif)
            .set_font_size(font_size)
            .set_color(color)
            .set_italic(italic)
            .set_align(TextAlign::Center)
            .set_overflow(TextOverflow::Clip);
        target_dl.push(DrawCommand::TextRun {
            rect,
            text: text.to_string(),
            style: st,
        });
    }
    if let Some(target_boxes) = boxes.as_deref_mut() {
        target_boxes.push(MathPaintBox::new(rect, false));
    }
}

/// Shared recursive layout and painting kernel for `MathNode` ASTs.
///
/// # Arguments
///
/// - `&MathNode` - AST node to render.
/// - `Point` - `(left_x, baseline_y)` anchor coordinate.
/// - `f32` - Logical font size.
/// - `Color` - Foreground ink color.
/// - `&mut Option<&mut DisplayList>` - Optional vector display list.
/// - `&mut Option<&mut Vec<MathPaintBox>>` - Optional box recorder.
///
/// # Returns
///
/// - `MathBoxMetrics` - Measured metrics of the rendered node.
fn emit_math_node(
    node: &MathNode,
    origin: Point,
    font_size: f32,
    color: Color,
    dl: &mut Option<&mut DisplayList>,
    boxes: &mut Option<&mut Vec<MathPaintBox>>,
) -> MathBoxMetrics {
    let safe_font: f32 = font_size.max(MATH_MIN_FONT_SIZE);
    let metrics: MathBoxMetrics = measure_math_node(node, safe_font);
    let ox: f32 = origin.get_x();
    let baseline_y: f32 = origin.get_y();
    let axis: f32 = safe_font * MATH_AXIS_RATIO;
    match node {
        MathNode::Number(val) | MathNode::Text(val) | MathNode::Symbol(val) => {
            let rect: Rect = Rect::new(
                ox,
                baseline_y - metrics.get_ascent(),
                metrics.get_width(),
                metrics.total_height(),
            );
            emit_math_text(val.as_str(), rect, safe_font, false, color, dl, boxes);
        }
        MathNode::Ident(val) => {
            let rect: Rect = Rect::new(
                ox,
                baseline_y - metrics.get_ascent(),
                metrics.get_width(),
                metrics.total_height(),
            );
            emit_math_text(val.as_str(), rect, safe_font, true, color, dl, boxes);
        }
        MathNode::Fraction {
            numerator,
            denominator,
        } => {
            let child_font: f32 = (safe_font * MATH_FRAC_SCALE).max(MATH_MIN_FONT_SIZE);
            let num_m: MathBoxMetrics = measure_math_node(numerator, child_font);
            let den_m: MathBoxMetrics = measure_math_node(denominator, child_font);
            let rule_y: f32 = baseline_y - axis;
            let num_x: f32 = ox + (metrics.get_width() - num_m.get_width()) * 0.5;
            let num_base_y: f32 = rule_y - MATH_FRAC_GAP_Y - num_m.get_descent();
            let _: MathBoxMetrics = emit_math_node(
                numerator,
                Point::new(num_x, num_base_y),
                child_font,
                color,
                dl,
                boxes,
            );
            emit_math_line(
                Point::new(ox + 1.0, rule_y),
                Point::new(ox + metrics.get_width() - 1.0, rule_y),
                color,
                MATH_RULE_THICKNESS,
                dl,
                boxes,
            );
            let den_x: f32 = ox + (metrics.get_width() - den_m.get_width()) * 0.5;
            let den_base_y: f32 = rule_y + MATH_FRAC_GAP_Y + den_m.get_ascent();
            let _: MathBoxMetrics = emit_math_node(
                denominator,
                Point::new(den_x, den_base_y),
                child_font,
                color,
                dl,
                boxes,
            );
        }
        MathNode::Sqrt { index, radicand } => {
            let rad_m: MathBoxMetrics = measure_math_node(radicand, safe_font);
            let idx_font: f32 = (safe_font * MATH_SCRIPT_SCALE).max(MATH_MIN_FONT_SIZE);
            let idx_extra_w: f32 = if let Some(idx_node) = index {
                let idx_m: MathBoxMetrics = measure_math_node(idx_node, idx_font);
                let extra: f32 = (idx_m.get_width() - MATH_SQRT_HOOK_WIDTH * 0.35).max(0.0);
                let idx_base_y: f32 = baseline_y - rad_m.get_ascent() * 0.45 - idx_m.get_descent();
                let _: MathBoxMetrics = emit_math_node(
                    idx_node,
                    Point::new(ox, idx_base_y),
                    idx_font,
                    color,
                    dl,
                    boxes,
                );
                extra
            } else {
                0.0
            };
            let hook_start_x: f32 = ox + idx_extra_w;
            let rad_x: f32 = hook_start_x + MATH_SQRT_HOOK_WIDTH;
            let overbar_y: f32 = baseline_y - rad_m.get_ascent() - MATH_SQRT_TOP_GAP;
            let trough_y: f32 = baseline_y + rad_m.get_descent();
            let mid_hook_y: f32 = overbar_y + (trough_y - overbar_y) * 0.55;
            emit_math_line(
                Point::new(hook_start_x + 1.0, mid_hook_y),
                Point::new(hook_start_x + MATH_SQRT_HOOK_WIDTH * 0.42, trough_y),
                color,
                MATH_RULE_THICKNESS,
                dl,
                boxes,
            );
            emit_math_line(
                Point::new(hook_start_x + MATH_SQRT_HOOK_WIDTH * 0.42, trough_y),
                Point::new(rad_x - 1.5, overbar_y),
                color,
                MATH_RULE_THICKNESS,
                dl,
                boxes,
            );
            emit_math_line(
                Point::new(rad_x - 1.5, overbar_y),
                Point::new(rad_x + rad_m.get_width() + MATH_SQRT_END_PAD, overbar_y),
                color,
                MATH_RULE_THICKNESS,
                dl,
                boxes,
            );
            let _: MathBoxMetrics = emit_math_node(
                radicand,
                Point::new(rad_x, baseline_y),
                safe_font,
                color,
                dl,
                boxes,
            );
        }
        MathNode::SupSub { base, sup, sub } => {
            let base_m: MathBoxMetrics = emit_math_node(
                base,
                Point::new(ox, baseline_y),
                safe_font,
                color,
                dl,
                boxes,
            );
            let script_font: f32 = (safe_font * MATH_SCRIPT_SCALE).max(MATH_MIN_FONT_SIZE);
            let script_x: f32 = ox + base_m.get_width() + MATH_SCRIPT_GAP_X;
            let mid_y: f32 = baseline_y - safe_font * 0.32;
            let mut sup_bottom_y: Option<f32> = None;
            if let Some(sup_node) = sup.as_deref() {
                let sm: MathBoxMetrics = measure_math_node(sup_node, script_font);
                let sup_base_y: f32 = (baseline_y - base_m.get_ascent() * 0.65)
                    .min(mid_y - MATH_SCRIPT_GAP_Y * 0.5 - sm.get_descent());
                let _: MathBoxMetrics = emit_math_node(
                    sup_node,
                    Point::new(script_x, sup_base_y),
                    script_font,
                    color,
                    dl,
                    boxes,
                );
                sup_bottom_y = Some(sup_base_y + sm.get_descent());
            }
            if let Some(sub_node) = sub.as_deref() {
                let sub_m: MathBoxMetrics = measure_math_node(sub_node, script_font);
                let mut sub_base_y: f32 =
                    baseline_y + base_m.get_descent() * 0.5 + sub_m.get_ascent() * 0.5;
                if let Some(sup_bot) = sup_bottom_y {
                    sub_base_y = sub_base_y.max(sup_bot + MATH_SCRIPT_GAP_Y + sub_m.get_ascent());
                }
                let _: MathBoxMetrics = emit_math_node(
                    sub_node,
                    Point::new(script_x, sub_base_y),
                    script_font,
                    color,
                    dl,
                    boxes,
                );
            }
        }
        MathNode::Operator { kind, lower, upper } => {
            let op_font: f32 = if *kind == MathOperatorKind::Limit {
                safe_font
            } else {
                safe_font * MATH_BIG_OP_SCALE
            };
            let op_text: &str = operator_glyph(*kind);
            let op_w: f32 = measure_text_advance(op_text, op_font);
            let op_h: f32 = op_font * (MATH_ASCENT_RATIO + MATH_DESCENT_RATIO);
            let axis_y: f32 = baseline_y - axis;
            let op_top: f32 = axis_y - op_h * 0.5;
            let op_bot: f32 = axis_y + op_h * 0.5;
            let op_x: f32 = ox + (metrics.get_width() - op_w) * 0.5;
            emit_math_text(
                op_text,
                Rect::new(op_x, op_top, op_w, op_h),
                op_font,
                false,
                color,
                dl,
                boxes,
            );
            let lim_font: f32 = (safe_font * MATH_SCRIPT_SCALE).max(MATH_MIN_FONT_SIZE);
            if let Some(up_node) = upper.as_deref() {
                let um: MathBoxMetrics = measure_math_node(up_node, lim_font);
                let ux: f32 = ox + (metrics.get_width() - um.get_width()) * 0.5;
                let u_base_y: f32 = op_top - MATH_FRAC_GAP_Y - um.get_descent();
                let _: MathBoxMetrics = emit_math_node(
                    up_node,
                    Point::new(ux, u_base_y),
                    lim_font,
                    color,
                    dl,
                    boxes,
                );
            }
            if let Some(lo_node) = lower.as_deref() {
                let lm: MathBoxMetrics = measure_math_node(lo_node, lim_font);
                let lx: f32 = ox + (metrics.get_width() - lm.get_width()) * 0.5;
                let l_base_y: f32 = op_bot + MATH_FRAC_GAP_Y + lm.get_ascent();
                let _: MathBoxMetrics = emit_math_node(
                    lo_node,
                    Point::new(lx, l_base_y),
                    lim_font,
                    color,
                    dl,
                    boxes,
                );
            }
        }
        MathNode::Matrix {
            bracket,
            right_bracket,
            rows,
        } => {
            let cell_font: f32 = (safe_font * MATH_FRAC_SCALE).max(MATH_MIN_FONT_SIZE);
            let (col_widths, row_metrics): (Vec<f32>, Vec<(f32, f32)>) =
                measure_matrix_grid(rows.as_slice(), cell_font);
            let inner_h: f32 = row_metrics
                .iter()
                .map(|(asc, desc): &(f32, f32)| *asc + *desc)
                .sum::<f32>()
                + (row_metrics.len().saturating_sub(1) as f32) * MATH_MATRIX_ROW_GAP;
            let rb: MathBracketKind = right_bracket.unwrap_or(*bracket);
            let left_w: f32 = if *bracket == MathBracketKind::Plain {
                2.0
            } else {
                MATH_BRACKET_WIDTH
            };
            let right_w: f32 = if rb == MathBracketKind::Plain {
                2.0
            } else {
                MATH_BRACKET_WIDTH
            };
            let top_y: f32 = baseline_y - metrics.get_ascent() + 1.0;
            let bot_y: f32 = baseline_y + metrics.get_descent() - 1.0;
            emit_bracket_inner(*bracket, true, (ox, top_y, bot_y), color, dl, boxes);
            let mut row_top_y: f32 = (baseline_y - axis) - inner_h * 0.5;
            for (r_idx, row) in rows.iter().enumerate() {
                let (r_asc, r_desc): (f32, f32) = row_metrics[r_idx];
                let row_base_y: f32 = row_top_y + r_asc;
                let mut col_x: f32 = ox + left_w + 2.0;
                for (c_idx, cell) in row.iter().enumerate() {
                    let cm: MathBoxMetrics = measure_math_node(cell, cell_font);
                    let cell_x: f32 = col_x + (col_widths[c_idx] - cm.get_width()) * 0.5;
                    let _: MathBoxMetrics = emit_math_node(
                        cell,
                        Point::new(cell_x, row_base_y),
                        cell_font,
                        color,
                        dl,
                        boxes,
                    );
                    col_x += col_widths[c_idx] + MATH_MATRIX_COL_GAP;
                }
                row_top_y += r_asc + r_desc + MATH_MATRIX_ROW_GAP;
            }
            emit_bracket_inner(
                rb,
                false,
                (ox + metrics.get_width() - right_w, top_y, bot_y),
                color,
                dl,
                boxes,
            );
        }
        MathNode::Delimiter { left, right, inner } => {
            let lw: f32 = if *left == MathBracketKind::Plain {
                0.0
            } else {
                MATH_BRACKET_WIDTH
            };
            let top_y: f32 = baseline_y - metrics.get_ascent();
            let bot_y: f32 = baseline_y + metrics.get_descent();
            emit_bracket_inner(*left, true, (ox, top_y, bot_y), color, dl, boxes);
            let inner_m: MathBoxMetrics = emit_math_node(
                inner,
                Point::new(ox + lw + 1.0, baseline_y),
                safe_font,
                color,
                dl,
                boxes,
            );
            emit_bracket_inner(
                *right,
                false,
                (ox + lw + 1.0 + inner_m.get_width() + 1.0, top_y, bot_y),
                color,
                dl,
                boxes,
            );
        }
        MathNode::Group(items) => {
            let mut cursor_x: f32 = ox;
            for (idx, item) in items.iter().enumerate() {
                if idx > 0 {
                    cursor_x += MATH_GROUP_GAP;
                }
                let child_m: MathBoxMetrics = emit_math_node(
                    item,
                    Point::new(cursor_x, baseline_y),
                    safe_font,
                    color,
                    dl,
                    boxes,
                );
                cursor_x += child_m.get_width();
            }
        }
    }
    metrics
}

/// Computes all positioned bounding rectangles produced when laying out `node` at `origin`.
///
/// # Arguments
///
/// - `&MathNode` - Structured LaTeX AST node.
/// - `Point` - `(left_x, baseline_y)` layout origin.
/// - `f32` - Logical font size in pixels.
///
/// # Returns
///
/// - `Vec<MathPaintBox>` - Ordered bounding rectangles of text runs and vector rules.
#[must_use]
pub(crate) fn layout_math_boxes(
    node: &MathNode,
    origin: Point,
    font_size: f32,
) -> Vec<MathPaintBox> {
    let mut boxes: Vec<MathPaintBox> = Vec::new();
    let mut dl_none: Option<&mut DisplayList> = None;
    let mut box_slot: Option<&mut Vec<MathPaintBox>> = Some(&mut boxes);
    let _: MathBoxMetrics = emit_math_node(
        node,
        origin,
        font_size,
        COLOR_WHITE,
        &mut dl_none,
        &mut box_slot,
    );
    boxes
}

/// Renders a structured `MathNode` AST onto `display_list` with crisp vector primitives and `TextRun` commands.
///
/// # Arguments
///
/// - `&MathNode` - Structured LaTeX AST node.
/// - `Point` - `(left_x, baseline_y)` anchor point in logical canvas pixels.
/// - `f32` - Logical font size in pixels.
/// - `Color` - Foreground ink color.
/// - `&mut DisplayList` - Target backend-agnostic vector display list.
///
/// # Returns
///
/// - `MathBoxMetrics` - Measured bounding metrics of the painted expression.
pub(crate) fn paint_math_node(
    node: &MathNode,
    origin: Point,
    font_size: f32,
    color: Color,
    display_list: &mut DisplayList,
) -> MathBoxMetrics {
    let mut dl_slot: Option<&mut DisplayList> = Some(display_list);
    let mut box_none: Option<&mut Vec<MathPaintBox>> = None;
    emit_math_node(node, origin, font_size, color, &mut dl_slot, &mut box_none)
}
