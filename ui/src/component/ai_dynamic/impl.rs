use super::*;

/// Human-readable formatting for `AiDynamicParseError`.
impl fmt::Display for AiDynamicParseError {
    /// Formats a parse or budget validation error into diagnostic text.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Error variant reference.
    /// - `&mut fmt::Formatter<'_>` - Output formatter.
    ///
    /// # Returns
    ///
    /// - `fmt::Result` - Formatting outcome.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::EmptyInput => f.write_str(AI_DYNAMIC_ERR_EMPTY),
            Self::InvalidJson(detail) => write!(f, "invalid JSON: {detail}"),
            Self::BudgetExceeded(detail) => write!(f, "sandbox budget exceeded: {detail}"),
            Self::InvalidSpec(detail) => write!(f, "invalid spec: {detail}"),
        }
    }
}

/// Standard `Error` marker implementation for `AiDynamicParseError`.
impl error::Error for AiDynamicParseError {}

/// Default empty specification containing a blank vertical layout root.
impl Default for AiDynamicSpec {
    /// Creates an empty valid `AiDynamicSpec` with schema version `2`.
    ///
    /// # Returns
    ///
    /// - `Self` - Default empty specification.
    fn default() -> Self {
        Self {
            version: AI_DYNAMIC_SCHEMA_VERSION,
            title: String::new(),
            subtitle: String::new(),
            initial_state: AiDynamicStateMap::new(),
            root: AiDynamicNode::Column {
                gap: AI_DYNAMIC_DEFAULT_GAP,
                padding: 0.0,
                align: AiDynamicAlign::Start,
                children: Vec::new(),
            },
            handlers: BTreeMap::new(),
            on_mount: Vec::new(),
        }
    }
}

/// Default empty source holding a default `AiDynamicSpec`.
impl Default for AiDynamicSource {
    /// Creates a default empty static specification source.
    ///
    /// # Returns
    ///
    /// - `Self` - Default `AiDynamicSource::Spec`.
    fn default() -> Self {
        Self::Spec(Box::default())
    }
}

/// Loop scope constructors and identifier lookups for `AiDynamicEvalScope`.
impl AiDynamicEvalScope {
    /// Constructs a loop scope binding `item_var` to `item_val` and `index_var` to `index_val`.
    ///
    /// # Arguments
    ///
    /// - `String` - Item variable identifier.
    /// - `Value` - Bound JSON item value.
    /// - `String` - Index variable identifier.
    /// - `usize` - Bound 0-based loop index.
    ///
    /// # Returns
    ///
    /// - `Self` - Populated loop evaluation scope.
    #[must_use]
    pub fn with_item(
        item_var: String,
        item_val: Value,
        index_var: String,
        index_val: usize,
    ) -> Self {
        Self {
            item_var,
            item_val: Some(item_val),
            index_var,
            index_val: Some(index_val),
        }
    }

    /// Resolves a bare identifier against loop bindings first and then the active state map.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Loop evaluation scope reference.
    /// - `&str` - Identifier name.
    /// - `&AiDynamicStateMap` - Active reactive state map.
    ///
    /// # Returns
    ///
    /// - `Value` - Resolved JSON value (`Value::Null` when unbound).
    #[must_use]
    pub fn resolve_ident(&self, ident: &str, state: &AiDynamicStateMap) -> Value {
        let Self {
            item_var,
            item_val,
            index_var,
            index_val,
        } = self;
        if !item_var.is_empty()
            && ident == item_var
            && let Some(val) = item_val
        {
            return val.clone();
        }
        if !index_var.is_empty()
            && ident == index_var
            && let Some(idx) = index_val
        {
            return Value::from(*idx as u64);
        }
        if ident == AI_DYNAMIC_KEY_STATE {
            let mut obj: Map<String, Value> = Map::new();
            for (k, v) in state {
                let _: Option<Value> = obj.insert(k.clone(), v.clone());
            }
            return Value::Object(obj);
        }
        state.get(ident).cloned().unwrap_or(Value::Null)
    }
}

/// Operation execution helpers for `AiDynamicRuntime`.
impl AiDynamicRuntime {
    /// Constructs a new internal [`AiDynamicRuntime`] from grouped state, handlers, audio, and host callback parts.
    ///
    /// # Arguments
    ///
    /// - `Signal<AiDynamicStateMap>` - Reactive state map signal.
    /// - `Rc<AiDynamicStateMap>` - Immutable initial state snapshot.
    /// - `Rc<BTreeMap<String, Vec<AiDynamicOp>>>` - Shared named handlers map.
    /// - `Rc<RefCell<AudioBus>>` - Shared native audio bus.
    /// - `Option<AiDynamicHostCallback>` - Optional host bridge callback.
    /// - `ThemeTokens` - Base theme tokens.
    ///
    /// # Returns
    ///
    /// - `Self` - Initialized runtime instance.
    #[must_use]
    pub(crate) fn create(
        state: Signal<AiDynamicStateMap>,
        initial_state: Rc<AiDynamicStateMap>,
        handlers: Rc<BTreeMap<String, Vec<AiDynamicOp>>>,
        audio_bus: Rc<RefCell<AudioBus>>,
        host_callback: Option<AiDynamicHostCallback>,
        tokens: ThemeTokens,
    ) -> Self {
        Self {
            state,
            initial_state,
            handlers,
            audio_bus,
            toast: Signal::new(None),
            toast_seq: Rc::new(Cell::new(0)),
            active_webview: Signal::new(None),
            host_callback,
            tokens,
        }
    }

    /// Executes `ops` against the live reactive state signal, updating toasts, WebView preview state, and host callbacks.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Runtime context reference.
    /// - `&[AiDynamicOp]` - Operations to execute.
    /// - `&AiDynamicEvalScope` - Active loop evaluation scope.
    pub(crate) fn execute_ops(&self, ops: &[AiDynamicOp], scope: &AiDynamicEvalScope) {
        let empty_event: BTreeMap<String, Value> = BTreeMap::new();
        self.execute_ops_with_event(
            ops,
            scope,
            &empty_event,
            (AI_C2D_DEFAULT_WIDTH_PX, AI_C2D_DEFAULT_HEIGHT_PX),
        );
    }

    /// Executes `ops` with an explicit event payload map and viewport dimensions, updating state, toasts, audio bus, WebView state, and host callbacks.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Runtime context reference.
    /// - `&[AiDynamicOp]` - Operations to execute.
    /// - `&AiDynamicEvalScope` - Active loop evaluation scope.
    /// - `&BTreeMap<String, Value>` - Event payload map bound to `event.*` inside `RunScript`.
    /// - `(f32, f32)` - Active viewport dimensions `(width, height)`.
    pub(crate) fn execute_ops_with_event(
        &self,
        ops: &[AiDynamicOp],
        scope: &AiDynamicEvalScope,
        event_map: &BTreeMap<String, Value>,
        viewport_dims: (f32, f32),
    ) {
        if ops.is_empty() {
            return;
        }
        let Self {
            state,
            initial_state,
            handlers,
            audio_bus,
            toast,
            toast_seq,
            active_webview,
            host_callback,
            ..
        } = self;
        let mut next_state: AiDynamicStateMap = state.get_untracked();
        let prev_state: AiDynamicStateMap = next_state.clone();
        let (maybe_toast, host_events): (Option<AiDynamicToastState>, Vec<AiDynamicHostEvent>) =
            execute_ai_dynamic_ops_with_context(
                ops,
                &mut next_state,
                initial_state,
                handlers,
                scope,
                event_map,
                viewport_dims,
            );
        if next_state != prev_state {
            let _: bool = state.set(next_state);
        }
        if let Some(mut next_toast) = maybe_toast {
            let seq: u64 = toast_seq.get().saturating_add(1);
            toast_seq.set(seq);
            let _: &mut AiDynamicToastState = next_toast.set_seq(seq);
            let _: bool = toast.set(Some(next_toast));
        }
        for ev in host_events {
            match &ev {
                AiDynamicHostEvent::OpenWebView { url, title } => {
                    let _: bool = active_webview.set(Some((title.clone(), url.clone())));
                }
                AiDynamicHostEvent::CloseWebView => {
                    let _: bool = active_webview.set(None);
                }
                AiDynamicHostEvent::PlaySound {
                    cue,
                    volume,
                    pan,
                    pitch,
                } => {
                    if let Ok(mut bus) = audio_bus.try_borrow_mut() {
                        bus.play(resolve_ai_sound_cue(cue), *volume, *pan, *pitch);
                    }
                }
                AiDynamicHostEvent::EmitAction { .. }
                | AiDynamicHostEvent::CopyText { .. }
                | AiDynamicHostEvent::PlayTone { .. }
                | AiDynamicHostEvent::SendPrompt { .. } => {}
            }
            if let Some(cb_rc) = host_callback
                && let Ok(mut cb) = cb_rc.try_borrow_mut()
            {
                cb(ev);
            }
        }
    }
}

/// Recursive-descent sandboxed expression parser methods for `AiDynamicExprParser`.
impl<'a> AiDynamicExprParser<'a> {
    /// Returns the current lookahead token cursor offset.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Parser reference.
    ///
    /// # Returns
    ///
    /// - `usize` - Current token index.
    pub(crate) fn get_pos(&self) -> usize {
        self.pos
    }

    /// Updates the lookahead token cursor offset.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Parser mutable reference.
    /// - `usize` - New cursor offset.
    pub(crate) fn set_pos(&mut self, next: usize) {
        self.pos = next;
    }

    /// Returns the current recursion depth.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Parser reference.
    ///
    /// # Returns
    ///
    /// - `usize` - Current recursion depth.
    pub(crate) fn get_depth(&self) -> usize {
        self.depth
    }

    /// Updates the current recursion depth.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Parser mutable reference.
    /// - `usize` - New depth value.
    pub(crate) fn set_depth(&mut self, next: usize) {
        self.depth = next;
    }

    /// Returns the borrowed token slice.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Parser reference.
    ///
    /// # Returns
    ///
    /// - `&'a [AiDynamicExprToken]` - Input token slice.
    pub(crate) fn get_tokens(&self) -> &'a [AiDynamicExprToken] {
        self.tokens
    }

    /// Returns the active reactive state map reference.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Parser reference.
    ///
    /// # Returns
    ///
    /// - `&'a AiDynamicStateMap` - State map reference.
    pub(crate) fn get_state(&self) -> &'a AiDynamicStateMap {
        self.state
    }

    /// Returns the active loop scope reference.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Parser reference.
    ///
    /// # Returns
    ///
    /// - `&'a AiDynamicEvalScope` - Loop scope reference.
    pub(crate) fn get_scope(&self) -> &'a AiDynamicEvalScope {
        self.scope
    }

    /// Peeks the current token without consuming it.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Parser reference.
    ///
    /// # Returns
    ///
    /// - `Option<&'a AiDynamicExprToken>` - Current lookahead token.
    pub(crate) fn peek(&self) -> Option<&'a AiDynamicExprToken> {
        self.get_tokens().get(self.get_pos())
    }

    /// Consumes and returns the current token.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Parser mutable reference.
    ///
    /// # Returns
    ///
    /// - `Option<&'a AiDynamicExprToken>` - Consumed token.
    pub(crate) fn advance(&mut self) -> Option<&'a AiDynamicExprToken> {
        let cur: usize = self.get_pos();
        let tok: Option<&'a AiDynamicExprToken> = self.get_tokens().get(cur);
        if tok.is_some() {
            self.set_pos(cur + 1);
        }
        tok
    }

    /// Parses a ternary conditional expression (`cond ? then_expr : else_expr`).
    ///
    /// # Arguments
    ///
    /// - `&Self` - Parser mutable reference.
    ///
    /// # Returns
    ///
    /// - `Value` - Evaluated result value.
    pub(crate) fn parse_ternary(&mut self) -> Value {
        let cur_depth: usize = self.get_depth();
        if cur_depth >= AI_DYNAMIC_MAX_EXPR_DEPTH {
            return Value::Null;
        }
        self.set_depth(cur_depth + 1);
        let cond: Value = self.parse_or();
        let out: Value = if matches!(self.peek(), Some(AiDynamicExprToken::Question)) {
            let _: Option<&AiDynamicExprToken> = self.advance();
            let then_val: Value = self.parse_ternary();
            if matches!(self.peek(), Some(AiDynamicExprToken::Colon)) {
                let _: Option<&AiDynamicExprToken> = self.advance();
            }
            let else_val: Value = self.parse_ternary();
            if value_to_bool(&cond) {
                then_val
            } else {
                else_val
            }
        } else {
            cond
        };
        self.set_depth(cur_depth);
        out
    }

    /// Parses a logical OR chain (`a || b`).
    ///
    /// # Arguments
    ///
    /// - `&Self` - Parser mutable reference.
    ///
    /// # Returns
    ///
    /// - `Value` - Evaluated result value.
    pub(crate) fn parse_or(&mut self) -> Value {
        let mut left: Value = self.parse_and();
        while matches!(self.peek(), Some(AiDynamicExprToken::OrOr)) {
            let _: Option<&AiDynamicExprToken> = self.advance();
            let right: Value = self.parse_and();
            left = Value::Bool(value_to_bool(&left) || value_to_bool(&right));
        }
        left
    }

    /// Parses a logical AND chain (`a && b`).
    ///
    /// # Arguments
    ///
    /// - `&Self` - Parser mutable reference.
    ///
    /// # Returns
    ///
    /// - `Value` - Evaluated result value.
    pub(crate) fn parse_and(&mut self) -> Value {
        let mut left: Value = self.parse_equality();
        while matches!(self.peek(), Some(AiDynamicExprToken::AndAnd)) {
            let _: Option<&AiDynamicExprToken> = self.advance();
            let right: Value = self.parse_equality();
            left = Value::Bool(value_to_bool(&left) && value_to_bool(&right));
        }
        left
    }

    /// Parses equality comparisons (`==`, `!=`).
    ///
    /// # Arguments
    ///
    /// - `&Self` - Parser mutable reference.
    ///
    /// # Returns
    ///
    /// - `Value` - Evaluated boolean or operand value.
    pub(crate) fn parse_equality(&mut self) -> Value {
        let mut left: Value = self.parse_comparison();
        while let Some(tok) = self.peek() {
            let is_eq: bool = match tok {
                AiDynamicExprToken::EqEq => true,
                AiDynamicExprToken::NotEq => false,
                _ => break,
            };
            let _: Option<&AiDynamicExprToken> = self.advance();
            let right: Value = self.parse_comparison();
            let equal: bool = if left.is_number() && right.is_number() {
                (value_to_f64(&left) - value_to_f64(&right)).abs() < 1e-9
            } else {
                left == right
            };
            left = Value::Bool(if is_eq { equal } else { !equal });
        }
        left
    }

    /// Parses ordered relational comparisons (`<`, `<=`, `>`, `>=`).
    ///
    /// # Arguments
    ///
    /// - `&Self` - Parser mutable reference.
    ///
    /// # Returns
    ///
    /// - `Value` - Evaluated boolean or operand value.
    pub(crate) fn parse_comparison(&mut self) -> Value {
        let mut left: Value = self.parse_additive();
        while let Some(tok) = self.peek().cloned() {
            match tok {
                AiDynamicExprToken::Lt
                | AiDynamicExprToken::LtEq
                | AiDynamicExprToken::Gt
                | AiDynamicExprToken::GtEq => {
                    let _: Option<&AiDynamicExprToken> = self.advance();
                    let right: Value = self.parse_additive();
                    let lnum: f64 = value_to_f64(&left);
                    let rnum: f64 = value_to_f64(&right);
                    let verdict: bool = match tok {
                        AiDynamicExprToken::Lt => lnum < rnum,
                        AiDynamicExprToken::LtEq => lnum <= rnum,
                        AiDynamicExprToken::Gt => lnum > rnum,
                        _ => lnum >= rnum,
                    };
                    left = Value::Bool(verdict);
                }
                _ => break,
            }
        }
        left
    }

    /// Parses additive operations (`+` numeric addition or string concatenation, `-` subtraction).
    ///
    /// # Arguments
    ///
    /// - `&Self` - Parser mutable reference.
    ///
    /// # Returns
    ///
    /// - `Value` - Evaluated sum, concatenation, or difference.
    pub(crate) fn parse_additive(&mut self) -> Value {
        let mut left: Value = self.parse_multiplicative();
        while let Some(tok) = self.peek().cloned() {
            match tok {
                AiDynamicExprToken::Plus => {
                    let _: Option<&AiDynamicExprToken> = self.advance();
                    let right: Value = self.parse_multiplicative();
                    if left.is_string() || right.is_string() {
                        let combined: String = format!(
                            "{}{}",
                            value_to_display_string(&left),
                            value_to_display_string(&right)
                        );
                        left = Value::String(combined);
                    } else {
                        left = f64_to_json_value(value_to_f64(&left) + value_to_f64(&right));
                    }
                }
                AiDynamicExprToken::Minus => {
                    let _: Option<&AiDynamicExprToken> = self.advance();
                    let right: Value = self.parse_multiplicative();
                    left = f64_to_json_value(value_to_f64(&left) - value_to_f64(&right));
                }
                _ => break,
            }
        }
        left
    }

    /// Parses multiplicative operations (`*`, `/`, `%`) with safe zero-division guards.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Parser mutable reference.
    ///
    /// # Returns
    ///
    /// - `Value` - Evaluated product, quotient, or remainder.
    pub(crate) fn parse_multiplicative(&mut self) -> Value {
        let mut left: Value = self.parse_unary();
        while let Some(tok) = self.peek().cloned() {
            match tok {
                AiDynamicExprToken::Star => {
                    let _: Option<&AiDynamicExprToken> = self.advance();
                    let right: Value = self.parse_unary();
                    left = f64_to_json_value(value_to_f64(&left) * value_to_f64(&right));
                }
                AiDynamicExprToken::Slash => {
                    let _: Option<&AiDynamicExprToken> = self.advance();
                    let right: Value = self.parse_unary();
                    let denom: f64 = value_to_f64(&right);
                    let res: f64 = if denom.abs() < f64::EPSILON {
                        0.0
                    } else {
                        value_to_f64(&left) / denom
                    };
                    left = f64_to_json_value(res);
                }
                AiDynamicExprToken::Percent => {
                    let _: Option<&AiDynamicExprToken> = self.advance();
                    let right: Value = self.parse_unary();
                    let denom: f64 = value_to_f64(&right);
                    let res: f64 = if denom.abs() < f64::EPSILON {
                        0.0
                    } else {
                        value_to_f64(&left) % denom
                    };
                    left = f64_to_json_value(res);
                }
                _ => break,
            }
        }
        left
    }

    /// Parses unary prefix operators (`!`, `-`).
    ///
    /// # Arguments
    ///
    /// - `&Self` - Parser mutable reference.
    ///
    /// # Returns
    ///
    /// - `Value` - Evaluated unary result.
    pub(crate) fn parse_unary(&mut self) -> Value {
        match self.peek() {
            Some(AiDynamicExprToken::Bang) => {
                let _: Option<&AiDynamicExprToken> = self.advance();
                let inner: Value = self.parse_unary();
                Value::Bool(!value_to_bool(&inner))
            }
            Some(AiDynamicExprToken::Minus) => {
                let _: Option<&AiDynamicExprToken> = self.advance();
                let inner: Value = self.parse_unary();
                f64_to_json_value(-value_to_f64(&inner))
            }
            _ => self.parse_postfix(),
        }
    }

    /// Parses postfix property access (`.field`) and index access (`[expr]`).
    ///
    /// # Arguments
    ///
    /// - `&Self` - Parser mutable reference.
    ///
    /// # Returns
    ///
    /// - `Value` - Resolved member or element value.
    pub(crate) fn parse_postfix(&mut self) -> Value {
        let mut val: Value = self.parse_primary();
        loop {
            match self.peek() {
                Some(AiDynamicExprToken::Dot) => {
                    let _: Option<&AiDynamicExprToken> = self.advance();
                    let field_name: String = match self.advance() {
                        Some(AiDynamicExprToken::Ident(name)) => name.clone(),
                        _ => break,
                    };
                    val = match val {
                        Value::Object(ref map) => {
                            map.get(&field_name).cloned().unwrap_or(Value::Null)
                        }
                        Value::Array(ref items) if field_name == AI_DYNAMIC_FN_LEN => {
                            Value::from(items.len() as u64)
                        }
                        Value::String(ref text) if field_name == AI_DYNAMIC_FN_LEN => {
                            Value::from(text.chars().count() as u64)
                        }
                        _ => Value::Null,
                    };
                }
                Some(AiDynamicExprToken::LBracket) => {
                    let _: Option<&AiDynamicExprToken> = self.advance();
                    let idx_val: Value = self.parse_ternary();
                    if matches!(self.peek(), Some(AiDynamicExprToken::RBracket)) {
                        let _: Option<&AiDynamicExprToken> = self.advance();
                    }
                    val = match val {
                        Value::Array(ref items) => {
                            let raw_idx: f64 = value_to_f64(&idx_val);
                            if raw_idx >= 0.0 {
                                items
                                    .get(raw_idx.round() as usize)
                                    .cloned()
                                    .unwrap_or(Value::Null)
                            } else {
                                Value::Null
                            }
                        }
                        Value::Object(ref map) => {
                            let key: String = value_to_display_string(&idx_val);
                            map.get(&key).cloned().unwrap_or(Value::Null)
                        }
                        _ => Value::Null,
                    };
                }
                _ => break,
            }
        }
        val
    }

    /// Parses primary literals, parenthesized expressions, array/object literals, function calls, and variable lookups.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Parser mutable reference.
    ///
    /// # Returns
    ///
    /// - `Value` - Evaluated primary value.
    pub(crate) fn parse_primary(&mut self) -> Value {
        let Some(tok) = self.advance().cloned() else {
            return Value::Null;
        };
        match tok {
            AiDynamicExprToken::Number(num) => f64_to_json_value(num),
            AiDynamicExprToken::Str(text) => Value::String(text),
            AiDynamicExprToken::Bool(flag) => Value::Bool(flag),
            AiDynamicExprToken::Null => Value::Null,
            AiDynamicExprToken::LParen => {
                let inner: Value = self.parse_ternary();
                if matches!(self.peek(), Some(AiDynamicExprToken::RParen)) {
                    let _: Option<&AiDynamicExprToken> = self.advance();
                }
                inner
            }
            AiDynamicExprToken::LBracket => self.parse_array_literal(),
            AiDynamicExprToken::LBrace => self.parse_object_literal(),
            AiDynamicExprToken::Ident(name) => {
                if matches!(self.peek(), Some(AiDynamicExprToken::LParen)) {
                    let _: Option<&AiDynamicExprToken> = self.advance();
                    let mut args: Vec<Value> = Vec::new();
                    while !matches!(self.peek(), None | Some(AiDynamicExprToken::RParen)) {
                        args.push(self.parse_ternary());
                        if matches!(self.peek(), Some(AiDynamicExprToken::Comma)) {
                            let _: Option<&AiDynamicExprToken> = self.advance();
                        } else {
                            break;
                        }
                    }
                    if matches!(self.peek(), Some(AiDynamicExprToken::RParen)) {
                        let _: Option<&AiDynamicExprToken> = self.advance();
                    }
                    self.eval_builtin_call(&name, &args)
                } else {
                    self.get_scope().resolve_ident(&name, self.get_state())
                }
            }
            _ => Value::Null,
        }
    }

    /// Parses an array literal (`[expr1, expr2, ...]`).
    ///
    /// # Arguments
    ///
    /// - `&Self` - Parser mutable reference.
    ///
    /// # Returns
    ///
    /// - `Value` - JSON array value.
    pub(crate) fn parse_array_literal(&mut self) -> Value {
        let mut items: Vec<Value> = Vec::new();
        while !matches!(self.peek(), None | Some(AiDynamicExprToken::RBracket)) {
            items.push(self.parse_ternary());
            if matches!(self.peek(), Some(AiDynamicExprToken::Comma)) {
                let _: Option<&AiDynamicExprToken> = self.advance();
            } else {
                break;
            }
        }
        if matches!(self.peek(), Some(AiDynamicExprToken::RBracket)) {
            let _: Option<&AiDynamicExprToken> = self.advance();
        }
        Value::Array(items)
    }

    /// Parses an object literal (`{ "key": expr, ident: expr }`).
    ///
    /// # Arguments
    ///
    /// - `&Self` - Parser mutable reference.
    ///
    /// # Returns
    ///
    /// - `Value` - JSON object value.
    pub(crate) fn parse_object_literal(&mut self) -> Value {
        let mut map: Map<String, Value> = Map::new();
        while !matches!(self.peek(), None | Some(AiDynamicExprToken::RBrace)) {
            let key: String = match self.advance() {
                Some(AiDynamicExprToken::Str(s)) => s.clone(),
                Some(AiDynamicExprToken::Ident(s)) => s.clone(),
                _ => break,
            };
            if matches!(self.peek(), Some(AiDynamicExprToken::Colon)) {
                let _: Option<&AiDynamicExprToken> = self.advance();
            }
            let val: Value = self.parse_ternary();
            let _: Option<Value> = map.insert(key, val);
            if matches!(self.peek(), Some(AiDynamicExprToken::Comma)) {
                let _: Option<&AiDynamicExprToken> = self.advance();
            } else {
                break;
            }
        }
        if matches!(self.peek(), Some(AiDynamicExprToken::RBrace)) {
            let _: Option<&AiDynamicExprToken> = self.advance();
        }
        Value::Object(map)
    }

    /// Evaluates a whitelisted deterministic built-in expression helper function.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Parser reference.
    /// - `&str` - Function name.
    /// - `&[Value]` - Evaluated argument values.
    ///
    /// # Returns
    ///
    /// - `Value` - Evaluated function result (`Value::Null` for unknown functions).
    pub(crate) fn eval_builtin_call(&self, name: &str, args: &[Value]) -> Value {
        let lower: String = name.to_ascii_lowercase();
        match lower.as_str() {
            AI_DYNAMIC_FN_LEN => {
                let count: usize = match args.first() {
                    Some(Value::Array(arr)) => arr.len(),
                    Some(Value::String(text)) => text.chars().count(),
                    Some(Value::Object(map)) => map.len(),
                    _ => 0,
                };
                Value::from(count as u64)
            }
            AI_DYNAMIC_FN_ROUND => {
                let val: f64 = args.first().map(value_to_f64).unwrap_or(0.0);
                let digits: i32 = args
                    .get(1)
                    .map(|v: &Value| value_to_f64(v).round() as i32)
                    .unwrap_or(0)
                    .clamp(0, 6);
                let factor: f64 = 10f64.powi(digits);
                f64_to_json_value((val * factor).round() / factor)
            }
            AI_DYNAMIC_FN_FLOOR => {
                let val: f64 = args.first().map(value_to_f64).unwrap_or(0.0);
                f64_to_json_value(val.floor())
            }
            AI_DYNAMIC_FN_CEIL => {
                let val: f64 = args.first().map(value_to_f64).unwrap_or(0.0);
                f64_to_json_value(val.ceil())
            }
            AI_DYNAMIC_FN_ABS => {
                let val: f64 = args.first().map(value_to_f64).unwrap_or(0.0);
                f64_to_json_value(val.abs())
            }
            AI_DYNAMIC_FN_MIN => {
                if args.is_empty() {
                    return f64_to_json_value(0.0);
                }
                let mut best: f64 = f64::INFINITY;
                for arg in args {
                    let v: f64 = value_to_f64(arg);
                    if v < best {
                        best = v;
                    }
                }
                f64_to_json_value(if best.is_finite() { best } else { 0.0 })
            }
            AI_DYNAMIC_FN_MAX => {
                if args.is_empty() {
                    return f64_to_json_value(0.0);
                }
                let mut best: f64 = f64::NEG_INFINITY;
                for arg in args {
                    let v: f64 = value_to_f64(arg);
                    if v > best {
                        best = v;
                    }
                }
                f64_to_json_value(if best.is_finite() { best } else { 0.0 })
            }
            AI_DYNAMIC_FN_UPPER => {
                let text: String = args
                    .first()
                    .map(value_to_display_string)
                    .unwrap_or_default();
                Value::String(text.to_uppercase())
            }
            AI_DYNAMIC_FN_LOWER => {
                let text: String = args
                    .first()
                    .map(value_to_display_string)
                    .unwrap_or_default();
                Value::String(text.to_lowercase())
            }
            AI_DYNAMIC_FN_TRIM => {
                let text: String = args
                    .first()
                    .map(value_to_display_string)
                    .unwrap_or_default();
                Value::String(text.trim().to_string())
            }
            AI_DYNAMIC_FN_CONTAINS => {
                let found: bool = match (args.first(), args.get(1)) {
                    (Some(Value::String(hay)), Some(needle)) => {
                        hay.contains(&value_to_display_string(needle))
                    }
                    (Some(Value::Array(arr)), Some(needle)) => {
                        arr.iter().any(|v: &Value| v == needle)
                    }
                    _ => false,
                };
                Value::Bool(found)
            }
            AI_DYNAMIC_FN_COUNT_WHERE => {
                let count: usize = match (args.first(), args.get(1), args.get(2)) {
                    (Some(Value::Array(arr)), Some(field_val), Some(expected)) => {
                        let field: String = value_to_display_string(field_val);
                        arr.iter()
                            .filter(|item: &&Value| {
                                item.as_object()
                                    .and_then(|obj: &Map<String, Value>| obj.get(&field))
                                    .is_some_and(|v: &Value| v == expected)
                            })
                            .count()
                    }
                    _ => 0,
                };
                Value::from(count as u64)
            }
            AI_DYNAMIC_FN_STR => Value::String(
                args.first()
                    .map(value_to_display_string)
                    .unwrap_or_default(),
            ),
            AI_DYNAMIC_FN_NUM => {
                let val: f64 = args.first().map(value_to_f64).unwrap_or(0.0);
                f64_to_json_value(val)
            }
            _ => Value::Null,
        }
    }
}

/// Constructors and fluent builders for `EuvAiDynamicUi`.
impl EuvAiDynamicUi {
    /// Creates an `EuvAiDynamicUi` component rendering a static `AiDynamicSpec`.
    ///
    /// # Arguments
    ///
    /// - `AiDynamicSpec` - Parsed declarative specification.
    /// - `ThemeTokens` - Active design tokens.
    ///
    /// # Returns
    ///
    /// - `Self` - Configured component descriptor.
    #[must_use]
    pub fn from_spec(spec: AiDynamicSpec, tokens: ThemeTokens) -> Self {
        Self::new(AiDynamicSource::Spec(Box::new(spec)), tokens)
    }

    /// Creates an `EuvAiDynamicUi` component driven by a reactive `Signal<Option<AiDynamicSpec>>`.
    ///
    /// # Arguments
    ///
    /// - `Signal<Option<AiDynamicSpec>>` - Reactive specification signal.
    /// - `ThemeTokens` - Active design tokens.
    ///
    /// # Returns
    ///
    /// - `Self` - Configured component descriptor.
    #[must_use]
    pub fn from_spec_signal(spec: Signal<Option<AiDynamicSpec>>, tokens: ThemeTokens) -> Self {
        Self::new(AiDynamicSource::SpecSignal(spec), tokens)
    }

    /// Creates an `EuvAiDynamicUi` component driven by a reactive raw or streaming JSON/OpenUI-Lang `Signal<String>`.
    ///
    /// # Arguments
    ///
    /// - `Signal<String>` - Reactive JSON or OpenUI-Lang payload signal.
    /// - `ThemeTokens` - Active design tokens.
    ///
    /// # Returns
    ///
    /// - `Self` - Configured component descriptor.
    #[must_use]
    pub fn from_json_signal(json: Signal<String>, tokens: ThemeTokens) -> Self {
        Self::new(AiDynamicSource::JsonSignal(json), tokens)
    }

    /// Creates an `EuvAiDynamicUi` component driven by a live progressive streaming signal supporting both OpenUI-Lang and JSON with state-preserving reconciliation.
    ///
    /// # Arguments
    ///
    /// - `Signal<String>` - Reactive progressive stream buffer signal.
    /// - `ThemeTokens` - Active design tokens.
    ///
    /// # Returns
    ///
    /// - `Self` - Configured streaming component descriptor with `streaming_mode` enabled.
    #[must_use]
    pub fn from_stream_signal(stream: Signal<String>, tokens: ThemeTokens) -> Self {
        Self::new(AiDynamicSource::StreamSignal(stream), tokens).streaming_mode(true)
    }

    /// Binds an external controlled reactive state map signal.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source component.
    /// - `Signal<AiDynamicStateMap>` - Controlled state map signal.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated component.
    #[must_use]
    pub fn state(mut self, state: Signal<AiDynamicStateMap>) -> Self {
        self.set_state(Some(state));
        self
    }

    /// Attaches a host bridge callback invoked for `EmitAction`, `OpenWebView`, `CloseWebView`, and `CopyText`.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source component.
    /// - `CallbackFn` - Host event callback closure.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated component.
    #[must_use]
    pub fn on_host_event<CallbackFn>(mut self, callback: CallbackFn) -> Self
    where
        CallbackFn: FnMut(AiDynamicHostEvent) + 'static,
    {
        self.set_on_host_event(Some(Rc::new(RefCell::new(callback))));
        self
    }

    /// Hides or shows the built-in specification title/subtitle header bar.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source component.
    /// - `bool` - When `true`, omits the built-in header bar.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated component.
    #[must_use]
    pub fn hide_header(mut self, hide: bool) -> Self {
        self.set_hide_header(hide);
        self
    }

    /// Enables or disables progressive partial-JSON auto-closing and live streaming badge for `JsonSignal` sources.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source component.
    /// - `bool` - Whether progressive streaming mode is enabled.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated component.
    #[must_use]
    pub fn streaming_mode(mut self, enabled: bool) -> Self {
        self.set_streaming_mode(enabled);
        self
    }
}

/// Component rendering implementation for [`EuvAiDynamicUi`].
impl EuvAiDynamicUi {
    /// Renders `EuvAiDynamicUi` into the ambient framework-managed `Context`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Component descriptor reference.
    ///
    /// # Returns
    ///
    /// - `NodeId` - Mounted root scene node handle.
    pub fn render(&self) -> NodeId {
        let base_tokens: ThemeTokens = self.get_tokens();
        let hide_header: bool = self.get_hide_header();
        let streaming_mode: bool = self.get_streaming_mode();
        let custom_style: Option<Style> = self.get_style();
        let Self {
            source,
            state,
            on_host_event,
            ..
        } = self;
        let source_owned: AiDynamicSource = source.clone();
        let external_state: Option<Signal<AiDynamicStateMap>> = *state;
        let host_cb: Option<AiDynamicHostCallback> = on_host_event.clone();
        let root_style = move || -> Style {
            let live: ThemeTokens = use_live_tokens(base_tokens);
            let pal: ThemePalette = live.get_palette();
            let geom: ThemeGeometry = live.get_geometry();
            let base: Style = style! {
                Width::Size(Length::Percent(100.0))
                Width::Min(Length::Number(0.0))
                Space::Padding(Edges::all(SPACE_MD))
                Space::Gap(Length::Number(SPACE_MD))
                Paint::Background(pal.get_card())
                Paint::Border(Border::new(geom.get_border_width(), pal.get_border()))
                Paint::Radius(Length::Number(geom.get_radius_lg()))
                Layout::Overflow(Overflow::Hidden)
            };
            base.with_overrides(custom_style)
        };
        match source_owned {
            AiDynamicSource::Spec(spec) => {
                let state_sig: Signal<AiDynamicStateMap> =
                    external_state.unwrap_or_else(|| Signal::new(spec.get_initial_state().clone()));
                let runtime: AiDynamicRuntime = AiDynamicRuntime::create(
                    state_sig,
                    Rc::new(spec.get_initial_state().clone()),
                    Rc::new(spec.get_handlers().clone()),
                    Rc::new(RefCell::new(AudioBus::default())),
                    host_cb,
                    base_tokens,
                );
                if !spec.get_on_mount().is_empty() {
                    runtime.execute_ops(spec.get_on_mount(), &AiDynamicEvalScope::default());
                }
                let body: NodeId = mount_ai_dynamic_spec_body(&spec, runtime, hide_header, false);
                view! {
                    column {
                        bind_style: root_style
                        { body }
                    }
                }
            }
            AiDynamicSource::SpecSignal(spec_sig) => {
                let shared_state: Signal<AiDynamicStateMap> =
                    external_state.unwrap_or_else(|| Signal::new(AiDynamicStateMap::new()));
                let shared_audio: Rc<RefCell<AudioBus>> =
                    Rc::new(RefCell::new(AudioBus::default()));
                let build_spec = move || -> Vec<NodeId> {
                    let live: ThemeTokens = use_live_tokens(base_tokens);
                    let Some(spec) = spec_sig.get() else {
                        return vec![view! {
                            EuvEmpty {
                                title: AI_DYNAMIC_EMPTY_SPEC_TITLE.to_string()
                                description: AI_DYNAMIC_EMPTY_SPEC_DESC.to_string()
                                tokens: live
                            }
                        }];
                    };
                    let mut merged_state: AiDynamicStateMap = shared_state.get_untracked();
                    let mut changed: bool = false;
                    for (k, v) in spec.get_initial_state().iter() {
                        if !merged_state.contains_key(k) {
                            let _: Option<Value> = merged_state.insert(k.clone(), v.clone());
                            changed = true;
                        }
                    }
                    if changed {
                        let _: bool = shared_state.set(merged_state);
                    }
                    let runtime: AiDynamicRuntime = AiDynamicRuntime::create(
                        shared_state,
                        Rc::new(spec.get_initial_state().clone()),
                        Rc::new(spec.get_handlers().clone()),
                        Rc::clone(&shared_audio),
                        host_cb.clone(),
                        base_tokens,
                    );
                    if !spec.get_on_mount().is_empty() {
                        runtime.execute_ops(spec.get_on_mount(), &AiDynamicEvalScope::default());
                    }
                    vec![mount_ai_dynamic_spec_body(
                        &spec,
                        runtime,
                        hide_header,
                        false,
                    )]
                };
                view! {
                    column {
                        bind_style: root_style
                        bind_children: build_spec
                    }
                }
            }
            AiDynamicSource::JsonSignal(json_sig) | AiDynamicSource::StreamSignal(json_sig) => {
                let is_stream_mode: bool = streaming_mode;
                let shared_state: Signal<AiDynamicStateMap> =
                    external_state.unwrap_or_else(|| Signal::new(AiDynamicStateMap::new()));
                let shared_audio: Rc<RefCell<AudioBus>> =
                    Rc::new(RefCell::new(AudioBus::default()));
                let mounted_on_complete: Rc<Cell<bool>> = Rc::new(Cell::new(false));
                let build_json = move || -> Vec<NodeId> {
                    let live: ThemeTokens = use_live_tokens(base_tokens);
                    let raw: String = json_sig.get();
                    if raw.trim().is_empty() {
                        mounted_on_complete.set(false);
                        return vec![view! {
                            EuvEmpty {
                                title: AI_DYNAMIC_EMPTY_SPEC_TITLE.to_string()
                                description: AI_DYNAMIC_EMPTY_SPEC_DESC.to_string()
                                tokens: live
                            }
                        }];
                    }
                    match parse_ai_dynamic_spec(&raw) {
                        Ok(spec) => {
                            let mut cur_state: AiDynamicStateMap = shared_state.get_untracked();
                            let mut changed: bool = false;
                            for (k, v) in spec.get_initial_state().iter() {
                                if !cur_state.contains_key(k) {
                                    let _: Option<Value> = cur_state.insert(k.clone(), v.clone());
                                    changed = true;
                                }
                            }
                            if changed {
                                let _: bool = shared_state.set(cur_state);
                            }
                            let runtime: AiDynamicRuntime = AiDynamicRuntime::create(
                                shared_state,
                                Rc::new(spec.get_initial_state().clone()),
                                Rc::new(spec.get_handlers().clone()),
                                Rc::clone(&shared_audio),
                                host_cb.clone(),
                                base_tokens,
                            );
                            if !spec.get_on_mount().is_empty() && !mounted_on_complete.get() {
                                mounted_on_complete.set(true);
                                runtime.execute_ops(
                                    spec.get_on_mount(),
                                    &AiDynamicEvalScope::default(),
                                );
                            }
                            vec![mount_ai_dynamic_spec_body(
                                &spec,
                                runtime,
                                hide_header,
                                false,
                            )]
                        }
                        Err(err) => {
                            mounted_on_complete.set(false);
                            if is_stream_mode
                                && let Some(partial_spec) = parse_streaming_ai_dynamic_spec(&raw)
                            {
                                let mut cur_state: AiDynamicStateMap = shared_state.get_untracked();
                                let mut changed: bool = false;
                                for (k, v) in partial_spec.get_initial_state().iter() {
                                    if !cur_state.contains_key(k) {
                                        let _: Option<Value> =
                                            cur_state.insert(k.clone(), v.clone());
                                        changed = true;
                                    }
                                }
                                if changed {
                                    let _: bool = shared_state.set(cur_state);
                                }
                                let runtime: AiDynamicRuntime = AiDynamicRuntime::create(
                                    shared_state,
                                    Rc::new(partial_spec.get_initial_state().clone()),
                                    Rc::new(partial_spec.get_handlers().clone()),
                                    Rc::clone(&shared_audio),
                                    host_cb.clone(),
                                    base_tokens,
                                );
                                return vec![mount_ai_dynamic_spec_body(
                                    &partial_spec,
                                    runtime,
                                    hide_header,
                                    true,
                                )];
                            }
                            vec![view! {
                                EuvAlert {
                                    title: AI_DYNAMIC_ERR_TITLE.to_string()
                                    description: err.to_string()
                                    tone: EuvTone::Destructive
                                    tokens: live
                                }
                            }]
                        }
                    }
                };
                view! {
                    column {
                        bind_style: root_style
                        bind_children: build_json
                    }
                }
            }
        }
    }
}

/// Static associated API wrappers on `AiDynamicSpec`.
impl AiDynamicSpec {
    /// Returns the concise LLM system prompt contract documenting the `euv-ui` AI Dynamic UI schema.
    ///
    /// # Returns
    ///
    /// - `&'static str` - Machine-readable prompt contract string.
    #[must_use]
    pub fn prompt_contract() -> &'static str {
        ai_dynamic_ui_prompt_contract()
    }

    /// Returns the machine-readable JSON Schema (Draft 2020-12) describing `AiDynamicSpec` for LLM tool definitions.
    ///
    /// # Returns
    ///
    /// - `Value` - Structured JSON Schema document.
    #[must_use]
    pub fn json_schema() -> Value {
        ai_dynamic_ui_json_schema()
    }

    /// Parses an LLM-generated `AiDynamicSpec` with resilient fence stripping, trailing-comma repair, alias normalization, and strict sandbox budget enforcement.
    ///
    /// # Arguments
    ///
    /// - `&str` - Raw JSON or Markdown-fenced LLM output.
    ///
    /// # Returns
    ///
    /// - `Result<AiDynamicSpec, AiDynamicParseError>` - Validated specification or structured parse error.
    pub fn parse(raw: &str) -> Result<AiDynamicSpec, AiDynamicParseError> {
        parse_ai_dynamic_spec(raw)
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
    pub fn parse_streaming(partial_json: &str) -> Option<AiDynamicSpec> {
        parse_streaming_ai_dynamic_spec(partial_json)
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
    pub fn eval_expr(expr: &str, state: &AiDynamicStateMap, scope: &AiDynamicEvalScope) -> Value {
        eval_ai_dynamic_expr(expr, state, scope)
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
    pub fn eval_bool(expr: &str, state: &AiDynamicStateMap, scope: &AiDynamicEvalScope) -> bool {
        eval_ai_dynamic_bool(expr, state, scope)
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
    pub fn interpolate_template(
        template: &str,
        state: &AiDynamicStateMap,
        scope: &AiDynamicEvalScope,
    ) -> String {
        interpolate_ai_dynamic_template(template, state, scope)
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
    pub fn execute_ops(
        ops: &[AiDynamicOp],
        state: &mut AiDynamicStateMap,
        initial_state: &AiDynamicStateMap,
        scope: &AiDynamicEvalScope,
    ) -> (Option<AiDynamicToastState>, Vec<AiDynamicHostEvent>) {
        execute_ai_dynamic_ops(ops, state, initial_state, scope)
    }
}
