use super::*;

/// Returns `true` when `ch` is considered an identifier word character (`alphanumeric` or `_`).
///
/// # Arguments
///
/// - `char` - Character to test.
///
/// # Returns
///
/// - `bool` - Whether `ch` belongs to a word token.
#[inline(always)]
fn is_code_find_word_char(ch: char) -> bool {
    ch.is_alphanumeric() || ch == '_'
}

/// Returns `true` when UTF-8 byte boundary `byte_pos` sits on a word boundary within `line`.
///
/// # Arguments
///
/// - `&str` - Source line.
/// - `usize` - UTF-8 character boundary byte index inside `line`.
///
/// # Returns
///
/// - `bool` - Whether the characters on either side transition between word and non-word.
fn is_code_find_word_boundary(line: &str, byte_pos: usize) -> bool {
    let left_word: bool = line
        .get(..byte_pos)
        .and_then(|prefix: &str| prefix.chars().next_back())
        .is_some_and(is_code_find_word_char);
    let right_word: bool = line
        .get(byte_pos..)
        .and_then(|suffix: &str| suffix.chars().next())
        .is_some_and(is_code_find_word_char);
    left_word != right_word
}

/// Returns `true` when a candidate match `[start_byte, end_byte)` satisfies VS Code's Whole Word (`ab`) constraint.
///
/// # Arguments
///
/// - `&str` - Source line.
/// - `usize` - Match start byte offset.
/// - `usize` - Match end byte offset.
///
/// # Returns
///
/// - `bool` - Whether both edges respect word boundaries when adjacent characters are word characters.
fn matches_whole_word_bounds(line: &str, start_byte: usize, end_byte: usize) -> bool {
    let starts_word: bool = line
        .get(start_byte..end_byte)
        .and_then(|slice: &str| slice.chars().next())
        .is_some_and(is_code_find_word_char);
    let ends_word: bool = line
        .get(start_byte..end_byte)
        .and_then(|slice: &str| slice.chars().next_back())
        .is_some_and(is_code_find_word_char);
    let left_ok: bool = !starts_word
        || line
            .get(..start_byte)
            .and_then(|prefix: &str| prefix.chars().next_back())
            .is_none_or(|ch: char| !is_code_find_word_char(ch));
    let right_ok: bool = !ends_word
        || line
            .get(end_byte..)
            .and_then(|suffix: &str| suffix.chars().next())
            .is_none_or(|ch: char| !is_code_find_word_char(ch));
    left_ok && right_ok
}

/// Compares two characters according to `match_case`.
///
/// # Arguments
///
/// - `char` - Candidate text character.
/// - `char` - Pattern literal character.
/// - `bool` - Whether comparison is case-sensitive.
///
/// # Returns
///
/// - `bool` - Whether the characters match.
#[inline(always)]
fn chars_match_with_case(lhs: char, rhs: char, match_case: bool) -> bool {
    if match_case {
        lhs == rhs
    } else if lhs.is_ascii() && rhs.is_ascii() {
        lhs.eq_ignore_ascii_case(&rhs)
    } else {
        lhs.to_lowercase().eq(rhs.to_lowercase())
    }
}

/// Tests whether `ch` matches a compiled regex character atom.
///
/// # Arguments
///
/// - `&CodeFindRegexAtom` - Compiled character atom.
/// - `char` - Input character from the searched line.
/// - `bool` - Whether matching is case-sensitive.
///
/// # Returns
///
/// - `bool` - Whether `ch` satisfies the atom.
fn atom_matches_char(atom: &CodeFindRegexAtom, ch: char, match_case: bool) -> bool {
    match atom {
        CodeFindRegexAtom::Any => ch != '\n' && ch != '\r',
        CodeFindRegexAtom::Literal(lit) => chars_match_with_case(ch, *lit, match_case),
        CodeFindRegexAtom::Digit(positive) => ch.is_ascii_digit() == *positive,
        CodeFindRegexAtom::Word(positive) => is_code_find_word_char(ch) == *positive,
        CodeFindRegexAtom::Space(positive) => ch.is_whitespace() == *positive,
        CodeFindRegexAtom::Class {
            negated,
            ranges,
            shorthands,
        } => {
            let mut hit: bool = false;
            for &(lo, hi) in ranges.iter() {
                if match_case {
                    if ch >= lo && ch <= hi {
                        hit = true;
                        break;
                    }
                } else {
                    let lc: char = ch.to_ascii_lowercase();
                    let l_lo: char = lo.to_ascii_lowercase();
                    let l_hi: char = hi.to_ascii_lowercase();
                    if (ch >= lo && ch <= hi) || (lc >= l_lo && lc <= l_hi) {
                        hit = true;
                        break;
                    }
                }
            }
            if !hit {
                for short in shorthands.iter() {
                    if atom_matches_char(short, ch, match_case) {
                        hit = true;
                        break;
                    }
                }
            }
            if *negated { !hit } else { hit }
        }
    }
}

/// Parses an escape sequence following `\` inside a regex pattern.
///
/// # Arguments
///
/// - `&[char]` - Pattern characters.
/// - `&mut usize` - Cursor positioned immediately after `\`.
///
/// # Returns
///
/// - `Result<CodeFindRegexNode, String>` - Parsed regex node or syntax error.
fn parse_regex_escape(chars: &[char], pos: &mut usize) -> Result<CodeFindRegexNode, String> {
    if *pos >= chars.len() {
        return Err(CODE_FIND_ERR_TRAILING_ESCAPE.to_string());
    }
    let ch: char = chars[*pos];
    *pos += 1;
    let node: CodeFindRegexNode = match ch {
        'd' => CodeFindRegexNode::Atom(CodeFindRegexAtom::Digit(true)),
        'D' => CodeFindRegexNode::Atom(CodeFindRegexAtom::Digit(false)),
        'w' => CodeFindRegexNode::Atom(CodeFindRegexAtom::Word(true)),
        'W' => CodeFindRegexNode::Atom(CodeFindRegexAtom::Word(false)),
        's' => CodeFindRegexNode::Atom(CodeFindRegexAtom::Space(true)),
        'S' => CodeFindRegexNode::Atom(CodeFindRegexAtom::Space(false)),
        'b' => CodeFindRegexNode::WordBoundary(true),
        'B' => CodeFindRegexNode::WordBoundary(false),
        't' => CodeFindRegexNode::Atom(CodeFindRegexAtom::Literal('\t')),
        'n' => CodeFindRegexNode::Atom(CodeFindRegexAtom::Literal('\n')),
        'r' => CodeFindRegexNode::Atom(CodeFindRegexAtom::Literal('\r')),
        other => CodeFindRegexNode::Atom(CodeFindRegexAtom::Literal(other)),
    };
    Ok(node)
}

/// Parses a bracket character class `[...]` starting immediately after `[`.
///
/// # Arguments
///
/// - `&[char]` - Pattern characters.
/// - `&mut usize` - Cursor positioned immediately after `[`.
///
/// # Returns
///
/// - `Result<CodeFindRegexAtom, String>` - Compiled character class atom or syntax error.
fn parse_regex_class(chars: &[char], pos: &mut usize) -> Result<CodeFindRegexAtom, String> {
    let mut negated: bool = false;
    if *pos < chars.len() && chars[*pos] == '^' {
        negated = true;
        *pos += 1;
    }
    let mut ranges: Vec<(char, char)> = Vec::new();
    let mut shorthands: Vec<CodeFindRegexAtom> = Vec::new();
    let mut first: bool = true;
    while *pos < chars.len() {
        let ch: char = chars[*pos];
        if ch == ']' && !first {
            *pos += 1;
            return Ok(CodeFindRegexAtom::Class {
                negated,
                ranges,
                shorthands,
            });
        }
        first = false;
        let item_char: Option<char> = if ch == '\\' {
            *pos += 1;
            if *pos >= chars.len() {
                return Err(CODE_FIND_ERR_TRAILING_ESCAPE.to_string());
            }
            let esc: char = chars[*pos];
            *pos += 1;
            match esc {
                'd' => {
                    shorthands.push(CodeFindRegexAtom::Digit(true));
                    None
                }
                'D' => {
                    shorthands.push(CodeFindRegexAtom::Digit(false));
                    None
                }
                'w' => {
                    shorthands.push(CodeFindRegexAtom::Word(true));
                    None
                }
                'W' => {
                    shorthands.push(CodeFindRegexAtom::Word(false));
                    None
                }
                's' => {
                    shorthands.push(CodeFindRegexAtom::Space(true));
                    None
                }
                'S' => {
                    shorthands.push(CodeFindRegexAtom::Space(false));
                    None
                }
                't' => Some('\t'),
                'n' => Some('\n'),
                'r' => Some('\r'),
                other => Some(other),
            }
        } else {
            *pos += 1;
            Some(ch)
        };
        if let Some(start_ch) = item_char {
            if *pos + 1 < chars.len() && chars[*pos] == '-' && chars[*pos + 1] != ']' {
                *pos += 1;
                let end_ch: char = if chars[*pos] == '\\' {
                    *pos += 1;
                    if *pos >= chars.len() {
                        return Err(CODE_FIND_ERR_TRAILING_ESCAPE.to_string());
                    }
                    let esc_end: char = chars[*pos];
                    *pos += 1;
                    match esc_end {
                        't' => '\t',
                        'n' => '\n',
                        'r' => '\r',
                        other => other,
                    }
                } else {
                    let raw_end: char = chars[*pos];
                    *pos += 1;
                    raw_end
                };
                if start_ch > end_ch {
                    return Err(CODE_FIND_ERR_BAD_RANGE.to_string());
                }
                ranges.push((start_ch, end_ch));
            } else {
                ranges.push((start_ch, start_ch));
            }
        }
    }
    Err(CODE_FIND_ERR_UNCLOSED_CLASS.to_string())
}

/// Parses an ASCII decimal integer slice into `usize` without heap allocation.
///
/// # Arguments
///
/// - `&[char]` - Non-empty ASCII digit slice.
///
/// # Returns
///
/// - `Option<usize>` - Parsed integer value, or `None` on overflow or empty input.
fn parse_ascii_usize(digits: &[char]) -> Option<usize> {
    if digits.is_empty() {
        return None;
    }
    let mut acc: usize = 0;
    for &ch in digits.iter() {
        let d: usize = ch.to_digit(10)? as usize;
        acc = acc.checked_mul(10)?.checked_add(d)?;
    }
    Some(acc)
}

/// Parses a curly-brace repetition quantifier `{m}`, `{m,}`, or `{m,n}` when valid.
///
/// # Arguments
///
/// - `&[char]` - Pattern characters.
/// - `&mut usize` - Cursor positioned on `{`.
///
/// # Returns
///
/// - `Result<Option<(usize, Option<usize>)>, String>` - Parsed `(min, max)` bounds, `Ok(None)` if literal `{`, or range error.
fn parse_regex_brace_quantifier(
    chars: &[char],
    pos: &mut usize,
) -> Result<Option<(usize, Option<usize>)>, String> {
    let save: usize = *pos;
    *pos += 1;
    let min_start: usize = *pos;
    while *pos < chars.len() && chars[*pos].is_ascii_digit() {
        *pos += 1;
    }
    if *pos == min_start {
        *pos = save;
        return Ok(None);
    }
    let min_val: usize = parse_ascii_usize(&chars[min_start..*pos])
        .ok_or_else(|| CODE_FIND_ERR_BAD_RANGE.to_string())?;
    if *pos < chars.len() && chars[*pos] == '}' {
        *pos += 1;
        return Ok(Some((min_val, Some(min_val))));
    }
    if *pos >= chars.len() || chars[*pos] != ',' {
        *pos = save;
        return Ok(None);
    }
    *pos += 1;
    if *pos < chars.len() && chars[*pos] == '}' {
        *pos += 1;
        return Ok(Some((min_val, None)));
    }
    let max_start: usize = *pos;
    while *pos < chars.len() && chars[*pos].is_ascii_digit() {
        *pos += 1;
    }
    if *pos == max_start || *pos >= chars.len() || chars[*pos] != '}' {
        *pos = save;
        return Ok(None);
    }
    let max_val: usize = parse_ascii_usize(&chars[max_start..*pos])
        .ok_or_else(|| CODE_FIND_ERR_BAD_RANGE.to_string())?;
    *pos += 1;
    if max_val < min_val {
        return Err(CODE_FIND_ERR_BAD_RANGE.to_string());
    }
    Ok(Some((min_val, Some(max_val))))
}

/// Parses an alternation expression `branch1 | branch2 | ...` up to `)` or end-of-input.
///
/// # Arguments
///
/// - `&[char]` - Pattern characters.
/// - `&mut usize` - Current cursor position.
/// - `usize` - Current parenthesis recursion depth.
///
/// # Returns
///
/// - `Result<CodeFindRegexNode, String>` - Compiled regex AST node or syntax error.
fn parse_regex_alt(
    chars: &[char],
    pos: &mut usize,
    depth: usize,
) -> Result<CodeFindRegexNode, String> {
    if depth > 32 {
        return Err(CODE_FIND_ERR_TOO_COMPLEX.to_string());
    }
    let mut branches: Vec<CodeFindRegexNode> = Vec::new();
    branches.push(parse_regex_seq(chars, pos, depth)?);
    while *pos < chars.len() && chars[*pos] == '|' {
        *pos += 1;
        branches.push(parse_regex_seq(chars, pos, depth)?);
    }
    if branches.len() == 1 {
        Ok(branches.pop().unwrap_or(CodeFindRegexNode::Empty))
    } else {
        Ok(CodeFindRegexNode::Alt(branches))
    }
}

/// Parses a concatenated sequence of quantified regex atoms up to `|`, `)`, or end-of-input.
///
/// # Arguments
///
/// - `&[char]` - Pattern characters.
/// - `&mut usize` - Current cursor position.
/// - `usize` - Current parenthesis recursion depth.
///
/// # Returns
///
/// - `Result<CodeFindRegexNode, String>` - Compiled sequence AST node or syntax error.
fn parse_regex_seq(
    chars: &[char],
    pos: &mut usize,
    depth: usize,
) -> Result<CodeFindRegexNode, String> {
    let mut items: Vec<CodeFindRegexNode> = Vec::new();
    while *pos < chars.len() {
        let ch: char = chars[*pos];
        if ch == '|' || ch == ')' {
            break;
        }
        let mut atom_node: CodeFindRegexNode = match ch {
            '*' | '+' | '?' => return Err(CODE_FIND_ERR_BAD_QUANTIFIER.to_string()),
            '^' => {
                *pos += 1;
                CodeFindRegexNode::LineStart
            }
            '$' => {
                *pos += 1;
                CodeFindRegexNode::LineEnd
            }
            '.' => {
                *pos += 1;
                CodeFindRegexNode::Atom(CodeFindRegexAtom::Any)
            }
            '\\' => {
                *pos += 1;
                parse_regex_escape(chars, pos)?
            }
            '[' => {
                *pos += 1;
                CodeFindRegexNode::Atom(parse_regex_class(chars, pos)?)
            }
            '(' => {
                *pos += 1;
                if *pos + 1 < chars.len() && chars[*pos] == '?' && chars[*pos + 1] == ':' {
                    *pos += 2;
                }
                let inner: CodeFindRegexNode = parse_regex_alt(chars, pos, depth + 1)?;
                if *pos >= chars.len() || chars[*pos] != ')' {
                    return Err(CODE_FIND_ERR_UNCLOSED_GROUP.to_string());
                }
                *pos += 1;
                inner
            }
            other => {
                *pos += 1;
                CodeFindRegexNode::Atom(CodeFindRegexAtom::Literal(other))
            }
        };
        if *pos < chars.len() {
            let quant: Option<(usize, Option<usize>)> = match chars[*pos] {
                '*' => {
                    *pos += 1;
                    Some((0, None))
                }
                '+' => {
                    *pos += 1;
                    Some((1, None))
                }
                '?' => {
                    *pos += 1;
                    Some((0, Some(1)))
                }
                '{' => parse_regex_brace_quantifier(chars, pos)?,
                _ => None,
            };
            if let Some((min, max)) = quant {
                let lazy: bool = if *pos < chars.len() && chars[*pos] == '?' {
                    *pos += 1;
                    true
                } else {
                    false
                };
                atom_node = CodeFindRegexNode::Repeat {
                    inner: Box::new(atom_node),
                    min,
                    max,
                    lazy,
                };
            }
        }
        items.push(atom_node);
    }
    if items.is_empty() {
        Ok(CodeFindRegexNode::Empty)
    } else if items.len() == 1 {
        Ok(items.pop().unwrap_or(CodeFindRegexNode::Empty))
    } else {
        Ok(CodeFindRegexNode::Seq(items))
    }
}

/// Compiles a user regex pattern string into a bounded AST.
///
/// # Arguments
///
/// - `&str` - User regular expression pattern.
///
/// # Returns
///
/// - `Result<CodeFindRegexNode, String>` - Compiled regex root or user-visible error message.
fn compile_code_find_regex(pattern: &str) -> Result<CodeFindRegexNode, String> {
    let chars: Vec<char> = pattern.chars().collect();
    let mut pos: usize = 0;
    let ast: CodeFindRegexNode = parse_regex_alt(&chars, &mut pos, 0)?;
    if pos < chars.len() {
        return Err(CODE_FIND_ERR_UNMATCHED_PAREN.to_string());
    }
    Ok(ast)
}

/// Evaluates `node` at UTF-8 byte position `idx` inside `line`, returning candidate end byte offsets in priority order.
///
/// # Arguments
///
/// - `&CodeFindRegexNode` - Regex AST node to match.
/// - `&str` - Source line being searched.
/// - `usize` - Starting UTF-8 byte offset inside `line`.
/// - `bool` - Whether matching is case-sensitive.
/// - `&mut usize` - Shared ReDoS step budget counter.
///
/// # Returns
///
/// - `Vec<usize>` - Prioritized end UTF-8 byte offsets where `node` matched.
fn eval_regex_node(
    node: &CodeFindRegexNode,
    line: &str,
    idx: usize,
    match_case: bool,
    steps: &mut usize,
) -> Vec<usize> {
    if *steps >= CODE_FIND_MAX_REGEX_STEPS {
        return Vec::new();
    }
    *steps += 1;
    match node {
        CodeFindRegexNode::Empty => vec![idx],
        CodeFindRegexNode::LineStart => {
            if idx == 0 {
                vec![idx]
            } else {
                Vec::new()
            }
        }
        CodeFindRegexNode::LineEnd => {
            if idx == line.len() {
                vec![idx]
            } else {
                Vec::new()
            }
        }
        CodeFindRegexNode::WordBoundary(positive) => {
            if is_code_find_word_boundary(line, idx) == *positive {
                vec![idx]
            } else {
                Vec::new()
            }
        }
        CodeFindRegexNode::Atom(atom) => {
            if let Some(ch) = line.get(idx..).and_then(|s: &str| s.chars().next())
                && atom_matches_char(atom, ch, match_case)
            {
                vec![idx + ch.len_utf8()]
            } else {
                Vec::new()
            }
        }
        CodeFindRegexNode::Seq(items) => {
            let mut states: Vec<usize> = vec![idx];
            for item in items.iter() {
                let mut next_states: Vec<usize> = Vec::new();
                for pos in states.into_iter() {
                    if *steps >= CODE_FIND_MAX_REGEX_STEPS {
                        break;
                    }
                    let outs: Vec<usize> = eval_regex_node(item, line, pos, match_case, steps);
                    for end_pos in outs.into_iter() {
                        if !next_states.contains(&end_pos) {
                            next_states.push(end_pos);
                        }
                    }
                }
                states = next_states;
                if states.is_empty() {
                    break;
                }
            }
            states
        }
        CodeFindRegexNode::Alt(branches) => {
            let mut out: Vec<usize> = Vec::new();
            for branch in branches.iter() {
                if *steps >= CODE_FIND_MAX_REGEX_STEPS {
                    break;
                }
                for end_pos in eval_regex_node(branch, line, idx, match_case, steps) {
                    if !out.contains(&end_pos) {
                        out.push(end_pos);
                    }
                }
            }
            out
        }
        CodeFindRegexNode::Repeat {
            inner,
            min,
            max,
            lazy,
        } => {
            let max_cap: usize = max.unwrap_or(line.len().saturating_sub(idx) + 1);
            let mut layers: Vec<Vec<usize>> = Vec::new();
            let mut cur_layer: Vec<usize> = vec![idx];
            layers.push(cur_layer.clone());
            let mut count: usize = 0;
            while count < max_cap && !cur_layer.is_empty() && *steps < CODE_FIND_MAX_REGEX_STEPS {
                let mut next_layer: Vec<usize> = Vec::new();
                for &p in cur_layer.iter() {
                    let outs: Vec<usize> = eval_regex_node(inner, line, p, match_case, steps);
                    for end_pos in outs.into_iter() {
                        if end_pos > p && !next_layer.contains(&end_pos) {
                            next_layer.push(end_pos);
                        }
                    }
                }
                if next_layer.is_empty() {
                    break;
                }
                count += 1;
                cur_layer = next_layer;
                layers.push(cur_layer.clone());
            }
            let mut out: Vec<usize> = Vec::new();
            if *lazy {
                for (rep, layer) in layers.iter().enumerate() {
                    if rep >= *min {
                        for &p in layer.iter() {
                            if !out.contains(&p) {
                                out.push(p);
                            }
                        }
                    }
                }
            } else {
                for (rep, layer) in layers.iter().enumerate().rev() {
                    if rep >= *min {
                        for &p in layer.iter() {
                            if !out.contains(&p) {
                                out.push(p);
                            }
                        }
                    }
                }
            }
            out
        }
    }
}

/// Finds all non-overlapping literal matches on a single line according to `options`.
///
/// # Arguments
///
/// - `&str` - Source line text.
/// - `&str` - Non-empty literal query string.
/// - `CodeFindOptions` - Active Match Case and Whole Word flags.
/// - `usize` - Zero-based line index.
/// - `u8` - Pane discriminator.
/// - `&mut Vec<CodeFindMatch>` - Output match vector.
fn collect_literal_matches_on_line(
    line: &str,
    query: &str,
    options: CodeFindOptions,
    line_index: usize,
    pane: u8,
    out: &mut Vec<CodeFindMatch>,
) {
    if query.is_empty() || line.is_empty() {
        return;
    }
    let match_case: bool = options.get_match_case();
    let whole_word: bool = options.get_whole_word();
    if match_case {
        let mut cursor: usize = 0;
        while cursor <= line.len() && out.len() < CODE_FIND_MAX_MATCHES {
            let Some(rel) = line[cursor..].find(query) else {
                break;
            };
            let start_b: usize = cursor + rel;
            let end_b: usize = start_b + query.len();
            if !whole_word || matches_whole_word_bounds(line, start_b, end_b) {
                out.push(CodeFindMatch::new(line_index, start_b, end_b, pane));
                cursor = end_b;
            } else {
                let step: usize = line[start_b..]
                    .chars()
                    .next()
                    .map(char::len_utf8)
                    .unwrap_or(1);
                cursor = start_b + step;
            }
        }
        return;
    }
    let query_chars: Vec<char> = query.chars().collect();
    let line_chars: Vec<(usize, char)> = line.char_indices().collect();
    if query_chars.is_empty() || line_chars.len() < query_chars.len() {
        return;
    }
    let mut ci: usize = 0;
    let limit: usize = line_chars.len() - query_chars.len();
    while ci <= limit && out.len() < CODE_FIND_MAX_MATCHES {
        let mut matched: bool = true;
        for (qi, &qch) in query_chars.iter().enumerate() {
            if !chars_match_with_case(line_chars[ci + qi].1, qch, false) {
                matched = false;
                break;
            }
        }
        if matched {
            let start_b: usize = line_chars[ci].0;
            let last_ci: usize = ci + query_chars.len() - 1;
            let end_b: usize = line_chars[last_ci].0 + line_chars[last_ci].1.len_utf8();
            if !whole_word || matches_whole_word_bounds(line, start_b, end_b) {
                out.push(CodeFindMatch::new(line_index, start_b, end_b, pane));
                ci += query_chars.len();
                continue;
            }
        }
        ci += 1;
    }
}

/// Evaluates `query` across `lines` under `options`, tagging every match with `pane`.
///
/// # Arguments
///
/// - `&[&str]` - Source lines to search.
/// - `&str` - Query string.
/// - `CodeFindOptions` - Active search flags.
/// - `u8` - Pane discriminator (`0` default/left, `1` side-by-side right).
///
/// # Returns
///
/// - `CodeFindResult` - Collected matches and optional regex syntax error.
pub(crate) fn search_lines_internal(
    lines: &[&str],
    query: &str,
    options: CodeFindOptions,
    pane: u8,
) -> CodeFindResult {
    if query.is_empty() {
        return CodeFindResult::default();
    }
    if !options.get_use_regex() {
        let mut matches: Vec<CodeFindMatch> = Vec::new();
        for (line_idx, &line) in lines.iter().enumerate() {
            if matches.len() >= CODE_FIND_MAX_MATCHES {
                break;
            }
            collect_literal_matches_on_line(line, query, options, line_idx, pane, &mut matches);
        }
        return CodeFindResult {
            matches,
            regex_error: None,
        };
    }
    let compiled: CodeFindRegexNode = match compile_code_find_regex(query) {
        Ok(node) => node,
        Err(err_msg) => {
            return CodeFindResult {
                matches: Vec::new(),
                regex_error: Some(err_msg),
            };
        }
    };
    let match_case: bool = options.get_match_case();
    let whole_word: bool = options.get_whole_word();
    let mut matches: Vec<CodeFindMatch> = Vec::new();
    for (line_idx, &line) in lines.iter().enumerate() {
        if matches.len() >= CODE_FIND_MAX_MATCHES {
            break;
        }
        let mut pos: usize = 0;
        while pos <= line.len() && matches.len() < CODE_FIND_MAX_MATCHES {
            let mut steps: usize = 0;
            let ends: Vec<usize> = eval_regex_node(&compiled, line, pos, match_case, &mut steps);
            let accepted_end: Option<usize> = ends.into_iter().find(|&end_b: &usize| {
                end_b >= pos && (!whole_word || matches_whole_word_bounds(line, pos, end_b))
            });
            if let Some(end_b) = accepted_end {
                if end_b > pos {
                    matches.push(CodeFindMatch::new(line_idx, pos, end_b, pane));
                    pos = end_b;
                    continue;
                }
                if pos == line.len() {
                    break;
                }
                let step: usize = line[pos..].chars().next().map(char::len_utf8).unwrap_or(1);
                pos += step;
            } else {
                if pos == line.len() {
                    break;
                }
                let step: usize = line[pos..].chars().next().map(char::len_utf8).unwrap_or(1);
                pos += step;
            }
        }
    }
    CodeFindResult {
        matches,
        regex_error: None,
    }
}

/// Evaluates `query` against raw multi-line source code using the exact line-splitting semantics of `EuvCodeBlock`.
///
/// # Arguments
///
/// - `&str` - Raw code string.
/// - `&str` - Search query.
/// - `CodeFindOptions` - Active search flags.
///
/// # Returns
///
/// - `CodeFindResult` - Collected matches and optional regex error.
pub(crate) fn search_code_text_internal(
    code: &str,
    query: &str,
    options: CodeFindOptions,
) -> CodeFindResult {
    let lines: Vec<&str> = code.lines().chain(code.is_empty().then_some("")).collect();
    search_lines_internal(lines.as_slice(), query, options, 0)
}

/// Maps a raw UTF-8 byte offset within `raw_line` to its byte offset after replacing `\t` with `tab_spaces` spaces.
///
/// # Arguments
///
/// - `&str` - Unexpanded source line.
/// - `usize` - Number of ASCII space bytes replacing each `\t`.
/// - `usize` - Raw byte offset inside `raw_line`.
///
/// # Returns
///
/// - `usize` - Equivalent byte offset inside the tab-expanded line.
#[must_use]
pub(crate) fn map_raw_byte_to_expanded(
    raw_line: &str,
    tab_spaces: usize,
    raw_byte: usize,
) -> usize {
    let clamped: usize = raw_byte.min(raw_line.len());
    let tabs_before: usize = raw_line
        .as_bytes()
        .get(..clamped)
        .map(|slice: &[u8]| slice.iter().filter(|&&b: &&u8| b == b'\t').count())
        .unwrap_or(0);
    clamped + tabs_before.saturating_mul(tab_spaces.saturating_sub(1))
}

/// Collects expanded-line `(start_byte, end_byte, is_current)` match intervals for a specific `(line_index, pane)`.
///
/// # Arguments
///
/// - `&CodeFindState` - Active find widget state.
/// - `usize` - Zero-based line index.
/// - `u8` - Pane discriminator (`0` default/left, `1` side-by-side right).
/// - `&str` - Unexpanded raw line text.
/// - `usize` - Number of spaces per tab used when rendering this line (`2` for `EuvCodeBlock`, `4` for `EuvDiffViewer`).
///
/// # Returns
///
/// - `Vec<(usize, usize, bool)>` - Sorted expanded-line highlight intervals.
#[must_use]
pub(crate) fn collect_line_find_intervals(
    state: &CodeFindState,
    line_index: usize,
    pane: u8,
    raw_line: &str,
    tab_spaces: usize,
) -> Vec<(usize, usize, bool)> {
    if !state.get_open() || state.get_matches().is_empty() {
        return Vec::new();
    }
    let active_idx: usize = state.get_active_index().min(state.get_matches().len() - 1);
    let mut intervals: Vec<(usize, usize, bool)> = Vec::new();
    for (idx, m) in state.get_matches().iter().enumerate() {
        if m.get_line_index() == line_index && m.get_pane() == pane {
            let exp_start: usize =
                map_raw_byte_to_expanded(raw_line, tab_spaces, m.get_start_byte());
            let exp_end: usize = map_raw_byte_to_expanded(raw_line, tab_spaces, m.get_end_byte());
            if exp_end > exp_start {
                intervals.push((exp_start, exp_end, idx == active_idx));
            }
        }
    }
    intervals
}

/// Splits a rendered token span `[span_start, span_end)` against sorted line match intervals `(m_start, m_end, is_current)`.
///
/// # Arguments
///
/// - `usize` - Inclusive start byte offset of the span inside the expanded line.
/// - `usize` - Exclusive end byte offset of the span inside the expanded line.
/// - `&[(usize, usize, bool)]` - Sorted match intervals on the same expanded line.
///
/// # Returns
///
/// - `Vec<(usize, usize, CodeFindMatchHighlight)>` - Non-overlapping sub-spans covering `[span_start, span_end)`.
#[must_use]
pub(crate) fn split_span_by_find_intervals(
    span_start: usize,
    span_end: usize,
    intervals: &[(usize, usize, bool)],
) -> Vec<(usize, usize, CodeFindMatchHighlight)> {
    if span_start >= span_end {
        return Vec::new();
    }
    if intervals.is_empty() {
        return vec![(span_start, span_end, CodeFindMatchHighlight::None)];
    }
    let mut out: Vec<(usize, usize, CodeFindMatchHighlight)> = Vec::new();
    let mut cursor: usize = span_start;
    for &(m_start, m_end, is_current) in intervals.iter() {
        if m_end <= cursor {
            continue;
        }
        if m_start >= span_end {
            break;
        }
        let ov_start: usize = m_start.max(cursor);
        let ov_end: usize = m_end.min(span_end);
        if ov_start > cursor {
            out.push((cursor, ov_start, CodeFindMatchHighlight::None));
        }
        if ov_end > ov_start {
            let hl: CodeFindMatchHighlight = if is_current {
                CodeFindMatchHighlight::Current
            } else {
                CodeFindMatchHighlight::Other
            };
            out.push((ov_start, ov_end, hl));
            cursor = ov_end;
        }
    }
    if cursor < span_end {
        out.push((cursor, span_end, CodeFindMatchHighlight::None));
    }
    out
}

/// Extracts a single-line initial seed string from selected text inside a code block (matching VS Code's `seedSearchStringFromSelection`).
///
/// # Arguments
///
/// - `Option<String>` - Currently selected text inside the code block, if any.
///
/// # Returns
///
/// - `Option<String>` - Single-line non-empty seed query, or `None` when empty or multi-line.
#[must_use]
pub(crate) fn seed_query_from_selection(selected: Option<String>) -> Option<String> {
    let text: String = selected?;
    if text.is_empty() || text.contains('\n') || text.contains('\r') || text.len() > 256 {
        return None;
    }
    Some(text)
}

/// Focuses the find widget input node, optionally updates its value, and selects all text so typing immediately replaces it.
///
/// # Arguments
///
/// - `&mut SceneTree` - Mutable retained scene tree.
/// - `NodeId` - Find widget `NodeKind::Input` handle.
/// - `Option<&str>` - Optional replacement value to load into the input before selecting all.
pub(crate) fn focus_code_find_input_in_tree(
    tree: &mut SceneTree,
    input_node: NodeId,
    set_value_opt: Option<&str>,
) {
    if let Some(node) = tree.get_node_mut(input_node)
        && let NodeKind::Input(state) = node.get_mut_kind()
    {
        if let Some(val) = set_value_opt {
            let _: &mut InputNodeState = state.set_value(val.to_string());
        }
        let _: bool = state.select_all();
    }
    let _: Vec<(EventHandler, Event)> = tree.update_focus(Some(input_node));
    tree.set_caret_visible(true);
    let dirty: u16 = DIRTY_LAYOUT | DIRTY_PAINT;
    tree.mark_dirty(input_node, dirty | DIRTY_TEXT);
}

/// Updates all mounted VS Code `.find-widget` node styles, option toggles, counter label, disabled nav cursors, and visibility in place without dropping focus.
///
/// # Arguments
///
/// - `&mut SceneTree` - Mutable retained scene tree.
/// - `CodeFindWidgetHandles` - Mounted widget handles.
/// - `&CodeFindState` - Active find widget state.
/// - `CodeFindTheme` - Resolved VS Code find theme colors and radii.
/// - `&UiI18nStrings` - Active localized labels.
pub(crate) fn sync_code_find_bar_in_tree(
    tree: &mut SceneTree,
    handles: CodeFindWidgetHandles,
    state: &CodeFindState,
    theme: CodeFindTheme,
    i18n: &UiI18nStrings,
) {
    let is_open: bool = state.get_open();
    let strip_display: Display = if is_open {
        Display::Flex
    } else {
        Display::None
    };
    let dirty_layout: u16 = DIRTY_LAYOUT | DIRTY_SUBTREE_LAYOUT;
    let dirty_all: u16 = dirty_layout | DIRTY_PAINT;
    if let Some(strip) = tree.get_node_mut(handles.get_strip_node()) {
        let lay: &mut LayoutStyle = strip.get_mut_style().get_mut_layout();
        let changed_disp: bool = lay.get_display() != strip_display;
        let _: &mut LayoutStyle = lay.set_display(strip_display);
        let _: &mut PaintStyle = strip
            .get_mut_style()
            .get_mut_paint()
            .set_background(Some(theme.get_widget_bg()));
        tree.mark_dirty(
            handles.get_strip_node(),
            if changed_disp { dirty_all } else { DIRTY_PAINT },
        );
    }
    if let Some(box_n) = tree.get_node_mut(handles.get_box_node()) {
        let _: &mut PaintStyle = box_n
            .get_mut_style()
            .get_mut_paint()
            .set_background(Some(theme.get_widget_bg()))
            .set_border(Border::new(1.0, theme.get_widget_border()))
            .set_radius(CornerRadius::all(theme.get_widget_radius()));
        tree.mark_dirty(handles.get_box_node(), DIRTY_PAINT);
    }
    let has_error: bool = state.regex_error().is_some()
        || (!state.get_query().is_empty() && state.get_matches().is_empty());
    let input_border_color: Color = if state.regex_error().is_some() {
        theme.get_error_fg()
    } else if is_open {
        theme.get_focus_border()
    } else {
        theme.get_input_border()
    };
    if let Some(wrap_n) = tree.get_node_mut(handles.get_input_wrap_node()) {
        let _: &mut PaintStyle = wrap_n
            .get_mut_style()
            .get_mut_paint()
            .set_background(Some(theme.get_input_bg()))
            .set_border(Border::new(1.0, input_border_color))
            .set_radius(CornerRadius::all(theme.get_button_radius()));
        tree.mark_dirty(handles.get_input_wrap_node(), DIRTY_PAINT);
    }
    if let Some(in_n) = tree.get_node_mut(handles.get_input_node()) {
        let _: &mut TextStyle = in_n
            .get_mut_style()
            .get_mut_text()
            .set_color(theme.get_input_fg());
        let _: &mut PaintStyle = in_n
            .get_mut_style()
            .get_mut_paint()
            .set_background(Some(COLOR_TRANSPARENT));
        if let NodeKind::Input(in_st) = in_n.get_mut_kind() {
            if in_st.get_placeholder().as_str() != i18n.get_find_placeholder().as_ref() {
                let _: &mut InputNodeState =
                    in_st.set_placeholder(i18n.get_find_placeholder().to_string());
            }
            if in_st.get_value().as_str() != state.get_query().as_str() {
                let _: &mut InputNodeState = in_st.set_value(state.get_query().clone());
            }
        }
        tree.mark_dirty(handles.get_input_node(), DIRTY_PAINT | DIRTY_TEXT);
    }
    let opts: CodeFindOptions = state.get_options();
    let option_specs: [(NodeId, NodeId, bool, &str); 3] = [
        (
            handles.get_case_btn(),
            handles.get_case_txt(),
            opts.get_match_case(),
            i18n.get_find_match_case().as_ref(),
        ),
        (
            handles.get_word_btn(),
            handles.get_word_txt(),
            opts.get_whole_word(),
            i18n.get_find_whole_word().as_ref(),
        ),
        (
            handles.get_regex_btn(),
            handles.get_regex_txt(),
            opts.get_use_regex(),
            i18n.get_find_regex().as_ref(),
        ),
    ];
    for (btn_id, txt_id, is_active, a11y_lbl) in option_specs {
        let btn_bg: Color = if is_active {
            theme.get_option_active_bg()
        } else {
            COLOR_TRANSPARENT
        };
        let btn_border: Color = if is_active {
            theme.get_focus_border()
        } else {
            COLOR_TRANSPARENT
        };
        let txt_fg: Color = if is_active {
            theme.get_option_active_fg()
        } else {
            theme.get_icon_fg()
        };
        let mut hover_paint: PaintStyle = PaintStyle::default();
        let _: &mut PaintStyle = hover_paint
            .set_background(Some(if is_active {
                theme.get_option_active_bg()
            } else {
                theme.get_option_hover_bg()
            }))
            .set_border(Border::new(1.0, btn_border))
            .set_radius(CornerRadius::all(theme.get_button_radius()))
            .set_cursor(CursorIcon::Pointer);
        if let Some(btn_n) = tree.get_node_mut(btn_id) {
            let _: &mut PaintStyle = btn_n
                .get_mut_style()
                .get_mut_paint()
                .set_background(Some(btn_bg))
                .set_border(Border::new(1.0, btn_border))
                .set_radius(CornerRadius::all(theme.get_button_radius()))
                .set_cursor(CursorIcon::Pointer);
            let _: &mut SceneNode = btn_n.set_hover_style(Some(hover_paint));
            let mut a11y: A11yProps = A11yProps::new(A11yRole::Button, a11y_lbl.to_string());
            let _: &mut A11yProps = a11y.set_checked(Some(is_active));
            *btn_n.get_mut_a11y() = Some(a11y);
            tree.mark_dirty(btn_id, DIRTY_PAINT);
        }
        if let Some(txt_n) = tree.get_node_mut(txt_id) {
            let _: &mut TextStyle = txt_n.get_mut_style().get_mut_text().set_color(txt_fg);
            tree.mark_dirty(txt_id, DIRTY_PAINT);
        }
    }
    let counter_text: String = state.counter_label(i18n);
    let counter_fg: Color = if has_error {
        theme.get_error_fg()
    } else {
        theme.get_widget_fg()
    };
    if let Some(cnt_n) = tree.get_node_mut(handles.get_count_txt()) {
        let changed_txt: bool = matches!(
            cnt_n.get_kind(),
            NodeKind::Text(existing) if existing.as_str() != counter_text.as_str()
        );
        if changed_txt {
            let _: &mut SceneNode = cnt_n.set_kind(NodeKind::Text(counter_text));
        }
        let _: &mut TextStyle = cnt_n.get_mut_style().get_mut_text().set_color(counter_fg);
        let dirty_text: u16 = DIRTY_LAYOUT | DIRTY_TEXT;
        let mask: u16 = if changed_txt {
            dirty_text | DIRTY_PAINT
        } else {
            DIRTY_PAINT
        };
        tree.mark_dirty(handles.get_count_txt(), mask);
    }
    let nav_enabled: bool = state.has_matches();
    let nav_specs: [(NodeId, NodeId, bool, &str); 3] = [
        (
            handles.get_prev_btn(),
            handles.get_prev_icon(),
            nav_enabled,
            i18n.get_find_prev().as_ref(),
        ),
        (
            handles.get_next_btn(),
            handles.get_next_icon(),
            nav_enabled,
            i18n.get_find_next().as_ref(),
        ),
        (
            handles.get_close_btn(),
            handles.get_close_icon(),
            true,
            i18n.get_close().as_ref(),
        ),
    ];
    for (btn_id, icon_id, enabled, a11y_lbl) in nav_specs {
        let cursor: CursorIcon = if enabled {
            CursorIcon::Pointer
        } else {
            CursorIcon::NotAllowed
        };
        let hover_opt: Option<PaintStyle> = if enabled {
            let mut hp: PaintStyle = PaintStyle::default();
            let _: &mut PaintStyle = hp
                .set_background(Some(theme.get_option_hover_bg()))
                .set_radius(CornerRadius::all(theme.get_button_radius()))
                .set_cursor(CursorIcon::Pointer);
            Some(hp)
        } else {
            None
        };
        if let Some(btn_n) = tree.get_node_mut(btn_id) {
            let _: &mut PaintStyle = btn_n
                .get_mut_style()
                .get_mut_paint()
                .set_background(Some(COLOR_TRANSPARENT))
                .set_radius(CornerRadius::all(theme.get_button_radius()))
                .set_cursor(cursor);
            let _: &mut SceneNode = btn_n.set_hover_style(hover_opt);
            let mut a11y: A11yProps = A11yProps::new(A11yRole::Button, a11y_lbl.to_string());
            let _: &mut A11yProps = a11y.set_disabled(!enabled);
            *btn_n.get_mut_a11y() = Some(a11y);
            tree.mark_dirty(btn_id, DIRTY_PAINT);
        }
        tree.mark_dirty(icon_id, DIRTY_PAINT);
    }
}

/// Builds one inline VS Code find option toggle button (`Aa`, `ab`, or `.*`) inside the scene tree.
///
/// # Arguments
///
/// - `&mut SceneTree` - Mutable retained scene tree.
/// - `CodeFindTheme` - Resolved find widget theme colors and radii.
/// - `&str` - Compact monospace button caption.
/// - `&str` - Accessible button label.
///
/// # Returns
///
/// - `(NodeId, NodeId)` - Created `(button_node, label_node)` handles.
fn build_code_find_option_btn_in_tree(
    tree_ref: &mut SceneTree,
    theme: CodeFindTheme,
    caption: &str,
    a11y_lbl: &str,
) -> (NodeId, NodeId) {
    let mut btn_st: Style = style! {
        Text::SelectMode(TextSelectMode::None)
    };
    let _: &mut LayoutStyle = btn_st
        .get_mut_layout()
        .set_flex_direction(FlexDirection::Row)
        .set_justify_content(JustifyContent::Center)
        .set_align_items(AlignItems::Center)
        .set_width(Length::Number(CODE_FIND_OPTION_BTN_SIZE))
        .set_height(Length::Number(CODE_FIND_OPTION_BTN_SIZE))
        .set_flex_shrink(0.0);
    let _: &mut PaintStyle = btn_st
        .get_mut_paint()
        .set_background(Some(COLOR_TRANSPARENT))
        .set_border(Border::new(1.0, COLOR_TRANSPARENT))
        .set_radius(CornerRadius::all(theme.get_button_radius()))
        .set_cursor(CursorIcon::Pointer);
    let btn_id: NodeId = tree_ref.create_view(btn_st);
    let mut txt_st: Style = style! {
        Text::SelectMode(TextSelectMode::None)
    };
    let _: &mut TextStyle = txt_st
        .get_mut_text()
        .set_family(FontFamily::Monospace)
        .set_font_size(10.5)
        .set_weight(FontWeight::SemiBold)
        .set_color(theme.get_icon_fg())
        .set_overflow(TextOverflow::Clip);
    let txt_id: NodeId = tree_ref.create_text(caption.to_string(), txt_st);
    tree_ref.append_child(btn_id, txt_id);
    if let Some(bn) = tree_ref.get_node_mut(btn_id) {
        bn.get_mut_interaction().set_focusable(true);
        *bn.get_mut_a11y() = Some(A11yProps::new(A11yRole::Button, a11y_lbl.to_string()));
    }
    (btn_id, txt_id)
}

/// Builds one icon navigation or close button inside the VS Code find widget.
///
/// # Arguments
///
/// - `&mut SceneTree` - Mutable retained scene tree.
/// - `ThemeTokens` - Base theme tokens for live theme resolution.
/// - `CodeFindTheme` - Initial resolved find widget theme.
/// - `Signal<CodeFindState>` - Reactive find state controlling disabled appearance.
/// - `(EuvIconName, bool, &str)` - Tuple of `(icon_name, always_enabled, a11y_label)`.
///
/// # Returns
///
/// - `(NodeId, NodeId)` - Created `(button_node, icon_canvas_node)` handles.
fn build_code_find_nav_btn_in_tree(
    tree_ref: &mut SceneTree,
    base_tokens: ThemeTokens,
    theme: CodeFindTheme,
    find_sig: Signal<CodeFindState>,
    spec: (EuvIconName, bool, &str),
) -> (NodeId, NodeId) {
    let (icon_name, always_enabled, a11y_lbl): (EuvIconName, bool, &str) = spec;
    let mut btn_st: Style = style! {
        Text::SelectMode(TextSelectMode::None)
    };
    let _: &mut LayoutStyle = btn_st
        .get_mut_layout()
        .set_flex_direction(FlexDirection::Row)
        .set_justify_content(JustifyContent::Center)
        .set_align_items(AlignItems::Center)
        .set_width(Length::Number(CODE_FIND_NAV_BTN_SIZE))
        .set_height(Length::Number(CODE_FIND_NAV_BTN_SIZE))
        .set_flex_shrink(0.0);
    let _: &mut PaintStyle = btn_st
        .get_mut_paint()
        .set_background(Some(COLOR_TRANSPARENT))
        .set_radius(CornerRadius::all(theme.get_button_radius()))
        .set_cursor(if always_enabled {
            CursorIcon::Pointer
        } else {
            CursorIcon::NotAllowed
        });
    let btn_id: NodeId = tree_ref.create_view(btn_st);
    let mut icon_st: Style = Style::default();
    let _: &mut LayoutStyle = icon_st
        .get_mut_layout()
        .set_width(Length::Number(13.0))
        .set_height(Length::Number(13.0))
        .set_flex_shrink(0.0);
    let painter: CanvasDrawCallback = Rc::new(RefCell::new(
        move |bounds: Rect, draw_list: &mut DisplayList| {
            let cur_theme: CodeFindTheme =
                CodeFindTheme::resolve(live_tokens_untracked(base_tokens));
            let enabled: bool = always_enabled
                || find_sig
                    .try_get_untracked()
                    .is_some_and(|st: CodeFindState| st.has_matches());
            let fg: Color = if enabled {
                cur_theme.get_icon_fg()
            } else {
                cur_theme.get_disabled_fg()
            };
            draw_euv_icon(icon_name, bounds, draw_list, fg);
        },
    ));
    let icon_id: NodeId =
        tree_ref.create_canvas_with_caching(icon_st, CanvasCaching::RetainedStatic, painter);
    tree_ref.append_child(btn_id, icon_id);
    if let Some(bn) = tree_ref.get_node_mut(btn_id) {
        bn.get_mut_interaction().set_focusable(true);
        let mut a11y: A11yProps = A11yProps::new(A11yRole::Button, a11y_lbl.to_string());
        let _: &mut A11yProps = a11y.set_disabled(!always_enabled);
        *bn.get_mut_a11y() = Some(a11y);
    }
    (btn_id, icon_id)
}

/// Attaches a click handler for one find option toggle button (`0 = case`, `1 = whole word`, `2 = regex`).
///
/// # Arguments
///
/// - `&mut SceneTree` - Mutable retained scene tree.
/// - `(NodeId, NodeId, u8)` - Tuple of `(button_node, input_node, mode_kind)`.
/// - `Signal<CodeFindState>` - Reactive find state signal.
/// - `SceneHandle` - Shared scene handle for restoring focus to the find input.
/// - `CodeFindSearchCallback` - Search evaluator callback.
/// - `CodeFindRevealCallback` - Active match reveal callback.
fn attach_code_find_toggle_in_tree(
    tree_ref: &mut SceneTree,
    target: (NodeId, NodeId, u8),
    find_sig: Signal<CodeFindState>,
    sc: SceneHandle,
    srch: CodeFindSearchCallback,
    rev: CodeFindRevealCallback,
) {
    let (btn_id, input_node, mode_kind): (NodeId, NodeId, u8) = target;
    let handler: EventHandler = Rc::new(RefCell::new(move |_: &Event| {
        let mut st: CodeFindState = find_sig.get_untracked();
        match mode_kind {
            0 => st.toggle_match_case(),
            1 => st.toggle_whole_word(),
            _ => st.toggle_use_regex(),
        }
        let res: CodeFindResult = srch(st.get_query().as_str(), st.get_options());
        st.apply_search(res);
        let active_opt: Option<CodeFindMatch> = st.active_match();
        let _: bool = find_sig.set_if_changed(st);
        sc.with_write(
            |sc_tree: &mut SceneTree| {
                let _: Vec<(EventHandler, Event)> = sc_tree.update_focus(Some(input_node));
            },
            (),
        );
        if let Some(m) = active_opt {
            rev(m);
        }
    }));
    if let Some(bn) = tree_ref.get_node_mut(btn_id) {
        bn.get_mut_handlers().set_on_click(Some(handler));
    }
}

/// Mounts the complete VS Code `.find-widget` bar directly into `tree` (hidden via `Display::None` until opened by `Ctrl+F` / `Cmd+F`).
///
/// # Arguments
///
/// - `&mut SceneTree` - Mutable retained scene tree.
/// - `SceneHandle` - Shared scene handle captured by widget callbacks.
/// - `ThemeTokens` - Base theme tokens for live theme resolution.
/// - `Signal<CodeFindState>` - Reactive find state signal shared with the host code block or diff viewer.
/// - `CodeFindSearchCallback` - Callback evaluating a search query against the host lines.
/// - `CodeFindRevealCallback` - Callback scrolling/expanding the host view to reveal a selected match.
///
/// # Returns
///
/// - `CodeFindWidgetHandles` - Mounted widget handles for direct focus and reactive synchronization.
pub(crate) fn mount_code_find_bar_in_tree(
    tree: &mut SceneTree,
    scene: SceneHandle,
    base_tokens: ThemeTokens,
    find_sig: Signal<CodeFindState>,
    run_search: CodeFindSearchCallback,
    on_reveal_match: CodeFindRevealCallback,
) -> CodeFindWidgetHandles {
    let init_tok: ThemeTokens = live_tokens_untracked(base_tokens);
    let theme: CodeFindTheme = CodeFindTheme::resolve(init_tok);
    let i18n: UiI18nStrings = UiI18nStrings::current();
    let mut strip_st: Style = style! {
        Text::SelectMode(TextSelectMode::None)
    };
    let _: &mut LayoutStyle = strip_st
        .get_mut_layout()
        .set_display(Display::None)
        .set_flex_direction(FlexDirection::Row)
        .set_flex_wrap(FlexWrap::NoWrap)
        .set_justify_content(JustifyContent::End)
        .set_align_items(AlignItems::Center)
        .set_width(Length::Percent(100.0))
        .set_min_width(Length::Number(0.0))
        .set_flex_shrink(0.0)
        .set_padding(Edges::new(3.0, 6.0, 3.0, 6.0))
        .set_overflow(Overflow::Hidden);
    let _: &mut PaintStyle = strip_st
        .get_mut_paint()
        .set_background(Some(theme.get_widget_bg()));
    let strip_node: NodeId = tree.create_view(strip_st);
    if let Some(sn) = tree.get_node_mut(strip_node) {
        *sn.get_mut_a11y() = Some(A11yProps::new(
            A11yRole::Region,
            CODE_FIND_A11Y_REGION.to_string(),
        ));
    }
    let mut box_st: Style = style! {
        Text::SelectMode(TextSelectMode::None)
    };
    let _: &mut LayoutStyle = box_st
        .get_mut_layout()
        .set_flex_direction(FlexDirection::Row)
        .set_flex_wrap(FlexWrap::NoWrap)
        .set_align_items(AlignItems::Center)
        .set_width(Length::Percent(100.0))
        .set_max_width(Length::Number(CODE_FIND_BAR_MAX_WIDTH))
        .set_min_width(Length::Number(0.0))
        .set_height(Length::Number(CODE_FIND_BAR_HEIGHT))
        .set_flex_shrink(1.0)
        .set_padding(Edges::new(4.0, 5.0, 4.0, 6.0))
        .set_column_gap(4.0)
        .set_overflow(Overflow::Hidden);
    let _: &mut PaintStyle = box_st
        .get_mut_paint()
        .set_background(Some(theme.get_widget_bg()))
        .set_border(Border::new(1.0, theme.get_widget_border()))
        .set_radius(CornerRadius::all(theme.get_widget_radius()));
    let box_node: NodeId = tree.create_view(box_st);
    let mut input_wrap_st: Style = Style::default();
    let _: &mut LayoutStyle = input_wrap_st
        .get_mut_layout()
        .set_flex_direction(FlexDirection::Row)
        .set_flex_wrap(FlexWrap::NoWrap)
        .set_align_items(AlignItems::Center)
        .set_flex_grow(1.0)
        .set_flex_shrink(1.0)
        .set_flex_basis(Length::Number(0.0))
        .set_min_width(Length::Number(88.0))
        .set_height(Length::Number(CODE_FIND_INPUT_HEIGHT))
        .set_padding(Edges::new(0.0, 3.0, 0.0, 6.0))
        .set_column_gap(2.0)
        .set_overflow(Overflow::Hidden);
    let _: &mut PaintStyle = input_wrap_st
        .get_mut_paint()
        .set_background(Some(theme.get_input_bg()))
        .set_border(Border::new(1.0, theme.get_focus_border()))
        .set_radius(CornerRadius::all(theme.get_button_radius()));
    let input_wrap_node: NodeId = tree.create_view(input_wrap_st);
    let mut input_state: InputNodeState = InputNodeState::default();
    let _: &mut InputNodeState =
        input_state.set_placeholder(i18n.get_find_placeholder().to_string());
    let mut input_st: Style = Style::default();
    let _: &mut LayoutStyle = input_st
        .get_mut_layout()
        .set_flex_grow(1.0)
        .set_flex_shrink(1.0)
        .set_flex_basis(Length::Number(0.0))
        .set_min_width(Length::Number(32.0))
        .set_height(Length::Percent(100.0))
        .set_padding(Edges::new(2.0, 2.0, 2.0, 0.0));
    let _: &mut TextStyle = input_st
        .get_mut_text()
        .set_font_size(12.5)
        .set_line_height(1.25)
        .set_color(theme.get_input_fg())
        .set_overflow(TextOverflow::Clip);
    let _: &mut PaintStyle = input_st
        .get_mut_paint()
        .set_background(Some(COLOR_TRANSPARENT))
        .set_cursor(CursorIcon::Text);
    let input_node: NodeId = tree.create_input(input_state, input_st);
    if let Some(in_n) = tree.get_node_mut(input_node) {
        in_n.get_mut_interaction().set_focusable(true);
        *in_n.get_mut_a11y() = Some(A11yProps::new(
            A11yRole::TextInput,
            i18n.get_find_placeholder().to_string(),
        ));
    }
    let (case_btn, case_txt): (NodeId, NodeId) = build_code_find_option_btn_in_tree(
        tree,
        theme,
        CODE_FIND_OPT_CASE_TEXT,
        i18n.get_find_match_case().as_ref(),
    );
    let (word_btn, word_txt): (NodeId, NodeId) = build_code_find_option_btn_in_tree(
        tree,
        theme,
        CODE_FIND_OPT_WORD_TEXT,
        i18n.get_find_whole_word().as_ref(),
    );
    let (regex_btn, regex_txt): (NodeId, NodeId) = build_code_find_option_btn_in_tree(
        tree,
        theme,
        CODE_FIND_OPT_REGEX_TEXT,
        i18n.get_find_regex().as_ref(),
    );
    tree.append_children(
        input_wrap_node,
        &[input_node, case_btn, word_btn, regex_btn],
    );
    let mut count_st: Style = style! {
        Text::SelectMode(TextSelectMode::None)
    };
    let _: &mut LayoutStyle = count_st
        .get_mut_layout()
        .set_flex_shrink(0.0)
        .set_min_width(Length::Number(52.0))
        .set_padding(Edges::symmetric(0.0, 2.0));
    let _: &mut TextStyle = count_st
        .get_mut_text()
        .set_font_size(11.0)
        .set_color(theme.get_widget_fg())
        .set_align(TextAlign::Center)
        .set_overflow(TextOverflow::Clip);
    let count_txt: NodeId = tree.create_text(i18n.get_find_no_results().to_string(), count_st);
    let (prev_btn, prev_icon): (NodeId, NodeId) = build_code_find_nav_btn_in_tree(
        tree,
        base_tokens,
        theme,
        find_sig,
        (EuvIconName::ArrowUp, false, i18n.get_find_prev().as_ref()),
    );
    let (next_btn, next_icon): (NodeId, NodeId) = build_code_find_nav_btn_in_tree(
        tree,
        base_tokens,
        theme,
        find_sig,
        (EuvIconName::ArrowDown, false, i18n.get_find_next().as_ref()),
    );
    let (close_btn, close_icon): (NodeId, NodeId) = build_code_find_nav_btn_in_tree(
        tree,
        base_tokens,
        theme,
        find_sig,
        (EuvIconName::Close, true, i18n.get_close().as_ref()),
    );
    tree.append_children(
        box_node,
        &[input_wrap_node, count_txt, prev_btn, next_btn, close_btn],
    );
    tree.append_child(strip_node, box_node);
    let handles: CodeFindWidgetHandles = CodeFindWidgetHandles {
        strip_node,
        box_node,
        input_wrap_node,
        input_node,
        case_btn,
        case_txt,
        word_btn,
        word_txt,
        regex_btn,
        regex_txt,
        count_txt,
        prev_btn,
        prev_icon,
        next_btn,
        next_icon,
        close_btn,
        close_icon,
    };
    let search_change: CodeFindSearchCallback = Rc::clone(&run_search);
    let reveal_change: CodeFindRevealCallback = Rc::clone(&on_reveal_match);
    let on_input_change: EventHandler = Rc::new(RefCell::new(move |ev: &Event| {
        if let EventKind::Change(next_query) = ev.get_kind() {
            let mut st: CodeFindState = find_sig.get_untracked();
            let _: &mut CodeFindState = st.set_query(next_query.clone()).set_active_index(0);
            let res: CodeFindResult = search_change(st.get_query().as_str(), st.get_options());
            st.apply_search(res);
            let active_opt: Option<CodeFindMatch> = st.active_match();
            let _: bool = find_sig.set_if_changed(st);
            if let Some(m) = active_opt {
                reveal_change(m);
            }
        }
    }));
    let search_key: CodeFindSearchCallback = Rc::clone(&run_search);
    let reveal_key: CodeFindRevealCallback = Rc::clone(&on_reveal_match);
    let scene_key: SceneHandle = scene.clone();
    let on_input_key: EventHandler = Rc::new(RefCell::new(move |ev: &Event| {
        let EventKind::KeyDown(code, mods) = *ev.get_kind() else {
            return;
        };
        if code == KeyCode::Escape {
            let mut st: CodeFindState = find_sig.get_untracked();
            if st.get_open() {
                let _: &mut CodeFindState = st.set_open(false);
                let _: bool = find_sig.set_if_changed(st);
                scene_key.with_write(
                    |sc_tree: &mut SceneTree| {
                        let _: Vec<(EventHandler, Event)> = sc_tree.update_focus(None);
                    },
                    (),
                );
            }
            return;
        }
        if code == KeyCode::Enter || code == KeyCode::F3 {
            let mut st: CodeFindState = find_sig.get_untracked();
            let target_opt: Option<CodeFindMatch> = if mods.get_shift() {
                st.step_prev()
            } else {
                st.step_next()
            };
            let _: bool = find_sig.set_if_changed(st);
            if let Some(m) = target_opt {
                reveal_key(m);
            }
            return;
        }
        if mods.get_alt() && !mods.get_ctrl() && !mods.get_meta() {
            let mut st: CodeFindState = find_sig.get_untracked();
            let toggled: bool = match code {
                KeyCode::Character('c' | 'C') => {
                    st.toggle_match_case();
                    true
                }
                KeyCode::Character('w' | 'W') => {
                    st.toggle_whole_word();
                    true
                }
                KeyCode::Character('r' | 'R') => {
                    st.toggle_use_regex();
                    true
                }
                _ => false,
            };
            if toggled {
                let res: CodeFindResult = search_key(st.get_query().as_str(), st.get_options());
                st.apply_search(res);
                let active_opt: Option<CodeFindMatch> = st.active_match();
                let _: bool = find_sig.set_if_changed(st);
                if let Some(m) = active_opt {
                    reveal_key(m);
                }
            }
        }
    }));
    if let Some(in_n) = tree.get_node_mut(input_node) {
        let handlers: &mut EventHandlers = in_n.get_mut_handlers();
        handlers.set_on_change(Some(on_input_change));
        handlers.set_on_key_down(Some(on_input_key));
    }
    attach_code_find_toggle_in_tree(
        tree,
        (case_btn, input_node, 0),
        find_sig,
        scene.clone(),
        Rc::clone(&run_search),
        Rc::clone(&on_reveal_match),
    );
    attach_code_find_toggle_in_tree(
        tree,
        (word_btn, input_node, 1),
        find_sig,
        scene.clone(),
        Rc::clone(&run_search),
        Rc::clone(&on_reveal_match),
    );
    attach_code_find_toggle_in_tree(
        tree,
        (regex_btn, input_node, 2),
        find_sig,
        scene.clone(),
        Rc::clone(&run_search),
        Rc::clone(&on_reveal_match),
    );
    let rev_prev: Rc<dyn Fn(CodeFindMatch)> = Rc::clone(&on_reveal_match);
    let sc_prev: SceneHandle = scene.clone();
    let on_prev_click: EventHandler = Rc::new(RefCell::new(move |_: &Event| {
        let mut st: CodeFindState = find_sig.get_untracked();
        if !st.has_matches() {
            return;
        }
        let target_opt: Option<CodeFindMatch> = st.step_prev();
        let _: bool = find_sig.set_if_changed(st);
        sc_prev.with_write(
            |sc_tree: &mut SceneTree| {
                let _: Vec<(EventHandler, Event)> = sc_tree.update_focus(Some(input_node));
            },
            (),
        );
        if let Some(m) = target_opt {
            rev_prev(m);
        }
    }));
    let rev_next: Rc<dyn Fn(CodeFindMatch)> = Rc::clone(&on_reveal_match);
    let sc_next: SceneHandle = scene.clone();
    let on_next_click: EventHandler = Rc::new(RefCell::new(move |_: &Event| {
        let mut st: CodeFindState = find_sig.get_untracked();
        if !st.has_matches() {
            return;
        }
        let target_opt: Option<CodeFindMatch> = st.step_next();
        let _: bool = find_sig.set_if_changed(st);
        sc_next.with_write(
            |sc_tree: &mut SceneTree| {
                let _: Vec<(EventHandler, Event)> = sc_tree.update_focus(Some(input_node));
            },
            (),
        );
        if let Some(m) = target_opt {
            rev_next(m);
        }
    }));
    let sc_close: SceneHandle = scene.clone();
    let on_close_click: EventHandler = Rc::new(RefCell::new(move |_: &Event| {
        let mut st: CodeFindState = find_sig.get_untracked();
        if st.get_open() {
            let _: &mut CodeFindState = st.set_open(false);
            let _: bool = find_sig.set_if_changed(st);
            sc_close.with_write(
                |sc_tree: &mut SceneTree| {
                    let _: Vec<(EventHandler, Event)> = sc_tree.update_focus(None);
                },
                (),
            );
        }
    }));
    if let Some(bn) = tree.get_node_mut(prev_btn) {
        bn.get_mut_handlers().set_on_click(Some(on_prev_click));
    }
    if let Some(bn) = tree.get_node_mut(next_btn) {
        bn.get_mut_handlers().set_on_click(Some(on_next_click));
    }
    if let Some(bn) = tree.get_node_mut(close_btn) {
        bn.get_mut_handlers().set_on_click(Some(on_close_click));
    }
    mark_theme_owned(
        tree,
        &[
            strip_node,
            box_node,
            input_wrap_node,
            input_node,
            case_btn,
            case_txt,
            word_btn,
            word_txt,
            regex_btn,
            regex_txt,
            count_txt,
            prev_btn,
            prev_icon,
            next_btn,
            next_icon,
            close_btn,
            close_icon,
        ],
    );
    let sc_sync: SceneHandle = scene;
    let first_sync: Cell<bool> = Cell::new(true);
    let (bar_scope, _): (Scope, Effect) = Scope::run(|_: Scope| {
        Effect::new(move || {
            let live_tok: ThemeTokens = use_live_tokens(base_tokens);
            let cur_state: CodeFindState = find_sig.get();
            let cur_i18n: UiI18nStrings = UiI18nStrings::use_global().get();
            if first_sync.replace(false) && !cur_state.get_open() {
                return;
            }
            let live_theme: CodeFindTheme = CodeFindTheme::resolve(live_tok);
            sc_sync.with_write(
                |sc_tree: &mut SceneTree| {
                    sync_code_find_bar_in_tree(sc_tree, handles, &cur_state, live_theme, &cur_i18n);
                },
                (),
            );
        })
    });
    tree.attach_scope(strip_node, bar_scope);
    handles
}
