use super::*;

/// Public static OpenUI-Lang compiler entrypoints on [`EuvOpenUiParser`].
impl EuvOpenUiParser {
    /// Returns `true` when `raw` looks like a line-oriented OpenUI-Lang program (`ident = Component(...)`).
    ///
    /// # Arguments
    ///
    /// - `&str` - Raw payload string.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when OpenUI-Lang syntax is detected.
    #[must_use]
    pub fn looks_like_openui(raw: &str) -> bool {
        looks_like_ai_openui(raw)
    }

    /// Compiles a zero-JSON OpenUI-Lang program into a validated [`AiDynamicSpec`].
    ///
    /// # Arguments
    ///
    /// - `&str` - Raw or fenced OpenUI-Lang source text.
    /// - `bool` - Enables progressive streaming tolerance when `true`.
    ///
    /// # Returns
    ///
    /// - `Result<AiDynamicSpec, AiDynamicParseError>` - Validated specification or parse error.
    pub fn compile(raw: &str, streaming: bool) -> Result<AiDynamicSpec, AiDynamicParseError> {
        compile_ai_openui_to_spec(raw, streaming)
    }
}

/// Incremental dual-syntax (OpenUI-Lang + JSON) streaming methods for [`AiDynamicStreamCompiler`].
impl AiDynamicStreamCompiler {
    /// Creates a fresh empty [`AiDynamicStreamCompiler`].
    ///
    /// # Returns
    ///
    /// - `Self` - Initial compiler in [`AiDynamicStreamPhase::Awaiting`].
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Returns the latest compiled renderable specification, if available.
    ///
    /// # Returns
    ///
    /// - `Option<&AiDynamicSpec>` - Latest valid specification.
    #[must_use]
    pub fn latest_spec(&self) -> Option<&AiDynamicSpec> {
        let Self { latest_spec, .. } = self;
        latest_spec.as_ref()
    }

    /// Appends a streaming token delta and returns `true` when the compiled specification or phase changed.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable stream compiler.
    /// - `&str` - Newly arrived token chunk.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when UI should update.
    pub fn push_chunk(&mut self, delta: &str) -> bool {
        if delta.is_empty() {
            return false;
        }
        let next_chunks: u64 = self.get_total_chunks().saturating_add(1);
        let _: &mut Self = self.set_total_chunks(next_chunks);
        self.get_mut_buffer().push_str(delta);
        self.recompile_current_buffer()
    }

    /// Replaces the accumulated stream buffer with `source` and incrementally parses JSON or OpenUI-Lang.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable stream compiler.
    /// - `&str` - Full accumulated source text received so far.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when the compiled specification or phase changed.
    pub fn update_source(&mut self, source: &str) -> bool {
        if source == self.get_buffer() {
            return false;
        }
        if !self.get_buffer().is_empty() && source.starts_with(self.get_buffer()) {
            let prefix_len: usize = self.get_buffer().len();
            let delta: &str = &source[prefix_len..];
            return self.push_chunk(delta);
        }
        self.reset_incremental_state();
        let next_chunks: u64 = self.get_total_chunks().saturating_add(1);
        let _: &mut Self = self
            .set_total_chunks(next_chunks)
            .set_buffer(source.to_string());
        self.recompile_current_buffer()
    }

    /// Resets incremental cursor caches when the stream source is replaced non-monotonically.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable stream compiler.
    fn reset_incremental_state(&mut self) {
        let _: &mut Self = self
            .set_syntax_mode(AiDynamicStreamSyntax::Unknown)
            .set_committed_offset(0)
            .set_committed_statement_count(0)
            .set_in_triple(false)
            .set_in_quote(None)
            .set_escaped(false)
            .set_fence_body_start(None)
            .set_has_opening_fence(false)
            .set_fence_closed(false);
        self.get_mut_pending_stmt().clear();
        self.get_mut_delim_stack().clear();
        let Self {
            committed_program, ..
        } = self;
        *committed_program = AiOpenUiProgram::default();
    }

    /// Commits a freshly compiled specification and updates streaming phase and revision monotonically.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable stream compiler.
    /// - `AiDynamicSpec` - Newly compiled specification.
    /// - `AiDynamicStreamPhase` - Target lifecycle phase (`Streaming` or `Complete`).
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when phase or specification changed.
    fn commit_compiled_spec(
        &mut self,
        spec: AiDynamicSpec,
        next_phase: AiDynamicStreamPhase,
    ) -> bool {
        let prev_phase: AiDynamicStreamPhase = self.get_phase();
        let changed: bool = prev_phase != next_phase || self.latest_spec() != Some(&spec);
        let _: &mut Self = self.set_phase(next_phase);
        if changed {
            let next_rev: u64 = self.get_revision().saturating_add(1);
            let _: &mut Self = self.set_revision(next_rev);
            let Self { latest_spec, .. } = self;
            *latest_spec = Some(spec);
        }
        changed
    }

    /// Advances the OpenUI-Lang incremental statement cursor over newly arrived complete lines and compiles the current snapshot in O(1) amortized work per chunk.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable stream compiler.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when the compiled specification or phase changed.
    fn compile_openui_incremental(&mut self) -> bool {
        if self.get_fence_body_start().is_none() {
            let buf_view: &str = self.get_buffer();
            let trimmed_start: usize = buf_view.len().saturating_sub(buf_view.trim_start().len());
            let rest: &str = &buf_view[trimmed_start..];
            if let Some(after_open) = rest.strip_prefix(AI_DYNAMIC_FENCE_PREFIX) {
                let Some(nl_idx) = after_open.find('\n') else {
                    return false;
                };
                let body_start: usize = trimmed_start + AI_DYNAMIC_FENCE_PREFIX.len() + nl_idx + 1;
                let _: &mut Self = self
                    .set_has_opening_fence(true)
                    .set_fence_body_start(Some(body_start))
                    .set_committed_offset(body_start);
            } else {
                let _: &mut Self = self
                    .set_has_opening_fence(false)
                    .set_fence_body_start(Some(trimmed_start))
                    .set_committed_offset(trimmed_start);
            }
        }
        let committed_start: usize = self.get_committed_offset();
        let mut scan_end: usize = self.get_buffer().len();
        if self.get_has_opening_fence() && !self.get_fence_closed() {
            let tail_slice: &str = &self.get_buffer()[committed_start..];
            if let Some(close_rel) = tail_slice.find(AI_DYNAMIC_FENCE_PREFIX) {
                scan_end = committed_start + close_rel;
                let _: &mut Self = self.set_fence_closed(true);
            }
        }
        if committed_start < scan_end {
            let unscanned: String = self.get_buffer()[committed_start..scan_end].to_string();
            let mut local_consumed: usize = 0;
            while let Some(nl_rel) = unscanned[local_consumed..].find('\n') {
                let line_end: usize = local_consumed + nl_rel;
                let line_raw: &str = unscanned[local_consumed..line_end].trim_end_matches('\r');
                local_consumed = line_end + 1;
                let scanned_bytes: u64 = self
                    .get_reparse_bytes_total()
                    .saturating_add((line_raw.len() + 1) as u64);
                let _: &mut Self = self.set_reparse_bytes_total(scanned_bytes);
                let Self {
                    pending_stmt,
                    delim_stack,
                    in_triple,
                    in_quote,
                    escaped,
                    committed_program,
                    committed_statement_count,
                    ..
                } = self;
                if let Some(stmt) = feed_ai_openui_line(
                    line_raw,
                    pending_stmt,
                    delim_stack,
                    in_triple,
                    in_quote,
                    escaped,
                ) {
                    parse_and_insert_ai_openui_statement(committed_program, &stmt, false);
                    *committed_statement_count = committed_statement_count.saturating_add(1);
                }
            }
            if local_consumed > 0 {
                let _: &mut Self = self.set_committed_offset(committed_start + local_consumed);
            }
        }
        let tail_start: usize = self.get_committed_offset();
        let tail_end: usize = if self.get_has_opening_fence() && self.get_fence_closed() {
            let body_start: usize = self.get_fence_body_start().unwrap_or(0);
            self.get_buffer()[body_start..]
                .find(AI_DYNAMIC_FENCE_PREFIX)
                .map(|rel: usize| body_start + rel)
                .unwrap_or_else(|| self.get_buffer().len())
        } else {
            self.get_buffer().len()
        };
        let trailing_line: String = if tail_start < tail_end {
            self.get_buffer()[tail_start..tail_end]
                .trim_end_matches('\r')
                .to_string()
        } else {
            String::new()
        };
        let fence_complete: bool = !self.get_has_opening_fence() || self.get_fence_closed();
        if trailing_line.trim().is_empty() && self.get_pending_stmt().trim().is_empty() {
            let Self {
                committed_program, ..
            } = self;
            if let Ok(spec) = compile_ai_openui_program_to_spec(committed_program) {
                let phase: AiDynamicStreamPhase =
                    if fence_complete && committed_program.problems.is_empty() {
                        AiDynamicStreamPhase::Complete
                    } else {
                        AiDynamicStreamPhase::Streaming
                    };
                return self.commit_compiled_spec(spec, phase);
            }
            return false;
        }
        let scanned_tail: u64 = self
            .get_reparse_bytes_total()
            .saturating_add(trailing_line.len() as u64);
        let _: &mut Self = self.set_reparse_bytes_total(scanned_tail);
        let mut temp_stmt: String = self.get_pending_stmt().clone();
        let mut temp_stack: Vec<char> = self.get_delim_stack().clone();
        let mut temp_triple: bool = self.get_in_triple();
        let mut temp_quote: Option<char> = self.get_in_quote();
        let mut temp_escaped: bool = self.get_escaped();
        let mut preview_prog: AiOpenUiProgram = {
            let Self {
                committed_program, ..
            } = self;
            committed_program.clone()
        };
        if !trailing_line.is_empty()
            && let Some(completed_tail) = feed_ai_openui_line(
                &trailing_line,
                &mut temp_stmt,
                &mut temp_stack,
                &mut temp_triple,
                &mut temp_quote,
                &mut temp_escaped,
            )
        {
            parse_and_insert_ai_openui_statement(&mut preview_prog, &completed_tail, false);
            if let Ok(spec) = compile_ai_openui_program_to_spec(&preview_prog) {
                let phase: AiDynamicStreamPhase =
                    if fence_complete && preview_prog.problems.is_empty() {
                        AiDynamicStreamPhase::Complete
                    } else {
                        AiDynamicStreamPhase::Streaming
                    };
                return self.commit_compiled_spec(spec, phase);
            }
            return false;
        }
        if !temp_stmt.trim().is_empty()
            && let Some(salvaged) = salvage_streaming_ai_openui_stmt(&temp_stmt)
        {
            parse_and_insert_ai_openui_statement(&mut preview_prog, &salvaged, true);
        }
        if let Ok(partial) = compile_ai_openui_program_to_spec(&preview_prog) {
            return self.commit_compiled_spec(partial, AiDynamicStreamPhase::Streaming);
        }
        false
    }

    /// Compiles the current buffered source incrementally without double-parsing and preserves `latest_spec` across transient mid-stream syntax errors.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable stream compiler.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when the compiled specification or phase changed.
    fn recompile_current_buffer(&mut self) -> bool {
        let prev_phase: AiDynamicStreamPhase = self.get_phase();
        let trimmed_empty: bool = self.get_buffer().trim().is_empty();
        if trimmed_empty {
            let changed: bool =
                prev_phase != AiDynamicStreamPhase::Awaiting || self.latest_spec().is_some();
            self.reset_incremental_state();
            let _: &mut Self = self.set_phase(AiDynamicStreamPhase::Awaiting);
            let Self { latest_spec, .. } = self;
            *latest_spec = None;
            return changed;
        }
        if self.get_syntax_mode() == AiDynamicStreamSyntax::Unknown {
            if looks_like_ai_openui(self.get_buffer()) {
                let _: &mut Self = self.set_syntax_mode(AiDynamicStreamSyntax::OpenUi);
            } else {
                let stripped: String = strip_openui_fence(self.get_buffer());
                let first_meaningful: Option<&str> = stripped
                    .lines()
                    .map(str::trim)
                    .find(|l: &&str| !l.is_empty() && !l.starts_with("//") && !l.starts_with('#'));
                if let Some(first_line) = first_meaningful
                    && (first_line.starts_with('{') || first_line.starts_with('['))
                {
                    let _: &mut Self = self.set_syntax_mode(AiDynamicStreamSyntax::Json);
                }
            }
        }
        if self.get_syntax_mode() == AiDynamicStreamSyntax::OpenUi {
            return self.compile_openui_incremental();
        }
        let scanned_bytes: u64 = self
            .get_reparse_bytes_total()
            .saturating_add(self.get_buffer().len() as u64);
        let _: &mut Self = self.set_reparse_bytes_total(scanned_bytes);
        if is_json_structurally_balanced(self.get_buffer()) {
            let complete_res: Result<AiDynamicSpec, AiDynamicParseError> =
                parse_ai_dynamic_spec(self.get_buffer());
            if let Ok(complete) = complete_res {
                return self.commit_compiled_spec(complete, AiDynamicStreamPhase::Complete);
            }
        }
        if let Some(partial) = parse_streaming_ai_dynamic_spec(self.get_buffer()) {
            return self.commit_compiled_spec(partial, AiDynamicStreamPhase::Streaming);
        }
        false
    }
}

/// Recursive-descent expression parser methods for [`AiOpenUiCursor`].
impl<'a> AiOpenUiCursor<'a> {
    /// Peeks the current token without consuming it.
    ///
    /// # Returns
    ///
    /// - `Option<&'a AiOpenUiToken>` - Current lookahead token.
    fn peek(&self) -> Option<&'a AiOpenUiToken> {
        let Self { tokens, pos } = self;
        tokens.get(*pos)
    }

    /// Consumes and returns the current token.
    ///
    /// # Returns
    ///
    /// - `Option<&'a AiOpenUiToken>` - Consumed token.
    fn next_tok(&mut self) -> Option<&'a AiOpenUiToken> {
        let Self { tokens, pos } = self;
        let tok: Option<&'a AiOpenUiToken> = tokens.get(*pos);
        if tok.is_some() {
            *pos += 1;
        }
        tok
    }

    /// Parses one OpenUI-Lang expression.
    ///
    /// # Returns
    ///
    /// - `Result<AiOpenUiExpr, String>` - Parsed AST expression or syntax error.
    pub(crate) fn parse_expr(&mut self) -> Result<AiOpenUiExpr, String> {
        let Some(tok) = self.next_tok() else {
            return Err(AI_OPENUI_ERR_EOF.to_string());
        };
        match tok {
            AiOpenUiToken::String(s) => Ok(AiOpenUiExpr::String(s.clone())),
            AiOpenUiToken::Number(n) => Ok(AiOpenUiExpr::Number(*n)),
            AiOpenUiToken::Bool(b) => Ok(AiOpenUiExpr::Bool(*b)),
            AiOpenUiToken::Null => Ok(AiOpenUiExpr::Null),
            AiOpenUiToken::Ident(name) => {
                let ident: String = name.clone();
                if self.peek() == Some(&AiOpenUiToken::LParen) {
                    let _: Option<&'a AiOpenUiToken> = self.next_tok();
                    let args: Vec<AiOpenUiExpr> =
                        self.parse_delimited_list(&AiOpenUiToken::RParen)?;
                    Ok(AiOpenUiExpr::Call { name: ident, args })
                } else {
                    Ok(AiOpenUiExpr::Ident(ident))
                }
            }
            AiOpenUiToken::Action(name) => {
                let verb: String = name.clone();
                let args: Vec<AiOpenUiExpr> = if self.peek() == Some(&AiOpenUiToken::LParen) {
                    let _: Option<&'a AiOpenUiToken> = self.next_tok();
                    self.parse_delimited_list(&AiOpenUiToken::RParen)?
                } else {
                    Vec::new()
                };
                Ok(AiOpenUiExpr::Action { name: verb, args })
            }
            AiOpenUiToken::LBracket => {
                let items: Vec<AiOpenUiExpr> =
                    self.parse_delimited_list(&AiOpenUiToken::RBracket)?;
                Ok(AiOpenUiExpr::Array(items))
            }
            AiOpenUiToken::LBrace => self.parse_object(),
            other => Err(format!("unexpected token `{other:?}`")),
        }
    }

    /// Parses a comma-separated list terminated by `closing`.
    ///
    /// # Arguments
    ///
    /// - `&AiOpenUiToken` - Closing delimiter token.
    ///
    /// # Returns
    ///
    /// - `Result<Vec<AiOpenUiExpr>, String>` - Parsed list items.
    fn parse_delimited_list(
        &mut self,
        closing: &AiOpenUiToken,
    ) -> Result<Vec<AiOpenUiExpr>, String> {
        let mut items: Vec<AiOpenUiExpr> = Vec::new();
        while let Some(tok) = self.peek() {
            if tok == closing {
                let _: Option<&'a AiOpenUiToken> = self.next_tok();
                return Ok(items);
            }
            items.push(self.parse_expr()?);
            if self.peek() == Some(&AiOpenUiToken::Comma) {
                let _: Option<&'a AiOpenUiToken> = self.next_tok();
            } else if self.peek() == Some(closing) {
                let _: Option<&'a AiOpenUiToken> = self.next_tok();
                return Ok(items);
            } else {
                return Err(format!("expected `,` or `{closing:?}`"));
            }
        }
        Err(format!("unclosed delimiter `{closing:?}`"))
    }

    /// Parses a `{ key: value, ... }` object literal after `{`.
    ///
    /// # Returns
    ///
    /// - `Result<AiOpenUiExpr, String>` - Parsed object expression.
    fn parse_object(&mut self) -> Result<AiOpenUiExpr, String> {
        let mut map: BTreeMap<String, AiOpenUiExpr> = BTreeMap::new();
        while let Some(tok) = self.peek() {
            if *tok == AiOpenUiToken::RBrace {
                let _: Option<&'a AiOpenUiToken> = self.next_tok();
                return Ok(AiOpenUiExpr::Object(map));
            }
            let key: String = match self.next_tok() {
                Some(AiOpenUiToken::Ident(k)) | Some(AiOpenUiToken::String(k)) => k.clone(),
                _ => return Err(AI_OPENUI_ERR_OBJ.to_string()),
            };
            if self.next_tok() != Some(&AiOpenUiToken::Colon) {
                return Err(AI_OPENUI_ERR_OBJ.to_string());
            }
            let val: AiOpenUiExpr = self.parse_expr()?;
            let _: Option<AiOpenUiExpr> = map.insert(key, val);
            if self.peek() == Some(&AiOpenUiToken::Comma) {
                let _: Option<&'a AiOpenUiToken> = self.next_tok();
            } else if self.peek() == Some(&AiOpenUiToken::RBrace) {
                let _: Option<&'a AiOpenUiToken> = self.next_tok();
                return Ok(AiOpenUiExpr::Object(map));
            } else {
                return Err(AI_OPENUI_ERR_OBJ.to_string());
            }
        }
        Err(AI_OPENUI_ERR_OBJ_OPEN.to_string())
    }
}

/// AST-to-`AiDynamicNode` lowering helpers for [`AiOpenUiCompileCtx`].
impl AiOpenUiCompileCtx {
    /// Dereferences hoisted identifier chains up to `AI_OPENUI_MAX_DEPTH`.
    ///
    /// # Arguments
    ///
    /// - `&AiOpenUiExpr` - Source expression.
    /// - `usize` - Current recursion depth.
    ///
    /// # Returns
    ///
    /// - `Option<AiOpenUiExpr>` - Resolved expression or `None`.
    fn resolve_expr(&self, expr: &AiOpenUiExpr, depth: usize) -> Option<AiOpenUiExpr> {
        if depth >= AI_OPENUI_MAX_DEPTH {
            return None;
        }
        let Self { bindings, .. } = self;
        match expr {
            AiOpenUiExpr::Ident(name) => {
                let target: &AiOpenUiExpr = bindings.get(name)?;
                self.resolve_expr(target, depth + 1)
            }
            other => Some(other.clone()),
        }
    }

    /// Resolves `expr` into a string when primitive or hoisted literal.
    ///
    /// # Arguments
    ///
    /// - `&AiOpenUiExpr` - Source expression.
    /// - `usize` - Current depth.
    ///
    /// # Returns
    ///
    /// - `Option<String>` - Resolved string.
    pub(crate) fn resolve_string(&self, expr: &AiOpenUiExpr, depth: usize) -> Option<String> {
        let resolved: AiOpenUiExpr = self.resolve_expr(expr, depth)?;
        match resolved {
            AiOpenUiExpr::String(s) => Some(s),
            AiOpenUiExpr::Number(n) => Some(ai_script_num_to_val(n).to_string()),
            AiOpenUiExpr::Bool(b) => Some(b.to_string()),
            _ => None,
        }
    }

    /// Resolves a string argument or script identifier binding name.
    ///
    /// # Arguments
    ///
    /// - `&AiOpenUiExpr` - Source expression.
    /// - `usize` - Current depth.
    ///
    /// # Returns
    ///
    /// - `Option<String>` - Resolved handler/script name or string.
    fn resolve_handler_name(&self, expr: &AiOpenUiExpr, depth: usize) -> Option<String> {
        if let AiOpenUiExpr::Ident(name) = expr {
            let Self { scripts, .. } = self;
            if scripts.contains_key(name) {
                return Some(name.clone());
            }
        }
        self.resolve_string(expr, depth)
    }

    /// Resolves a script source body either from a `Script("...")` binding name or direct string literal.
    ///
    /// # Arguments
    ///
    /// - `&AiOpenUiExpr` - Source expression.
    /// - `usize` - Current depth.
    ///
    /// # Returns
    ///
    /// - `Option<String>` - Resolved script source text.
    fn resolve_script_body(&self, expr: &AiOpenUiExpr, depth: usize) -> Option<String> {
        if let AiOpenUiExpr::Ident(name) = expr {
            let Self { scripts, .. } = self;
            if let Some(code) = scripts.get(name) {
                return Some(code.clone());
            }
        }
        if let Some(AiOpenUiExpr::Call { name, args }) = self.resolve_expr(expr, depth)
            && name.eq_ignore_ascii_case(AI_OPENUI_KW_SCRIPT)
            && let Some(first) = args.first()
        {
            return self.resolve_string(first, depth + 1);
        }
        self.resolve_string(expr, depth)
    }

    /// Resolves `expr` into an `f64` when numeric.
    ///
    /// # Arguments
    ///
    /// - `&AiOpenUiExpr` - Source expression.
    /// - `usize` - Current depth.
    ///
    /// # Returns
    ///
    /// - `Option<f64>` - Parsed number.
    fn resolve_number(&self, expr: &AiOpenUiExpr, depth: usize) -> Option<f64> {
        match self.resolve_expr(expr, depth)? {
            AiOpenUiExpr::Number(n) => Some(n),
            AiOpenUiExpr::String(s) => s.trim().parse::<f64>().ok(),
            _ => None,
        }
    }

    /// Resolves `expr` into a `bool`.
    ///
    /// # Arguments
    ///
    /// - `&AiOpenUiExpr` - Source expression.
    /// - `usize` - Current depth.
    ///
    /// # Returns
    ///
    /// - `Option<bool>` - Resolved boolean.
    fn resolve_bool(&self, expr: &AiOpenUiExpr, depth: usize) -> Option<bool> {
        match self.resolve_expr(expr, depth)? {
            AiOpenUiExpr::Bool(b) => Some(b),
            _ => None,
        }
    }

    /// Converts an OpenUI-Lang expression into a `serde_json::Value`.
    ///
    /// # Arguments
    ///
    /// - `&AiOpenUiExpr` - Source expression.
    /// - `usize` - Current depth.
    ///
    /// # Returns
    ///
    /// - `Value` - JSON value.
    pub(crate) fn expr_to_json(&self, expr: &AiOpenUiExpr, depth: usize) -> Value {
        let Some(resolved) = self.resolve_expr(expr, depth) else {
            return Value::Null;
        };
        match resolved {
            AiOpenUiExpr::String(s) => Value::String(s),
            AiOpenUiExpr::Number(n) => ai_script_num_to_val(n),
            AiOpenUiExpr::Bool(b) => Value::Bool(b),
            AiOpenUiExpr::Null => Value::Null,
            AiOpenUiExpr::Array(items) => Value::Array(
                items
                    .iter()
                    .map(|item: &AiOpenUiExpr| self.expr_to_json(item, depth + 1))
                    .collect(),
            ),
            AiOpenUiExpr::Object(map) => {
                let mut out: Map<String, Value> = Map::new();
                for (k, v) in map {
                    let _: Option<Value> = out.insert(k, self.expr_to_json(&v, depth + 1));
                }
                Value::Object(out)
            }
            AiOpenUiExpr::Ident(id) => Value::String(id),
            AiOpenUiExpr::Call { name, .. } | AiOpenUiExpr::Action { name, .. } => {
                Value::String(name)
            }
        }
    }

    /// Compiles an `@Action(...)` or script binding reference into an [`AiDynamicOp`].
    ///
    /// # Arguments
    ///
    /// - `&AiOpenUiExpr` - Action or script reference expression.
    /// - `usize` - Current depth.
    ///
    /// # Returns
    ///
    /// - `Option<AiDynamicOp>` - Compiled operation or `None`.
    pub(crate) fn compile_action_op(
        &mut self,
        expr: &AiOpenUiExpr,
        depth: usize,
    ) -> Option<AiDynamicOp> {
        if let AiOpenUiExpr::Ident(name) = expr {
            let has_script: bool = {
                let Self { scripts, .. } = self;
                scripts.contains_key(name)
            };
            if has_script {
                return Some(AiDynamicOp::CallHandler {
                    handler_id: name.clone(),
                    args: BTreeMap::new(),
                });
            }
        }
        let resolved: AiOpenUiExpr = self.resolve_expr(expr, depth)?;
        let AiOpenUiExpr::Action { name, args } = resolved else {
            return None;
        };
        match name.to_ascii_lowercase().as_str() {
            "set" => {
                let key: String = args
                    .first()
                    .and_then(|a: &AiOpenUiExpr| self.resolve_string(a, depth + 1))?;
                let val: Value = args
                    .get(1)
                    .map(|a: &AiOpenUiExpr| self.expr_to_json(a, depth + 1))
                    .unwrap_or(Value::Null);
                Some(AiDynamicOp::SetState { key, value: val })
            }
            "inc" | "increment" => {
                let key: String = args
                    .first()
                    .and_then(|a: &AiOpenUiExpr| self.resolve_string(a, depth + 1))?;
                let delta: f64 = args
                    .get(1)
                    .and_then(|a: &AiOpenUiExpr| self.resolve_number(a, depth + 1))
                    .unwrap_or(1.0);
                Some(AiDynamicOp::Increment { key, delta })
            }
            AI_OPENUI_KW_TOGGLE => {
                let key: String = args
                    .first()
                    .and_then(|a: &AiOpenUiExpr| self.resolve_string(a, depth + 1))?;
                Some(AiDynamicOp::ToggleState { key })
            }
            "eval" => {
                let key: String = args
                    .first()
                    .and_then(|a: &AiOpenUiExpr| self.resolve_string(a, depth + 1))?;
                let expr_str: String = args
                    .get(1)
                    .and_then(|a: &AiOpenUiExpr| self.resolve_string(a, depth + 1))
                    .unwrap_or_default();
                Some(AiDynamicOp::EvalExpr {
                    key,
                    expr: expr_str,
                })
            }
            "run" | "script" | "call" => {
                let first: &AiOpenUiExpr = args.first()?;
                if let Some(handler_id) = self.resolve_handler_name(first, depth + 1) {
                    let has_script: bool = {
                        let Self { scripts, .. } = self;
                        scripts.contains_key(&handler_id)
                    };
                    if has_script {
                        return Some(AiDynamicOp::CallHandler {
                            handler_id,
                            args: BTreeMap::new(),
                        });
                    }
                    return Some(AiDynamicOp::RunScript { code: handler_id });
                }
                None
            }
            "reset" => Some(AiDynamicOp::ResetState),
            "toast" => {
                let msg: String = args
                    .first()
                    .and_then(|a: &AiOpenUiExpr| self.resolve_string(a, depth + 1))
                    .unwrap_or_default();
                Some(AiDynamicOp::Toast {
                    message_expr: msg,
                    tone: AiDynamicTone::Primary,
                })
            }
            "copy" | "copytext" => {
                let text: String = args
                    .first()
                    .and_then(|a: &AiOpenUiExpr| self.resolve_string(a, depth + 1))
                    .unwrap_or_default();
                Some(AiDynamicOp::CopyText { text_expr: text })
            }
            "openurl" | "openwebview" => {
                let url: String = args
                    .first()
                    .and_then(|a: &AiOpenUiExpr| self.resolve_string(a, depth + 1))
                    .unwrap_or_default();
                let title: String = args
                    .get(1)
                    .and_then(|a: &AiOpenUiExpr| self.resolve_string(a, depth + 1))
                    .unwrap_or_default();
                Some(AiDynamicOp::OpenWebView {
                    url_expr: url,
                    title_expr: title,
                })
            }
            "closewebview" => Some(AiDynamicOp::CloseWebView),
            "toassistant" | "sendprompt" | "prompt" => {
                let prompt: String = args
                    .first()
                    .and_then(|a: &AiOpenUiExpr| self.resolve_string(a, depth + 1))
                    .unwrap_or_default();
                Some(AiDynamicOp::SendPrompt {
                    prompt_expr: prompt,
                })
            }
            "sound" | "playsound" => {
                let cue: String = args
                    .first()
                    .and_then(|a: &AiOpenUiExpr| self.resolve_string(a, depth + 1))
                    .unwrap_or_else(|| AI_CUE_CLICK.to_string());
                let vol: f32 = args
                    .get(1)
                    .and_then(|a: &AiOpenUiExpr| self.resolve_number(a, depth + 1))
                    .unwrap_or(0.8) as f32;
                Some(AiDynamicOp::PlaySound {
                    cue,
                    volume: vol,
                    pan: 0.0,
                    pitch: 1.0,
                })
            }
            "emit" | "action" => {
                let action: String = args
                    .first()
                    .and_then(|a: &AiOpenUiExpr| self.resolve_string(a, depth + 1))
                    .unwrap_or_default();
                let payload_expr: String = args
                    .get(1)
                    .and_then(|a: &AiOpenUiExpr| self.resolve_string(a, depth + 1))
                    .unwrap_or_default();
                Some(AiDynamicOp::EmitAction {
                    action,
                    payload_expr,
                })
            }
            _ => None,
        }
    }

    /// Compiles an array or single expression into child [`AiDynamicNode`] elements.
    ///
    /// # Arguments
    ///
    /// - `&AiOpenUiExpr` - Child list or single node expression.
    /// - `usize` - Current depth.
    ///
    /// # Returns
    ///
    /// - `Vec<AiDynamicNode>` - Compiled child nodes.
    fn compile_children(&mut self, expr: &AiOpenUiExpr, depth: usize) -> Vec<AiDynamicNode> {
        let Some(resolved) = self.resolve_expr(expr, depth) else {
            return Vec::new();
        };
        match resolved {
            AiOpenUiExpr::Array(items) => items
                .iter()
                .filter_map(|item: &AiOpenUiExpr| self.compile_node(item, depth + 1))
                .collect(),
            single => self.compile_node(&single, depth + 1).into_iter().collect(),
        }
    }

    /// Registers an inline script body or action into `self.handlers` and returns its handler key.
    ///
    /// # Arguments
    ///
    /// - `&AiOpenUiExpr` - Handler reference, `Script(...)`, or `@Action(...)`.
    /// - `usize` - Current depth.
    ///
    /// # Returns
    ///
    /// - `String` - Registered handler key (empty when omitted).
    fn register_handler_ref(&mut self, expr: &AiOpenUiExpr, depth: usize) -> String {
        if let Some(name) = self.resolve_handler_name(expr, depth) {
            let is_known: bool = {
                let Self {
                    scripts, handlers, ..
                } = self;
                scripts.contains_key(&name) || handlers.contains_key(&name)
            };
            if is_known {
                return name;
            }
        }
        if let Some(op) = self.compile_action_op(expr, depth) {
            let key: String = {
                let Self {
                    next_handler_id,
                    handlers,
                    ..
                } = self;
                let id: String = format!("__openui_h_{next_handler_id}");
                *next_handler_id = next_handler_id.saturating_add(1);
                let _: Option<Vec<AiDynamicOp>> = handlers.insert(id.clone(), vec![op]);
                id
            };
            return key;
        }
        if let Some(code) = self.resolve_script_body(expr, depth)
            && !code.trim().is_empty()
        {
            let key: String = {
                let Self {
                    next_handler_id,
                    handlers,
                    ..
                } = self;
                let id: String = format!("__openui_s_{next_handler_id}");
                *next_handler_id = next_handler_id.saturating_add(1);
                let _: Option<Vec<AiDynamicOp>> =
                    handlers.insert(id.clone(), vec![AiDynamicOp::RunScript { code }]);
                id
            };
            return key;
        }
        String::new()
    }

    /// Decodes an OpenUI-Lang object literal into an [`AiDynamicStyle`].
    ///
    /// # Arguments
    ///
    /// - `&AiOpenUiExpr` - Style object expression.
    /// - `usize` - Current depth.
    ///
    /// # Returns
    ///
    /// - `AiDynamicStyle` - Parsed style overrides (defaults on mismatch).
    fn parse_style_obj(&self, expr: &AiOpenUiExpr, depth: usize) -> AiDynamicStyle {
        let val: Value = self.expr_to_json(expr, depth);
        from_value::<AiDynamicStyle>(val).unwrap_or_default()
    }

    /// Maps a tone name string onto [`AiDynamicTone`].
    ///
    /// # Arguments
    ///
    /// - `&str` - Raw tone name.
    ///
    /// # Returns
    ///
    /// - `AiDynamicTone` - Semantic tone.
    fn parse_tone(raw: &str) -> AiDynamicTone {
        match raw.trim().to_ascii_lowercase().as_str() {
            AI_TOK_PRIMARY => AiDynamicTone::Primary,
            AI_TOK_SUCCESS => AiDynamicTone::Success,
            AI_TOK_WARNING => AiDynamicTone::Warning,
            AI_TOK_DESTRUCTIVE | "danger" | "error" => AiDynamicTone::Destructive,
            _ => AiDynamicTone::Neutral,
        }
    }

    /// Compiles one OpenUI-Lang component expression into an [`AiDynamicNode`].
    ///
    /// # Arguments
    ///
    /// - `&AiOpenUiExpr` - Component expression.
    /// - `usize` - Current depth.
    ///
    /// # Returns
    ///
    /// - `Option<AiDynamicNode>` - Compiled node, or `None` when unresolved.
    pub(crate) fn compile_node(
        &mut self,
        expr: &AiOpenUiExpr,
        depth: usize,
    ) -> Option<AiDynamicNode> {
        let resolved: AiOpenUiExpr = self.resolve_expr(expr, depth)?;
        let AiOpenUiExpr::Call { name, args } = resolved else {
            return None;
        };
        let lower: String = name.to_ascii_lowercase();
        match lower.as_str() {
            "column" | "vstack" | "vbox" => {
                let children: Vec<AiDynamicNode> = args
                    .first()
                    .map(|a: &AiOpenUiExpr| self.compile_children(a, depth + 1))
                    .unwrap_or_default();
                let gap: f32 = args
                    .get(1)
                    .and_then(|a: &AiOpenUiExpr| self.resolve_number(a, depth + 1))
                    .unwrap_or(AI_DYNAMIC_DEFAULT_GAP as f64) as f32;
                Some(AiDynamicNode::Column {
                    gap,
                    padding: 0.0,
                    align: AiDynamicAlign::Stretch,
                    children,
                })
            }
            "row" | "hstack" | "hbox" => {
                let children: Vec<AiDynamicNode> = args
                    .first()
                    .map(|a: &AiOpenUiExpr| self.compile_children(a, depth + 1))
                    .unwrap_or_default();
                let gap: f32 = args
                    .get(1)
                    .and_then(|a: &AiOpenUiExpr| self.resolve_number(a, depth + 1))
                    .unwrap_or(AI_DYNAMIC_DEFAULT_GAP as f64) as f32;
                let wrap: bool = args
                    .get(2)
                    .and_then(|a: &AiOpenUiExpr| self.resolve_bool(a, depth + 1))
                    .unwrap_or(true);
                Some(AiDynamicNode::Row {
                    gap,
                    wrap,
                    align: AiDynamicAlign::Center,
                    dir: String::new(),
                    children,
                })
            }
            AI_OPENUI_KW_SCROLL | AI_OPENUI_KW_SCROLL_VIEW => {
                let first_is_num: bool = args
                    .first()
                    .and_then(|a: &AiOpenUiExpr| self.resolve_number(a, depth + 1))
                    .is_some();
                let (children, max_height): (Vec<AiDynamicNode>, f32) = if first_is_num {
                    let h: f32 = args
                        .first()
                        .and_then(|a: &AiOpenUiExpr| self.resolve_number(a, depth + 1))
                        .unwrap_or(AI_DYNAMIC_DEFAULT_SCROLL_MAX_H as f64)
                        as f32;
                    let ch: Vec<AiDynamicNode> = args
                        .get(1)
                        .map(|a: &AiOpenUiExpr| self.compile_children(a, depth + 1))
                        .unwrap_or_default();
                    (ch, h)
                } else {
                    let ch: Vec<AiDynamicNode> = args
                        .first()
                        .map(|a: &AiOpenUiExpr| self.compile_children(a, depth + 1))
                        .unwrap_or_default();
                    let h: f32 = args
                        .get(1)
                        .and_then(|a: &AiOpenUiExpr| self.resolve_number(a, depth + 1))
                        .unwrap_or(AI_DYNAMIC_DEFAULT_SCROLL_MAX_H as f64)
                        as f32;
                    (ch, h)
                };
                Some(AiDynamicNode::Scroll {
                    max_height,
                    children,
                })
            }
            "box" | "div" | "view" => {
                let children: Vec<AiDynamicNode> = args
                    .first()
                    .map(|a: &AiOpenUiExpr| self.compile_children(a, depth + 1))
                    .unwrap_or_default();
                let style: AiDynamicStyle = args
                    .get(1)
                    .map(|a: &AiOpenUiExpr| self.parse_style_obj(a, depth + 1))
                    .unwrap_or_default();
                let on_click: Vec<AiDynamicOp> = args
                    .get(2)
                    .and_then(|a: &AiOpenUiExpr| self.compile_action_op(a, depth + 1))
                    .into_iter()
                    .collect();
                Some(AiDynamicNode::Box {
                    style,
                    style_expr: String::new(),
                    on_click,
                    children,
                })
            }
            "stack" | "zstack" => {
                let children: Vec<AiDynamicNode> = args
                    .first()
                    .map(|a: &AiOpenUiExpr| self.compile_children(a, depth + 1))
                    .unwrap_or_default();
                let style: AiDynamicStyle = args
                    .get(1)
                    .map(|a: &AiOpenUiExpr| self.parse_style_obj(a, depth + 1))
                    .unwrap_or_default();
                Some(AiDynamicNode::Stack { style, children })
            }
            "grid" => {
                let columns: usize =
                    args.first()
                        .and_then(|a: &AiOpenUiExpr| self.resolve_number(a, depth + 1))
                        .unwrap_or(AI_DYNAMIC_DEFAULT_GRID_COLS as f64)
                        .clamp(1.0, AI_DYNAMIC_MAX_GRID_COLS as f64) as usize;
                let children: Vec<AiDynamicNode> = args
                    .get(1)
                    .map(|a: &AiOpenUiExpr| self.compile_children(a, depth + 1))
                    .unwrap_or_default();
                let gap: f32 = args
                    .get(2)
                    .and_then(|a: &AiOpenUiExpr| self.resolve_number(a, depth + 1))
                    .unwrap_or(AI_DYNAMIC_DEFAULT_GAP as f64) as f32;
                Some(AiDynamicNode::Grid {
                    columns,
                    template: String::new(),
                    gap,
                    dir: String::new(),
                    children,
                })
            }
            "card" => {
                let title: String = args
                    .first()
                    .and_then(|a: &AiOpenUiExpr| self.resolve_string(a, depth + 1))
                    .unwrap_or_default();
                let (subtitle, children): (String, Vec<AiDynamicNode>) = match args.len() {
                    0 | 1 => (String::new(), Vec::new()),
                    2 => (String::new(), self.compile_children(&args[1], depth + 1)),
                    _ => (
                        self.resolve_string(&args[1], depth + 1).unwrap_or_default(),
                        self.compile_children(&args[2], depth + 1),
                    ),
                };
                Some(AiDynamicNode::Card {
                    title,
                    subtitle,
                    children,
                })
            }
            "modal" | "dialog" => {
                let title: String = args
                    .first()
                    .and_then(|a: &AiOpenUiExpr| self.resolve_string(a, depth + 1))
                    .unwrap_or_default();
                let state_key: String = args
                    .get(1)
                    .and_then(|a: &AiOpenUiExpr| self.resolve_string(a, depth + 1))
                    .unwrap_or_default();
                let children: Vec<AiDynamicNode> = args
                    .get(2)
                    .map(|a: &AiOpenUiExpr| self.compile_children(a, depth + 1))
                    .unwrap_or_default();
                Some(AiDynamicNode::Modal {
                    title,
                    state_key,
                    open_expr: String::new(),
                    children,
                })
            }
            "heading" => {
                let text: String = args
                    .first()
                    .and_then(|a: &AiOpenUiExpr| self.resolve_string(a, depth + 1))
                    .unwrap_or_default();
                let level: u8 = args
                    .get(1)
                    .and_then(|a: &AiOpenUiExpr| self.resolve_number(a, depth + 1))
                    .unwrap_or(2.0)
                    .clamp(1.0, 4.0) as u8;
                Some(AiDynamicNode::Heading { level, text })
            }
            "text" => {
                let text: String = args
                    .first()
                    .and_then(|a: &AiOpenUiExpr| self.resolve_string(a, depth + 1))
                    .unwrap_or_default();
                let style_name: String = args
                    .get(1)
                    .and_then(|a: &AiOpenUiExpr| self.resolve_string(a, depth + 1))
                    .unwrap_or_default();
                let style: AiDynamicTextStyle = match style_name.to_ascii_lowercase().as_str() {
                    "muted" => AiDynamicTextStyle::Muted,
                    "bold" => AiDynamicTextStyle::Bold,
                    "mono" => AiDynamicTextStyle::Mono,
                    AI_OPENUI_KW_CODE => AiDynamicTextStyle::Code,
                    _ => AiDynamicTextStyle::Body,
                };
                Some(AiDynamicNode::Text {
                    text,
                    style,
                    tone: AiDynamicTone::Neutral,
                })
            }
            "badge" => {
                let label: String = args
                    .first()
                    .and_then(|a: &AiOpenUiExpr| self.resolve_string(a, depth + 1))
                    .unwrap_or_default();
                let tone: AiDynamicTone = args
                    .get(1)
                    .and_then(|a: &AiOpenUiExpr| self.resolve_string(a, depth + 1))
                    .map(|s: String| Self::parse_tone(&s))
                    .unwrap_or(AiDynamicTone::Neutral);
                Some(AiDynamicNode::Badge { label, tone })
            }
            "stat" | "metric" => {
                let label: String = args
                    .first()
                    .and_then(|a: &AiOpenUiExpr| self.resolve_string(a, depth + 1))
                    .unwrap_or_default();
                let value: String = args
                    .get(1)
                    .and_then(|a: &AiOpenUiExpr| self.resolve_string(a, depth + 1))
                    .unwrap_or_default();
                let delta: String = args
                    .get(2)
                    .and_then(|a: &AiOpenUiExpr| self.resolve_string(a, depth + 1))
                    .unwrap_or_default();
                let tone: AiDynamicTone = args
                    .get(3)
                    .and_then(|a: &AiOpenUiExpr| self.resolve_string(a, depth + 1))
                    .map(|s: String| Self::parse_tone(&s))
                    .unwrap_or(AiDynamicTone::Neutral);
                Some(AiDynamicNode::Stat {
                    label,
                    value,
                    delta,
                    tone,
                })
            }
            "alert" | "callout" => {
                let title: String = args
                    .first()
                    .and_then(|a: &AiOpenUiExpr| self.resolve_string(a, depth + 1))
                    .unwrap_or_default();
                let description: String = args
                    .get(1)
                    .and_then(|a: &AiOpenUiExpr| self.resolve_string(a, depth + 1))
                    .unwrap_or_default();
                let tone: AiDynamicTone = args
                    .get(2)
                    .and_then(|a: &AiOpenUiExpr| self.resolve_string(a, depth + 1))
                    .map(|s: String| Self::parse_tone(&s))
                    .unwrap_or(AiDynamicTone::Primary);
                Some(AiDynamicNode::Alert {
                    title,
                    description,
                    tone,
                })
            }
            "progress" => {
                let value_expr: String = args
                    .first()
                    .and_then(|a: &AiOpenUiExpr| self.resolve_string(a, depth + 1))
                    .unwrap_or_else(|| "0".to_string());
                let label: String = args
                    .get(1)
                    .and_then(|a: &AiOpenUiExpr| self.resolve_string(a, depth + 1))
                    .unwrap_or_default();
                Some(AiDynamicNode::Progress {
                    label,
                    value_expr,
                    show_percent: true,
                })
            }
            "divider" | "separator" => Some(AiDynamicNode::Divider { vertical: false }),
            "spacer" => {
                let size: f32 =
                    args.first()
                        .and_then(|a: &AiOpenUiExpr| self.resolve_number(a, depth + 1))
                        .unwrap_or(AI_DYNAMIC_DEFAULT_SPACER_PX as f64) as f32;
                Some(AiDynamicNode::Spacer { size })
            }
            "button" | "btn" => {
                let label: String = args
                    .first()
                    .and_then(|a: &AiOpenUiExpr| self.resolve_string(a, depth + 1))
                    .unwrap_or_default();
                let mut on_click: Vec<AiDynamicOp> = Vec::new();
                let mut variant: AiDynamicButtonVariant = AiDynamicButtonVariant::Primary;
                for arg in args.iter().skip(1) {
                    if let Some(op) = self.compile_action_op(arg, depth + 1) {
                        on_click.push(op);
                    } else if let Some(vname) = self.resolve_string(arg, depth + 1) {
                        variant = match vname.to_ascii_lowercase().as_str() {
                            "secondary" => AiDynamicButtonVariant::Secondary,
                            "outline" => AiDynamicButtonVariant::Outline,
                            "ghost" => AiDynamicButtonVariant::Ghost,
                            "destructive" | "danger" => AiDynamicButtonVariant::Destructive,
                            _ => AiDynamicButtonVariant::Primary,
                        };
                    }
                }
                Some(AiDynamicNode::Button {
                    label,
                    variant,
                    full_width: false,
                    disabled_expr: String::new(),
                    on_click,
                })
            }
            "input" => {
                let state_key: String = args
                    .first()
                    .and_then(|a: &AiOpenUiExpr| self.resolve_string(a, depth + 1))
                    .unwrap_or_default();
                let placeholder: String = args
                    .get(1)
                    .and_then(|a: &AiOpenUiExpr| self.resolve_string(a, depth + 1))
                    .unwrap_or_default();
                let on_submit: Vec<AiDynamicOp> = args
                    .get(2)
                    .and_then(|a: &AiOpenUiExpr| self.compile_action_op(a, depth + 1))
                    .into_iter()
                    .collect();
                Some(AiDynamicNode::Input {
                    state_key,
                    placeholder,
                    password: false,
                    on_change: Vec::new(),
                    on_submit,
                })
            }
            "textarea" => {
                let state_key: String = args
                    .first()
                    .and_then(|a: &AiOpenUiExpr| self.resolve_string(a, depth + 1))
                    .unwrap_or_default();
                let placeholder: String = args
                    .get(1)
                    .and_then(|a: &AiOpenUiExpr| self.resolve_string(a, depth + 1))
                    .unwrap_or_default();
                let height: f32 =
                    args.get(2)
                        .and_then(|a: &AiOpenUiExpr| self.resolve_number(a, depth + 1))
                        .unwrap_or(AI_DYNAMIC_DEFAULT_TEXTAREA_H as f64) as f32;
                Some(AiDynamicNode::Textarea {
                    state_key,
                    placeholder,
                    height,
                    on_change: Vec::new(),
                })
            }
            "switch" | AI_OPENUI_KW_TOGGLE => {
                let state_key: String = args
                    .first()
                    .and_then(|a: &AiOpenUiExpr| self.resolve_string(a, depth + 1))
                    .unwrap_or_default();
                let label: String = args
                    .get(1)
                    .and_then(|a: &AiOpenUiExpr| self.resolve_string(a, depth + 1))
                    .unwrap_or_default();
                Some(AiDynamicNode::Switch {
                    state_key,
                    label,
                    on_change: Vec::new(),
                })
            }
            "slider" => {
                let state_key: String = args
                    .first()
                    .and_then(|a: &AiOpenUiExpr| self.resolve_string(a, depth + 1))
                    .unwrap_or_default();
                let min: f32 = args
                    .get(1)
                    .and_then(|a: &AiOpenUiExpr| self.resolve_number(a, depth + 1))
                    .unwrap_or(0.0) as f32;
                let max: f32 = args
                    .get(2)
                    .and_then(|a: &AiOpenUiExpr| self.resolve_number(a, depth + 1))
                    .unwrap_or(100.0) as f32;
                let step: f32 = args
                    .get(3)
                    .and_then(|a: &AiOpenUiExpr| self.resolve_number(a, depth + 1))
                    .unwrap_or(1.0) as f32;
                let label: String = args
                    .get(4)
                    .and_then(|a: &AiOpenUiExpr| self.resolve_string(a, depth + 1))
                    .unwrap_or_default();
                Some(AiDynamicNode::Slider {
                    state_key,
                    label,
                    min,
                    max,
                    step,
                    on_change: Vec::new(),
                })
            }
            "gamecanvas" | "canvas2d" | "canvas" => {
                let first_is_title: bool = args
                    .first()
                    .and_then(|a: &AiOpenUiExpr| self.resolve_expr(a, depth + 1))
                    .is_some_and(|e: AiOpenUiExpr| matches!(e, AiOpenUiExpr::String(_)));
                let off: usize = if first_is_title { 1 } else { 0 };
                let width: f32 =
                    args.get(off)
                        .and_then(|a: &AiOpenUiExpr| self.resolve_number(a, depth + 1))
                        .unwrap_or(AI_C2D_DEFAULT_WIDTH_PX as f64) as f32;
                let height: f32 =
                    args.get(off + 1)
                        .and_then(|a: &AiOpenUiExpr| self.resolve_number(a, depth + 1))
                        .unwrap_or(AI_C2D_DEFAULT_HEIGHT_PX as f64) as f32;
                let mut background: String = String::new();
                let mut draw_script: String = String::new();
                let mut on_mount_handler: String = String::new();
                let mut on_tick_handler: String = String::new();
                let mut tick_ms: u32 = 16;
                let mut on_key_handler: String = String::new();
                let mut on_pointer_down_handler: String = String::new();
                let mut on_pointer_move_handler: String = String::new();
                let mut on_pointer_up_handler: String = String::new();
                let mut on_wheel_handler: String = String::new();
                let mut interactive_controls: bool = true;
                let mut allow_fullscreen: bool = true;
                let mut cfg_obj: Option<BTreeMap<String, AiOpenUiExpr>> = None;
                for extra in args.iter().skip(off + 2) {
                    if let Some(AiOpenUiExpr::Object(map)) = self.resolve_expr(extra, depth + 1) {
                        cfg_obj = Some(map);
                    } else if draw_script.is_empty()
                        && let Some(body) = self.resolve_script_body(extra, depth + 1)
                    {
                        draw_script = body;
                    } else if on_tick_handler.is_empty() {
                        on_tick_handler = self.register_handler_ref(extra, depth + 1);
                    } else if on_key_handler.is_empty() {
                        on_key_handler = self.register_handler_ref(extra, depth + 1);
                    }
                }
                if let Some(map) = cfg_obj {
                    if let Some(e) = map.get("background").or_else(|| map.get(AI_OPENUI_OPT_BG)) {
                        background = self.resolve_string(e, depth + 2).unwrap_or_default();
                    }
                    if let Some(e) = map
                        .get(AI_OPENUI_OPT_DRAW)
                        .or_else(|| map.get(AI_OPENUI_OPT_DRAW_SCRIPT))
                    {
                        draw_script = self.resolve_script_body(e, depth + 2).unwrap_or_default();
                    }
                    if let Some(e) = map.get("on_mount").or_else(|| map.get("on_mount_handler")) {
                        on_mount_handler = self.register_handler_ref(e, depth + 2);
                    }
                    if let Some(e) = map.get("on_tick").or_else(|| map.get("on_tick_handler")) {
                        on_tick_handler = self.register_handler_ref(e, depth + 2);
                    }
                    if let Some(e) = map.get("tick_ms") {
                        tick_ms = self.resolve_number(e, depth + 2).unwrap_or(16.0).max(0.0) as u32;
                    } else if let Some(e) = map.get(AI_OPENUI_OPT_FPS) {
                        let fps_val: f64 = self
                            .resolve_number(e, depth + 2)
                            .unwrap_or(60.0)
                            .clamp(1.0, 60.0);
                        tick_ms = (1000.0 / fps_val).round() as u32;
                    }
                    if let Some(e) = map.get("on_key").or_else(|| map.get("on_key_handler")) {
                        on_key_handler = self.register_handler_ref(e, depth + 2);
                    }
                    if let Some(e) = map
                        .get("on_pointer_down")
                        .or_else(|| map.get("on_pointer_down_handler"))
                    {
                        on_pointer_down_handler = self.register_handler_ref(e, depth + 2);
                    }
                    if let Some(e) = map
                        .get("on_pointer_move")
                        .or_else(|| map.get("on_pointer_move_handler"))
                    {
                        on_pointer_move_handler = self.register_handler_ref(e, depth + 2);
                    }
                    if let Some(e) = map
                        .get("on_pointer_up")
                        .or_else(|| map.get("on_pointer_up_handler"))
                    {
                        on_pointer_up_handler = self.register_handler_ref(e, depth + 2);
                    }
                    if let Some(e) = map.get("on_wheel").or_else(|| map.get("on_wheel_handler")) {
                        on_wheel_handler = self.register_handler_ref(e, depth + 2);
                    }
                    if let Some(e) = map
                        .get("controls")
                        .or_else(|| map.get("interactive_controls"))
                    {
                        interactive_controls = self.resolve_bool(e, depth + 2).unwrap_or(true);
                    }
                    if let Some(e) = map
                        .get(AI_OPENUI_OPT_FULLSCREEN)
                        .or_else(|| map.get(AI_OPENUI_OPT_ALLOW_FULLSCREEN))
                    {
                        allow_fullscreen = self.resolve_bool(e, depth + 2).unwrap_or(true);
                    }
                }
                Some(AiDynamicNode::Canvas2d {
                    width,
                    height,
                    background,
                    commands: Vec::new(),
                    draw_script,
                    on_mount_handler,
                    on_tick_handler,
                    tick_ms,
                    on_key_handler,
                    on_pointer_down_handler,
                    on_pointer_move_handler,
                    on_pointer_up_handler,
                    on_wheel_handler,
                    interactive_controls,
                    allow_fullscreen,
                })
            }
            "scene3d" | "viewport3d" => {
                let title: String = args
                    .first()
                    .and_then(|a: &AiOpenUiExpr| self.resolve_string(a, depth + 1))
                    .unwrap_or_default();
                let mut shape: AiScene3dShape = AiScene3dShape::Cube;
                let mut accent_hex: String = String::new();
                let mut auto_rotate: bool = true;
                let mut height: f32 = AI_S3D_DEFAULT_HEIGHT_PX;
                let mut draw_script: String = String::new();
                let mut on_tick_handler: String = String::new();
                let mut tick_ms: u32 = 33;
                let mut on_key_handler: String = String::new();
                let mut on_pick_handler: String = String::new();
                let mut allow_fullscreen: bool = true;
                let mut num_seen: usize = 0;
                let mut cfg_obj: Option<BTreeMap<String, AiOpenUiExpr>> = None;
                for extra in args.iter().skip(1) {
                    if let Some(AiOpenUiExpr::Object(map)) = self.resolve_expr(extra, depth + 1) {
                        cfg_obj = Some(map);
                    } else if let Some(n) = self.resolve_number(extra, depth + 1) {
                        num_seen += 1;
                        if num_seen == 2 || (num_seen == 1 && args.len() <= 3) {
                            height = (n as f32).clamp(120.0, 900.0);
                        }
                    } else if draw_script.is_empty()
                        && let Some(body) = self.resolve_script_body(extra, depth + 1)
                    {
                        if matches!(
                            self.resolve_expr(extra, depth + 1),
                            Some(AiOpenUiExpr::String(_))
                        ) && !body.contains('(')
                        {
                            shape = parse_ai_scene3d_shape(&body);
                        } else {
                            draw_script = body;
                        }
                    }
                }
                if let Some(map) = cfg_obj {
                    if let Some(e) = map.get("shape")
                        && let Some(s) = self.resolve_string(e, depth + 2)
                    {
                        shape = parse_ai_scene3d_shape(&s);
                    }
                    if let Some(e) = map.get("accent").or_else(|| map.get("accent_hex")) {
                        accent_hex = self.resolve_string(e, depth + 2).unwrap_or_default();
                    }
                    if let Some(e) = map.get("auto_rotate") {
                        auto_rotate = self.resolve_bool(e, depth + 2).unwrap_or(true);
                    }
                    if let Some(e) = map.get("height") {
                        height = self
                            .resolve_number(e, depth + 2)
                            .unwrap_or(AI_S3D_DEFAULT_HEIGHT_PX as f64)
                            as f32;
                    }
                    if let Some(e) = map
                        .get(AI_OPENUI_OPT_DRAW)
                        .or_else(|| map.get(AI_OPENUI_OPT_DRAW_SCRIPT))
                    {
                        draw_script = self.resolve_script_body(e, depth + 2).unwrap_or_default();
                    }
                    if let Some(e) = map.get("on_tick").or_else(|| map.get("on_tick_handler")) {
                        on_tick_handler = self.register_handler_ref(e, depth + 2);
                    }
                    if let Some(e) = map.get("tick_ms") {
                        tick_ms = self.resolve_number(e, depth + 2).unwrap_or(33.0).max(0.0) as u32;
                    } else if let Some(e) = map.get(AI_OPENUI_OPT_FPS) {
                        let fps_val: f64 = self
                            .resolve_number(e, depth + 2)
                            .unwrap_or(30.0)
                            .clamp(1.0, 60.0);
                        tick_ms = (1000.0 / fps_val).round() as u32;
                    }
                    if let Some(e) = map.get("on_key").or_else(|| map.get("on_key_handler")) {
                        on_key_handler = self.register_handler_ref(e, depth + 2);
                    }
                    if let Some(e) = map.get("on_pick").or_else(|| map.get("on_pick_handler")) {
                        on_pick_handler = self.register_handler_ref(e, depth + 2);
                    }
                    if let Some(e) = map
                        .get(AI_OPENUI_OPT_FULLSCREEN)
                        .or_else(|| map.get(AI_OPENUI_OPT_ALLOW_FULLSCREEN))
                    {
                        allow_fullscreen = self.resolve_bool(e, depth + 2).unwrap_or(true);
                    }
                }
                Some(AiDynamicNode::Viewport3d {
                    title,
                    shape,
                    accent_hex,
                    auto_rotate,
                    height,
                    commands: Vec::new(),
                    draw_script,
                    on_tick_handler,
                    tick_ms,
                    on_key_handler,
                    on_pick_handler,
                    allow_fullscreen,
                })
            }
            "markdown" => {
                let source: String = args
                    .first()
                    .and_then(|a: &AiOpenUiExpr| self.resolve_string(a, depth + 1))
                    .unwrap_or_default();
                Some(AiDynamicNode::Markdown { source })
            }
            "codeblock" | AI_OPENUI_KW_CODE => {
                let code: String = args
                    .first()
                    .and_then(|a: &AiOpenUiExpr| self.resolve_string(a, depth + 1))
                    .unwrap_or_default();
                let language: String = args
                    .get(1)
                    .and_then(|a: &AiOpenUiExpr| self.resolve_string(a, depth + 1))
                    .unwrap_or_default();
                let filename: String = args
                    .get(2)
                    .and_then(|a: &AiOpenUiExpr| self.resolve_string(a, depth + 1))
                    .unwrap_or_default();
                Some(AiDynamicNode::CodeBlock {
                    code,
                    language,
                    filename,
                })
            }
            "mermaid" | "diagram" => {
                let source: String = args
                    .first()
                    .and_then(|a: &AiOpenUiExpr| self.resolve_string(a, depth + 1))
                    .unwrap_or_default();
                Some(AiDynamicNode::Mermaid { source })
            }
            "webview" => {
                let title: String = args
                    .first()
                    .and_then(|a: &AiOpenUiExpr| self.resolve_string(a, depth + 1))
                    .unwrap_or_default();
                let url: String = args
                    .get(1)
                    .and_then(|a: &AiOpenUiExpr| self.resolve_string(a, depth + 1))
                    .unwrap_or_default();
                Some(AiDynamicNode::WebView {
                    title,
                    url,
                    description: String::new(),
                })
            }
            "conditional" | "if" => {
                let when_expr: String = args
                    .first()
                    .and_then(|a: &AiOpenUiExpr| self.resolve_string(a, depth + 1))
                    .unwrap_or_default();
                let then_nodes: Vec<AiDynamicNode> = args
                    .get(1)
                    .map(|a: &AiOpenUiExpr| self.compile_children(a, depth + 1))
                    .unwrap_or_default();
                let else_nodes: Vec<AiDynamicNode> = args
                    .get(2)
                    .map(|a: &AiOpenUiExpr| self.compile_children(a, depth + 1))
                    .unwrap_or_default();
                Some(AiDynamicNode::Conditional {
                    when_expr,
                    then_nodes,
                    else_nodes,
                })
            }
            "repeat" | "list" => {
                let items_key: String = args
                    .first()
                    .and_then(|a: &AiOpenUiExpr| self.resolve_string(a, depth + 1))
                    .unwrap_or_default();
                let template: Vec<AiDynamicNode> = args
                    .get(1)
                    .map(|a: &AiOpenUiExpr| self.compile_children(a, depth + 1))
                    .unwrap_or_default();
                let empty_text: String = args
                    .get(2)
                    .and_then(|a: &AiOpenUiExpr| self.resolve_string(a, depth + 1))
                    .unwrap_or_default();
                Some(AiDynamicNode::Repeat {
                    items_key,
                    item_var: AI_DYNAMIC_DEFAULT_ITEM_VAR.to_string(),
                    index_var: AI_DYNAMIC_DEFAULT_INDEX_VAR.to_string(),
                    template,
                    empty_text,
                })
            }
            AI_OPENUI_KW_RADIO_GROUP => {
                let state_key: String = args
                    .first()
                    .and_then(|a: &AiOpenUiExpr| self.resolve_string(a, depth + 1))
                    .unwrap_or_default();
                let options: Vec<String> = args
                    .get(1)
                    .and_then(|a: &AiOpenUiExpr| self.resolve_expr(a, depth + 1))
                    .and_then(|e: AiOpenUiExpr| match e {
                        AiOpenUiExpr::Array(items) => Some(
                            items
                                .iter()
                                .filter_map(|it: &AiOpenUiExpr| self.resolve_string(it, depth + 2))
                                .collect(),
                        ),
                        _ => None,
                    })
                    .unwrap_or_default();
                Some(AiDynamicNode::RadioGroup {
                    state_key,
                    label: String::new(),
                    options,
                    on_change: Vec::new(),
                })
            }
            AI_OPENUI_KW_DIFF_VIEWER => {
                let old_text: String = args
                    .first()
                    .and_then(|a: &AiOpenUiExpr| self.resolve_string(a, depth + 1))
                    .unwrap_or_default();
                let new_text: String = args
                    .get(1)
                    .and_then(|a: &AiOpenUiExpr| self.resolve_string(a, depth + 1))
                    .unwrap_or_default();
                Some(AiDynamicNode::DiffViewer {
                    old_title: String::new(),
                    new_title: String::new(),
                    old_text,
                    new_text,
                    side_by_side: false,
                })
            }
            AI_OPENUI_KW_JSON_TREE => {
                let source: String = args
                    .first()
                    .and_then(|a: &AiOpenUiExpr| self.resolve_string(a, depth + 1))
                    .unwrap_or_default();
                Some(AiDynamicNode::JsonTree {
                    title: String::new(),
                    source,
                })
            }
            "avatar" => {
                let initials: String = args
                    .first()
                    .and_then(|a: &AiOpenUiExpr| self.resolve_string(a, depth + 1))
                    .unwrap_or_default();
                let size: f32 =
                    args.get(1)
                        .and_then(|a: &AiOpenUiExpr| self.resolve_number(a, depth + 1))
                        .unwrap_or(AI_DYNAMIC_DEFAULT_AVATAR_SZ as f64) as f32;
                Some(AiDynamicNode::Avatar { initials, size })
            }
            "spinner" => {
                let label: String = args
                    .first()
                    .and_then(|a: &AiOpenUiExpr| self.resolve_string(a, depth + 1))
                    .unwrap_or_default();
                let size: f32 =
                    args.get(1)
                        .and_then(|a: &AiOpenUiExpr| self.resolve_number(a, depth + 1))
                        .unwrap_or(AI_DYNAMIC_DEFAULT_SPINNER_SZ as f64) as f32;
                Some(AiDynamicNode::Spinner { size, label })
            }
            AI_OPENUI_KW_ACCORDION => {
                let raw_items: Vec<Value> = args
                    .first()
                    .map(|a: &AiOpenUiExpr| self.expr_to_json(a, depth + 1))
                    .and_then(|v: Value| v.as_array().cloned())
                    .unwrap_or_default();
                let items: Vec<AiDynamicAccordionItem> = raw_items
                    .iter()
                    .filter_map(|v: &Value| {
                        let obj: &Map<String, Value> = v.as_object()?;
                        let title: String = obj
                            .get(AI_OPENUI_KW_TITLE)
                            .and_then(Value::as_str)
                            .unwrap_or_default()
                            .to_string();
                        let content: String = obj
                            .get(AI_OPENUI_KEY_CONTENT)
                            .and_then(Value::as_str)
                            .unwrap_or_default()
                            .to_string();
                        Some(AiDynamicAccordionItem::new(title, content))
                    })
                    .collect();
                let state_key: String = args
                    .get(1)
                    .and_then(|a: &AiOpenUiExpr| self.resolve_string(a, depth + 1))
                    .unwrap_or_default();
                Some(AiDynamicNode::Accordion { items, state_key })
            }
            AI_OPENUI_KW_TIMELINE => {
                let raw_items: Vec<Value> = args
                    .first()
                    .map(|a: &AiOpenUiExpr| self.expr_to_json(a, depth + 1))
                    .and_then(|v: Value| v.as_array().cloned())
                    .unwrap_or_default();
                let items: Vec<AiDynamicTimelineItem> = raw_items
                    .iter()
                    .filter_map(|v: &Value| {
                        let obj: &Map<String, Value> = v.as_object()?;
                        let title: String = obj
                            .get(AI_OPENUI_KW_TITLE)
                            .and_then(Value::as_str)
                            .unwrap_or_default()
                            .to_string();
                        let timestamp: String = obj
                            .get(AI_OPENUI_KEY_TIMESTAMP)
                            .and_then(Value::as_str)
                            .unwrap_or_default()
                            .to_string();
                        let detail: String = obj
                            .get(AI_OPENUI_KEY_DETAIL)
                            .and_then(Value::as_str)
                            .unwrap_or_default()
                            .to_string();
                        Some(AiDynamicTimelineItem::new(title, timestamp, detail))
                    })
                    .collect();
                Some(AiDynamicNode::Timeline { items })
            }
            AI_OPENUI_KW_BREADCRUMB => {
                let items: Vec<String> = args
                    .first()
                    .map(|a: &AiOpenUiExpr| self.expr_to_json(a, depth + 1))
                    .and_then(|v: Value| v.as_array().cloned())
                    .unwrap_or_default()
                    .into_iter()
                    .filter_map(|v: Value| v.as_str().map(str::to_string))
                    .collect();
                let state_key: String = args
                    .get(1)
                    .and_then(|a: &AiOpenUiExpr| self.resolve_string(a, depth + 1))
                    .unwrap_or_default();
                Some(AiDynamicNode::Breadcrumb {
                    items,
                    state_key,
                    on_select: Vec::new(),
                })
            }
            AI_OPENUI_KW_STREAMING_MD => {
                let text: String = args
                    .first()
                    .and_then(|a: &AiOpenUiExpr| self.resolve_string(a, depth + 1))
                    .unwrap_or_default();
                let streaming: bool = args
                    .get(1)
                    .and_then(|a: &AiOpenUiExpr| self.resolve_bool(a, depth + 1))
                    .unwrap_or(false);
                Some(AiDynamicNode::StreamingMarkdown { text, streaming })
            }
            _ => None,
        }
    }
}
