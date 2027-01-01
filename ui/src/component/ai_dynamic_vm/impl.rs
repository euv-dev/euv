use super::*;

/// Display implementation formatting [`AiScriptDiagnostic`] into a concise single-line summary.
impl fmt::Display for AiScriptDiagnostic {
    /// Formats a structured dynamic script diagnostic.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Diagnostic instance.
    /// - `&mut fmt::Formatter<'_>` - Output formatter.
    ///
    /// # Returns
    ///
    /// - `fmt::Result` - Formatting outcome.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.line > 0 {
            write!(
                f,
                "[{}] line {}:{}: {}",
                self.code, self.line, self.column, self.message
            )
        } else {
            write!(f, "[{}] {}", self.code, self.message)
        }
    }
}

/// Implements `impl error::Error for AiScriptDiagnostic {}`.
impl error::Error for AiScriptDiagnostic {}

/// Accessors for optional fields on [`AiScriptExecResult`].
impl AiScriptExecResult {
    /// Returns the mutated reactive state map when the script wrote to `state.*`, or `None` for zero-clone read-only executions.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Execution result reference.
    ///
    /// # Returns
    ///
    /// - `Option<&BTreeMap<String, Value>>` - Mutated state map if state changed, otherwise `None`.
    #[must_use]
    pub fn mutated_state(&self) -> Option<&BTreeMap<String, Value>> {
        let Self { mutated_state, .. } = self;
        mutated_state.as_ref()
    }

    /// Consumes the result and returns the mutated reactive state map without cloning when the script mutated `state.*`.
    ///
    /// # Arguments
    ///
    /// - `Self` - Owned execution result.
    ///
    /// # Returns
    ///
    /// - `Option<BTreeMap<String, Value>>` - Owned mutated state map if state changed, otherwise `None`.
    #[must_use]
    pub fn into_mutated_state(self) -> Option<BTreeMap<String, Value>> {
        let Self { mutated_state, .. } = self;
        mutated_state
    }

    /// Returns a zero-clone view of the post-execution reactive state, borrowing `base_state` when the script did not mutate state.
    ///
    /// # Arguments
    ///
    /// - `&'a self` - Execution result reference.
    /// - `&'a BTreeMap<String, Value>` - Input state map passed to script execution.
    ///
    /// # Returns
    ///
    /// - `&'a BTreeMap<String, Value>` - Mutated state map if modified, otherwise `base_state`.
    #[must_use]
    pub fn resolved_state<'a>(
        &'a self,
        base_state: &'a BTreeMap<String, Value>,
    ) -> &'a BTreeMap<String, Value> {
        let Self { mutated_state, .. } = self;
        mutated_state.as_ref().unwrap_or(base_state)
    }

    /// Returns the optional explicit return value emitted by `return expr;`.
    ///
    /// # Returns
    ///
    /// - `Option<&Value>` - Returned JSON value if any.
    #[must_use]
    pub fn return_value(&self) -> Option<&Value> {
        let Self { return_value, .. } = self;
        return_value.as_ref()
    }
}

/// Default full-featured sandboxed policy permitting dynamic UI scripts, audio, WebViews, host actions, and event bus within strict resource quotas.
impl Default for AiDynamicSandboxPolicy {
    /// Creates a default [`AiDynamicSandboxPolicy`] with bounded fuel (`AI_SCRIPT_MAX_STEPS`), 512 KiB heap cap, and 16 ms frame-budget watchdog.
    ///
    /// # Returns
    ///
    /// - `Self` - Default sandbox policy.
    fn default() -> Self {
        Self {
            allow_script: true,
            allow_audio: true,
            allow_webview: true,
            allow_host_actions: true,
            allow_event_bus: true,
            max_script_steps: AI_SCRIPT_MAX_STEPS,
            max_heap_bytes: AI_SCRIPT_MAX_HEAP_BYTES,
            max_frame_budget_us: AI_SCRIPT_DEFAULT_FRAME_BUDGET_US,
        }
    }
}

/// Security preset constructors for [`AiDynamicSandboxPolicy`].
impl AiDynamicSandboxPolicy {
    /// Returns a strict read-only untrusted policy disabling dynamic scripts, WebViews, host bridge actions, and event bus emissions while tightening resource quotas.
    ///
    /// # Returns
    ///
    /// - `Self` - Strict untrusted sandbox policy.
    #[must_use]
    pub fn strict() -> Self {
        Self {
            allow_script: false,
            allow_audio: false,
            allow_webview: false,
            allow_host_actions: false,
            allow_event_bus: false,
            max_script_steps: 20_000,
            max_heap_bytes: 65_536,
            max_frame_budget_us: 4_000,
        }
    }
}

/// Default 60Hz fixed-timestep game loop accumulator.
impl Default for AiGameLoopAccumulator {
    /// Creates a default 60Hz [`AiGameLoopAccumulator`] with 4-substep spiral-of-death clamping.
    ///
    /// # Returns
    ///
    /// - `Self` - Default 60Hz accumulator instance.
    fn default() -> Self {
        Self::for_hz(60.0)
    }
}

/// Fixed-timestep 60-240Hz stepping and telemetry methods for [`AiGameLoopAccumulator`].
impl AiGameLoopAccumulator {
    /// Constructs a fixed-timestep accumulator targeting `hz` updates per second (clamped to `15.0..=240.0`).
    ///
    /// # Arguments
    ///
    /// - `f64` - Target simulation frequency in Hertz (`60.0`, `120.0`, `240.0`, etc.).
    ///
    /// # Returns
    ///
    /// - `Self` - Configured accumulator instance.
    #[must_use]
    pub fn for_hz(hz: f64) -> Self {
        let clamped_hz: f64 = if hz.is_finite() {
            hz.clamp(15.0, 240.0)
        } else {
            60.0
        };
        Self {
            fixed_dt: 1.0 / clamped_hz,
            accumulator: 0.0,
            max_frame_dt: 0.1,
            max_substeps: 4,
            elapsed_secs: 0.0,
            total_steps: 0,
            smoothed_fps: clamped_hz,
        }
    }

    /// Advances the accumulator by `raw_dt` seconds, returning `(substeps_to_run, interpolation_alpha)`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable accumulator reference.
    /// - `f64` - Measured wall-clock delta seconds since the previous tick.
    ///
    /// # Returns
    ///
    /// - `(u32, f64)` - Tuple of bounded fixed substeps to execute and render interpolation factor in `[0.0, 1.0)`.
    pub fn advance(&mut self, raw_dt: f64) -> (u32, f64) {
        let fixed: f64 = self.get_fixed_dt().max(1.0 / 240.0);
        let max_dt: f64 = self.get_max_frame_dt().max(fixed);
        let dt: f64 = if raw_dt.is_finite() && raw_dt > 0.0 {
            raw_dt.min(max_dt)
        } else {
            0.0
        };
        if dt > 1e-6 {
            let inst_fps: f64 = (1.0 / dt).clamp(1.0, 1000.0);
            let prev_fps: f64 = self.get_smoothed_fps();
            let _: &mut Self = self.set_smoothed_fps(prev_fps * 0.85 + inst_fps * 0.15);
        }
        let mut acc: f64 = self.get_accumulator() + dt;
        let max_steps: u32 = self.get_max_substeps().max(1);
        let mut steps: u32 = 0;
        while acc >= fixed && steps < max_steps {
            acc -= fixed;
            steps = steps.saturating_add(1);
        }
        if acc >= fixed {
            acc %= fixed;
        }
        let next_elapsed: f64 = self.get_elapsed_secs() + (steps as f64) * fixed;
        let next_total: u64 = self.get_total_steps().saturating_add(steps as u64);
        let _: &mut Self = self
            .set_accumulator(acc)
            .set_elapsed_secs(next_elapsed)
            .set_total_steps(next_total);
        let alpha: f64 = (acc / fixed).clamp(0.0, 1.0);
        (steps, alpha)
    }

    /// Resets accumulated time, elapsed simulation seconds, and step counters while preserving target frequency.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable accumulator reference.
    pub fn reset(&mut self) {
        let target_fps: f64 = 1.0 / self.get_fixed_dt().max(1.0 / 240.0);
        let _: &mut Self = self
            .set_accumulator(0.0)
            .set_elapsed_secs(0.0)
            .set_total_steps(0)
            .set_smoothed_fps(target_fps);
    }
}

/// Public static sandboxed micro-VM entrypoints for compiling and executing dynamic scripts.
impl AiDynamicScriptVm {
    /// Parses and pre-compiles a sandboxed script into a reusable [`CompiledDynamicScript`] AST, returning a structured [`AiScriptDiagnostic`] on failure.
    ///
    /// # Arguments
    ///
    /// - `&str` - Sandboxed script source code.
    ///
    /// # Returns
    ///
    /// - `Result<CompiledDynamicScript, AiScriptDiagnostic>` - Pre-compiled AST or structured syntax diagnostic.
    pub fn compile_diagnostic(code: &str) -> Result<CompiledDynamicScript, AiScriptDiagnostic> {
        let tokens: Vec<AiScriptSpannedToken> = lex_ai_script_source(code)?;
        let mut parser: AiScriptParser<'_> = AiScriptParser {
            tokens: tokens.as_slice(),
            source: code,
            pos: 0,
            depth: 0,
        };
        let raw_stmts: Vec<AiScriptStmt> = parser.parse_program()?;
        let mut functions: BTreeMap<String, AiScriptFnDef> = BTreeMap::new();
        let mut stmts: Vec<AiScriptStmt> = Vec::with_capacity(raw_stmts.len());
        for stmt in raw_stmts.into_iter() {
            match stmt {
                AiScriptStmt::FnDecl { name, params, body } => {
                    let _: Option<AiScriptFnDef> =
                        functions.insert(name, AiScriptFnDef { params, body });
                }
                other => stmts.push(other),
            }
        }
        Ok(CompiledDynamicScript { stmts, functions })
    }

    /// Parses and pre-compiles a sandboxed script into a reusable [`CompiledDynamicScript`] AST with hoisted user functions.
    ///
    /// # Arguments
    ///
    /// - `&str` - Sandboxed script source code.
    ///
    /// # Returns
    ///
    /// - `Result<CompiledDynamicScript, String>` - Pre-compiled AST ready for 60fps execution, or a syntax diagnostic.
    pub fn compile(code: &str) -> Result<CompiledDynamicScript, String> {
        Self::compile_diagnostic(code).map_err(|diag: AiScriptDiagnostic| diag.to_string())
    }

    /// Compiles `code` through the bounded per-thread AST cache, returning a shared `Rc<CompiledDynamicScript>`.
    ///
    /// # Arguments
    ///
    /// - `&str` - Sandboxed script source code.
    ///
    /// # Returns
    ///
    /// - `Result<Rc<CompiledDynamicScript>, AiScriptDiagnostic>` - Cached compiled AST or structured syntax diagnostic.
    pub fn compile_cached(code: &str) -> Result<Rc<CompiledDynamicScript>, AiScriptDiagnostic> {
        compile_ai_script_cached(code)
    }

    /// Returns cumulative `(hits, misses)` for the thread-local compiled dynamic script AST cache.
    ///
    /// # Returns
    ///
    /// - `(u64, u64)` - `(cache_hits, cache_misses)`.
    #[must_use]
    pub fn ast_cache_stats() -> (u64, u64) {
        ai_script_ast_cache_stats()
    }

    /// Clears the thread-local compiled dynamic script AST cache and resets telemetry counters.
    pub fn clear_ast_cache() {
        clear_ai_script_ast_cache();
    }

    /// Publishes `payload` onto `topic` in the cross-component dynamic UI event bus.
    ///
    /// # Arguments
    ///
    /// - `&str` - Destination topic name.
    /// - `Value` - Arbitrary JSON event payload.
    ///
    /// # Returns
    ///
    /// - `u64` - Monotonic publication sequence number (`0` for empty topics).
    pub fn publish_bus_event(topic: &str, payload: Value) -> u64 {
        publish_ai_dynamic_bus_event(topic, payload)
    }

    /// Reads the latest published payload for `topic` from the cross-component dynamic UI event bus.
    ///
    /// # Arguments
    ///
    /// - `&str` - Topic name.
    ///
    /// # Returns
    ///
    /// - `Option<Value>` - Latest payload if present.
    #[must_use]
    pub fn latest_bus_event(topic: &str) -> Option<Value> {
        latest_ai_dynamic_bus_event(topic)
    }

    /// Lists all active topic identifiers currently retained on the cross-component event bus.
    ///
    /// # Returns
    ///
    /// - `Vec<String>` - Sorted topic names.
    #[must_use]
    pub fn bus_topics() -> Vec<String> {
        list_ai_dynamic_bus_topics()
    }

    /// Clears all retained topics and resets sequence counters on the cross-component event bus.
    pub fn clear_bus() {
        clear_ai_dynamic_bus();
    }

    /// Returns a snapshot of dynamic script execution counts, faults, policy denials, peak quotas, and recent history.
    ///
    /// # Returns
    ///
    /// - `AiDynamicTelemetrySnapshot` - Per-thread observability snapshot.
    #[must_use]
    pub fn telemetry_snapshot() -> AiDynamicTelemetrySnapshot {
        snapshot_ai_dynamic_telemetry()
    }

    /// Resets all per-thread dynamic UI telemetry counters and clears the recent execution ring buffer.
    pub fn reset_telemetry() {
        reset_ai_dynamic_telemetry();
    }

    /// Executes a pre-compiled script inside a copy-on-write execution environment governed by `policy`.
    ///
    /// # Arguments
    ///
    /// - `&'a CompiledDynamicScript` - Pre-compiled script AST.
    /// - `&'a BTreeMap<String, Value>` - Borrowed initial reactive state map (`state.*`).
    /// - `&'a BTreeMap<String, Value>` - Borrowed read-only event payload map (`event.*`).
    /// - `(f32, f32)` - Logical viewport dimensions `(width, height)`.
    /// - `AiDynamicSandboxPolicy` - Capability and resource quota policy.
    ///
    /// # Returns
    ///
    /// - `Result<(AiScriptExecEnv<'a>, AiScriptFlow), String>` - Final execution environment and control-flow result.
    fn run_compiled_with_policy<'a>(
        compiled: &'a CompiledDynamicScript,
        state: &'a BTreeMap<String, Value>,
        event: &'a BTreeMap<String, Value>,
        canvas_size: (f32, f32),
        policy: AiDynamicSandboxPolicy,
    ) -> Result<(AiScriptExecEnv<'a>, AiScriptFlow), String> {
        if !policy.get_allow_script() {
            record_ai_dynamic_telemetry(
                AI_TELEMETRY_KIND_POLICY,
                0,
                0,
                0,
                AI_SCRIPT_DIAG_POLICY,
                true,
            );
            return Err(AI_SCRIPT_ERR_POLICY_SCRIPT.to_string());
        }
        let seed: u64 = state
            .get(AI_SCRIPT_STATE_RNG_KEY)
            .and_then(|v: &Value| v.as_u64())
            .filter(|n: &u64| *n != 0)
            .unwrap_or(AI_SCRIPT_DEFAULT_RNG_SEED);
        let safe_w: f32 = if canvas_size.0 > 0.0 && canvas_size.0.is_finite() {
            canvas_size.0
        } else {
            AI_SCRIPT_DEFAULT_CANVAS_W
        };
        let safe_h: f32 = if canvas_size.1 > 0.0 && canvas_size.1.is_finite() {
            canvas_size.1
        } else {
            AI_SCRIPT_DEFAULT_CANVAS_H
        };
        let started_at: MonotonicInstant = MonotonicInstant::now();
        let mut env: AiScriptExecEnv<'a> = AiScriptExecEnv {
            base_state: state,
            mutated_state: None,
            event,
            functions: &compiled.functions,
            scopes: vec![BTreeMap::new()],
            frame_pool: Vec::with_capacity(4),
            lambdas: Vec::new(),
            canvas_size: (safe_w, safe_h),
            draw_commands: Vec::new(),
            scene3d_commands: Vec::new(),
            audio_commands: Vec::new(),
            host_commands: Vec::new(),
            staged_bus: BTreeMap::new(),
            bus_events: Vec::new(),
            rng_state: seed,
            steps: 0,
            heap_bytes: 0,
            policy,
            started_at,
            depth: 0,
            pending_throw: None,
        };
        let flow: AiScriptFlow = match env.exec_block(&compiled.stmts) {
            Ok(f) => f,
            Err(err) => {
                let diag: AiScriptDiagnostic = classify_ai_script_runtime_diagnostic(err.clone());
                let elapsed_us: u64 = env.started_at.elapsed().as_micros() as u64;
                let is_policy: bool = diag.get_code() == AI_SCRIPT_DIAG_POLICY;
                record_ai_dynamic_telemetry(
                    AI_TELEMETRY_KIND_SCRIPT,
                    env.steps,
                    env.heap_bytes,
                    elapsed_us,
                    diag.get_code(),
                    is_policy,
                );
                return Err(err);
            }
        };
        if let AiScriptFlow::Throw(val) = flow {
            let err_msg: String = format!(
                "{AI_SCRIPT_ERR_UNCAUGHT_PREFIX}{}",
                ai_script_val_to_string(&val)
            );
            let elapsed_us: u64 = env.started_at.elapsed().as_micros() as u64;
            record_ai_dynamic_telemetry(
                AI_TELEMETRY_KIND_SCRIPT,
                env.steps,
                env.heap_bytes,
                elapsed_us,
                AI_SCRIPT_DIAG_THROW,
                false,
            );
            return Err(err_msg);
        }
        if env.rng_state != seed {
            let rng_val: Value = Value::from(env.rng_state);
            let _: Option<Value> = env
                .state_mut()
                .insert(AI_SCRIPT_STATE_RNG_KEY.to_string(), rng_val);
        }
        Ok((env, flow))
    }

    /// Executes a pre-compiled script inside a copy-on-write execution environment using [`AiDynamicSandboxPolicy::default`].
    ///
    /// # Arguments
    ///
    /// - `&'a CompiledDynamicScript` - Pre-compiled script AST.
    /// - `&'a BTreeMap<String, Value>` - Borrowed initial reactive state map (`state.*`).
    /// - `&'a BTreeMap<String, Value>` - Borrowed read-only event payload map (`event.*`).
    /// - `(f32, f32)` - Logical viewport dimensions `(width, height)`.
    ///
    /// # Returns
    ///
    /// - `Result<(AiScriptExecEnv<'a>, AiScriptFlow), String>` - Final execution environment and control-flow result.
    fn run_compiled<'a>(
        compiled: &'a CompiledDynamicScript,
        state: &'a BTreeMap<String, Value>,
        event: &'a BTreeMap<String, Value>,
        canvas_size: (f32, f32),
    ) -> Result<(AiScriptExecEnv<'a>, AiScriptFlow), String> {
        Self::run_compiled_with_policy(
            compiled,
            state,
            event,
            canvas_size,
            AiDynamicSandboxPolicy::default(),
        )
    }

    /// Executes a pre-compiled [`CompiledDynamicScript`] under an explicit [`AiDynamicSandboxPolicy`].
    ///
    /// # Arguments
    ///
    /// - `&CompiledDynamicScript` - Pre-compiled script AST.
    /// - `&BTreeMap<String, Value>` - Active reactive state map (`state.*`).
    /// - `&BTreeMap<String, Value>` - Event payload map (`event.*`).
    /// - `(f32, f32)` - Logical viewport dimensions `(width, height)`.
    /// - `AiDynamicSandboxPolicy` - Capability and resource quota policy.
    ///
    /// # Returns
    ///
    /// - `Result<AiScriptExecResult, String>` - Execution outcome or safety diagnostic.
    pub fn execute_compiled_with_policy(
        compiled: &CompiledDynamicScript,
        state: &BTreeMap<String, Value>,
        event: &BTreeMap<String, Value>,
        canvas_size: (f32, f32),
        policy: AiDynamicSandboxPolicy,
    ) -> Result<AiScriptExecResult, String> {
        let (mut env, flow): (AiScriptExecEnv<'_>, AiScriptFlow) =
            Self::run_compiled_with_policy(compiled, state, event, canvas_size, policy)?;
        let elapsed_us: u64 = env.started_at.elapsed().as_micros() as u64;
        let return_value: Option<Value> = match flow {
            AiScriptFlow::Return(val) => Some(val),
            _ => None,
        };
        let state_changed: bool = env.mutated_state.is_some();
        let mutated_state: Option<BTreeMap<String, Value>> = env.mutated_state;
        for ev in env.bus_events.iter_mut() {
            let seq: u64 = publish_ai_dynamic_bus_event(ev.get_topic(), ev.get_payload().clone());
            let _: &mut AiScriptBusEvent = ev.set_seq(seq);
        }
        record_ai_dynamic_telemetry(
            AI_TELEMETRY_KIND_SCRIPT,
            env.steps,
            env.heap_bytes,
            elapsed_us,
            "",
            false,
        );
        Ok(AiScriptExecResult {
            mutated_state,
            state_changed,
            return_value,
            draw_commands: env.draw_commands,
            scene3d_commands: env.scene3d_commands,
            audio_commands: env.audio_commands,
            host_commands: env.host_commands,
            bus_events: env.bus_events,
            steps_used: env.steps,
            heap_bytes: env.heap_bytes,
            elapsed_us,
        })
    }

    /// Executes a pre-compiled [`CompiledDynamicScript`] against `state` and `event` with zero re-parsing overhead.
    ///
    /// # Arguments
    ///
    /// - `&CompiledDynamicScript` - Pre-compiled script AST.
    /// - `&BTreeMap<String, Value>` - Active reactive state map (`state.*`).
    /// - `&BTreeMap<String, Value>` - Event payload map (`event.*`).
    /// - `(f32, f32)` - Logical viewport dimensions `(width, height)`.
    ///
    /// # Returns
    ///
    /// - `Result<AiScriptExecResult, String>` - Execution outcome or safety diagnostic.
    pub fn execute_compiled(
        compiled: &CompiledDynamicScript,
        state: &BTreeMap<String, Value>,
        event: &BTreeMap<String, Value>,
        canvas_size: (f32, f32),
    ) -> Result<AiScriptExecResult, String> {
        Self::execute_compiled_with_policy(
            compiled,
            state,
            event,
            canvas_size,
            AiDynamicSandboxPolicy::default(),
        )
    }

    /// Compiles (via the per-thread AST cache) and executes a dynamic script under an explicit [`AiDynamicSandboxPolicy`].
    ///
    /// # Arguments
    ///
    /// - `&str` - Sandboxed script source code.
    /// - `&BTreeMap<String, Value>` - Initial reactive state map (`state.*`).
    /// - `&BTreeMap<String, Value>` - Event payload map (`event.*`).
    /// - `(f32, f32)` - Logical viewport dimensions `(width, height)`.
    /// - `AiDynamicSandboxPolicy` - Capability and resource quota policy.
    ///
    /// # Returns
    ///
    /// - `Result<AiScriptExecResult, AiScriptDiagnostic>` - Execution outcome or structured diagnostic.
    pub fn execute_with_policy(
        code: &str,
        state: &BTreeMap<String, Value>,
        event: &BTreeMap<String, Value>,
        canvas_size: (f32, f32),
        policy: AiDynamicSandboxPolicy,
    ) -> Result<AiScriptExecResult, AiScriptDiagnostic> {
        if !policy.get_allow_script() {
            record_ai_dynamic_telemetry(
                AI_TELEMETRY_KIND_POLICY,
                0,
                0,
                0,
                AI_SCRIPT_DIAG_POLICY,
                true,
            );
            return Err(classify_ai_script_runtime_diagnostic(
                AI_SCRIPT_ERR_POLICY_SCRIPT.to_string(),
            ));
        }
        let compiled: Rc<CompiledDynamicScript> = match Self::compile_cached(code) {
            Ok(ast) => ast,
            Err(diag) => {
                record_ai_dynamic_telemetry(
                    AI_TELEMETRY_KIND_SCRIPT,
                    0,
                    0,
                    0,
                    diag.get_code(),
                    false,
                );
                return Err(diag);
            }
        };
        Self::execute_compiled_with_policy(&compiled, state, event, canvas_size, policy)
            .map_err(classify_ai_script_runtime_diagnostic)
    }

    /// Compiles (via the per-thread AST cache) and executes a dynamic script, returning a structured [`AiScriptDiagnostic`] on syntax or runtime failure.
    ///
    /// # Arguments
    ///
    /// - `&str` - Sandboxed script source code.
    /// - `&BTreeMap<String, Value>` - Initial reactive state map (`state.*`).
    /// - `&BTreeMap<String, Value>` - Event payload map (`event.*`).
    /// - `(f32, f32)` - Logical viewport dimensions `(width, height)`.
    ///
    /// # Returns
    ///
    /// - `Result<AiScriptExecResult, AiScriptDiagnostic>` - Execution outcome or structured diagnostic.
    pub fn execute_diagnostic(
        code: &str,
        state: &BTreeMap<String, Value>,
        event: &BTreeMap<String, Value>,
        canvas_size: (f32, f32),
    ) -> Result<AiScriptExecResult, AiScriptDiagnostic> {
        Self::execute_with_policy(
            code,
            state,
            event,
            canvas_size,
            AiDynamicSandboxPolicy::default(),
        )
    }

    /// Compiles (via the per-thread AST cache) and executes a sandboxed dynamic script in one call.
    ///
    /// # Arguments
    ///
    /// - `&str` - Sandboxed script source code.
    /// - `&BTreeMap<String, Value>` - Initial reactive state map (`state.*`).
    /// - `&BTreeMap<String, Value>` - Event payload map (`event.*`).
    /// - `(f32, f32)` - Logical viewport dimensions `(width, height)`.
    ///
    /// # Returns
    ///
    /// - `Result<AiScriptExecResult, String>` - Execution outcome or safety/syntax diagnostic.
    pub fn execute(
        code: &str,
        state: &BTreeMap<String, Value>,
        event: &BTreeMap<String, Value>,
        canvas_size: (f32, f32),
    ) -> Result<AiScriptExecResult, String> {
        Self::execute_diagnostic(code, state, event, canvas_size)
            .map_err(|diag: AiScriptDiagnostic| diag.to_string())
    }

    /// Evaluates a pre-compiled 2D draw script against live reactive state, returning bounded GPU draw commands.
    ///
    /// # Arguments
    ///
    /// - `&CompiledDynamicScript` - Pre-compiled draw script AST.
    /// - `&BTreeMap<String, Value>` - Live reactive state map.
    /// - `(f32, f32)` - Logical canvas dimensions `(width, height)`.
    ///
    /// # Returns
    ///
    /// - `Result<Vec<AiCanvasDrawCmd>, String>` - Bounded 2D draw commands or diagnostic.
    pub fn render_canvas_compiled(
        compiled: &CompiledDynamicScript,
        state: &BTreeMap<String, Value>,
        canvas_size: (f32, f32),
    ) -> Result<Vec<AiCanvasDrawCmd>, String> {
        let empty_event: BTreeMap<String, Value> = BTreeMap::new();
        let (env, _): (AiScriptExecEnv<'_>, AiScriptFlow) =
            Self::run_compiled(compiled, state, &empty_event, canvas_size)?;
        Ok(env.draw_commands)
    }

    /// Evaluates a 2D draw script source string (via the per-thread AST cache) against live reactive state.
    ///
    /// # Arguments
    ///
    /// - `&str` - Draw script source.
    /// - `&BTreeMap<String, Value>` - Live reactive state map.
    /// - `(f32, f32)` - Logical canvas dimensions `(width, height)`.
    ///
    /// # Returns
    ///
    /// - `Result<Vec<AiCanvasDrawCmd>, String>` - Bounded 2D draw commands or diagnostic.
    pub fn render_canvas(
        draw_script: &str,
        state: &BTreeMap<String, Value>,
        canvas_size: (f32, f32),
    ) -> Result<Vec<AiCanvasDrawCmd>, String> {
        let compiled: Rc<CompiledDynamicScript> =
            Self::compile_cached(draw_script).map_err(|d: AiScriptDiagnostic| d.to_string())?;
        Self::render_canvas_compiled(&compiled, state, canvas_size)
    }

    /// Evaluates a pre-compiled 3D scene script against live reactive state, returning bounded 3D scene commands.
    ///
    /// # Arguments
    ///
    /// - `&CompiledDynamicScript` - Pre-compiled 3D scene script AST.
    /// - `&BTreeMap<String, Value>` - Live reactive state map.
    /// - `(f32, f32)` - Logical viewport dimensions `(width, height)`.
    ///
    /// # Returns
    ///
    /// - `Result<Vec<AiScene3dCmd>, String>` - Bounded 3D scene commands or diagnostic.
    pub fn render_scene3d_compiled(
        compiled: &CompiledDynamicScript,
        state: &BTreeMap<String, Value>,
        canvas_size: (f32, f32),
    ) -> Result<Vec<AiScene3dCmd>, String> {
        let empty_event: BTreeMap<String, Value> = BTreeMap::new();
        let (env, _): (AiScriptExecEnv<'_>, AiScriptFlow) =
            Self::run_compiled(compiled, state, &empty_event, canvas_size)?;
        Ok(env.scene3d_commands)
    }

    /// Validates that a sandboxed script parses cleanly within byte and nesting limits without executing side effects.
    ///
    /// # Arguments
    ///
    /// - `&str` - Script source text to validate.
    ///
    /// # Returns
    ///
    /// - `Result<(), String>` - `Ok(())` when syntactically valid and within sandbox limits.
    pub fn validate_syntax(code: &str) -> Result<(), String> {
        let _: CompiledDynamicScript = Self::compile(code)?;
        Ok(())
    }
}

/// Recursive-descent parser methods for [`AiScriptParser`].
impl<'a> AiScriptParser<'a> {
    /// Builds a structured syntax diagnostic anchored at the current (or previous) token position.
    ///
    /// # Arguments
    ///
    /// - `&str` - Machine-readable diagnostic code.
    /// - `String` - Human-readable error description.
    ///
    /// # Returns
    ///
    /// - `AiScriptDiagnostic` - Diagnostic with 1-based coordinates and source caret snippet.
    fn diag_here(&self, code: &str, message: String) -> AiScriptDiagnostic {
        let Self {
            tokens,
            source,
            pos,
            ..
        } = self;
        let (line, col): (u32, u32) = tokens
            .get(*pos)
            .or_else(|| tokens.get(pos.saturating_sub(1)))
            .map(|sp: &AiScriptSpannedToken| (sp.line, sp.column))
            .unwrap_or((1, 1));
        build_ai_script_diagnostic(code, message, source, line, col)
    }

    /// Peeks the current token without advancing.
    ///
    /// # Returns
    ///
    /// - `Option<&'a AiScriptToken>` - Current token or `None` at EOF.
    fn peek(&self) -> Option<&'a AiScriptToken> {
        let Self { tokens, pos, .. } = self;
        tokens
            .get(*pos)
            .map(|sp: &'a AiScriptSpannedToken| &sp.token)
    }

    /// Peeks the token at `pos + offset` without advancing.
    ///
    /// # Arguments
    ///
    /// - `usize` - Relative lookahead offset.
    ///
    /// # Returns
    ///
    /// - `Option<&'a AiScriptToken>` - Token at offset or `None`.
    fn peek_offset(&self, offset: usize) -> Option<&'a AiScriptToken> {
        let Self { tokens, pos, .. } = self;
        tokens
            .get(pos.saturating_add(offset))
            .map(|sp: &'a AiScriptSpannedToken| &sp.token)
    }

    /// Consumes and returns the current token.
    ///
    /// # Returns
    ///
    /// - `Option<&'a AiScriptToken>` - Consumed token or `None` at EOF.
    fn advance(&mut self) -> Option<&'a AiScriptToken> {
        let Self { tokens, pos, .. } = self;
        let tok: Option<&'a AiScriptToken> = tokens
            .get(*pos)
            .map(|sp: &'a AiScriptSpannedToken| &sp.token);
        if tok.is_some() {
            *pos += 1;
        }
        tok
    }

    /// Consumes `expected` or returns a structured syntax diagnostic.
    ///
    /// # Arguments
    ///
    /// - `&AiScriptToken` - Required token.
    ///
    /// # Returns
    ///
    /// - `Result<(), AiScriptDiagnostic>` - Unit on match or diagnostic.
    fn consume_token(&mut self, expected: &AiScriptToken) -> Result<(), AiScriptDiagnostic> {
        match self.advance() {
            Some(tok) if tok == expected => Ok(()),
            other => Err(self.diag_here(
                AI_SCRIPT_DIAG_SYNTAX,
                format!("expected `{expected:?}`, found `{other:?}`"),
            )),
        }
    }

    /// Consumes an optional trailing semicolon `;`.
    fn consume_optional_semi(&mut self) {
        if self.peek() == Some(&AiScriptToken::Semi) {
            let _: Option<&'a AiScriptToken> = self.advance();
        }
    }

    /// Increments nesting depth and enforces `AI_SCRIPT_MAX_DEPTH`.
    ///
    /// # Returns
    ///
    /// - `Result<(), AiScriptDiagnostic>` - Unit when within depth limit.
    fn enter_depth(&mut self) -> Result<(), AiScriptDiagnostic> {
        let is_over: bool = {
            let Self { depth, .. } = self;
            *depth >= AI_SCRIPT_MAX_DEPTH
        };
        if is_over {
            return Err(self.diag_here(AI_SCRIPT_DIAG_DEPTH, AI_SCRIPT_ERR_DEPTH_LIMIT.to_string()));
        }
        let Self { depth, .. } = self;
        *depth += 1;
        Ok(())
    }

    /// Decrements nesting depth cleanly.
    fn leave_depth(&mut self) {
        let Self { depth, .. } = self;
        *depth = depth.saturating_sub(1);
    }

    /// Parses all top-level statements until EOF.
    ///
    /// # Returns
    ///
    /// - `Result<Vec<AiScriptStmt>, AiScriptDiagnostic>` - Parsed statement sequence.
    pub(crate) fn parse_program(&mut self) -> Result<Vec<AiScriptStmt>, AiScriptDiagnostic> {
        let mut stmts: Vec<AiScriptStmt> = Vec::new();
        while let Some(tok) = self.peek() {
            if *tok == AiScriptToken::Semi {
                let _: Option<&'a AiScriptToken> = self.advance();
                continue;
            }
            stmts.push(self.parse_stmt()?);
        }
        Ok(stmts)
    }

    /// Parses a `{ ... }` statement block.
    ///
    /// # Returns
    ///
    /// - `Result<Vec<AiScriptStmt>, AiScriptDiagnostic>` - Block statements.
    fn parse_block(&mut self) -> Result<Vec<AiScriptStmt>, AiScriptDiagnostic> {
        self.enter_depth()?;
        self.consume_token(&AiScriptToken::LBrace)?;
        let mut stmts: Vec<AiScriptStmt> = Vec::new();
        while let Some(tok) = self.peek() {
            if *tok == AiScriptToken::RBrace {
                let _: Option<&'a AiScriptToken> = self.advance();
                self.leave_depth();
                return Ok(stmts);
            }
            if *tok == AiScriptToken::Semi {
                let _: Option<&'a AiScriptToken> = self.advance();
                continue;
            }
            stmts.push(self.parse_stmt()?);
        }
        self.leave_depth();
        Err(self.diag_here(AI_SCRIPT_DIAG_SYNTAX, AI_SCRIPT_ERR_EOF.to_string()))
    }

    /// Parses one statement.
    ///
    /// # Returns
    ///
    /// - `Result<AiScriptStmt, AiScriptDiagnostic>` - Parsed statement node.
    fn parse_stmt(&mut self) -> Result<AiScriptStmt, AiScriptDiagnostic> {
        if let Some(AiScriptToken::Ident(word)) = self.peek() {
            match word.as_str() {
                AI_SCRIPT_KW_FN | AI_SCRIPT_KW_FUNCTION => return self.parse_fn_decl(),
                AI_SCRIPT_KW_LET | AI_SCRIPT_KW_CONST => return self.parse_let_stmt(),
                AI_SCRIPT_KW_IF => return self.parse_if_stmt(),
                AI_SCRIPT_KW_WHILE => return self.parse_while_stmt(),
                AI_SCRIPT_KW_FOR => return self.parse_for_stmt(),
                AI_SCRIPT_KW_TRY => return self.parse_try_catch_stmt(),
                AI_SCRIPT_KW_THROW => return self.parse_throw_stmt(),
                AI_SCRIPT_KW_MATCH => return self.parse_match_stmt(),
                AI_SCRIPT_KW_BREAK => {
                    let _: Option<&'a AiScriptToken> = self.advance();
                    self.consume_optional_semi();
                    return Ok(AiScriptStmt::Break);
                }
                AI_SCRIPT_KW_CONTINUE => {
                    let _: Option<&'a AiScriptToken> = self.advance();
                    self.consume_optional_semi();
                    return Ok(AiScriptStmt::Continue);
                }
                AI_SCRIPT_KW_RETURN => {
                    let _: Option<&'a AiScriptToken> = self.advance();
                    let val: Option<AiScriptExpr> = match self.peek() {
                        None | Some(AiScriptToken::Semi) | Some(AiScriptToken::RBrace) => None,
                        _ => Some(self.parse_expr()?),
                    };
                    self.consume_optional_semi();
                    return Ok(AiScriptStmt::Return(val));
                }
                _ => {}
            }
        }
        let expr: AiScriptExpr = self.parse_expr()?;
        let assign_op: Option<AiScriptAssignOp> = match self.peek() {
            Some(AiScriptToken::Assign) => Some(AiScriptAssignOp::Set),
            Some(AiScriptToken::PlusAssign) => Some(AiScriptAssignOp::Add),
            Some(AiScriptToken::MinusAssign) => Some(AiScriptAssignOp::Sub),
            Some(AiScriptToken::StarAssign) => Some(AiScriptAssignOp::Mul),
            Some(AiScriptToken::SlashAssign) => Some(AiScriptAssignOp::Div),
            Some(AiScriptToken::RemAssign) => Some(AiScriptAssignOp::Rem),
            _ => None,
        };
        if let Some(op) = assign_op {
            let _: Option<&'a AiScriptToken> = self.advance();
            let rhs: AiScriptExpr = self.parse_expr()?;
            self.consume_optional_semi();
            let (root, path): (String, Vec<AiScriptPathSeg>) = self.extract_lvalue(expr)?;
            return Ok(AiScriptStmt::Assign {
                root,
                path,
                op,
                value: rhs,
            });
        }
        self.consume_optional_semi();
        Ok(AiScriptStmt::Expr(expr))
    }

    /// Parses `try { ... } catch (err) { ... }` (with optional `(err)` binding).
    ///
    /// # Returns
    ///
    /// - `Result<AiScriptStmt, AiScriptDiagnostic>` - Structured try/catch statement.
    fn parse_try_catch_stmt(&mut self) -> Result<AiScriptStmt, AiScriptDiagnostic> {
        let _: Option<&'a AiScriptToken> = self.advance();
        let try_body: Vec<AiScriptStmt> = self.parse_block()?;
        match self.advance() {
            Some(AiScriptToken::Ident(w)) if w == AI_SCRIPT_KW_CATCH => {}
            _ => {
                return Err(self.diag_here(AI_SCRIPT_DIAG_SYNTAX, AI_SCRIPT_ERR_CATCH.to_string()));
            }
        }
        let catch_var: Option<String> = if self.peek() == Some(&AiScriptToken::LParen) {
            let _: Option<&'a AiScriptToken> = self.advance();
            let var_name: String = match self.advance() {
                Some(AiScriptToken::Ident(n)) => n.clone(),
                _ => {
                    return Err(
                        self.diag_here(AI_SCRIPT_DIAG_SYNTAX, AI_SCRIPT_ERR_IDENT.to_string())
                    );
                }
            };
            self.consume_token(&AiScriptToken::RParen)?;
            Some(var_name)
        } else {
            None
        };
        let catch_body: Vec<AiScriptStmt> = self.parse_block()?;
        Ok(AiScriptStmt::TryCatch {
            try_body,
            catch_var,
            catch_body,
        })
    }

    /// Parses `throw expr;`.
    ///
    /// # Returns
    ///
    /// - `Result<AiScriptStmt, AiScriptDiagnostic>` - Throw statement.
    fn parse_throw_stmt(&mut self) -> Result<AiScriptStmt, AiScriptDiagnostic> {
        let _: Option<&'a AiScriptToken> = self.advance();
        let expr: AiScriptExpr = self.parse_expr()?;
        self.consume_optional_semi();
        Ok(AiScriptStmt::Throw(expr))
    }

    /// Parses `match scrutinee { pat1 | pat2 => { ... }, _ => { ... } }`.
    ///
    /// # Returns
    ///
    /// - `Result<AiScriptStmt, AiScriptDiagnostic>` - Pattern match statement.
    fn parse_match_stmt(&mut self) -> Result<AiScriptStmt, AiScriptDiagnostic> {
        let _: Option<&'a AiScriptToken> = self.advance();
        let scrutinee: AiScriptExpr = if self.peek() == Some(&AiScriptToken::LParen) {
            let _: Option<&'a AiScriptToken> = self.advance();
            let inner: AiScriptExpr = self.parse_expr()?;
            self.consume_token(&AiScriptToken::RParen)?;
            inner
        } else {
            self.parse_expr()?
        };
        self.enter_depth()?;
        self.consume_token(&AiScriptToken::LBrace)?;
        let mut arms: Vec<AiScriptMatchArm> = Vec::new();
        while let Some(tok) = self.peek() {
            if *tok == AiScriptToken::RBrace {
                let _: Option<&'a AiScriptToken> = self.advance();
                self.leave_depth();
                return Ok(AiScriptStmt::Match { scrutinee, arms });
            }
            if *tok == AiScriptToken::Comma || *tok == AiScriptToken::Semi {
                let _: Option<&'a AiScriptToken> = self.advance();
                continue;
            }
            let pattern: AiScriptMatchPattern = if matches!(self.peek(), Some(AiScriptToken::Ident(w)) if w == AI_SCRIPT_KW_WILDCARD)
            {
                let _: Option<&'a AiScriptToken> = self.advance();
                AiScriptMatchPattern::Wildcard
            } else {
                let mut values: Vec<AiScriptExpr> = vec![self.parse_equality()?];
                while self.peek() == Some(&AiScriptToken::BitOr) {
                    let _: Option<&'a AiScriptToken> = self.advance();
                    values.push(self.parse_equality()?);
                }
                AiScriptMatchPattern::Values(values)
            };
            if self.peek() != Some(&AiScriptToken::FatArrow) {
                self.leave_depth();
                return Err(
                    self.diag_here(AI_SCRIPT_DIAG_SYNTAX, AI_SCRIPT_ERR_MATCH_ARROW.to_string())
                );
            }
            let _: Option<&'a AiScriptToken> = self.advance();
            let body: Vec<AiScriptStmt> = if self.peek() == Some(&AiScriptToken::LBrace) {
                self.parse_block()?
            } else {
                vec![self.parse_stmt()?]
            };
            if self.peek() == Some(&AiScriptToken::Comma) {
                let _: Option<&'a AiScriptToken> = self.advance();
            }
            arms.push(AiScriptMatchArm { pattern, body });
        }
        self.leave_depth();
        Err(self.diag_here(AI_SCRIPT_DIAG_SYNTAX, AI_SCRIPT_ERR_EOF.to_string()))
    }

    /// Parses a user-defined function declaration `fn name(a, b) { ... }`.
    ///
    /// # Returns
    ///
    /// - `Result<AiScriptStmt, AiScriptDiagnostic>` - Function declaration statement.
    fn parse_fn_decl(&mut self) -> Result<AiScriptStmt, AiScriptDiagnostic> {
        let _: Option<&'a AiScriptToken> = self.advance();
        let name: String = match self.advance() {
            Some(AiScriptToken::Ident(n)) => n.clone(),
            _ => return Err(self.diag_here(AI_SCRIPT_DIAG_SYNTAX, AI_SCRIPT_ERR_IDENT.to_string())),
        };
        self.consume_token(&AiScriptToken::LParen)?;
        let mut params: Vec<String> = Vec::new();
        while let Some(tok) = self.peek() {
            if *tok == AiScriptToken::RParen {
                let _: Option<&'a AiScriptToken> = self.advance();
                break;
            }
            let param_name: String = match self.advance() {
                Some(AiScriptToken::Ident(p)) => p.clone(),
                _ => {
                    return Err(
                        self.diag_here(AI_SCRIPT_DIAG_SYNTAX, AI_SCRIPT_ERR_IDENT.to_string())
                    );
                }
            };
            params.push(param_name);
            if self.peek() == Some(&AiScriptToken::Comma) {
                let _: Option<&'a AiScriptToken> = self.advance();
            } else if self.peek() == Some(&AiScriptToken::RParen) {
                let _: Option<&'a AiScriptToken> = self.advance();
                break;
            } else {
                return Err(self.diag_here(AI_SCRIPT_DIAG_SYNTAX, AI_SCRIPT_ERR_IDENT.to_string()));
            }
        }
        let body: Vec<AiScriptStmt> = self.parse_block()?;
        Ok(AiScriptStmt::FnDecl { name, params, body })
    }

    /// Extracts `(root, path)` from an assignment target expression.
    ///
    /// # Arguments
    ///
    /// - `AiScriptExpr` - Left-hand expression.
    ///
    /// # Returns
    ///
    /// - `Result<(String, Vec<AiScriptPathSeg>), AiScriptDiagnostic>` - Root variable and nested path.
    fn extract_lvalue(
        &self,
        expr: AiScriptExpr,
    ) -> Result<(String, Vec<AiScriptPathSeg>), AiScriptDiagnostic> {
        let mut rev_segs: Vec<AiScriptPathSeg> = Vec::new();
        let mut cur: AiScriptExpr = expr;
        loop {
            match cur {
                AiScriptExpr::Ident(root) => {
                    rev_segs.reverse();
                    return Ok((root, rev_segs));
                }
                AiScriptExpr::Field { target, field } => {
                    rev_segs.push(AiScriptPathSeg::Field(field));
                    cur = *target;
                }
                AiScriptExpr::Index { target, index } => {
                    rev_segs.push(AiScriptPathSeg::Index(*index));
                    cur = *target;
                }
                _ => {
                    return Err(
                        self.diag_here(AI_SCRIPT_DIAG_SYNTAX, AI_SCRIPT_ERR_LVALUE.to_string())
                    );
                }
            }
        }
    }

    /// Parses `let ident = expr;` or `const ident = expr;`.
    ///
    /// # Returns
    ///
    /// - `Result<AiScriptStmt, AiScriptDiagnostic>` - Local variable declaration.
    fn parse_let_stmt(&mut self) -> Result<AiScriptStmt, AiScriptDiagnostic> {
        let _: Option<&'a AiScriptToken> = self.advance();
        let name: String = match self.advance() {
            Some(AiScriptToken::Ident(n)) => n.clone(),
            _ => return Err(self.diag_here(AI_SCRIPT_DIAG_SYNTAX, AI_SCRIPT_ERR_IDENT.to_string())),
        };
        self.consume_token(&AiScriptToken::Assign)?;
        let value: AiScriptExpr = self.parse_expr()?;
        self.consume_optional_semi();
        Ok(AiScriptStmt::Let { name, value })
    }

    /// Parses `if cond { ... } else ...`.
    ///
    /// # Returns
    ///
    /// - `Result<AiScriptStmt, AiScriptDiagnostic>` - Conditional statement.
    fn parse_if_stmt(&mut self) -> Result<AiScriptStmt, AiScriptDiagnostic> {
        let _: Option<&'a AiScriptToken> = self.advance();
        let cond: AiScriptExpr = if self.peek() == Some(&AiScriptToken::LParen) {
            let _: Option<&'a AiScriptToken> = self.advance();
            let inner: AiScriptExpr = self.parse_expr()?;
            self.consume_token(&AiScriptToken::RParen)?;
            inner
        } else {
            self.parse_expr()?
        };
        let then_body: Vec<AiScriptStmt> = self.parse_block()?;
        let else_body: Vec<AiScriptStmt> = if matches!(self.peek(), Some(AiScriptToken::Ident(w)) if w == AI_SCRIPT_KW_ELSE)
        {
            let _: Option<&'a AiScriptToken> = self.advance();
            if matches!(self.peek(), Some(AiScriptToken::Ident(w)) if w == AI_SCRIPT_KW_IF) {
                vec![self.parse_if_stmt()?]
            } else {
                self.parse_block()?
            }
        } else {
            Vec::new()
        };
        Ok(AiScriptStmt::If {
            cond,
            then_body,
            else_body,
        })
    }

    /// Parses `while cond { ... }`.
    ///
    /// # Returns
    ///
    /// - `Result<AiScriptStmt, AiScriptDiagnostic>` - While loop statement.
    fn parse_while_stmt(&mut self) -> Result<AiScriptStmt, AiScriptDiagnostic> {
        let _: Option<&'a AiScriptToken> = self.advance();
        let cond: AiScriptExpr = if self.peek() == Some(&AiScriptToken::LParen) {
            let _: Option<&'a AiScriptToken> = self.advance();
            let inner: AiScriptExpr = self.parse_expr()?;
            self.consume_token(&AiScriptToken::RParen)?;
            inner
        } else {
            self.parse_expr()?
        };
        let body: Vec<AiScriptStmt> = self.parse_block()?;
        Ok(AiScriptStmt::While { cond, body })
    }

    /// Parses `for var in start..end { ... }` or `for var in iterable { ... }`.
    ///
    /// # Returns
    ///
    /// - `Result<AiScriptStmt, AiScriptDiagnostic>` - For loop statement.
    fn parse_for_stmt(&mut self) -> Result<AiScriptStmt, AiScriptDiagnostic> {
        let _: Option<&'a AiScriptToken> = self.advance();
        let has_paren: bool = self.peek() == Some(&AiScriptToken::LParen);
        if has_paren {
            let _: Option<&'a AiScriptToken> = self.advance();
        }
        let var: String = match self.advance() {
            Some(AiScriptToken::Ident(n)) => n.clone(),
            _ => return Err(self.diag_here(AI_SCRIPT_DIAG_SYNTAX, AI_SCRIPT_ERR_IDENT.to_string())),
        };
        match self.advance() {
            Some(AiScriptToken::Ident(w)) if w == AI_SCRIPT_KW_IN => {}
            _ => {
                return Err(self.diag_here(AI_SCRIPT_DIAG_SYNTAX, AI_SCRIPT_ERR_FOR_IN.to_string()));
            }
        }
        let first_expr: AiScriptExpr = self.parse_expr()?;
        if self.peek() == Some(&AiScriptToken::DotDot) {
            let _: Option<&'a AiScriptToken> = self.advance();
            let end_expr: AiScriptExpr = self.parse_expr()?;
            if has_paren {
                self.consume_token(&AiScriptToken::RParen)?;
            }
            let body: Vec<AiScriptStmt> = self.parse_block()?;
            return Ok(AiScriptStmt::ForRange {
                var,
                start: first_expr,
                end: end_expr,
                body,
            });
        }
        if has_paren {
            self.consume_token(&AiScriptToken::RParen)?;
        }
        let body: Vec<AiScriptStmt> = self.parse_block()?;
        Ok(AiScriptStmt::ForIn {
            var,
            iterable: first_expr,
            body,
        })
    }

    /// Parses an expression starting at ternary precedence.
    ///
    /// # Returns
    ///
    /// - `Result<AiScriptExpr, AiScriptDiagnostic>` - Parsed expression.
    fn parse_expr(&mut self) -> Result<AiScriptExpr, AiScriptDiagnostic> {
        self.enter_depth()?;
        let out: Result<AiScriptExpr, AiScriptDiagnostic> = self.parse_ternary();
        self.leave_depth();
        out
    }

    /// Parses ternary `cond ? then_expr : else_expr`.
    ///
    /// # Returns
    ///
    /// - `Result<AiScriptExpr, AiScriptDiagnostic>` - Parsed expression.
    fn parse_ternary(&mut self) -> Result<AiScriptExpr, AiScriptDiagnostic> {
        let cond: AiScriptExpr = self.parse_null_coalesce()?;
        if self.peek() == Some(&AiScriptToken::Question) {
            let _: Option<&'a AiScriptToken> = self.advance();
            let then_expr: AiScriptExpr = self.parse_expr()?;
            self.consume_token(&AiScriptToken::Colon)?;
            let else_expr: AiScriptExpr = self.parse_expr()?;
            return Ok(AiScriptExpr::Ternary {
                cond: Box::new(cond),
                then_expr: Box::new(then_expr),
                else_expr: Box::new(else_expr),
            });
        }
        Ok(cond)
    }

    /// Parses null-coalescing `a ?? b`.
    ///
    /// # Returns
    ///
    /// - `Result<AiScriptExpr, AiScriptDiagnostic>` - Parsed expression.
    fn parse_null_coalesce(&mut self) -> Result<AiScriptExpr, AiScriptDiagnostic> {
        let mut left: AiScriptExpr = self.parse_or()?;
        while self.peek() == Some(&AiScriptToken::NullCoalesce) {
            let _: Option<&'a AiScriptToken> = self.advance();
            let right: AiScriptExpr = self.parse_or()?;
            left = AiScriptExpr::Binary {
                op: AiScriptBinOp::NullCoalesce,
                left: Box::new(left),
                right: Box::new(right),
            };
        }
        Ok(left)
    }

    /// Parses logical OR `a || b`.
    ///
    /// # Returns
    ///
    /// - `Result<AiScriptExpr, AiScriptDiagnostic>` - Parsed expression.
    fn parse_or(&mut self) -> Result<AiScriptExpr, AiScriptDiagnostic> {
        let mut left: AiScriptExpr = self.parse_and()?;
        while self.peek() == Some(&AiScriptToken::Or) {
            let _: Option<&'a AiScriptToken> = self.advance();
            let right: AiScriptExpr = self.parse_and()?;
            left = AiScriptExpr::Binary {
                op: AiScriptBinOp::Or,
                left: Box::new(left),
                right: Box::new(right),
            };
        }
        Ok(left)
    }

    /// Parses logical AND `a && b`.
    ///
    /// # Returns
    ///
    /// - `Result<AiScriptExpr, AiScriptDiagnostic>` - Parsed expression.
    fn parse_and(&mut self) -> Result<AiScriptExpr, AiScriptDiagnostic> {
        let mut left: AiScriptExpr = self.parse_bitwise()?;
        while self.peek() == Some(&AiScriptToken::And) {
            let _: Option<&'a AiScriptToken> = self.advance();
            let right: AiScriptExpr = self.parse_bitwise()?;
            left = AiScriptExpr::Binary {
                op: AiScriptBinOp::And,
                left: Box::new(left),
                right: Box::new(right),
            };
        }
        Ok(left)
    }

    /// Parses bitwise operators `&`, `|`, `^`.
    ///
    /// # Returns
    ///
    /// - `Result<AiScriptExpr, AiScriptDiagnostic>` - Parsed expression.
    fn parse_bitwise(&mut self) -> Result<AiScriptExpr, AiScriptDiagnostic> {
        let mut left: AiScriptExpr = self.parse_equality()?;
        loop {
            let op: AiScriptBinOp = match self.peek() {
                Some(AiScriptToken::BitAnd) => AiScriptBinOp::BitAnd,
                Some(AiScriptToken::BitOr) => AiScriptBinOp::BitOr,
                Some(AiScriptToken::BitXor) => AiScriptBinOp::BitXor,
                _ => break,
            };
            let _: Option<&'a AiScriptToken> = self.advance();
            let right: AiScriptExpr = self.parse_equality()?;
            left = AiScriptExpr::Binary {
                op,
                left: Box::new(left),
                right: Box::new(right),
            };
        }
        Ok(left)
    }

    /// Parses equality operators `==` and `!=`.
    ///
    /// # Returns
    ///
    /// - `Result<AiScriptExpr, AiScriptDiagnostic>` - Parsed expression.
    fn parse_equality(&mut self) -> Result<AiScriptExpr, AiScriptDiagnostic> {
        let mut left: AiScriptExpr = self.parse_comparison()?;
        loop {
            let op: AiScriptBinOp = match self.peek() {
                Some(AiScriptToken::Eq) => AiScriptBinOp::Eq,
                Some(AiScriptToken::Ne) => AiScriptBinOp::Ne,
                _ => break,
            };
            let _: Option<&'a AiScriptToken> = self.advance();
            let right: AiScriptExpr = self.parse_comparison()?;
            left = AiScriptExpr::Binary {
                op,
                left: Box::new(left),
                right: Box::new(right),
            };
        }
        Ok(left)
    }

    /// Parses relational comparisons `<`, `<=`, `>`, `>=`.
    ///
    /// # Returns
    ///
    /// - `Result<AiScriptExpr, AiScriptDiagnostic>` - Parsed expression.
    fn parse_comparison(&mut self) -> Result<AiScriptExpr, AiScriptDiagnostic> {
        let mut left: AiScriptExpr = self.parse_shift()?;
        loop {
            let op: AiScriptBinOp = match self.peek() {
                Some(AiScriptToken::Lt) => AiScriptBinOp::Lt,
                Some(AiScriptToken::Le) => AiScriptBinOp::Le,
                Some(AiScriptToken::Gt) => AiScriptBinOp::Gt,
                Some(AiScriptToken::Ge) => AiScriptBinOp::Ge,
                _ => break,
            };
            let _: Option<&'a AiScriptToken> = self.advance();
            let right: AiScriptExpr = self.parse_shift()?;
            left = AiScriptExpr::Binary {
                op,
                left: Box::new(left),
                right: Box::new(right),
            };
        }
        Ok(left)
    }

    /// Parses bit-shift operators `<<` and `>>`.
    ///
    /// # Returns
    ///
    /// - `Result<AiScriptExpr, AiScriptDiagnostic>` - Parsed expression.
    fn parse_shift(&mut self) -> Result<AiScriptExpr, AiScriptDiagnostic> {
        let mut left: AiScriptExpr = self.parse_additive()?;
        loop {
            let op: AiScriptBinOp = match self.peek() {
                Some(AiScriptToken::Shl) => AiScriptBinOp::Shl,
                Some(AiScriptToken::Shr) => AiScriptBinOp::Shr,
                _ => break,
            };
            let _: Option<&'a AiScriptToken> = self.advance();
            let right: AiScriptExpr = self.parse_additive()?;
            left = AiScriptExpr::Binary {
                op,
                left: Box::new(left),
                right: Box::new(right),
            };
        }
        Ok(left)
    }

    /// Parses additive operators `+` and `-`.
    ///
    /// # Returns
    ///
    /// - `Result<AiScriptExpr, AiScriptDiagnostic>` - Parsed expression.
    fn parse_additive(&mut self) -> Result<AiScriptExpr, AiScriptDiagnostic> {
        let mut left: AiScriptExpr = self.parse_multiplicative()?;
        loop {
            let op: AiScriptBinOp = match self.peek() {
                Some(AiScriptToken::Plus) => AiScriptBinOp::Add,
                Some(AiScriptToken::Minus) => AiScriptBinOp::Sub,
                _ => break,
            };
            let _: Option<&'a AiScriptToken> = self.advance();
            let right: AiScriptExpr = self.parse_multiplicative()?;
            left = AiScriptExpr::Binary {
                op,
                left: Box::new(left),
                right: Box::new(right),
            };
        }
        Ok(left)
    }

    /// Parses multiplicative operators `*`, `/`, `%`.
    ///
    /// # Returns
    ///
    /// - `Result<AiScriptExpr, AiScriptDiagnostic>` - Parsed expression.
    fn parse_multiplicative(&mut self) -> Result<AiScriptExpr, AiScriptDiagnostic> {
        let mut left: AiScriptExpr = self.parse_unary()?;
        loop {
            let op: AiScriptBinOp = match self.peek() {
                Some(AiScriptToken::Star) => AiScriptBinOp::Mul,
                Some(AiScriptToken::Slash) => AiScriptBinOp::Div,
                Some(AiScriptToken::Percent) => AiScriptBinOp::Rem,
                _ => break,
            };
            let _: Option<&'a AiScriptToken> = self.advance();
            let right: AiScriptExpr = self.parse_unary()?;
            left = AiScriptExpr::Binary {
                op,
                left: Box::new(left),
                right: Box::new(right),
            };
        }
        Ok(left)
    }

    /// Parses unary prefix `-x` and `!x`.
    ///
    /// # Returns
    ///
    /// - `Result<AiScriptExpr, AiScriptDiagnostic>` - Parsed expression.
    fn parse_unary(&mut self) -> Result<AiScriptExpr, AiScriptDiagnostic> {
        match self.peek() {
            Some(AiScriptToken::Minus) => {
                let _: Option<&'a AiScriptToken> = self.advance();
                let inner: AiScriptExpr = self.parse_unary()?;
                Ok(AiScriptExpr::Unary {
                    op: AiScriptUnaryOp::Neg,
                    expr: Box::new(inner),
                })
            }
            Some(AiScriptToken::Not) => {
                let _: Option<&'a AiScriptToken> = self.advance();
                let inner: AiScriptExpr = self.parse_unary()?;
                Ok(AiScriptExpr::Unary {
                    op: AiScriptUnaryOp::Not,
                    expr: Box::new(inner),
                })
            }
            _ => self.parse_postfix(),
        }
    }

    /// Parses postfix property access, indexing, and method calls.
    ///
    /// # Returns
    ///
    /// - `Result<AiScriptExpr, AiScriptDiagnostic>` - Parsed expression.
    fn parse_postfix(&mut self) -> Result<AiScriptExpr, AiScriptDiagnostic> {
        let mut expr: AiScriptExpr = self.parse_primary()?;
        loop {
            match self.peek() {
                Some(AiScriptToken::Dot) => {
                    let _: Option<&'a AiScriptToken> = self.advance();
                    let field: String = match self.advance() {
                        Some(AiScriptToken::Ident(name)) => name.clone(),
                        _ => {
                            return Err(self.diag_here(
                                AI_SCRIPT_DIAG_SYNTAX,
                                AI_SCRIPT_ERR_IDENT.to_string(),
                            ));
                        }
                    };
                    if self.peek() == Some(&AiScriptToken::LParen) {
                        let _: Option<&'a AiScriptToken> = self.advance();
                        let args: Vec<AiScriptExpr> =
                            self.parse_arg_list(&AiScriptToken::RParen)?;
                        expr = AiScriptExpr::MethodCall {
                            receiver: Box::new(expr),
                            method: field,
                            args,
                        };
                    } else {
                        expr = AiScriptExpr::Field {
                            target: Box::new(expr),
                            field,
                        };
                    }
                }
                Some(AiScriptToken::LBracket) => {
                    let _: Option<&'a AiScriptToken> = self.advance();
                    let index: AiScriptExpr = self.parse_expr()?;
                    self.consume_token(&AiScriptToken::RBracket)?;
                    expr = AiScriptExpr::Index {
                        target: Box::new(expr),
                        index: Box::new(index),
                    };
                }
                _ => break,
            }
        }
        Ok(expr)
    }

    /// Checks whether the tokens immediately following `(` form an arrow-lambda parameter list ending with `) =>`, consuming them on match.
    ///
    /// # Returns
    ///
    /// - `Option<Vec<String>>` - Parameter names when a parenthesized lambda header matched.
    fn try_consume_paren_lambda_params(&mut self) -> Option<Vec<String>> {
        let mut offset: usize = 0;
        let mut params: Vec<String> = Vec::new();
        if self.peek_offset(0) == Some(&AiScriptToken::RParen) {
            offset = 1;
        } else {
            loop {
                let Some(AiScriptToken::Ident(p)) = self.peek_offset(offset) else {
                    return None;
                };
                params.push(p.clone());
                offset += 1;
                match self.peek_offset(offset) {
                    Some(AiScriptToken::Comma) => {
                        offset += 1;
                    }
                    Some(AiScriptToken::RParen) => {
                        offset += 1;
                        break;
                    }
                    _ => return None,
                }
            }
        }
        if self.peek_offset(offset) != Some(&AiScriptToken::FatArrow) {
            return None;
        }
        let Self { pos, .. } = self;
        *pos += offset + 1;
        Some(params)
    }

    /// Parses primary literals, identifiers, arrow lambdas, calls, parenthesized expressions, arrays, and objects.
    ///
    /// # Returns
    ///
    /// - `Result<AiScriptExpr, AiScriptDiagnostic>` - Parsed primary expression.
    fn parse_primary(&mut self) -> Result<AiScriptExpr, AiScriptDiagnostic> {
        let Some(tok) = self.advance() else {
            return Err(self.diag_here(AI_SCRIPT_DIAG_SYNTAX, AI_SCRIPT_ERR_EOF.to_string()));
        };
        match tok {
            AiScriptToken::Number(n) => Ok(AiScriptExpr::Literal(ai_script_num_to_val(*n))),
            AiScriptToken::String(s) => Ok(AiScriptExpr::Literal(Value::String(s.clone()))),
            AiScriptToken::Bool(b) => Ok(AiScriptExpr::Literal(Value::Bool(*b))),
            AiScriptToken::Null => Ok(AiScriptExpr::Literal(Value::Null)),
            AiScriptToken::Ident(name) => {
                let ident: String = name.clone();
                if self.peek() == Some(&AiScriptToken::FatArrow) {
                    let _: Option<&'a AiScriptToken> = self.advance();
                    let body: AiScriptExpr = self.parse_expr()?;
                    Ok(AiScriptExpr::Lambda {
                        params: vec![ident],
                        body: Box::new(body),
                    })
                } else if self.peek() == Some(&AiScriptToken::LParen) {
                    let _: Option<&'a AiScriptToken> = self.advance();
                    let args: Vec<AiScriptExpr> = self.parse_arg_list(&AiScriptToken::RParen)?;
                    Ok(AiScriptExpr::Call { name: ident, args })
                } else {
                    Ok(AiScriptExpr::Ident(ident))
                }
            }
            AiScriptToken::LParen => {
                if let Some(params) = self.try_consume_paren_lambda_params() {
                    let body: AiScriptExpr = self.parse_expr()?;
                    return Ok(AiScriptExpr::Lambda {
                        params,
                        body: Box::new(body),
                    });
                }
                let inner: AiScriptExpr = self.parse_expr()?;
                self.consume_token(&AiScriptToken::RParen)?;
                Ok(inner)
            }
            AiScriptToken::LBracket => {
                let items: Vec<AiScriptExpr> = self.parse_arg_list(&AiScriptToken::RBracket)?;
                Ok(AiScriptExpr::Array(items))
            }
            AiScriptToken::LBrace => {
                let mut pairs: Vec<(String, AiScriptExpr)> = Vec::new();
                while let Some(next_tok) = self.peek() {
                    if *next_tok == AiScriptToken::RBrace {
                        let _: Option<&'a AiScriptToken> = self.advance();
                        return Ok(AiScriptExpr::Object(pairs));
                    }
                    let key: String = match self.advance() {
                        Some(AiScriptToken::Ident(k)) | Some(AiScriptToken::String(k)) => k.clone(),
                        _ => {
                            return Err(self.diag_here(
                                AI_SCRIPT_DIAG_SYNTAX,
                                AI_SCRIPT_ERR_IDENT.to_string(),
                            ));
                        }
                    };
                    self.consume_token(&AiScriptToken::Colon)?;
                    let val: AiScriptExpr = self.parse_expr()?;
                    pairs.push((key, val));
                    if self.peek() == Some(&AiScriptToken::Comma) {
                        let _: Option<&'a AiScriptToken> = self.advance();
                    } else if self.peek() == Some(&AiScriptToken::RBrace) {
                        let _: Option<&'a AiScriptToken> = self.advance();
                        return Ok(AiScriptExpr::Object(pairs));
                    } else {
                        return Err(self.diag_here(
                            AI_SCRIPT_DIAG_SYNTAX,
                            AI_SCRIPT_ERR_OBJ_DELIM.to_string(),
                        ));
                    }
                }
                Err(self.diag_here(AI_SCRIPT_DIAG_SYNTAX, AI_SCRIPT_ERR_EOF.to_string()))
            }
            other => Err(self.diag_here(
                AI_SCRIPT_DIAG_SYNTAX,
                format!("unexpected token `{other:?}`"),
            )),
        }
    }

    /// Parses a comma-separated expression list terminated by `closing`.
    ///
    /// # Arguments
    ///
    /// - `&AiScriptToken` - Closing delimiter (`RParen` or `RBracket`).
    ///
    /// # Returns
    ///
    /// - `Result<Vec<AiScriptExpr>, AiScriptDiagnostic>` - Parsed list elements.
    fn parse_arg_list(
        &mut self,
        closing: &AiScriptToken,
    ) -> Result<Vec<AiScriptExpr>, AiScriptDiagnostic> {
        let mut items: Vec<AiScriptExpr> = Vec::new();
        while let Some(tok) = self.peek() {
            if tok == closing {
                let _: Option<&'a AiScriptToken> = self.advance();
                return Ok(items);
            }
            items.push(self.parse_expr()?);
            if self.peek() == Some(&AiScriptToken::Comma) {
                let _: Option<&'a AiScriptToken> = self.advance();
                if self.peek() == Some(closing) {
                    let _: Option<&'a AiScriptToken> = self.advance();
                    return Ok(items);
                }
            } else if self.peek() == Some(closing) {
                let _: Option<&'a AiScriptToken> = self.advance();
                return Ok(items);
            } else {
                return Err(self.diag_here(
                    AI_SCRIPT_DIAG_SYNTAX,
                    format!("expected `,` or `{closing:?}`"),
                ));
            }
        }
        Err(self.diag_here(AI_SCRIPT_DIAG_SYNTAX, AI_SCRIPT_ERR_EOF.to_string()))
    }
}

/// Fuel-bounded sandboxed interpreter implementation for [`AiScriptExecEnv`].
impl<'a> AiScriptExecEnv<'a> {
    /// Returns a shared reference to the live reactive state map without cloning until first mutation.
    ///
    /// # Returns
    ///
    /// - `&BTreeMap<String, Value>` - Active reactive state map.
    fn state_ref(&self) -> &BTreeMap<String, Value> {
        let Self {
            base_state,
            mutated_state,
            ..
        } = self;
        mutated_state.as_ref().unwrap_or(base_state)
    }

    /// Materializes a private copy of `base_state` on first write and returns a mutable reference.
    ///
    /// # Returns
    ///
    /// - `&mut BTreeMap<String, Value>` - Mutable reactive state map.
    fn state_mut(&mut self) -> &mut BTreeMap<String, Value> {
        let Self {
            base_state,
            mutated_state,
            ..
        } = self;
        mutated_state.get_or_insert_with(|| (*base_state).clone())
    }

    /// Returns whether `name` is currently shadowed by a lexical local variable binding.
    ///
    /// # Arguments
    ///
    /// - `&str` - Identifier name to check.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when any active local scope binds `name`.
    fn has_local_binding(&self, name: &str) -> bool {
        let Self { scopes, .. } = self;
        scopes
            .iter()
            .rev()
            .any(|frame: &BTreeMap<String, Value>| frame.contains_key(name))
    }

    /// Consumes one fuel unit and enforces step cap and periodic frame-budget watchdog checks.
    ///
    /// # Returns
    ///
    /// - `Result<(), String>` - Unit when fuel and time budget remain.
    fn tick_fuel(&mut self) -> Result<(), String> {
        let Self {
            steps,
            policy,
            started_at,
            ..
        } = self;
        *steps = steps.saturating_add(1);
        let step_cap: usize = policy.get_max_script_steps().max(1);
        if *steps > step_cap {
            return Err(AI_SCRIPT_ERR_STEP_LIMIT.to_string());
        }
        let max_us: u64 = policy.get_max_frame_budget_us();
        if max_us > 0 && (*steps & 255) == 0 && (started_at.elapsed().as_micros() as u64) > max_us {
            return Err(AI_SCRIPT_ERR_BUDGET_LIMIT.to_string());
        }
        Ok(())
    }

    /// Accounts `bytes` of heap allocation in `O(1)` time and aborts if `policy.max_heap_bytes` is exceeded.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable execution environment.
    /// - `usize` - Estimated heap bytes to charge.
    ///
    /// # Returns
    ///
    /// - `Result<(), String>` - Unit within quota or `AI_SCRIPT_ERR_MEMORY_LIMIT`.
    fn charge_heap(&mut self, bytes: usize) -> Result<(), String> {
        let Self {
            heap_bytes, policy, ..
        } = self;
        *heap_bytes = heap_bytes.saturating_add(bytes);
        let cap: usize = policy.get_max_heap_bytes();
        if cap > 0 && *heap_bytes > cap {
            return Err(AI_SCRIPT_ERR_MEMORY_LIMIT.to_string());
        }
        Ok(())
    }

    /// Advances the deterministic Xorshift64* PRNG and returns a `u64`.
    ///
    /// # Returns
    ///
    /// - `u64` - Next pseudo-random word.
    fn next_rand_u64(&mut self) -> u64 {
        let Self { rng_state, .. } = self;
        let mut x: u64 = if *rng_state == 0 {
            AI_SCRIPT_DEFAULT_RNG_SEED
        } else {
            *rng_state
        };
        x ^= x >> 12;
        x ^= x << 25;
        x ^= x >> 27;
        *rng_state = x;
        x.wrapping_mul(0x2545_F491_4F6C_DD1D)
    }

    /// Executes a block of statements in a fresh lexical scope frame.
    ///
    /// # Arguments
    ///
    /// - `&[AiScriptStmt]` - Statements to execute.
    ///
    /// # Returns
    ///
    /// - `Result<AiScriptFlow, String>` - Control-flow signal or error.
    pub(crate) fn exec_block(&mut self, stmts: &[AiScriptStmt]) -> Result<AiScriptFlow, String> {
        {
            let Self {
                depth,
                scopes,
                frame_pool,
                ..
            } = self;
            if *depth >= AI_SCRIPT_MAX_DEPTH {
                return Err(AI_SCRIPT_ERR_DEPTH_LIMIT.to_string());
            }
            *depth += 1;
            let frame: BTreeMap<String, Value> = frame_pool.pop().unwrap_or_default();
            scopes.push(frame);
        }
        let mut outcome: Result<AiScriptFlow, String> = Ok(AiScriptFlow::Next);
        for stmt in stmts.iter() {
            match self.exec_stmt(stmt) {
                Ok(AiScriptFlow::Next) => {}
                other => {
                    outcome = other;
                    break;
                }
            }
        }
        {
            let Self {
                depth,
                scopes,
                frame_pool,
                ..
            } = self;
            if let Some(mut popped) = scopes.pop()
                && frame_pool.len() < 8
            {
                popped.clear();
                frame_pool.push(popped);
            }
            *depth = depth.saturating_sub(1);
        }
        outcome
    }

    /// Executes one statement node.
    ///
    /// # Arguments
    ///
    /// - `&AiScriptStmt` - Statement to run.
    ///
    /// # Returns
    ///
    /// - `Result<AiScriptFlow, String>` - Control-flow outcome or error.
    fn exec_stmt(&mut self, stmt: &AiScriptStmt) -> Result<AiScriptFlow, String> {
        self.tick_fuel()?;
        match stmt {
            AiScriptStmt::FnDecl { .. } => Ok(AiScriptFlow::Next),
            AiScriptStmt::Let { name, value } => {
                let val: Value = self.eval_expr(value)?;
                self.charge_heap(ai_script_estimate_val_bytes(&val))?;
                let Self { scopes, .. } = self;
                if let Some(frame) = scopes.last_mut() {
                    let _: Option<Value> = frame.insert(name.clone(), val);
                }
                Ok(AiScriptFlow::Next)
            }
            AiScriptStmt::Assign {
                root,
                path,
                op,
                value,
            } => {
                if path.is_empty() {
                    let rhs: Value = self.eval_expr(value)?;
                    self.charge_heap(ai_script_estimate_val_bytes(&rhs))?;
                    if root != AI_SCRIPT_IDENT_STATE {
                        let Self { scopes, .. } = self;
                        for frame in scopes.iter_mut().rev() {
                            if let Some(slot) = frame.get_mut(root.as_str()) {
                                apply_ai_script_assign(slot, *op, rhs);
                                return Ok(AiScriptFlow::Next);
                            }
                        }
                        if let Some(frame) = scopes.last_mut() {
                            let mut slot: Value = Value::Null;
                            apply_ai_script_assign(&mut slot, *op, rhs);
                            let _: Option<Value> = frame.insert(root.clone(), slot);
                        }
                    }
                    return Ok(AiScriptFlow::Next);
                }
                if root == AI_SCRIPT_IDENT_STATE
                    && path.len() == 1
                    && let AiScriptPathSeg::Field(field) = &path[0]
                {
                    let rhs: Value = self.eval_expr(value)?;
                    self.charge_heap(ai_script_estimate_val_bytes(&rhs))?;
                    let state: &mut BTreeMap<String, Value> = self.state_mut();
                    if let Some(slot) = state.get_mut(field.as_str()) {
                        apply_ai_script_assign(slot, *op, rhs);
                        return Ok(AiScriptFlow::Next);
                    }
                    if state.len() >= AI_SCRIPT_MAX_COLLECTION_LEN {
                        return Err(AI_SCRIPT_ERR_COLLECTION_LIMIT.to_string());
                    }
                    let mut slot: Value = Value::Null;
                    apply_ai_script_assign(&mut slot, *op, rhs);
                    let _: Option<Value> = state.insert(field.clone(), slot);
                    return Ok(AiScriptFlow::Next);
                }
                let mut eval_segs: Vec<Value> = Vec::with_capacity(path.len());
                for seg in path.iter() {
                    match seg {
                        AiScriptPathSeg::Field(f) => eval_segs.push(Value::String(f.clone())),
                        AiScriptPathSeg::Index(idx_expr) => {
                            eval_segs.push(self.eval_expr(idx_expr)?)
                        }
                    }
                }
                let rhs: Value = self.eval_expr(value)?;
                self.charge_heap(ai_script_estimate_val_bytes(&rhs))?;
                self.assign_path(root, &eval_segs, *op, rhs)?;
                Ok(AiScriptFlow::Next)
            }
            AiScriptStmt::Expr(expr) => {
                let _: Value = self.eval_expr(expr)?;
                Ok(AiScriptFlow::Next)
            }
            AiScriptStmt::If {
                cond,
                then_body,
                else_body,
            } => {
                let cond_val: Value = self.eval_expr(cond)?;
                if ai_script_val_is_truthy(&cond_val) {
                    self.exec_block(then_body)
                } else if !else_body.is_empty() {
                    self.exec_block(else_body)
                } else {
                    Ok(AiScriptFlow::Next)
                }
            }
            AiScriptStmt::While { cond, body } => {
                loop {
                    self.tick_fuel()?;
                    let cond_val: Value = self.eval_expr(cond)?;
                    if !ai_script_val_is_truthy(&cond_val) {
                        break;
                    }
                    match self.exec_block(body)? {
                        AiScriptFlow::Next | AiScriptFlow::Continue => {}
                        AiScriptFlow::Break => break,
                        AiScriptFlow::Return(val) => return Ok(AiScriptFlow::Return(val)),
                        AiScriptFlow::Throw(val) => return Ok(AiScriptFlow::Throw(val)),
                    }
                }
                Ok(AiScriptFlow::Next)
            }
            AiScriptStmt::ForRange {
                var,
                start,
                end,
                body,
            } => {
                let s_val: i64 = ai_script_val_as_f64(&self.eval_expr(start)?) as i64;
                let e_val: i64 = ai_script_val_as_f64(&self.eval_expr(end)?) as i64;
                let capped_end: i64 = e_val.min(s_val.saturating_add(AI_SCRIPT_MAX_RANGE_SPAN));
                let mut cur: i64 = s_val;
                if cur < capped_end {
                    {
                        let Self {
                            scopes, frame_pool, ..
                        } = self;
                        let mut loop_frame: BTreeMap<String, Value> =
                            frame_pool.pop().unwrap_or_default();
                        let _: Option<Value> = loop_frame.insert(var.clone(), Value::from(cur));
                        scopes.push(loop_frame);
                    }
                    let mut exit_flow: Result<AiScriptFlow, String> = Ok(AiScriptFlow::Next);
                    while cur < capped_end {
                        if let Err(err) = self.tick_fuel() {
                            exit_flow = Err(err);
                            break;
                        }
                        {
                            let Self { scopes, .. } = self;
                            if let Some(frame) = scopes.last_mut()
                                && let Some(slot) = frame.get_mut(var.as_str())
                            {
                                *slot = Value::from(cur);
                            }
                        }
                        match self.exec_block(body) {
                            Ok(AiScriptFlow::Next | AiScriptFlow::Continue) => {}
                            Ok(AiScriptFlow::Break) => break,
                            Ok(AiScriptFlow::Return(val)) => {
                                exit_flow = Ok(AiScriptFlow::Return(val));
                                break;
                            }
                            Ok(AiScriptFlow::Throw(val)) => {
                                exit_flow = Ok(AiScriptFlow::Throw(val));
                                break;
                            }
                            Err(err) => {
                                exit_flow = Err(err);
                                break;
                            }
                        }
                        cur += 1;
                    }
                    {
                        let Self {
                            scopes, frame_pool, ..
                        } = self;
                        if let Some(mut popped) = scopes.pop()
                            && frame_pool.len() < 8
                        {
                            popped.clear();
                            frame_pool.push(popped);
                        }
                    }
                    return exit_flow;
                }
                Ok(AiScriptFlow::Next)
            }
            AiScriptStmt::ForIn {
                var,
                iterable,
                body,
            } => {
                let iter_val: Value = self.eval_expr(iterable)?;
                let items: Vec<Value> = match iter_val {
                    Value::Array(arr) => arr,
                    Value::Object(map) => map.keys().cloned().map(Value::String).collect(),
                    _ => Vec::new(),
                };
                if !items.is_empty() {
                    {
                        let Self {
                            scopes, frame_pool, ..
                        } = self;
                        let mut loop_frame: BTreeMap<String, Value> =
                            frame_pool.pop().unwrap_or_default();
                        let _: Option<Value> = loop_frame.insert(var.clone(), Value::Null);
                        scopes.push(loop_frame);
                    }
                    let mut exit_flow: Result<AiScriptFlow, String> = Ok(AiScriptFlow::Next);
                    for item in items.into_iter().take(AI_SCRIPT_MAX_COLLECTION_LEN) {
                        if let Err(err) = self.tick_fuel() {
                            exit_flow = Err(err);
                            break;
                        }
                        {
                            let Self { scopes, .. } = self;
                            if let Some(frame) = scopes.last_mut()
                                && let Some(slot) = frame.get_mut(var.as_str())
                            {
                                *slot = item;
                            }
                        }
                        match self.exec_block(body) {
                            Ok(AiScriptFlow::Next | AiScriptFlow::Continue) => {}
                            Ok(AiScriptFlow::Break) => break,
                            Ok(AiScriptFlow::Return(val)) => {
                                exit_flow = Ok(AiScriptFlow::Return(val));
                                break;
                            }
                            Ok(AiScriptFlow::Throw(val)) => {
                                exit_flow = Ok(AiScriptFlow::Throw(val));
                                break;
                            }
                            Err(err) => {
                                exit_flow = Err(err);
                                break;
                            }
                        }
                    }
                    {
                        let Self {
                            scopes, frame_pool, ..
                        } = self;
                        if let Some(mut popped) = scopes.pop()
                            && frame_pool.len() < 8
                        {
                            popped.clear();
                            frame_pool.push(popped);
                        }
                    }
                    return exit_flow;
                }
                Ok(AiScriptFlow::Next)
            }
            AiScriptStmt::Break => Ok(AiScriptFlow::Break),
            AiScriptStmt::Continue => Ok(AiScriptFlow::Continue),
            AiScriptStmt::Return(expr_opt) => {
                let val: Value = match expr_opt {
                    Some(expr) => self.eval_expr(expr)?,
                    None => Value::Null,
                };
                Ok(AiScriptFlow::Return(val))
            }
            AiScriptStmt::Throw(expr) => {
                let val: Value = self.eval_expr(expr)?;
                Ok(AiScriptFlow::Throw(val))
            }
            AiScriptStmt::TryCatch {
                try_body,
                catch_var,
                catch_body,
            } => {
                let caught_val: Option<Value> = match self.exec_block(try_body) {
                    Ok(AiScriptFlow::Throw(val)) => Some(val),
                    Ok(other) => return Ok(other),
                    Err(err) => {
                        let thrown: Option<Value> = {
                            let Self { pending_throw, .. } = self;
                            pending_throw.take()
                        };
                        if let Some(val) = thrown {
                            Some(val)
                        } else {
                            return Err(err);
                        }
                    }
                };
                if let Some(val) = caught_val {
                    if let Some(var_name) = catch_var {
                        let mut frame: BTreeMap<String, Value> = BTreeMap::new();
                        let _: Option<Value> = frame.insert(var_name.clone(), val);
                        {
                            let Self { scopes, .. } = self;
                            scopes.push(frame);
                        }
                        let flow: Result<AiScriptFlow, String> = self.exec_block(catch_body);
                        {
                            let Self { scopes, .. } = self;
                            let _: Option<BTreeMap<String, Value>> = scopes.pop();
                        }
                        return flow;
                    }
                    return self.exec_block(catch_body);
                }
                Ok(AiScriptFlow::Next)
            }
            AiScriptStmt::Match { scrutinee, arms } => {
                let target: Value = self.eval_expr(scrutinee)?;
                for arm in arms.iter() {
                    let matched: bool = match &arm.pattern {
                        AiScriptMatchPattern::Wildcard => true,
                        AiScriptMatchPattern::Values(exprs) => {
                            let mut any_eq: bool = false;
                            for pat_expr in exprs.iter() {
                                let pat_val: Value = self.eval_expr(pat_expr)?;
                                if ai_script_cmp_values(&target, &pat_val) == Ordering::Equal {
                                    any_eq = true;
                                    break;
                                }
                            }
                            any_eq
                        }
                    };
                    if matched {
                        return self.exec_block(&arm.body);
                    }
                }
                Ok(AiScriptFlow::Next)
            }
        }
    }

    /// Assigns `rhs` to `root[segs...]` inside reactive `state` or active lexical scopes.
    ///
    /// # Arguments
    ///
    /// - `&str` - Root identifier (`state` or local variable).
    /// - `&[Value]` - Evaluated path segments.
    /// - `AiScriptAssignOp` - Assignment operator.
    /// - `Value` - Right-hand operand.
    ///
    /// # Returns
    ///
    /// - `Result<(), String>` - Unit on success or sandbox error.
    fn assign_path(
        &mut self,
        root: &str,
        segs: &[Value],
        op: AiScriptAssignOp,
        rhs: Value,
    ) -> Result<(), String> {
        if root == AI_SCRIPT_IDENT_STATE {
            let Some((first, rest)) = segs.split_first() else {
                return Ok(());
            };
            let key: String = ai_script_val_to_string(first);
            let state: &mut BTreeMap<String, Value> = self.state_mut();
            if !state.contains_key(&key) && state.len() >= AI_SCRIPT_MAX_COLLECTION_LEN {
                return Err(AI_SCRIPT_ERR_COLLECTION_LIMIT.to_string());
            }
            let entry: &mut Value = state.entry(key).or_insert(Value::Null);
            return mutate_ai_script_nested_value(entry, rest, op, rhs);
        }
        let Self { scopes, .. } = self;
        for frame in scopes.iter_mut().rev() {
            if let Some(slot) = frame.get_mut(root) {
                return mutate_ai_script_nested_value(slot, segs, op, rhs);
            }
        }
        if let Some(frame) = scopes.last_mut() {
            let mut slot: Value = Value::Null;
            mutate_ai_script_nested_value(&mut slot, segs, op, rhs)?;
            let _: Option<Value> = frame.insert(root.to_string(), slot);
        }
        Ok(())
    }

    /// Resolves a variable identifier from lexical scopes, `state`, `event`, constants, or viewport size.
    ///
    /// # Arguments
    ///
    /// - `&str` - Variable name.
    ///
    /// # Returns
    ///
    /// - `Value` - Resolved value or `Null`.
    fn lookup_ident(&self, name: &str) -> Value {
        let state: &BTreeMap<String, Value> = self.state_ref();
        let Self {
            event,
            functions,
            scopes,
            canvas_size,
            ..
        } = self;
        for frame in scopes.iter().rev() {
            if let Some(val) = frame.get(name) {
                return val.clone();
            }
        }
        match name {
            AI_SCRIPT_IDENT_STATE => ai_script_btree_to_obj(state),
            AI_SCRIPT_IDENT_EVENT => ai_script_btree_to_obj(event),
            AI_SCRIPT_IDENT_WIDTH => ai_script_num_to_val(canvas_size.0 as f64),
            AI_SCRIPT_IDENT_HEIGHT => ai_script_num_to_val(canvas_size.1 as f64),
            AI_SCRIPT_IDENT_PI => ai_script_num_to_val(PI as f64),
            AI_SCRIPT_IDENT_TAU => ai_script_num_to_val(TAU as f64),
            _ => state
                .get(name)
                .or_else(|| event.get(name))
                .cloned()
                .unwrap_or_else(|| {
                    if functions.contains_key(name) {
                        Value::String(name.to_string())
                    } else {
                        Value::Null
                    }
                }),
        }
    }

    /// Resolves a pure path expression (`ident`, `a.b`, `a[i].b`) by reference without cloning intermediate objects or arrays.
    ///
    /// # Arguments
    ///
    /// - `&AiScriptExpr` - Candidate path expression.
    ///
    /// # Returns
    ///
    /// - `Result<Option<Value>, String>` - `Ok(Some(val))` when resolved directly by reference, `Ok(None)` when general evaluation is required.
    fn try_eval_borrowed_chain(&mut self, expr: &AiScriptExpr) -> Result<Option<Value>, String> {
        let mut steps: Vec<Result<&str, &AiScriptExpr>> = Vec::with_capacity(4);
        let mut cursor: &AiScriptExpr = expr;
        loop {
            match cursor {
                AiScriptExpr::Field { target, field } => {
                    steps.push(Ok(field.as_str()));
                    cursor = target.as_ref();
                }
                AiScriptExpr::Index { target, index } => {
                    steps.push(Err(index.as_ref()));
                    cursor = target.as_ref();
                }
                AiScriptExpr::Ident(root_name) => {
                    if steps.len() < 2 {
                        return Ok(None);
                    }
                    let step_count: usize = steps.len();
                    let mut eval_indices: Vec<Option<Value>> = Vec::with_capacity(step_count);
                    for step in steps.iter().rev() {
                        match step {
                            Ok(_) => eval_indices.push(None),
                            Err(idx_expr) => {
                                eval_indices.push(Some(self.eval_expr(idx_expr)?));
                            }
                        }
                    }
                    for _ in 0..step_count {
                        self.tick_fuel()?;
                    }
                    let is_state_root: bool = root_name == AI_SCRIPT_IDENT_STATE
                        && !self.has_local_binding(AI_SCRIPT_IDENT_STATE);
                    let is_event_root: bool = root_name == AI_SCRIPT_IDENT_EVENT
                        && !self.has_local_binding(AI_SCRIPT_IDENT_EVENT);
                    let mut start_idx: usize = 0;
                    let mut val_ref: &Value = if is_state_root || is_event_root {
                        let first_step: Result<&str, &AiScriptExpr> = steps[step_count - 1];
                        let key_str: Cow<'_, str> = match (first_step, eval_indices[0].as_ref()) {
                            (Ok(f), _) => Cow::Borrowed(f),
                            (Err(_), Some(idx_v)) => Cow::Owned(ai_script_val_to_string(idx_v)),
                            _ => return Ok(Some(Value::Null)),
                        };
                        let map: &BTreeMap<String, Value> = if is_state_root {
                            self.state_ref()
                        } else {
                            let Self { event, .. } = self;
                            event
                        };
                        let Some(v) = map.get(key_str.as_ref()) else {
                            return Ok(Some(Value::Null));
                        };
                        start_idx = 1;
                        v
                    } else {
                        let Self {
                            scopes,
                            base_state,
                            mutated_state,
                            event,
                            ..
                        } = self;
                        let mut found: Option<&Value> = None;
                        for frame in scopes.iter().rev() {
                            if let Some(v) = frame.get(root_name.as_str()) {
                                found = Some(v);
                                break;
                            }
                        }
                        if found.is_none() {
                            let state_map: &BTreeMap<String, Value> =
                                mutated_state.as_ref().unwrap_or(base_state);
                            found = state_map
                                .get(root_name.as_str())
                                .or_else(|| event.get(root_name.as_str()));
                        }
                        let Some(v) = found else {
                            return Ok(None);
                        };
                        v
                    };
                    for idx_pos in start_idx..step_count {
                        let step: Result<&str, &AiScriptExpr> = steps[step_count - 1 - idx_pos];
                        let idx_opt: Option<&Value> = eval_indices[idx_pos].as_ref();
                        match (step, idx_opt) {
                            (Ok(field), _) => match val_ref {
                                Value::Object(map) => {
                                    let Some(next_v) = map.get(field) else {
                                        return Ok(Some(Value::Null));
                                    };
                                    val_ref = next_v;
                                }
                                Value::Array(arr)
                                    if field == AI_SCRIPT_FN_LEN
                                        || field == AI_SCRIPT_FN_LENGTH =>
                                {
                                    return Ok(Some(Value::from(arr.len() as u64)));
                                }
                                Value::String(s)
                                    if field == AI_SCRIPT_FN_LEN
                                        || field == AI_SCRIPT_FN_LENGTH =>
                                {
                                    return Ok(Some(Value::from(s.chars().count() as u64)));
                                }
                                _ => return Ok(Some(Value::Null)),
                            },
                            (Err(_), Some(idx_v)) => match val_ref {
                                Value::Array(arr) => {
                                    let raw_i: i64 = ai_script_val_as_f64(idx_v) as i64;
                                    if raw_i < 0 {
                                        return Ok(Some(Value::Null));
                                    }
                                    let Some(next_v) = arr.get(raw_i as usize) else {
                                        return Ok(Some(Value::Null));
                                    };
                                    val_ref = next_v;
                                }
                                Value::Object(map) => {
                                    let key: String = ai_script_val_to_string(idx_v);
                                    let Some(next_v) = map.get(key.as_str()) else {
                                        return Ok(Some(Value::Null));
                                    };
                                    val_ref = next_v;
                                }
                                Value::String(s) => {
                                    let raw_i: i64 = ai_script_val_as_f64(idx_v) as i64;
                                    if raw_i < 0 {
                                        return Ok(Some(Value::Null));
                                    }
                                    return Ok(Some(
                                        s.chars()
                                            .nth(raw_i as usize)
                                            .map(|c: char| Value::String(c.to_string()))
                                            .unwrap_or(Value::Null),
                                    ));
                                }
                                _ => return Ok(Some(Value::Null)),
                            },
                            _ => return Ok(Some(Value::Null)),
                        }
                    }
                    return Ok(Some(val_ref.clone()));
                }
                _ => return Ok(None),
            }
        }
    }

    /// Evaluates one expression AST node.
    ///
    /// # Arguments
    ///
    /// - `&AiScriptExpr` - Expression node.
    ///
    /// # Returns
    ///
    /// - `Result<Value, String>` - Evaluated JSON value or error.
    fn eval_expr(&mut self, expr: &AiScriptExpr) -> Result<Value, String> {
        self.tick_fuel()?;
        match expr {
            AiScriptExpr::Literal(val) => Ok(val.clone()),
            AiScriptExpr::Ident(name) => Ok(self.lookup_ident(name)),
            AiScriptExpr::Array(items) => {
                if items.len() > AI_SCRIPT_MAX_COLLECTION_LEN {
                    return Err(AI_SCRIPT_ERR_COLLECTION_LIMIT.to_string());
                }
                let mut out: Vec<Value> = Vec::with_capacity(items.len());
                for item in items.iter() {
                    out.push(self.eval_expr(item)?);
                }
                let val: Value = Value::Array(out);
                self.charge_heap(ai_script_estimate_val_bytes(&val))?;
                Ok(val)
            }
            AiScriptExpr::Object(pairs) => {
                if pairs.len() > AI_SCRIPT_MAX_COLLECTION_LEN {
                    return Err(AI_SCRIPT_ERR_COLLECTION_LIMIT.to_string());
                }
                let mut map: Map<String, Value> = Map::with_capacity(pairs.len());
                for (k, v_expr) in pairs.iter() {
                    let val: Value = self.eval_expr(v_expr)?;
                    let _: Option<Value> = map.insert(k.clone(), val);
                }
                let val: Value = Value::Object(map);
                self.charge_heap(ai_script_estimate_val_bytes(&val))?;
                Ok(val)
            }
            AiScriptExpr::Field { target, field } => {
                if let AiScriptExpr::Ident(root_name) = target.as_ref() {
                    if root_name == AI_SCRIPT_IDENT_STATE
                        && !self.has_local_binding(AI_SCRIPT_IDENT_STATE)
                    {
                        self.tick_fuel()?;
                        return Ok(self.state_ref().get(field).cloned().unwrap_or(Value::Null));
                    }
                    if root_name == AI_SCRIPT_IDENT_EVENT
                        && !self.has_local_binding(AI_SCRIPT_IDENT_EVENT)
                    {
                        self.tick_fuel()?;
                        let Self { event, .. } = self;
                        return Ok(event.get(field).cloned().unwrap_or(Value::Null));
                    }
                } else if let Some(fast_val) = self.try_eval_borrowed_chain(expr)? {
                    return Ok(fast_val);
                }
                let base: Value = self.eval_expr(target)?;
                match base {
                    Value::Object(map) => Ok(map.get(field).cloned().unwrap_or(Value::Null)),
                    Value::Array(arr)
                        if field == AI_SCRIPT_FN_LEN || field == AI_SCRIPT_FN_LENGTH =>
                    {
                        Ok(Value::from(arr.len() as u64))
                    }
                    Value::String(s)
                        if field == AI_SCRIPT_FN_LEN || field == AI_SCRIPT_FN_LENGTH =>
                    {
                        Ok(Value::from(s.chars().count() as u64))
                    }
                    _ => Ok(Value::Null),
                }
            }
            AiScriptExpr::Index { target, index } => {
                if let AiScriptExpr::Ident(root_name) = target.as_ref() {
                    if root_name == AI_SCRIPT_IDENT_STATE
                        && !self.has_local_binding(AI_SCRIPT_IDENT_STATE)
                    {
                        self.tick_fuel()?;
                        let idx_val: Value = self.eval_expr(index)?;
                        let key: String = ai_script_val_to_string(&idx_val);
                        return Ok(self.state_ref().get(&key).cloned().unwrap_or(Value::Null));
                    }
                    if root_name == AI_SCRIPT_IDENT_EVENT
                        && !self.has_local_binding(AI_SCRIPT_IDENT_EVENT)
                    {
                        self.tick_fuel()?;
                        let idx_val: Value = self.eval_expr(index)?;
                        let key: String = ai_script_val_to_string(&idx_val);
                        let Self { event, .. } = self;
                        return Ok(event.get(&key).cloned().unwrap_or(Value::Null));
                    }
                } else if let Some(fast_val) = self.try_eval_borrowed_chain(expr)? {
                    return Ok(fast_val);
                }
                let base: Value = self.eval_expr(target)?;
                let idx_val: Value = self.eval_expr(index)?;
                match (base, idx_val) {
                    (Value::Array(arr), idx_v) => {
                        let raw_i: i64 = ai_script_val_as_f64(&idx_v) as i64;
                        if raw_i < 0 {
                            Ok(Value::Null)
                        } else {
                            Ok(arr.get(raw_i as usize).cloned().unwrap_or(Value::Null))
                        }
                    }
                    (Value::Object(map), key_v) => {
                        let key: String = ai_script_val_to_string(&key_v);
                        Ok(map.get(&key).cloned().unwrap_or(Value::Null))
                    }
                    (Value::String(s), idx_v) => {
                        let raw_i: i64 = ai_script_val_as_f64(&idx_v) as i64;
                        if raw_i < 0 {
                            Ok(Value::Null)
                        } else {
                            Ok(s.chars()
                                .nth(raw_i as usize)
                                .map(|c: char| Value::String(c.to_string()))
                                .unwrap_or(Value::Null))
                        }
                    }
                    _ => Ok(Value::Null),
                }
            }
            AiScriptExpr::Unary { op, expr: inner } => {
                let val: Value = self.eval_expr(inner)?;
                match op {
                    AiScriptUnaryOp::Neg => Ok(ai_script_num_to_val(-ai_script_val_as_f64(&val))),
                    AiScriptUnaryOp::Not => Ok(Value::Bool(!ai_script_val_is_truthy(&val))),
                }
            }
            AiScriptExpr::Binary { op, left, right } => {
                if *op == AiScriptBinOp::And {
                    let lhs: Value = self.eval_expr(left)?;
                    if !ai_script_val_is_truthy(&lhs) {
                        return Ok(Value::Bool(false));
                    }
                    let rhs: Value = self.eval_expr(right)?;
                    return Ok(Value::Bool(ai_script_val_is_truthy(&rhs)));
                }
                if *op == AiScriptBinOp::Or {
                    let lhs: Value = self.eval_expr(left)?;
                    if ai_script_val_is_truthy(&lhs) {
                        return Ok(Value::Bool(true));
                    }
                    let rhs: Value = self.eval_expr(right)?;
                    return Ok(Value::Bool(ai_script_val_is_truthy(&rhs)));
                }
                if *op == AiScriptBinOp::NullCoalesce {
                    let lhs: Value = self.eval_expr(left)?;
                    if !lhs.is_null() {
                        return Ok(lhs);
                    }
                    return self.eval_expr(right);
                }
                let lhs: Value = self.eval_expr(left)?;
                let rhs: Value = self.eval_expr(right)?;
                eval_ai_script_binary_op(*op, lhs, rhs)
            }
            AiScriptExpr::Ternary {
                cond,
                then_expr,
                else_expr,
            } => {
                let c_val: Value = self.eval_expr(cond)?;
                if ai_script_val_is_truthy(&c_val) {
                    self.eval_expr(then_expr)
                } else {
                    self.eval_expr(else_expr)
                }
            }
            AiScriptExpr::Call { name, args } => {
                let mut vals: Vec<Value> = Vec::with_capacity(args.len());
                for arg in args.iter() {
                    vals.push(self.eval_expr(arg)?);
                }
                self.dispatch_call(name, vals)
            }
            AiScriptExpr::MethodCall {
                receiver,
                method,
                args,
            } => {
                let recv_val: Value = self.eval_expr(receiver)?;
                let mut vals: Vec<Value> = Vec::with_capacity(args.len() + 1);
                vals.push(recv_val);
                for arg in args.iter() {
                    vals.push(self.eval_expr(arg)?);
                }
                let out: Value = self.dispatch_call(method, vals)?;
                let is_mutating_method: bool = matches!(
                    method.as_str(),
                    AI_SCRIPT_FN_PUSH
                        | AI_SCRIPT_FN_POP
                        | AI_SCRIPT_FN_REMOVE
                        | AI_SCRIPT_FN_REVERSE
                        | AI_SCRIPT_FN_SORT
                );
                if is_mutating_method
                    && let Some((root_name, segs)) = self.extract_lvalue_path(receiver)?
                {
                    self.assign_path(&root_name, &segs, AiScriptAssignOp::Set, out.clone())?;
                }
                Ok(out)
            }
            AiScriptExpr::Lambda { params, body } => {
                let mut captured: BTreeMap<String, Value> = BTreeMap::new();
                let lambda_id: usize = {
                    let Self {
                        scopes, lambdas, ..
                    } = self;
                    if lambdas.len() >= AI_SCRIPT_MAX_COLLECTION_LEN {
                        return Err(AI_SCRIPT_ERR_COLLECTION_LIMIT.to_string());
                    }
                    for frame in scopes.iter() {
                        for (k, v) in frame.iter() {
                            let _: Option<Value> = captured.insert(k.clone(), v.clone());
                        }
                    }
                    let id: usize = lambdas.len();
                    lambdas.push(AiScriptLambdaDef {
                        params: params.clone(),
                        body: (**body).clone(),
                        captured,
                    });
                    id
                };
                let mut tag: Map<String, Value> = Map::with_capacity(1);
                let _: Option<Value> = tag.insert(
                    AI_SCRIPT_LAMBDA_TAG_KEY.to_string(),
                    Value::from(lambda_id as u64),
                );
                Ok(Value::Object(tag))
            }
        }
    }

    /// Extracts `(root_ident, path_segments)` when `expr` is a mutable variable or state path (`arr`, `state.items`, `grid[0]`).
    ///
    /// # Arguments
    ///
    /// - `&AiScriptExpr` - Candidate receiver expression.
    ///
    /// # Returns
    ///
    /// - `Result<Option<(String, Vec<Value>)>, String>` - Assignable path when `expr` is an lvalue, or `None` for temporaries.
    fn extract_lvalue_path(
        &mut self,
        expr: &AiScriptExpr,
    ) -> Result<Option<(String, Vec<Value>)>, String> {
        match expr {
            AiScriptExpr::Ident(name) => Ok(Some((name.clone(), Vec::new()))),
            AiScriptExpr::Field { target, field } => {
                let Some((root, mut segs)) = self.extract_lvalue_path(target)? else {
                    return Ok(None);
                };
                segs.push(Value::String(field.clone()));
                Ok(Some((root, segs)))
            }
            AiScriptExpr::Index { target, index } => {
                let Some((root, mut segs)) = self.extract_lvalue_path(target)? else {
                    return Ok(None);
                };
                segs.push(self.eval_expr(index)?);
                Ok(Some((root, segs)))
            }
            _ => Ok(None),
        }
    }

    /// Dispatches a local closure, user-defined function, or builtin helper with already-evaluated arguments.
    ///
    /// # Arguments
    ///
    /// - `&str` - Function or method name.
    /// - `Vec<Value>` - Evaluated argument values.
    ///
    /// # Returns
    ///
    /// - `Result<Value, String>` - Return value or error.
    fn dispatch_call(&mut self, name: &str, vals: Vec<Value>) -> Result<Value, String> {
        let local_callee: Option<Value> = {
            let Self { scopes, .. } = self;
            scopes
                .iter()
                .rev()
                .find_map(|frame: &BTreeMap<String, Value>| frame.get(name).cloned())
                .filter(|v: &Value| {
                    v.as_object()
                        .and_then(|m: &Map<String, Value>| m.get(AI_SCRIPT_LAMBDA_TAG_KEY))
                        .is_some()
                })
        };
        if let Some(callee) = local_callee {
            return self.call_callable(&callee, vals);
        }
        let user_fn: Option<&'a AiScriptFnDef> = {
            let Self { functions, .. } = self;
            functions.get(name)
        };
        if let Some(fn_def) = user_fn {
            return self.call_user_fn(fn_def, vals);
        }
        self.eval_builtin_values(name, vals)
    }

    /// Invokes a first-class lambda closure or hoisted function reference by value.
    ///
    /// # Arguments
    ///
    /// - `&Value` - Closure handle or hoisted function name.
    /// - `Vec<Value>` - Positional argument values.
    ///
    /// # Returns
    ///
    /// - `Result<Value, String>` - Callable return value or diagnostic.
    fn call_callable(&mut self, callee: &Value, args: Vec<Value>) -> Result<Value, String> {
        if let Some(id_u64) = callee
            .as_object()
            .and_then(|m: &Map<String, Value>| m.get(AI_SCRIPT_LAMBDA_TAG_KEY))
            .and_then(Value::as_u64)
        {
            let def: AiScriptLambdaDef = {
                let Self { lambdas, .. } = self;
                let Some(found) = lambdas.get(id_u64 as usize) else {
                    return Err(AI_SCRIPT_ERR_NOT_CALLABLE.to_string());
                };
                found.clone()
            };
            let mut frame: BTreeMap<String, Value> = def.captured;
            for (idx, param) in def.params.iter().enumerate() {
                let arg_val: Value = args.get(idx).cloned().unwrap_or(Value::Null);
                let _: Option<Value> = frame.insert(param.clone(), arg_val);
            }
            let saved_scopes: Vec<BTreeMap<String, Value>> = {
                let Self { depth, scopes, .. } = self;
                if *depth >= AI_SCRIPT_MAX_DEPTH {
                    return Err(AI_SCRIPT_ERR_DEPTH_LIMIT.to_string());
                }
                *depth += 1;
                replace(scopes, vec![frame])
            };
            let out: Result<Value, String> = self.eval_expr(&def.body);
            {
                let Self { depth, scopes, .. } = self;
                *scopes = saved_scopes;
                *depth = depth.saturating_sub(1);
            }
            return out;
        }
        if let Some(fn_name) = callee.as_str() {
            let user_fn: Option<&'a AiScriptFnDef> = {
                let Self { functions, .. } = self;
                functions.get(fn_name)
            };
            if let Some(fn_def) = user_fn {
                return self.call_user_fn(fn_def, args);
            }
        }
        Err(AI_SCRIPT_ERR_NOT_CALLABLE.to_string())
    }

    /// Executes a hoisted user-defined function in an isolated parameter scope frame.
    ///
    /// # Arguments
    ///
    /// - `&'a AiScriptFnDef` - Hoisted function definition.
    /// - `Vec<Value>` - Evaluated positional arguments.
    ///
    /// # Returns
    ///
    /// - `Result<Value, String>` - Function return value (`Null` when omitted).
    fn call_user_fn(
        &mut self,
        fn_def: &'a AiScriptFnDef,
        vals: Vec<Value>,
    ) -> Result<Value, String> {
        let mut frame: BTreeMap<String, Value> = BTreeMap::new();
        for (idx, param) in fn_def.params.iter().enumerate() {
            let arg_val: Value = vals.get(idx).cloned().unwrap_or(Value::Null);
            let _: Option<Value> = frame.insert(param.clone(), arg_val);
        }
        let saved_scopes: Vec<BTreeMap<String, Value>> = {
            let Self { depth, scopes, .. } = self;
            if *depth >= AI_SCRIPT_MAX_DEPTH {
                return Err(AI_SCRIPT_ERR_DEPTH_LIMIT.to_string());
            }
            *depth += 1;
            replace(scopes, vec![frame])
        };
        let flow: Result<AiScriptFlow, String> = self.exec_block(&fn_def.body);
        {
            let Self { depth, scopes, .. } = self;
            *scopes = saved_scopes;
            *depth = depth.saturating_sub(1);
        }
        match flow? {
            AiScriptFlow::Return(val) => Ok(val),
            AiScriptFlow::Throw(val) => {
                let msg: String = format!(
                    "{AI_SCRIPT_ERR_UNCAUGHT_PREFIX}{}",
                    ai_script_val_to_string(&val)
                );
                let Self { pending_throw, .. } = self;
                *pending_throw = Some(val);
                Err(msg)
            }
            _ => Ok(Value::Null),
        }
    }

    /// Executes a builtin math/collection/string/2D/3D/audio/host function.
    ///
    /// # Arguments
    ///
    /// - `&str` - Builtin identifier.
    /// - `Vec<Value>` - Evaluated arguments.
    ///
    /// # Returns
    ///
    /// - `Result<Value, String>` - Return value or diagnostic.
    fn eval_builtin_values(&mut self, name: &str, vals: Vec<Value>) -> Result<Value, String> {
        let num_at: &dyn Fn(usize, f64) -> f64 = &|idx: usize, fallback: f64| -> f64 {
            vals.get(idx).map(ai_script_val_as_f64).unwrap_or(fallback)
        };
        let str_at: &dyn Fn(usize) -> String = &|idx: usize| -> String {
            vals.get(idx)
                .map(ai_script_val_to_string)
                .unwrap_or_default()
        };
        let bool_at: &dyn Fn(usize, bool) -> bool = &|idx: usize, fallback: bool| -> bool {
            vals.get(idx)
                .map(ai_script_val_is_truthy)
                .unwrap_or(fallback)
        };
        match name {
            AI_SCRIPT_FN_MAP => {
                let items: Vec<Value> = match vals.first() {
                    Some(Value::Array(a)) => a.clone(),
                    _ => Vec::new(),
                };
                let callee: Value = vals.get(1).cloned().unwrap_or(Value::Null);
                let mut out: Vec<Value> = Vec::with_capacity(items.len());
                for (idx, item) in items
                    .into_iter()
                    .take(AI_SCRIPT_MAX_COLLECTION_LEN)
                    .enumerate()
                {
                    self.tick_fuel()?;
                    out.push(self.call_callable(&callee, vec![item, Value::from(idx as u64)])?);
                }
                Ok(Value::Array(out))
            }
            AI_SCRIPT_FN_FILTER => {
                let items: Vec<Value> = match vals.first() {
                    Some(Value::Array(a)) => a.clone(),
                    _ => Vec::new(),
                };
                let callee: Value = vals.get(1).cloned().unwrap_or(Value::Null);
                let mut out: Vec<Value> = Vec::new();
                for (idx, item) in items
                    .into_iter()
                    .take(AI_SCRIPT_MAX_COLLECTION_LEN)
                    .enumerate()
                {
                    self.tick_fuel()?;
                    let keep: Value =
                        self.call_callable(&callee, vec![item.clone(), Value::from(idx as u64)])?;
                    if ai_script_val_is_truthy(&keep) {
                        out.push(item);
                    }
                }
                Ok(Value::Array(out))
            }
            AI_SCRIPT_FN_REDUCE => {
                let items: Vec<Value> = match vals.first() {
                    Some(Value::Array(a)) => a.clone(),
                    _ => Vec::new(),
                };
                let callee: Value = vals.get(1).cloned().unwrap_or(Value::Null);
                let mut capped: Vec<Value> = items
                    .into_iter()
                    .take(AI_SCRIPT_MAX_COLLECTION_LEN)
                    .collect();
                let (mut acc, start_idx): (Value, usize) = if let Some(init) = vals.get(2) {
                    (init.clone(), 0)
                } else if !capped.is_empty() {
                    (capped.remove(0), 1)
                } else {
                    return Ok(Value::Null);
                };
                for (offset, item) in capped.into_iter().enumerate() {
                    self.tick_fuel()?;
                    acc = self.call_callable(
                        &callee,
                        vec![acc, item, Value::from((start_idx + offset) as u64)],
                    )?;
                }
                Ok(acc)
            }
            AI_SCRIPT_FN_FIND => {
                let items: Vec<Value> = match vals.first() {
                    Some(Value::Array(a)) => a.clone(),
                    _ => Vec::new(),
                };
                let callee: Value = vals.get(1).cloned().unwrap_or(Value::Null);
                for (idx, item) in items
                    .into_iter()
                    .take(AI_SCRIPT_MAX_COLLECTION_LEN)
                    .enumerate()
                {
                    self.tick_fuel()?;
                    let hit: Value =
                        self.call_callable(&callee, vec![item.clone(), Value::from(idx as u64)])?;
                    if ai_script_val_is_truthy(&hit) {
                        return Ok(item);
                    }
                }
                Ok(Value::Null)
            }
            AI_SCRIPT_FN_SOME => {
                let items: Vec<Value> = match vals.first() {
                    Some(Value::Array(a)) => a.clone(),
                    _ => Vec::new(),
                };
                let callee: Value = vals.get(1).cloned().unwrap_or(Value::Null);
                for (idx, item) in items
                    .into_iter()
                    .take(AI_SCRIPT_MAX_COLLECTION_LEN)
                    .enumerate()
                {
                    self.tick_fuel()?;
                    let hit: Value =
                        self.call_callable(&callee, vec![item, Value::from(idx as u64)])?;
                    if ai_script_val_is_truthy(&hit) {
                        return Ok(Value::Bool(true));
                    }
                }
                Ok(Value::Bool(false))
            }
            AI_SCRIPT_FN_EVERY => {
                let items: Vec<Value> = match vals.first() {
                    Some(Value::Array(a)) => a.clone(),
                    _ => Vec::new(),
                };
                let callee: Value = vals.get(1).cloned().unwrap_or(Value::Null);
                for (idx, item) in items
                    .into_iter()
                    .take(AI_SCRIPT_MAX_COLLECTION_LEN)
                    .enumerate()
                {
                    self.tick_fuel()?;
                    let hit: Value =
                        self.call_callable(&callee, vec![item, Value::from(idx as u64)])?;
                    if !ai_script_val_is_truthy(&hit) {
                        return Ok(Value::Bool(false));
                    }
                }
                Ok(Value::Bool(true))
            }
            AI_SCRIPT_FN_BUS_EMIT => {
                let Self {
                    policy,
                    staged_bus,
                    bus_events,
                    ..
                } = self;
                if !policy.get_allow_event_bus() {
                    return Err(AI_SCRIPT_ERR_POLICY_BUS.to_string());
                }
                let topic: String = str_at(0).trim().to_string();
                let payload: Value = vals.get(1).cloned().unwrap_or(Value::Null);
                if !topic.is_empty() && bus_events.len() < AI_SCRIPT_MAX_BUS_EVENTS {
                    let _: Option<Value> = staged_bus.insert(topic.clone(), payload.clone());
                    bus_events.push(AiScriptBusEvent::new(topic, payload, 0));
                    Ok(Value::Bool(true))
                } else {
                    Ok(Value::Bool(false))
                }
            }
            AI_SCRIPT_FN_BUS_LAST => {
                let topic: String = str_at(0).trim().to_string();
                let Self { staged_bus, .. } = self;
                let found: Value = staged_bus
                    .get(&topic)
                    .cloned()
                    .or_else(|| latest_ai_dynamic_bus_event(&topic))
                    .unwrap_or(Value::Null);
                Ok(found)
            }
            AI_SCRIPT_FN_BUS_TOPICS => {
                let Self { staged_bus, .. } = self;
                let mut set: BTreeSet<String> = list_ai_dynamic_bus_topics().into_iter().collect();
                for topic in staged_bus.keys() {
                    let _: bool = set.insert(topic.clone());
                }
                Ok(Value::Array(set.into_iter().map(Value::String).collect()))
            }
            AI_SCRIPT_FN_LEN | AI_SCRIPT_FN_LENGTH => {
                let count: usize = match vals.first() {
                    Some(Value::Array(a)) => a.len(),
                    Some(Value::Object(m)) => m.len(),
                    Some(Value::String(s)) => s.chars().count(),
                    _ => 0,
                };
                Ok(Value::from(count as u64))
            }
            AI_SCRIPT_FN_PUSH => {
                let mut arr: Vec<Value> = match vals.first() {
                    Some(Value::Array(a)) => a.clone(),
                    _ => Vec::new(),
                };
                if arr.len() >= AI_SCRIPT_MAX_COLLECTION_LEN {
                    return Err(AI_SCRIPT_ERR_COLLECTION_LIMIT.to_string());
                }
                arr.push(vals.get(1).cloned().unwrap_or(Value::Null));
                Ok(Value::Array(arr))
            }
            AI_SCRIPT_FN_POP => {
                let mut arr: Vec<Value> = match vals.first() {
                    Some(Value::Array(a)) => a.clone(),
                    _ => Vec::new(),
                };
                let _: Option<Value> = arr.pop();
                Ok(Value::Array(arr))
            }
            AI_SCRIPT_FN_SHIFT => {
                let mut arr: Vec<Value> = match vals.first() {
                    Some(Value::Array(a)) => a.clone(),
                    _ => Vec::new(),
                };
                if !arr.is_empty() {
                    let _: Value = arr.remove(0);
                }
                Ok(Value::Array(arr))
            }
            AI_SCRIPT_FN_UNSHIFT => {
                let mut arr: Vec<Value> = match vals.first() {
                    Some(Value::Array(a)) => a.clone(),
                    _ => Vec::new(),
                };
                if arr.len() >= AI_SCRIPT_MAX_COLLECTION_LEN {
                    return Err(AI_SCRIPT_ERR_COLLECTION_LIMIT.to_string());
                }
                arr.insert(0, vals.get(1).cloned().unwrap_or(Value::Null));
                Ok(Value::Array(arr))
            }
            AI_SCRIPT_FN_INSERT => {
                let mut arr: Vec<Value> = match vals.first() {
                    Some(Value::Array(a)) => a.clone(),
                    _ => Vec::new(),
                };
                if arr.len() >= AI_SCRIPT_MAX_COLLECTION_LEN {
                    return Err(AI_SCRIPT_ERR_COLLECTION_LIMIT.to_string());
                }
                let idx: usize = (num_at(1, 0.0) as i64).clamp(0, arr.len() as i64) as usize;
                arr.insert(idx, vals.get(2).cloned().unwrap_or(Value::Null));
                Ok(Value::Array(arr))
            }
            AI_SCRIPT_FN_REMOVE => {
                let mut arr: Vec<Value> = match vals.first() {
                    Some(Value::Array(a)) => a.clone(),
                    _ => Vec::new(),
                };
                let idx: i64 = num_at(1, -1.0) as i64;
                if idx >= 0 && (idx as usize) < arr.len() {
                    let _: Value = arr.remove(idx as usize);
                }
                Ok(Value::Array(arr))
            }
            AI_SCRIPT_FN_SLICE => {
                let start: usize = (num_at(1, 0.0) as i64).max(0) as usize;
                let end: usize =
                    (num_at(2, AI_SCRIPT_MAX_COLLECTION_LEN as f64) as i64).max(0) as usize;
                match vals.first() {
                    Some(Value::Array(a)) => {
                        let s: usize = start.min(a.len());
                        let e: usize = end.min(a.len()).max(s);
                        Ok(Value::Array(a[s..e].to_vec()))
                    }
                    Some(Value::String(text)) => {
                        let chars: Vec<char> = text.chars().collect();
                        let s: usize = start.min(chars.len());
                        let e: usize = end.min(chars.len()).max(s);
                        Ok(Value::String(chars[s..e].iter().collect()))
                    }
                    _ => Ok(Value::Array(Vec::new())),
                }
            }
            AI_SCRIPT_FN_CONCAT => {
                let mut out: Vec<Value> = match vals.first() {
                    Some(Value::Array(a)) => a.clone(),
                    _ => Vec::new(),
                };
                if let Some(Value::Array(b)) = vals.get(1) {
                    let room: usize = AI_SCRIPT_MAX_COLLECTION_LEN.saturating_sub(out.len());
                    out.extend(b.iter().take(room).cloned());
                }
                Ok(Value::Array(out))
            }
            AI_SCRIPT_FN_REVERSE => {
                let mut arr: Vec<Value> = match vals.first() {
                    Some(Value::Array(a)) => a.clone(),
                    _ => Vec::new(),
                };
                arr.reverse();
                Ok(Value::Array(arr))
            }
            AI_SCRIPT_FN_SORT => {
                let mut arr: Vec<Value> = match vals.first() {
                    Some(Value::Array(a)) => a.clone(),
                    _ => Vec::new(),
                };
                let desc: bool = bool_at(1, false);
                arr.sort_by(|a: &Value, b: &Value| {
                    let ord: Ordering = ai_script_cmp_values(a, b);
                    if desc { ord.reverse() } else { ord }
                });
                Ok(Value::Array(arr))
            }
            AI_SCRIPT_FN_SORT_BY => {
                let mut arr: Vec<Value> = match vals.first() {
                    Some(Value::Array(a)) => a.clone(),
                    _ => Vec::new(),
                };
                let field: String = str_at(1);
                let desc: bool = bool_at(2, false);
                arr.sort_by(|a: &Value, b: &Value| {
                    let va: &Value = a.get(&field).unwrap_or(&Value::Null);
                    let vb: &Value = b.get(&field).unwrap_or(&Value::Null);
                    let ord: Ordering = ai_script_cmp_values(va, vb);
                    if desc { ord.reverse() } else { ord }
                });
                Ok(Value::Array(arr))
            }
            AI_SCRIPT_FN_CONTAINS => match vals.first() {
                Some(Value::Array(a)) => {
                    let needle: &Value = vals.get(1).unwrap_or(&Value::Null);
                    Ok(Value::Bool(a.iter().any(|item: &Value| item == needle)))
                }
                Some(Value::String(s)) => Ok(Value::Bool(s.contains(&str_at(1)))),
                Some(Value::Object(m)) => Ok(Value::Bool(m.contains_key(&str_at(1)))),
                _ => Ok(Value::Bool(false)),
            },
            AI_SCRIPT_FN_INDEX_OF => match vals.first() {
                Some(Value::Array(a)) => {
                    let needle: &Value = vals.get(1).unwrap_or(&Value::Null);
                    let found: i64 = a
                        .iter()
                        .position(|item: &Value| item == needle)
                        .map(|idx: usize| idx as i64)
                        .unwrap_or(-1);
                    Ok(Value::from(found))
                }
                Some(Value::String(s)) => {
                    let sub: String = str_at(1);
                    let found: i64 = s.find(&sub).map(|idx: usize| idx as i64).unwrap_or(-1);
                    Ok(Value::from(found))
                }
                _ => Ok(Value::from(-1)),
            },
            AI_SCRIPT_FN_RANGE => {
                let start: i64 = num_at(0, 0.0) as i64;
                let end: i64 = num_at(1, start as f64) as i64;
                let step_raw: i64 = num_at(2, 1.0) as i64;
                let step: i64 = if step_raw == 0 { 1 } else { step_raw };
                let mut out: Vec<Value> = Vec::new();
                let mut cur: i64 = start;
                while out.len() < AI_SCRIPT_MAX_COLLECTION_LEN {
                    if (step > 0 && cur >= end) || (step < 0 && cur <= end) {
                        break;
                    }
                    out.push(Value::from(cur));
                    cur = cur.saturating_add(step);
                }
                Ok(Value::Array(out))
            }
            AI_SCRIPT_FN_FILL => {
                let count: usize =
                    (num_at(0, 0.0) as i64).clamp(0, AI_SCRIPT_MAX_COLLECTION_LEN as i64) as usize;
                let elem: Value = vals.get(1).cloned().unwrap_or(Value::Null);
                Ok(Value::Array(vec![elem; count]))
            }
            AI_SCRIPT_FN_ABS => Ok(ai_script_num_to_val(num_at(0, 0.0).abs())),
            AI_SCRIPT_FN_MIN => Ok(ai_script_num_to_val(num_at(0, 0.0).min(num_at(1, 0.0)))),
            AI_SCRIPT_FN_MAX => Ok(ai_script_num_to_val(num_at(0, 0.0).max(num_at(1, 0.0)))),
            AI_SCRIPT_FN_CLAMP => {
                let v: f64 = num_at(0, 0.0);
                let lo: f64 = num_at(1, 0.0);
                let hi: f64 = num_at(2, lo).max(lo);
                Ok(ai_script_num_to_val(v.clamp(lo, hi)))
            }
            AI_SCRIPT_FN_FLOOR => Ok(ai_script_num_to_val(num_at(0, 0.0).floor())),
            AI_SCRIPT_FN_CEIL => Ok(ai_script_num_to_val(num_at(0, 0.0).ceil())),
            AI_SCRIPT_FN_ROUND => {
                let v: f64 = num_at(0, 0.0);
                let digits: i32 = (num_at(1, 0.0) as i32).clamp(0, 8);
                if digits == 0 {
                    Ok(ai_script_num_to_val(v.round()))
                } else {
                    let scale: f64 = 10_f64.powi(digits);
                    Ok(ai_script_num_to_val((v * scale).round() / scale))
                }
            }
            AI_SCRIPT_FN_TRUNC => Ok(ai_script_num_to_val(num_at(0, 0.0).trunc())),
            AI_SCRIPT_FN_SQRT => Ok(ai_script_num_to_val(num_at(0, 0.0).max(0.0).sqrt())),
            AI_SCRIPT_FN_POW => Ok(ai_script_num_to_val(num_at(0, 0.0).powf(num_at(1, 1.0)))),
            AI_SCRIPT_FN_EXP => Ok(ai_script_num_to_val(num_at(0, 0.0).exp())),
            AI_SCRIPT_FN_LOG => Ok(ai_script_num_to_val(num_at(0, 1.0).max(1.0e-12).ln())),
            AI_SCRIPT_FN_SIN => Ok(ai_script_num_to_val(num_at(0, 0.0).sin())),
            AI_SCRIPT_FN_COS => Ok(ai_script_num_to_val(num_at(0, 0.0).cos())),
            AI_SCRIPT_FN_TAN => Ok(ai_script_num_to_val(num_at(0, 0.0).tan())),
            AI_SCRIPT_FN_ASIN => Ok(ai_script_num_to_val(num_at(0, 0.0).clamp(-1.0, 1.0).asin())),
            AI_SCRIPT_FN_ACOS => Ok(ai_script_num_to_val(num_at(0, 0.0).clamp(-1.0, 1.0).acos())),
            AI_SCRIPT_FN_ATAN => Ok(ai_script_num_to_val(num_at(0, 0.0).atan())),
            AI_SCRIPT_FN_ATAN2 => Ok(ai_script_num_to_val(num_at(0, 0.0).atan2(num_at(1, 1.0)))),
            AI_SCRIPT_FN_HYPOT => Ok(ai_script_num_to_val(num_at(0, 0.0).hypot(num_at(1, 0.0)))),
            AI_SCRIPT_FN_LERP => {
                let a: f64 = num_at(0, 0.0);
                let b: f64 = num_at(1, 0.0);
                let t: f64 = num_at(2, 0.0);
                Ok(ai_script_num_to_val(a + (b - a) * t))
            }
            AI_SCRIPT_FN_SIGN => {
                let v: f64 = num_at(0, 0.0);
                let s: f64 = if v > 0.0 {
                    1.0
                } else if v < 0.0 {
                    -1.0
                } else {
                    0.0
                };
                Ok(ai_script_num_to_val(s))
            }
            AI_SCRIPT_FN_DIST2D => {
                let dx: f64 = num_at(2, 0.0) - num_at(0, 0.0);
                let dy: f64 = num_at(3, 0.0) - num_at(1, 0.0);
                Ok(ai_script_num_to_val(dx.hypot(dy)))
            }
            AI_SCRIPT_FN_AABB_OVERLAP => {
                let x1: f64 = num_at(0, 0.0);
                let y1: f64 = num_at(1, 0.0);
                let w1: f64 = num_at(2, 0.0);
                let h1: f64 = num_at(3, 0.0);
                let x2: f64 = num_at(4, 0.0);
                let y2: f64 = num_at(5, 0.0);
                let w2: f64 = num_at(6, 0.0);
                let h2: f64 = num_at(7, 0.0);
                let non_empty: bool = w1 > 0.0 && h1 > 0.0 && w2 > 0.0 && h2 > 0.0;
                let overlaps_x: bool = x1 < x2 + w2 && x1 + w1 > x2;
                let overlaps_y: bool = y1 < y2 + h2 && y1 + h1 > y2;
                Ok(Value::Bool(non_empty && overlaps_x && overlaps_y))
            }
            AI_SCRIPT_FN_CIRCLE_OVERLAP => {
                let dx: f64 = num_at(3, 0.0) - num_at(0, 0.0);
                let dy: f64 = num_at(4, 0.0) - num_at(1, 0.0);
                let r1: f64 = num_at(2, 0.0);
                let r2: f64 = num_at(5, 0.0);
                let valid_radii: bool = r1 >= 0.0 && r2 >= 0.0;
                let rad_sum: f64 = r1 + r2;
                Ok(Value::Bool(
                    valid_radii && (dx * dx + dy * dy <= rad_sum * rad_sum),
                ))
            }
            AI_SCRIPT_FN_SMOOTHSTEP => {
                let edge0: f64 = num_at(0, 0.0);
                let edge1: f64 = num_at(1, 1.0);
                let x: f64 = num_at(2, 0.0);
                let span: f64 = edge1 - edge0;
                let out: f64 = if span.abs() <= f64::EPSILON {
                    if x < edge0 { 0.0 } else { 1.0 }
                } else {
                    let t: f64 = ((x - edge0) / span).clamp(0.0, 1.0);
                    t * t * (3.0 - 2.0 * t)
                };
                Ok(ai_script_num_to_val(out))
            }
            AI_SCRIPT_FN_RAND => {
                let word: u64 = self.next_rand_u64();
                let unit: f64 = ((word >> 11) as f64) * (1.0 / ((1u64 << 53) as f64));
                Ok(ai_script_num_to_val(unit))
            }
            AI_SCRIPT_FN_RAND_INT => {
                let lo: i64 = num_at(0, 0.0) as i64;
                let hi: i64 = (num_at(1, lo as f64) as i64).max(lo);
                let span: u64 = hi.saturating_sub(lo).saturating_add(1).max(1) as u64;
                let picked: i64 = lo.saturating_add((self.next_rand_u64() % span) as i64);
                Ok(Value::from(picked))
            }
            AI_SCRIPT_FN_NOISE2D => Ok(ai_script_num_to_val(ai_script_noise2d(
                num_at(0, 0.0),
                num_at(1, 0.0),
            ))),
            AI_SCRIPT_FN_STR => Ok(Value::String(str_at(0))),
            AI_SCRIPT_FN_NUM => Ok(ai_script_num_to_val(num_at(0, 0.0))),
            AI_SCRIPT_FN_INT => Ok(Value::from(num_at(0, 0.0).trunc() as i64)),
            AI_SCRIPT_FN_BOOL => Ok(Value::Bool(bool_at(0, false))),
            AI_SCRIPT_FN_LOWER => Ok(Value::String(str_at(0).to_lowercase())),
            AI_SCRIPT_FN_UPPER => Ok(Value::String(str_at(0).to_uppercase())),
            AI_SCRIPT_FN_TRIM => Ok(Value::String(str_at(0).trim().to_string())),
            AI_SCRIPT_FN_SPLIT => {
                let text: String = str_at(0);
                let sep: String = str_at(1);
                let parts: Vec<Value> = text
                    .split(&sep)
                    .take(AI_SCRIPT_MAX_COLLECTION_LEN)
                    .map(|p: &str| Value::String(p.to_string()))
                    .collect();
                Ok(Value::Array(parts))
            }
            AI_SCRIPT_FN_JOIN => {
                let sep: String = str_at(1);
                let out: String = match vals.first() {
                    Some(Value::Array(a)) => a
                        .iter()
                        .map(ai_script_val_to_string)
                        .collect::<Vec<String>>()
                        .join(&sep),
                    _ => String::new(),
                };
                Ok(Value::String(out))
            }
            AI_SCRIPT_FN_REPLACE => Ok(Value::String(str_at(0).replace(&str_at(1), &str_at(2)))),
            AI_SCRIPT_FN_STARTS_WITH => Ok(Value::Bool(str_at(0).starts_with(&str_at(1)))),
            AI_SCRIPT_FN_ENDS_WITH => Ok(Value::Bool(str_at(0).ends_with(&str_at(1)))),
            AI_SCRIPT_FN_SUBSTR => {
                let chars: Vec<char> = str_at(0).chars().collect();
                let start: usize = (num_at(1, 0.0) as i64).max(0) as usize;
                let count: usize = (num_at(2, chars.len() as f64) as i64).max(0) as usize;
                let s: usize = start.min(chars.len());
                let e: usize = s.saturating_add(count).min(chars.len());
                Ok(Value::String(chars[s..e].iter().collect()))
            }
            AI_SCRIPT_FN_KEYS => {
                let out: Vec<Value> = match vals.first() {
                    Some(Value::Object(m)) => m
                        .keys()
                        .map(|k: &String| Value::String(k.clone()))
                        .collect(),
                    _ => Vec::new(),
                };
                Ok(Value::Array(out))
            }
            AI_SCRIPT_FN_VALUES => {
                let out: Vec<Value> = match vals.first() {
                    Some(Value::Object(m)) => m.values().cloned().collect(),
                    _ => Vec::new(),
                };
                Ok(Value::Array(out))
            }
            AI_SCRIPT_FN_HAS_KEY => {
                let has: bool = match vals.first() {
                    Some(Value::Object(m)) => m.contains_key(&str_at(1)),
                    _ => false,
                };
                Ok(Value::Bool(has))
            }
            AI_SCRIPT_FN_DELETE_KEY => {
                let mut map: Map<String, Value> = match vals.first() {
                    Some(Value::Object(m)) => m.clone(),
                    _ => Map::new(),
                };
                let _: Option<Value> = map.remove(&str_at(1));
                Ok(Value::Object(map))
            }
            AI_SCRIPT_FN_MERGE => {
                let mut out: Map<String, Value> = match vals.first() {
                    Some(Value::Object(m)) => m.clone(),
                    _ => Map::new(),
                };
                if let Some(Value::Object(other)) = vals.get(1) {
                    for (k, v) in other.iter() {
                        if out.len() < AI_SCRIPT_MAX_COLLECTION_LEN || out.contains_key(k) {
                            let _: Option<Value> = out.insert(k.clone(), v.clone());
                        }
                    }
                }
                Ok(Value::Object(out))
            }
            AI_SCRIPT_FN_CLONE => Ok(vals.first().cloned().unwrap_or(Value::Null)),
            AI_SCRIPT_FN_JSON_PARSE => Ok(from_str::<Value>(&str_at(0)).unwrap_or(Value::Null)),
            AI_SCRIPT_FN_JSON_STRINGIFY => {
                let target: &Value = vals.first().unwrap_or(&Value::Null);
                Ok(Value::String(target.to_string()))
            }
            AI_SCRIPT_FN_TOAST => {
                let Self { host_commands, .. } = self;
                if host_commands.len() < AI_SCRIPT_MAX_HOST_CMDS {
                    host_commands.push(AiScriptHostCmd::Toast {
                        message: str_at(0),
                        tone: str_at(1),
                    });
                }
                Ok(Value::Null)
            }
            AI_SCRIPT_FN_COPY_TEXT => {
                let Self {
                    policy,
                    host_commands,
                    ..
                } = self;
                if !policy.get_allow_host_actions() {
                    return Err(AI_SCRIPT_ERR_POLICY_HOST.to_string());
                }
                if host_commands.len() < AI_SCRIPT_MAX_HOST_CMDS {
                    host_commands.push(AiScriptHostCmd::CopyText { text: str_at(0) });
                }
                Ok(Value::Null)
            }
            AI_SCRIPT_FN_EMIT_ACTION => {
                let Self {
                    policy,
                    host_commands,
                    ..
                } = self;
                if !policy.get_allow_host_actions() {
                    return Err(AI_SCRIPT_ERR_POLICY_HOST.to_string());
                }
                if host_commands.len() < AI_SCRIPT_MAX_HOST_CMDS {
                    host_commands.push(AiScriptHostCmd::EmitAction {
                        action: str_at(0),
                        payload: vals.get(1).cloned().unwrap_or(Value::Null),
                    });
                }
                Ok(Value::Null)
            }
            AI_SCRIPT_FN_OPEN_WEBVIEW => {
                let Self {
                    policy,
                    host_commands,
                    ..
                } = self;
                if !policy.get_allow_webview() {
                    return Err(AI_SCRIPT_ERR_POLICY_WEBVIEW.to_string());
                }
                if host_commands.len() < AI_SCRIPT_MAX_HOST_CMDS {
                    host_commands.push(AiScriptHostCmd::OpenWebView {
                        url: str_at(0),
                        title: str_at(1),
                    });
                }
                Ok(Value::Null)
            }
            AI_SCRIPT_FN_CLOSE_WEBVIEW => {
                let Self {
                    policy,
                    host_commands,
                    ..
                } = self;
                if !policy.get_allow_webview() {
                    return Err(AI_SCRIPT_ERR_POLICY_WEBVIEW.to_string());
                }
                if host_commands.len() < AI_SCRIPT_MAX_HOST_CMDS {
                    host_commands.push(AiScriptHostCmd::CloseWebView);
                }
                Ok(Value::Null)
            }
            AI_SCRIPT_FN_SEND_PROMPT => {
                let Self {
                    policy,
                    host_commands,
                    ..
                } = self;
                if !policy.get_allow_host_actions() {
                    return Err(AI_SCRIPT_ERR_POLICY_HOST.to_string());
                }
                if host_commands.len() < AI_SCRIPT_MAX_HOST_CMDS {
                    host_commands.push(AiScriptHostCmd::SendPrompt { prompt: str_at(0) });
                }
                Ok(Value::Null)
            }
            AI_SCRIPT_FN_PLAY_SOUND => {
                let Self {
                    policy,
                    audio_commands,
                    ..
                } = self;
                if !policy.get_allow_audio() {
                    return Err(AI_SCRIPT_ERR_POLICY_AUDIO.to_string());
                }
                if audio_commands.len() < AI_SCRIPT_MAX_AUDIO_CMDS {
                    audio_commands.push(AiScriptAudioCmd::Cue {
                        cue: str_at(0),
                        volume: (num_at(1, 0.8) as f32).clamp(0.0, 1.0),
                        pan: (num_at(2, 0.0) as f32).clamp(-1.0, 1.0),
                        pitch: (num_at(3, 1.0) as f32).clamp(0.25, 4.0),
                    });
                }
                Ok(Value::Null)
            }
            AI_SCRIPT_FN_PLAY_TONE => {
                let Self {
                    policy,
                    audio_commands,
                    ..
                } = self;
                if !policy.get_allow_audio() {
                    return Err(AI_SCRIPT_ERR_POLICY_AUDIO.to_string());
                }
                if audio_commands.len() < AI_SCRIPT_MAX_AUDIO_CMDS {
                    let wave_raw: String = str_at(2);
                    let wave: String = if wave_raw.trim().is_empty() {
                        AI_SCRIPT_WAVE_SINE.to_string()
                    } else {
                        wave_raw
                    };
                    audio_commands.push(AiScriptAudioCmd::Tone {
                        freq_hz: (num_at(0, 440.0) as f32).clamp(40.0, 8000.0),
                        duration_ms: (num_at(1, 120.0) as u32).clamp(10, 2000),
                        wave,
                        volume: (num_at(3, 0.5) as f32).clamp(0.0, 1.0),
                    });
                }
                Ok(Value::Null)
            }
            AI_SCRIPT_DRAW_CLEAR => {
                let Self { draw_commands, .. } = self;
                if draw_commands.len() < AI_SCRIPT_MAX_DRAW_CMDS {
                    draw_commands.push(AiCanvasDrawCmd::Clear { color: str_at(0) });
                }
                Ok(Value::Null)
            }
            AI_SCRIPT_DRAW_RECT => {
                let Self { draw_commands, .. } = self;
                if draw_commands.len() < AI_SCRIPT_MAX_DRAW_CMDS {
                    draw_commands.push(AiCanvasDrawCmd::Rect {
                        x: num_at(0, 0.0) as f32,
                        y: num_at(1, 0.0) as f32,
                        w: num_at(2, 16.0) as f32,
                        h: num_at(3, 16.0) as f32,
                        radius: num_at(5, 0.0) as f32,
                        color: str_at(4),
                        filled: true,
                        stroke_width: 0.0,
                    });
                }
                Ok(Value::Null)
            }
            AI_SCRIPT_DRAW_RECT_STROKE => {
                let Self { draw_commands, .. } = self;
                if draw_commands.len() < AI_SCRIPT_MAX_DRAW_CMDS {
                    draw_commands.push(AiCanvasDrawCmd::Rect {
                        x: num_at(0, 0.0) as f32,
                        y: num_at(1, 0.0) as f32,
                        w: num_at(2, 16.0) as f32,
                        h: num_at(3, 16.0) as f32,
                        radius: num_at(6, 0.0) as f32,
                        color: str_at(4),
                        filled: false,
                        stroke_width: num_at(5, AI_SCRIPT_DEFAULT_STROKE_W as f64) as f32,
                    });
                }
                Ok(Value::Null)
            }
            AI_SCRIPT_DRAW_GRADIENT_RECT => {
                let Self { draw_commands, .. } = self;
                if draw_commands.len() < AI_SCRIPT_MAX_DRAW_CMDS {
                    draw_commands.push(AiCanvasDrawCmd::GradientRect {
                        x: num_at(0, 0.0) as f32,
                        y: num_at(1, 0.0) as f32,
                        w: num_at(2, 64.0) as f32,
                        h: num_at(3, 64.0) as f32,
                        color_start: str_at(4),
                        color_end: str_at(5),
                        angle_deg: num_at(6, 90.0) as f32,
                        radius: num_at(7, 0.0) as f32,
                    });
                }
                Ok(Value::Null)
            }
            AI_SCRIPT_DRAW_RADIAL_GRADIENT => {
                let Self { draw_commands, .. } = self;
                if draw_commands.len() < AI_SCRIPT_MAX_DRAW_CMDS {
                    draw_commands.push(AiCanvasDrawCmd::RadialGradientRect {
                        x: num_at(0, 0.0) as f32,
                        y: num_at(1, 0.0) as f32,
                        w: num_at(2, 64.0) as f32,
                        h: num_at(3, 64.0) as f32,
                        inner_color: str_at(4),
                        outer_color: str_at(5),
                        center_x: num_at(6, 0.5) as f32,
                        center_y: num_at(7, 0.5) as f32,
                        grad_radius: num_at(8, 0.5) as f32,
                        radius: num_at(9, 0.0) as f32,
                    });
                }
                Ok(Value::Null)
            }
            AI_SCRIPT_DRAW_CONIC_GRADIENT => {
                let Self { draw_commands, .. } = self;
                if draw_commands.len() < AI_SCRIPT_MAX_DRAW_CMDS {
                    draw_commands.push(AiCanvasDrawCmd::ConicGradientRect {
                        x: num_at(0, 0.0) as f32,
                        y: num_at(1, 0.0) as f32,
                        w: num_at(2, 64.0) as f32,
                        h: num_at(3, 64.0) as f32,
                        color_start: str_at(4),
                        color_end: str_at(5),
                        start_angle_deg: num_at(6, 0.0) as f32,
                        center_x: num_at(7, 0.5) as f32,
                        center_y: num_at(8, 0.5) as f32,
                        radius: num_at(9, 0.0) as f32,
                    });
                }
                Ok(Value::Null)
            }
            AI_SCRIPT_DRAW_SHADOW => {
                let Self { draw_commands, .. } = self;
                if draw_commands.len() < AI_SCRIPT_MAX_DRAW_CMDS {
                    draw_commands.push(AiCanvasDrawCmd::BoxShadow {
                        x: num_at(0, 0.0) as f32,
                        y: num_at(1, 0.0) as f32,
                        w: num_at(2, 64.0) as f32,
                        h: num_at(3, 64.0) as f32,
                        radius: num_at(4, 8.0) as f32,
                        blur: num_at(5, 12.0) as f32,
                        offset_x: num_at(6, 0.0) as f32,
                        offset_y: num_at(7, 4.0) as f32,
                        color: str_at(8),
                    });
                }
                Ok(Value::Null)
            }
            AI_SCRIPT_DRAW_CIRCLE => {
                let Self { draw_commands, .. } = self;
                if draw_commands.len() < AI_SCRIPT_MAX_DRAW_CMDS {
                    draw_commands.push(AiCanvasDrawCmd::Circle {
                        cx: num_at(0, 0.0) as f32,
                        cy: num_at(1, 0.0) as f32,
                        r: num_at(2, 8.0) as f32,
                        color: str_at(3),
                        filled: true,
                        stroke_width: 0.0,
                    });
                }
                Ok(Value::Null)
            }
            AI_SCRIPT_DRAW_CIRCLE_STROKE => {
                let Self { draw_commands, .. } = self;
                if draw_commands.len() < AI_SCRIPT_MAX_DRAW_CMDS {
                    draw_commands.push(AiCanvasDrawCmd::Circle {
                        cx: num_at(0, 0.0) as f32,
                        cy: num_at(1, 0.0) as f32,
                        r: num_at(2, 8.0) as f32,
                        color: str_at(3),
                        filled: false,
                        stroke_width: num_at(4, AI_SCRIPT_DEFAULT_STROKE_W as f64) as f32,
                    });
                }
                Ok(Value::Null)
            }
            AI_SCRIPT_DRAW_ELLIPSE => {
                let Self { draw_commands, .. } = self;
                if draw_commands.len() < AI_SCRIPT_MAX_DRAW_CMDS {
                    draw_commands.push(AiCanvasDrawCmd::Ellipse {
                        cx: num_at(0, 0.0) as f32,
                        cy: num_at(1, 0.0) as f32,
                        rx: num_at(2, 16.0) as f32,
                        ry: num_at(3, 10.0) as f32,
                        color: str_at(4),
                        filled: bool_at(5, true),
                        stroke_width: num_at(6, AI_SCRIPT_DEFAULT_STROKE_W as f64) as f32,
                    });
                }
                Ok(Value::Null)
            }
            AI_SCRIPT_DRAW_TRIANGLE => {
                let Self { draw_commands, .. } = self;
                if draw_commands.len() < AI_SCRIPT_MAX_DRAW_CMDS {
                    draw_commands.push(AiCanvasDrawCmd::Triangle {
                        x0: num_at(0, 0.0) as f32,
                        y0: num_at(1, 0.0) as f32,
                        x1: num_at(2, 10.0) as f32,
                        y1: num_at(3, 20.0) as f32,
                        x2: num_at(4, 20.0) as f32,
                        y2: num_at(5, 0.0) as f32,
                        color: str_at(6),
                    });
                }
                Ok(Value::Null)
            }
            AI_SCRIPT_DRAW_POLYGON => {
                let Self { draw_commands, .. } = self;
                if draw_commands.len() < AI_SCRIPT_MAX_DRAW_CMDS {
                    let points: Vec<[f32; 2]> = vals
                        .first()
                        .map(extract_ai_script_points2d)
                        .unwrap_or_default();
                    draw_commands.push(AiCanvasDrawCmd::Polygon {
                        points,
                        color: str_at(1),
                        filled: bool_at(2, true),
                        stroke_width: num_at(3, AI_SCRIPT_DEFAULT_STROKE_W as f64) as f32,
                    });
                }
                Ok(Value::Null)
            }
            AI_SCRIPT_DRAW_POLYLINE => {
                let Self { draw_commands, .. } = self;
                if draw_commands.len() < AI_SCRIPT_MAX_DRAW_CMDS {
                    let points: Vec<[f32; 2]> = vals
                        .first()
                        .map(extract_ai_script_points2d)
                        .unwrap_or_default();
                    draw_commands.push(AiCanvasDrawCmd::Polyline {
                        points,
                        color: str_at(1),
                        width: num_at(2, AI_SCRIPT_DEFAULT_STROKE_W as f64) as f32,
                        closed: bool_at(3, false),
                    });
                }
                Ok(Value::Null)
            }
            AI_SCRIPT_DRAW_LINE => {
                let Self { draw_commands, .. } = self;
                if draw_commands.len() < AI_SCRIPT_MAX_DRAW_CMDS {
                    draw_commands.push(AiCanvasDrawCmd::Line {
                        x1: num_at(0, 0.0) as f32,
                        y1: num_at(1, 0.0) as f32,
                        x2: num_at(2, 0.0) as f32,
                        y2: num_at(3, 0.0) as f32,
                        color: str_at(4),
                        width: num_at(5, AI_SCRIPT_DEFAULT_STROKE_W as f64) as f32,
                    });
                }
                Ok(Value::Null)
            }
            AI_SCRIPT_DRAW_DASHED_LINE => {
                let Self { draw_commands, .. } = self;
                if draw_commands.len() < AI_SCRIPT_MAX_DRAW_CMDS {
                    draw_commands.push(AiCanvasDrawCmd::DashedLine {
                        x1: num_at(0, 0.0) as f32,
                        y1: num_at(1, 0.0) as f32,
                        x2: num_at(2, 0.0) as f32,
                        y2: num_at(3, 0.0) as f32,
                        color: str_at(4),
                        width: num_at(5, AI_SCRIPT_DEFAULT_STROKE_W as f64) as f32,
                        dash_len: num_at(6, 6.0) as f32,
                        gap_len: num_at(7, 4.0) as f32,
                        phase: num_at(8, 0.0) as f32,
                    });
                }
                Ok(Value::Null)
            }
            AI_SCRIPT_DRAW_ARC => {
                let Self { draw_commands, .. } = self;
                if draw_commands.len() < AI_SCRIPT_MAX_DRAW_CMDS {
                    draw_commands.push(AiCanvasDrawCmd::Arc {
                        cx: num_at(0, 0.0) as f32,
                        cy: num_at(1, 0.0) as f32,
                        r: num_at(2, 24.0) as f32,
                        start_deg: num_at(3, 0.0) as f32,
                        end_deg: num_at(4, 180.0) as f32,
                        color: str_at(5),
                        width: num_at(6, AI_SCRIPT_DEFAULT_STROKE_W as f64) as f32,
                        filled: bool_at(7, false),
                    });
                }
                Ok(Value::Null)
            }
            AI_SCRIPT_DRAW_TEXT => {
                let Self { draw_commands, .. } = self;
                if draw_commands.len() < AI_SCRIPT_MAX_DRAW_CMDS {
                    let style_hint: String = str_at(6).to_ascii_lowercase();
                    draw_commands.push(AiCanvasDrawCmd::Text {
                        x: num_at(0, 0.0) as f32,
                        y: num_at(1, 0.0) as f32,
                        text: str_at(2),
                        size: num_at(3, AI_SCRIPT_DEFAULT_TEXT_SIZE as f64) as f32,
                        color: str_at(4),
                        align: parse_ai_canvas_text_align(&str_at(5)),
                        bold: style_hint.contains(AI_SCRIPT_WEIGHT_BOLD),
                        mono: style_hint.contains(AI_SCRIPT_FONT_MONO),
                    });
                }
                Ok(Value::Null)
            }
            AI_SCRIPT_DRAW_GRID => {
                let Self { draw_commands, .. } = self;
                if draw_commands.len() < AI_SCRIPT_MAX_DRAW_CMDS {
                    draw_commands.push(AiCanvasDrawCmd::Grid {
                        cell_w: (num_at(0, 20.0) as f32).max(4.0),
                        cell_h: (num_at(1, 20.0) as f32).max(4.0),
                        color: str_at(2),
                        width: (num_at(3, 1.0) as f32).clamp(0.5, 4.0),
                    });
                }
                Ok(Value::Null)
            }
            AI_SCRIPT_DRAW_SPRITE_GRID => {
                let Self { draw_commands, .. } = self;
                if draw_commands.len() < AI_SCRIPT_MAX_DRAW_CMDS {
                    let rows: Vec<String> = match vals.get(3) {
                        Some(Value::Array(arr)) => {
                            arr.iter().take(64).map(ai_script_val_to_string).collect()
                        }
                        _ => Vec::new(),
                    };
                    let mut palette: BTreeMap<String, String> = BTreeMap::new();
                    if let Some(Value::Object(map)) = vals.get(4) {
                        for (k, v) in map.iter().take(64) {
                            let _: Option<String> =
                                palette.insert(k.clone(), ai_script_val_to_string(v));
                        }
                    }
                    draw_commands.push(AiCanvasDrawCmd::SpriteGrid {
                        x: num_at(0, 0.0) as f32,
                        y: num_at(1, 0.0) as f32,
                        pixel_size: (num_at(2, 4.0) as f32).clamp(1.0, 64.0),
                        rows,
                        palette,
                    });
                }
                Ok(Value::Null)
            }
            AI_SCRIPT_DRAW_CLIP_RECT => {
                let Self { draw_commands, .. } = self;
                if draw_commands.len() < AI_SCRIPT_MAX_DRAW_CMDS {
                    draw_commands.push(AiCanvasDrawCmd::PushClip {
                        x: num_at(0, 0.0) as f32,
                        y: num_at(1, 0.0) as f32,
                        w: num_at(2, 64.0) as f32,
                        h: num_at(3, 64.0) as f32,
                        radius: 0.0,
                    });
                }
                Ok(Value::Null)
            }
            AI_SCRIPT_DRAW_CLIP_ROUNDED => {
                let Self { draw_commands, .. } = self;
                if draw_commands.len() < AI_SCRIPT_MAX_DRAW_CMDS {
                    draw_commands.push(AiCanvasDrawCmd::PushClip {
                        x: num_at(0, 0.0) as f32,
                        y: num_at(1, 0.0) as f32,
                        w: num_at(2, 64.0) as f32,
                        h: num_at(3, 64.0) as f32,
                        radius: num_at(4, 8.0) as f32,
                    });
                }
                Ok(Value::Null)
            }
            AI_SCRIPT_DRAW_POP_CLIP => {
                let Self { draw_commands, .. } = self;
                if draw_commands.len() < AI_SCRIPT_MAX_DRAW_CMDS {
                    draw_commands.push(AiCanvasDrawCmd::PopClip);
                }
                Ok(Value::Null)
            }
            AI_SCRIPT_S3D_SKY => {
                let Self {
                    scene3d_commands, ..
                } = self;
                if scene3d_commands.len() < AI_SCRIPT_MAX_SCENE3D_CMDS {
                    scene3d_commands.push(AiScene3dCmd::Sky {
                        top_color: str_at(0),
                        bottom_color: str_at(1),
                    });
                }
                Ok(Value::Null)
            }
            AI_SCRIPT_S3D_CAMERA => {
                let Self {
                    scene3d_commands, ..
                } = self;
                if scene3d_commands.len() < AI_SCRIPT_MAX_SCENE3D_CMDS {
                    let (eye, target, fov_deg): ([f32; 3], [f32; 3], f32) =
                        if matches!(vals.first(), Some(Value::Array(_))) {
                            (
                                ai_script_val_vec3(vals.first(), [0.0, 3.0, 6.0]),
                                ai_script_val_vec3(vals.get(1), [0.0, 0.0, 0.0]),
                                (num_at(2, 50.0) as f32).clamp(20.0, 110.0),
                            )
                        } else {
                            (
                                [
                                    num_at(0, 0.0) as f32,
                                    num_at(1, 3.0) as f32,
                                    num_at(2, 6.0) as f32,
                                ],
                                [
                                    num_at(3, 0.0) as f32,
                                    num_at(4, 0.0) as f32,
                                    num_at(5, 0.0) as f32,
                                ],
                                (num_at(6, 50.0) as f32).clamp(20.0, 110.0),
                            )
                        };
                    scene3d_commands.push(AiScene3dCmd::Camera {
                        eye,
                        target,
                        fov_deg,
                    });
                }
                Ok(Value::Null)
            }
            AI_SCRIPT_S3D_LIGHT => {
                let Self {
                    scene3d_commands, ..
                } = self;
                if scene3d_commands.len() < AI_SCRIPT_MAX_SCENE3D_CMDS {
                    scene3d_commands.push(AiScene3dCmd::Light {
                        dir: [
                            num_at(0, 0.5) as f32,
                            num_at(1, 0.8) as f32,
                            num_at(2, 0.4) as f32,
                        ],
                        color: str_at(3),
                        intensity: (num_at(4, 1.0) as f32).clamp(0.1, 3.0),
                    });
                }
                Ok(Value::Null)
            }
            AI_SCRIPT_S3D_GRID => {
                let Self {
                    scene3d_commands, ..
                } = self;
                if scene3d_commands.len() < AI_SCRIPT_MAX_SCENE3D_CMDS {
                    let (y, color): (f32, String) = if matches!(vals.get(2), Some(Value::String(_)))
                    {
                        (0.0, str_at(2))
                    } else {
                        (num_at(2, 0.0) as f32, str_at(3))
                    };
                    scene3d_commands.push(AiScene3dCmd::Grid {
                        size: (num_at(0, 6.0) as f32).clamp(1.0, 40.0),
                        step: (num_at(1, 1.0) as f32).clamp(0.25, 10.0),
                        y,
                        color,
                    });
                }
                Ok(Value::Null)
            }
            AI_SCRIPT_S3D_MESH => {
                let Self {
                    scene3d_commands, ..
                } = self;
                if scene3d_commands.len() < AI_SCRIPT_MAX_SCENE3D_CMDS {
                    if matches!(vals.get(2), Some(Value::Array(_))) {
                        scene3d_commands.push(AiScene3dCmd::Mesh {
                            id: str_at(0),
                            shape: parse_ai_scene3d_shape(&str_at(1)),
                            pos: ai_script_val_vec3(vals.get(2), [0.0, 0.0, 0.0]),
                            rot: ai_script_val_vec3(vals.get(3), [0.0, 0.0, 0.0]),
                            scale: ai_script_val_vec3(vals.get(4), [1.0, 1.0, 1.0]),
                            color: str_at(5),
                            wireframe: bool_at(6, false),
                            metallic: (num_at(7, 0.0) as f32).clamp(0.0, 1.0),
                            roughness: (num_at(8, 0.45) as f32).clamp(0.05, 1.0),
                            emissive: (num_at(9, 0.0) as f32).clamp(0.0, 2.0),
                        });
                    } else {
                        scene3d_commands.push(AiScene3dCmd::Mesh {
                            shape: parse_ai_scene3d_shape(&str_at(0)),
                            pos: [
                                num_at(1, 0.0) as f32,
                                num_at(2, 0.0) as f32,
                                num_at(3, 0.0) as f32,
                            ],
                            rot: [
                                num_at(4, 0.0) as f32,
                                num_at(5, 0.0) as f32,
                                num_at(6, 0.0) as f32,
                            ],
                            scale: [
                                num_at(7, 1.0) as f32,
                                num_at(8, 1.0) as f32,
                                num_at(9, 1.0) as f32,
                            ],
                            color: str_at(10),
                            wireframe: bool_at(11, false),
                            id: str_at(12),
                            metallic: (num_at(13, 0.0) as f32).clamp(0.0, 1.0),
                            roughness: (num_at(14, 0.45) as f32).clamp(0.05, 1.0),
                            emissive: (num_at(15, 0.0) as f32).clamp(0.0, 2.0),
                        });
                    }
                }
                Ok(Value::Null)
            }
            AI_SCRIPT_S3D_PBR_MESH => {
                let Self {
                    scene3d_commands, ..
                } = self;
                if scene3d_commands.len() < AI_SCRIPT_MAX_SCENE3D_CMDS {
                    scene3d_commands.push(AiScene3dCmd::Mesh {
                        id: str_at(0),
                        shape: parse_ai_scene3d_shape(&str_at(1)),
                        pos: ai_script_val_vec3(vals.get(2), [0.0, 0.0, 0.0]),
                        rot: ai_script_val_vec3(vals.get(3), [0.0, 0.0, 0.0]),
                        scale: ai_script_val_vec3(vals.get(4), [1.0, 1.0, 1.0]),
                        color: str_at(5),
                        wireframe: false,
                        metallic: (num_at(6, 0.25) as f32).clamp(0.0, 1.0),
                        roughness: (num_at(7, 0.35) as f32).clamp(0.05, 1.0),
                        emissive: (num_at(8, 0.0) as f32).clamp(0.0, 2.0),
                    });
                }
                Ok(Value::Null)
            }
            AI_SCRIPT_S3D_POINT_LIGHT => {
                let Self {
                    scene3d_commands, ..
                } = self;
                if scene3d_commands.len() < AI_SCRIPT_MAX_SCENE3D_CMDS {
                    let (pos, color, intensity, radius): ([f32; 3], String, f32, f32) =
                        if matches!(vals.first(), Some(Value::Array(_))) {
                            (
                                ai_script_val_vec3(vals.first(), [0.0, 2.5, 2.0]),
                                str_at(1),
                                (num_at(2, 1.2) as f32).clamp(0.0, 5.0),
                                (num_at(3, 8.0) as f32).clamp(0.5, 60.0),
                            )
                        } else {
                            (
                                [
                                    num_at(0, 0.0) as f32,
                                    num_at(1, 2.5) as f32,
                                    num_at(2, 2.0) as f32,
                                ],
                                str_at(3),
                                (num_at(4, 1.2) as f32).clamp(0.0, 5.0),
                                (num_at(5, 8.0) as f32).clamp(0.5, 60.0),
                            )
                        };
                    scene3d_commands.push(AiScene3dCmd::PointLight {
                        pos,
                        color,
                        intensity,
                        radius,
                    });
                }
                Ok(Value::Null)
            }
            AI_SCRIPT_S3D_FOG => {
                let Self {
                    scene3d_commands, ..
                } = self;
                if scene3d_commands.len() < AI_SCRIPT_MAX_SCENE3D_CMDS {
                    let near: f32 = (num_at(1, 6.0) as f32).clamp(0.5, 80.0);
                    let far: f32 = (num_at(2, 24.0) as f32).clamp(near + 0.5, 200.0);
                    scene3d_commands.push(AiScene3dCmd::Fog {
                        color: str_at(0),
                        near,
                        far,
                        density: (num_at(3, 0.85) as f32).clamp(0.0, 1.0),
                    });
                }
                Ok(Value::Null)
            }
            AI_SCRIPT_S3D_SHADOW_PLANE => {
                let Self {
                    scene3d_commands, ..
                } = self;
                if scene3d_commands.len() < AI_SCRIPT_MAX_SCENE3D_CMDS {
                    scene3d_commands.push(AiScene3dCmd::ShadowPlane {
                        y: (num_at(0, -0.9) as f32).clamp(-50.0, 50.0),
                        opacity: (num_at(1, 0.38) as f32).clamp(0.0, 0.85),
                        blur: (num_at(2, 1.0) as f32).clamp(0.8, 2.0),
                    });
                }
                Ok(Value::Null)
            }
            AI_SCRIPT_FN_RAY_SPHERE_HIT => {
                let origin: [f32; 3] = ai_script_val_vec3(vals.first(), [0.0, 0.0, 0.0]);
                let dir: [f32; 3] = ai_script_val_vec3(vals.get(1), [0.0, 0.0, -1.0]);
                let center: [f32; 3] = ai_script_val_vec3(vals.get(2), [0.0, 0.0, 0.0]);
                let radius: f32 = num_at(3, 1.0) as f32;
                Ok(ai_script_ray_sphere_hit(origin, dir, center, radius))
            }
            AI_SCRIPT_FN_RAY_AABB_HIT => {
                let origin: [f32; 3] = ai_script_val_vec3(vals.first(), [0.0, 0.0, 0.0]);
                let dir: [f32; 3] = ai_script_val_vec3(vals.get(1), [0.0, 0.0, -1.0]);
                let bmin: [f32; 3] = ai_script_val_vec3(vals.get(2), [-1.0, -1.0, -1.0]);
                let bmax: [f32; 3] = ai_script_val_vec3(vals.get(3), [1.0, 1.0, 1.0]);
                Ok(ai_script_ray_aabb_hit(origin, dir, bmin, bmax))
            }
            AI_SCRIPT_FN_RESOLVE_CIRCLE => {
                let a: (f64, f64, f64, f64, f64) = (
                    num_at(0, 0.0),
                    num_at(1, 0.0),
                    num_at(2, 0.0),
                    num_at(3, 0.0),
                    num_at(4, 10.0),
                );
                let b: (f64, f64, f64, f64, f64) = (
                    num_at(5, 0.0),
                    num_at(6, 0.0),
                    num_at(7, 0.0),
                    num_at(8, 0.0),
                    num_at(9, 10.0),
                );
                Ok(ai_script_resolve_circle_collision(a, b, num_at(10, 0.9)))
            }
            AI_SCRIPT_FN_PARTICLE_BURST => {
                let Self { rng_state, .. } = self;
                Ok(ai_script_particle_burst(
                    rng_state,
                    (num_at(0, 0.0), num_at(1, 0.0)),
                    (num_at(2, 16.0).max(0.0) as usize).min(AI_SCRIPT_MAX_PARTICLES),
                    (num_at(3, 120.0), num_at(4, 0.65), num_at(5, 3.5)),
                    str_at(6),
                ))
            }
            AI_SCRIPT_FN_STEP_PARTICLES => {
                let arr: &[Value] = vals
                    .first()
                    .and_then(Value::as_array)
                    .map(Vec::as_slice)
                    .unwrap_or(&[]);
                Ok(ai_script_step_particles(
                    arr,
                    num_at(1, 1.0 / 60.0),
                    num_at(2, 240.0),
                    num_at(3, 0.98),
                ))
            }
            AI_SCRIPT_FN_DRAW_PARTICLES => {
                let Self { draw_commands, .. } = self;
                let arr: &[Value] = vals
                    .first()
                    .and_then(Value::as_array)
                    .map(Vec::as_slice)
                    .unwrap_or(&[]);
                ai_script_draw_particles(arr, draw_commands);
                Ok(Value::Null)
            }
            AI_SCRIPT_FN_IS_RTL => Ok(Value::Bool(I18nBundle::is_rtl_locale(&str_at(0)))),
            AI_SCRIPT_FN_PLURAL_CATEGORY => {
                let cat: PluralCategory =
                    I18nBundle::plural_category(&str_at(0), num_at(1, 0.0) as i64);
                let tok: &'static str = match cat {
                    PluralCategory::Zero => AI_SCRIPT_PLURAL_ZERO,
                    PluralCategory::One => AI_SCRIPT_PLURAL_ONE,
                    PluralCategory::Two => AI_SCRIPT_PLURAL_TWO,
                    PluralCategory::Few => AI_SCRIPT_PLURAL_FEW,
                    PluralCategory::Many => AI_SCRIPT_PLURAL_MANY,
                    PluralCategory::Other => AI_SCRIPT_PLURAL_OTHER,
                };
                Ok(Value::String(tok.to_string()))
            }
            AI_SCRIPT_FN_FORMAT_NUMBER => {
                let decimals: usize = (num_at(2, 0.0).max(0.0) as usize).min(6);
                Ok(Value::String(I18nBundle::format_number(
                    &str_at(0),
                    num_at(1, 0.0),
                    decimals,
                )))
            }
            AI_SCRIPT_FN_FORMAT_CURRENCY => Ok(Value::String(I18nBundle::format_currency(
                &str_at(0),
                num_at(1, 0.0),
                &str_at(2),
            ))),
            AI_SCRIPT_S3D_LINE => {
                let Self {
                    scene3d_commands, ..
                } = self;
                if scene3d_commands.len() < AI_SCRIPT_MAX_SCENE3D_CMDS {
                    if matches!(vals.first(), Some(Value::Array(_))) {
                        scene3d_commands.push(AiScene3dCmd::Line3d {
                            from: ai_script_val_vec3(vals.first(), [0.0, 0.0, 0.0]),
                            to: ai_script_val_vec3(vals.get(1), [0.0, 1.0, 0.0]),
                            color: str_at(2),
                            width: (num_at(3, 2.0) as f32).clamp(0.5, 12.0),
                        });
                    } else {
                        scene3d_commands.push(AiScene3dCmd::Line3d {
                            from: [
                                num_at(0, 0.0) as f32,
                                num_at(1, 0.0) as f32,
                                num_at(2, 0.0) as f32,
                            ],
                            to: [
                                num_at(3, 0.0) as f32,
                                num_at(4, 1.0) as f32,
                                num_at(5, 0.0) as f32,
                            ],
                            color: str_at(6),
                            width: (num_at(7, 2.0) as f32).clamp(0.5, 12.0),
                        });
                    }
                }
                Ok(Value::Null)
            }
            AI_SCRIPT_S3D_TEXT => {
                let Self {
                    scene3d_commands, ..
                } = self;
                if scene3d_commands.len() < AI_SCRIPT_MAX_SCENE3D_CMDS {
                    if matches!(vals.get(1), Some(Value::Array(_))) {
                        scene3d_commands.push(AiScene3dCmd::BillboardText {
                            text: str_at(0),
                            pos: ai_script_val_vec3(vals.get(1), [0.0, 0.0, 0.0]),
                            color: str_at(2),
                            size: (num_at(3, AI_SCRIPT_DEFAULT_TEXT_SIZE as f64) as f32)
                                .clamp(9.0, 48.0),
                        });
                    } else {
                        scene3d_commands.push(AiScene3dCmd::BillboardText {
                            pos: [
                                num_at(0, 0.0) as f32,
                                num_at(1, 0.0) as f32,
                                num_at(2, 0.0) as f32,
                            ],
                            text: str_at(3),
                            size: (num_at(4, AI_SCRIPT_DEFAULT_TEXT_SIZE as f64) as f32)
                                .clamp(9.0, 48.0),
                            color: str_at(5),
                        });
                    }
                }
                Ok(Value::Null)
            }
            _ => Ok(Value::Null),
        }
    }
}
