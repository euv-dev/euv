use super::*;

/// Human-readable diagnostic formatting for `WasmDynamicError`.
impl fmt::Display for WasmDynamicError {
    /// Formats a descriptive error string for logs and UI error boundaries.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Error variant reference.
    /// - `&mut Formatter<'_>` - Output formatter.
    ///
    /// # Returns
    ///
    /// - `fmt::Result` - Formatting result.
    fn fmt(&self, factor_val: &mut Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidUrl(url) => write!(factor_val, "invalid wasm URL: {url}"),
            Self::NetworkOffline(url) => write!(factor_val, "network offline while fetching {url}"),
            Self::HttpStatus { status, url } => {
                write!(factor_val, "HTTP {status} downloading {url}")
            }
            Self::Timeout { url, timeout_ms } => {
                write!(
                    factor_val,
                    "download timed out after {timeout_ms}ms for {url}"
                )
            }
            Self::Cancelled { request_id } => {
                write!(factor_val, "wasm request #{request_id} was cancelled")
            }
            Self::StaleResponse {
                request_id,
                active_request_id,
            } => write!(
                factor_val,
                "discarded stale wasm response #{request_id} (active #{active_request_id})"
            ),
            Self::BinaryTooLarge { actual, limit } => {
                write!(
                    factor_val,
                    "wasm binary {actual} bytes exceeds limit {limit}"
                )
            }
            Self::InvalidWasmBinary(msg) => write!(factor_val, "invalid wasm binary: {msg}"),
            Self::ChecksumMismatch { expected, actual } => {
                write!(
                    factor_val,
                    "wasm checksum mismatch: expected {expected:#018x}, got {actual:#018x}"
                )
            }
            Self::SignatureInvalid { expected, actual } => {
                write!(
                    factor_val,
                    "wasm signature invalid: expected {expected}, got {actual}"
                )
            }
            Self::AbiMismatch { expected, actual } => {
                write!(
                    factor_val,
                    "wasm ABI mismatch: host v{expected}, module v{actual}"
                )
            }
            Self::MissingExport(name) => {
                write!(factor_val, "wasm module missing required export `{name}`")
            }
            Self::VersionRegression { current, incoming } => {
                write!(
                    factor_val,
                    "wasm version regression blocked: active v{current}, incoming v{incoming}"
                )
            }
            Self::MemoryLimitExceeded { requested, limit } => {
                write!(
                    factor_val,
                    "wasm memory {requested} bytes exceeds limit {limit}"
                )
            }
            Self::MemoryOutOfBounds {
                addr,
                len,
                memory_size,
            } => write!(
                factor_val,
                "wasm memory out of bounds: [{addr}..+{len}] > {memory_size}"
            ),
            Self::OutOfFuel { limit } => {
                write!(
                    factor_val,
                    "wasm execution exceeded fuel budget ({limit} ops)"
                )
            }
            Self::ExecutionTrap(msg) => write!(factor_val, "wasm runtime trap: {msg}"),
            Self::InvalidUiPayload(msg) => {
                write!(factor_val, "invalid wasm native UI payload: {msg}")
            }
            Self::NoRollbackSnapshot => {
                write!(factor_val, "no prior verified wasm snapshot to roll back")
            }
        }
    }
}

/// Standard `Error` marker implementation for `WasmDynamicError`.
impl Error for WasmDynamicError {}

/// Safe production defaults for `WasmSandboxConfig`.
impl Default for WasmSandboxConfig {
    /// Returns balanced production sandbox ceilings (8 MiB binary, 4 MiB memory, 100k fuel, 2 retries, offline cache on).
    ///
    /// # Returns
    ///
    /// - `Self` - Default `WasmSandboxConfig`.
    fn default() -> Self {
        Self {
            max_binary_bytes: WASM_DEFAULT_MAX_BINARY_BYTES,
            max_memory_bytes: WASM_DEFAULT_MAX_MEMORY_BYTES,
            max_fuel: WASM_DEFAULT_MAX_FUEL,
            timeout_ms: WASM_DEFAULT_TIMEOUT_MS,
            max_retries: WASM_DEFAULT_MAX_RETRIES,
            allow_offline_cache: true,
            require_signature: false,
        }
    }
}

/// Scope key formatting and 3-tier constructor helpers for `WasmDynamicScope`.
impl WasmDynamicScope {
    /// Constructs a component-tier scope targeting `slot_id`.
    ///
    /// # Arguments
    ///
    /// - `S` - Target component slot identifier.
    ///
    /// # Returns
    ///
    /// - `Self` - Component-tier `WasmDynamicScope::Partial`.
    #[must_use]
    pub fn component<S>(slot_id: S) -> Self
    where
        S: Into<String>,
    {
        Self::Partial {
            slot_id: slot_id.into(),
        }
    }

    /// Constructs a page-tier scope targeting `route` (normalized with a leading `'/'`).
    ///
    /// # Arguments
    ///
    /// - `S` - Target route path (e.g. `"/settings"` or `"settings"`).
    ///
    /// # Returns
    ///
    /// - `Self` - Page-tier `WasmDynamicScope::Page`.
    #[must_use]
    pub fn page<S>(route: S) -> Self
    where
        S: Into<String>,
    {
        let raw: String = route.into();
        let trimmed: &str = raw.trim();
        let normalized: String = if trimmed.is_empty() {
            "/".to_string()
        } else if trimmed.starts_with('/') {
            trimmed.to_string()
        } else {
            format!("/{trimmed}")
        };
        Self::Page { route: normalized }
    }

    /// Constructs a full-application scope (`WasmDynamicScope::Global`).
    ///
    /// # Returns
    ///
    /// - `Self` - Full-app `WasmDynamicScope::Global`.
    #[must_use]
    pub fn full_app() -> Self {
        Self::Global
    }

    /// Returns the canonical 3-tier scope label (`"component"`, `"page"`, or `"app"`).
    ///
    /// # Arguments
    ///
    /// - `&Self` - Scope reference.
    ///
    /// # Returns
    ///
    /// - `&'static str` - Tier label string.
    #[must_use]
    pub fn tier_name(&self) -> &'static str {
        match self {
            Self::Partial { .. } => "component",
            Self::Page { .. } => "page",
            Self::Global => "app",
        }
    }

    /// Returns a stable unique registry key identifying this scope.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Scope reference.
    ///
    /// # Returns
    ///
    /// - `String` - Scope registry key.
    #[must_use]
    pub fn key(&self) -> String {
        match self {
            Self::Partial { slot_id } => format!("partial:{slot_id}"),
            Self::Page { route } => format!("page:{route}"),
            Self::Global => "global".to_string(),
        }
    }
}

/// Fluent builder helpers for `WasmDownloadRequest`.
impl WasmDownloadRequest {
    /// Creates a scoped component-slot `.wasm` download request.
    ///
    /// # Arguments
    ///
    /// - `String` - Source `.wasm` URL.
    /// - `String` - Target component slot ID.
    /// - `u64` - Release version number.
    ///
    /// # Returns
    ///
    /// - `Self` - Configured component download request.
    #[must_use]
    pub fn component(url: String, slot_id: String, version: u64) -> Self {
        Self::new(url, WasmDynamicScope::component(slot_id), version)
    }

    /// Creates a scoped partial-slot `.wasm` download request.
    ///
    /// # Arguments
    ///
    /// - `String` - Source `.wasm` URL.
    /// - `String` - Target partial slot ID.
    /// - `u64` - Release version number.
    ///
    /// # Returns
    ///
    /// - `Self` - Configured partial download request.
    #[must_use]
    pub fn partial(url: String, slot_id: String, version: u64) -> Self {
        Self::new(url, WasmDynamicScope::Partial { slot_id }, version)
    }

    /// Creates a scoped page-route `.wasm` download request.
    ///
    /// # Arguments
    ///
    /// - `String` - Source `.wasm` URL.
    /// - `String` - Target route path (e.g. `"/promo"`).
    /// - `u64` - Release version number.
    ///
    /// # Returns
    ///
    /// - `Self` - Configured page download request.
    #[must_use]
    pub fn page(url: String, route: String, version: u64) -> Self {
        Self::new(url, WasmDynamicScope::page(route), version)
    }

    /// Creates a global full-app `.wasm` download request.
    ///
    /// # Arguments
    ///
    /// - `String` - Source `.wasm` URL.
    /// - `u64` - Release version number.
    ///
    /// # Returns
    ///
    /// - `Self` - Configured global download request.
    #[must_use]
    pub fn global(url: String, version: u64) -> Self {
        Self::new(url, WasmDynamicScope::Global, version)
    }

    /// Creates a full-application `.wasm` download request (alias for `WasmDownloadRequest::global`).
    ///
    /// # Arguments
    ///
    /// - `String` - Source `.wasm` URL.
    /// - `u64` - Release version number.
    ///
    /// # Returns
    ///
    /// - `Self` - Configured full-app download request.
    #[must_use]
    pub fn full_app(url: String, version: u64) -> Self {
        Self::global(url, version)
    }

    /// Resolves the effective cache lookup key (`cache_key` if non-empty, otherwise `url`).
    ///
    /// # Arguments
    ///
    /// - `&Self` - Request reference.
    ///
    /// # Returns
    ///
    /// - `&str` - Effective cache key.
    #[must_use]
    pub fn resolved_cache_key(&self) -> &str {
        if self.get_cache_key().is_empty() {
            self.get_url().as_str()
        } else {
            self.get_cache_key().as_str()
        }
    }
}

/// Accessor helpers for `WasmExecutionOutput`.
impl WasmExecutionOutput {
    /// Returns the optional emitted partial `DynamicNodeSpec`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Execution output reference.
    ///
    /// # Returns
    ///
    /// - `Option<&DynamicNodeSpec>` - Emitted spec reference.
    #[must_use]
    pub fn emitted_spec(&self) -> Option<&DynamicNodeSpec> {
        let Self { emitted_spec, .. } = self;
        emitted_spec.as_ref()
    }

    /// Returns the optional emitted global `DynamicUpdateBundle`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Execution output reference.
    ///
    /// # Returns
    ///
    /// - `Option<&DynamicUpdateBundle>` - Emitted bundle reference.
    #[must_use]
    pub fn emitted_bundle(&self) -> Option<&DynamicUpdateBundle> {
        let Self { emitted_bundle, .. } = self;
        emitted_bundle.as_ref()
    }
}

/// Accessor helpers for `WasmMountedSnapshot`.
impl WasmMountedSnapshot {
    /// Returns the mounted partial spec if present.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Snapshot reference.
    ///
    /// # Returns
    ///
    /// - `Option<&DynamicNodeSpec>` - Mounted spec reference.
    #[must_use]
    pub fn spec_ref(&self) -> Option<&DynamicNodeSpec> {
        let Self { spec, .. } = self;
        spec.as_ref()
    }

    /// Returns the mounted global bundle if present.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Snapshot reference.
    ///
    /// # Returns
    ///
    /// - `Option<&DynamicUpdateBundle>` - Mounted bundle reference.
    #[must_use]
    pub fn bundle_ref(&self) -> Option<&DynamicUpdateBundle> {
        let Self { bundle, .. } = self;
        bundle.as_ref()
    }
}

/// Spec-compliant WebAssembly binary encoder methods for `WasmModuleBuilder`.
impl WasmModuleBuilder {
    /// Starts building a partial-slot `.wasm` module emitting `spec` through `env::euv_emit_ui`.
    ///
    /// # Arguments
    ///
    /// - `&DynamicNodeSpec` - Primary native UI subtree specification.
    ///
    /// # Returns
    ///
    /// - `Self` - Configured `.wasm` builder.
    #[must_use]
    pub fn partial_spec(spec: &DynamicNodeSpec) -> Self {
        let json: String = to_string(spec).unwrap_or_else(|_| "{}".to_string());
        Self {
            abi_version: WASM_ABI_VERSION,
            export_render: true,
            is_global_bundle: false,
            ui_payload_json: json,
            alt_ui_payload_json: String::new(),
            log_message: String::new(),
            fault: WasmFaultKind::None,
            custom_meta: Vec::new(),
        }
    }

    /// Starts building a global full-app `.wasm` module emitting `bundle` through `env::euv_emit_bundle`.
    ///
    /// # Arguments
    ///
    /// - `&DynamicUpdateBundle` - Full-app dynamic bundle specification.
    ///
    /// # Returns
    ///
    /// - `Self` - Configured global `.wasm` builder.
    #[must_use]
    pub fn global_bundle(bundle: &DynamicUpdateBundle) -> Self {
        let json: String = to_string(bundle).unwrap_or_else(|_| "{}".to_string());
        Self {
            abi_version: WASM_ABI_VERSION,
            export_render: true,
            is_global_bundle: true,
            ui_payload_json: json,
            alt_ui_payload_json: String::new(),
            log_message: String::new(),
            fault: WasmFaultKind::None,
            custom_meta: Vec::new(),
        }
    }

    /// Attaches an alternate interactive UI spec rendered whenever `euv_render(state)` receives a non-zero state.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source builder.
    /// - `&DynamicNodeSpec` - Alternate interactive state UI spec.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated builder.
    #[must_use]
    pub fn with_alt_spec(mut self, alt: &DynamicNodeSpec) -> Self {
        let json: String = to_string(alt).unwrap_or_else(|_| "{}".to_string());
        self.set_alt_ui_payload_json(json);
        self
    }

    /// Attaches an alternate global `DynamicUpdateBundle` JSON payload emitted when `euv_on_event` toggles state.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source builder.
    /// - `&DynamicUpdateBundle` - Alternate global bundle for odd state ticks.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated builder.
    #[must_use]
    pub fn with_alt_bundle(mut self, bundle: &DynamicUpdateBundle) -> Self {
        let json: String = bundle.to_json().unwrap_or_default();
        self.set_alt_ui_payload_json(json);
        self
    }

    /// Omits the `euv_render` export (used to test missing export rejection).
    ///
    /// # Arguments
    ///
    /// - `Self` - Source builder.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated builder.
    #[must_use]
    pub fn without_render_export(mut self) -> Self {
        self.set_export_render(false);
        self
    }

    /// Appends a WebAssembly section with length prefix into `out`.
    ///
    /// # Arguments
    ///
    /// - `&mut Vec<u8>` - Destination binary stream.
    /// - `u8` - WASM section ID.
    /// - `&[u8]` - Encoded section payload bytes.
    fn push_section(out: &mut Vec<u8>, sec_id: u8, payload: &[u8]) {
        out.push(sec_id);
        write_uleb128(out, payload.len() as u32);
        out.extend_from_slice(payload);
    }

    /// Encodes a UTF-8 WASM identifier name into `out`.
    ///
    /// # Arguments
    ///
    /// - `&mut Vec<u8>` - Destination byte vector.
    /// - `&str` - Identifier text.
    fn push_name(out: &mut Vec<u8>, name: &str) {
        write_uleb128(out, name.len() as u32);
        out.extend_from_slice(name.as_bytes());
    }

    /// Emits a complete spec-compliant executable `.wasm` binary buffer.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Configured builder.
    ///
    /// # Returns
    ///
    /// - `Vec<u8>` - Valid WebAssembly MVP binary bytes (`\0asm\x01\0\0\0...`).
    #[must_use]
    pub fn build(&self) -> Vec<u8> {
        let mut out: Vec<u8> = Vec::with_capacity(512);
        out.extend_from_slice(WASM_BINARY_MAGIC);
        out.extend_from_slice(WASM_BINARY_VERSION);
        let mut type_sec: Vec<u8> = Vec::new();
        write_uleb128(&mut type_sec, 3);
        type_sec.extend_from_slice(&[WASM_FUNCTYPE_TAG, 2, WASM_VALTYPE_I32, WASM_VALTYPE_I32, 0]);
        type_sec.extend_from_slice(&[WASM_FUNCTYPE_TAG, 1, WASM_VALTYPE_I32, 1, WASM_VALTYPE_I32]);
        type_sec.extend_from_slice(&[WASM_FUNCTYPE_TAG, 0, 1, WASM_VALTYPE_I32]);
        Self::push_section(&mut out, WASM_SEC_TYPE, &type_sec);
        let mut imp_sec: Vec<u8> = Vec::new();
        write_uleb128(&mut imp_sec, 2);
        let emit_name: &str = if self.get_is_global_bundle() {
            WASM_IMPORT_EMIT_BUNDLE
        } else {
            WASM_IMPORT_EMIT_UI
        };
        Self::push_name(&mut imp_sec, WASM_IMPORT_MODULE_ENV);
        Self::push_name(&mut imp_sec, emit_name);
        imp_sec.push(0x00);
        write_uleb128(&mut imp_sec, 0);
        Self::push_name(&mut imp_sec, WASM_IMPORT_MODULE_ENV);
        Self::push_name(&mut imp_sec, WASM_IMPORT_LOG);
        imp_sec.push(0x00);
        write_uleb128(&mut imp_sec, 0);
        Self::push_section(&mut out, WASM_SEC_IMPORT, &imp_sec);
        let mut func_sec: Vec<u8> = Vec::new();
        write_uleb128(&mut func_sec, 3);
        write_uleb128(&mut func_sec, 1);
        write_uleb128(&mut func_sec, 1);
        write_uleb128(&mut func_sec, 2);
        Self::push_section(&mut out, WASM_SEC_FUNCTION, &func_sec);
        let payload1: &[u8] = self.get_ui_payload_json().as_bytes();
        let payload2: &[u8] = self.get_alt_ui_payload_json().as_bytes();
        let log_bytes: &[u8] = self.get_log_message().as_bytes();
        let ptr1: i32 = 256;
        let ptr2: i32 = ptr1 + (payload1.len() as i32) + 16;
        let ptr_log: i32 = ptr2 + (payload2.len() as i32) + 16;
        let total_mem_needed: usize = (ptr_log as usize) + log_bytes.len() + 256;
        let min_pages: u32 = ((total_mem_needed / WASM_PAGE_BYTES) as u32) + 1;
        let mut mem_sec: Vec<u8> = Vec::new();
        write_uleb128(&mut mem_sec, 1);
        mem_sec.push(0x00);
        write_uleb128(&mut mem_sec, min_pages);
        Self::push_section(&mut out, WASM_SEC_MEMORY, &mem_sec);
        let mut exp_sec: Vec<u8> = Vec::new();
        let exp_count: u32 = if self.get_export_render() { 3 } else { 2 };
        write_uleb128(&mut exp_sec, exp_count);
        if self.get_export_render() {
            Self::push_name(&mut exp_sec, WASM_EXPORT_RENDER);
            exp_sec.push(0x00);
            write_uleb128(&mut exp_sec, 2);
        }
        Self::push_name(&mut exp_sec, WASM_EXPORT_ON_EVENT);
        exp_sec.push(0x00);
        write_uleb128(&mut exp_sec, 3);
        Self::push_name(&mut exp_sec, WASM_EXPORT_ABI);
        exp_sec.push(0x00);
        write_uleb128(&mut exp_sec, 4);
        Self::push_section(&mut out, WASM_SEC_EXPORT, &exp_sec);
        let mut render_body: Vec<u8> = vec![0x00];
        match self.get_fault() {
            WasmFaultKind::InfiniteLoopOutOfFuel => {
                render_body.push(OP_LOOP);
                render_body.push(0x40);
                render_body.push(OP_BR);
                write_uleb128(&mut render_body, 0);
                render_body.push(OP_END);
                render_body.push(OP_I32_CONST);
                write_sleb128(&mut render_body, 0);
                render_body.push(OP_END);
            }
            WasmFaultKind::ExecutionTrap => {
                render_body.push(OP_UNREACHABLE);
                render_body.push(OP_END);
            }
            _ => {
                if !payload2.is_empty() {
                    render_body.push(OP_LOCAL_GET);
                    write_uleb128(&mut render_body, 0);
                    render_body.push(OP_IF);
                    render_body.push(0x40);
                    render_body.push(OP_I32_CONST);
                    write_sleb128(&mut render_body, ptr2);
                    render_body.push(OP_I32_CONST);
                    write_sleb128(&mut render_body, payload2.len() as i32);
                    render_body.push(OP_CALL);
                    write_uleb128(&mut render_body, 0);
                    render_body.push(OP_ELSE);
                    render_body.push(OP_I32_CONST);
                    write_sleb128(&mut render_body, ptr1);
                    render_body.push(OP_I32_CONST);
                    write_sleb128(&mut render_body, payload1.len() as i32);
                    render_body.push(OP_CALL);
                    write_uleb128(&mut render_body, 0);
                    render_body.push(OP_END);
                } else {
                    render_body.push(OP_I32_CONST);
                    write_sleb128(&mut render_body, ptr1);
                    render_body.push(OP_I32_CONST);
                    write_sleb128(&mut render_body, payload1.len() as i32);
                    render_body.push(OP_CALL);
                    write_uleb128(&mut render_body, 0);
                }
                if !log_bytes.is_empty() {
                    render_body.push(OP_I32_CONST);
                    write_sleb128(&mut render_body, ptr_log);
                    render_body.push(OP_I32_CONST);
                    write_sleb128(&mut render_body, log_bytes.len() as i32);
                    render_body.push(OP_CALL);
                    write_uleb128(&mut render_body, 1);
                }
                render_body.push(OP_I32_CONST);
                write_sleb128(&mut render_body, 1);
                render_body.push(OP_END);
            }
        }
        let mut event_body: Vec<u8> = vec![0x00];
        event_body.push(OP_LOCAL_GET);
        write_uleb128(&mut event_body, 0);
        event_body.push(OP_I32_CONST);
        write_sleb128(&mut event_body, 1);
        event_body.push(OP_I32_ADD);
        event_body.push(OP_END);
        let mut abi_body: Vec<u8> = vec![0x00];
        abi_body.push(OP_I32_CONST);
        write_sleb128(&mut abi_body, self.get_abi_version() as i32);
        abi_body.push(OP_END);
        let mut code_sec: Vec<u8> = Vec::new();
        write_uleb128(&mut code_sec, 3);
        for body in [&render_body, &event_body, &abi_body] {
            write_uleb128(&mut code_sec, body.len() as u32);
            code_sec.extend_from_slice(body);
        }
        Self::push_section(&mut out, WASM_SEC_CODE, &code_sec);
        let mut data_sec: Vec<u8> = Vec::new();
        let mut seg_count: u32 = 1;
        if !payload2.is_empty() {
            seg_count += 1;
        }
        if !log_bytes.is_empty() {
            seg_count += 1;
        }
        write_uleb128(&mut data_sec, seg_count);
        Self::push_data_segment(&mut data_sec, ptr1, payload1);
        if !payload2.is_empty() {
            Self::push_data_segment(&mut data_sec, ptr2, payload2);
        }
        if !log_bytes.is_empty() {
            Self::push_data_segment(&mut data_sec, ptr_log, log_bytes);
        }
        Self::push_section(&mut out, WASM_SEC_DATA, &data_sec);
        if !self.get_custom_meta().is_empty() {
            let mut custom_sec: Vec<u8> = Vec::new();
            Self::push_name(&mut custom_sec, WASM_CUSTOM_META_SECTION);
            custom_sec.extend_from_slice(self.get_custom_meta().as_slice());
            Self::push_section(&mut out, WASM_SEC_CUSTOM, &custom_sec);
        }
        out
    }

    /// Appends one active WASM linear memory data segment into `out`.
    ///
    /// # Arguments
    ///
    /// - `&mut Vec<u8>` - Data section accumulator.
    /// - `i32` - Linear memory base offset.
    /// - `&[u8]` - Data bytes to initialize.
    fn push_data_segment(out: &mut Vec<u8>, offset: i32, data: &[u8]) {
        write_uleb128(out, 0);
        out.push(OP_I32_CONST);
        write_sleb128(out, offset);
        out.push(OP_END);
        write_uleb128(out, data.len() as u32);
        out.extend_from_slice(data);
    }
}

/// Registry management methods for `RegistryWasmFetcher`.
impl RegistryWasmFetcher {
    /// Registers a `.wasm` payload under `url` with an ETag and optional fault behavior.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Registry fetcher reference.
    /// - `String` - Target bundle URL.
    /// - `Vec<u8>` - Raw `.wasm` bytes.
    /// - `String` - ETag identifier.
    /// - `WasmFaultKind` - Fault mode (`WasmFaultKind::None` for healthy delivery).
    pub fn register(&self, url: String, bytes: Vec<u8>, etag: String, fault: WasmFaultKind) {
        let Self { records, .. } = self;
        if let Ok(mut guard) = records.try_borrow_mut() {
            let _: Option<RegistryWasmRecord> =
                guard.insert(url, RegistryWasmRecord::new(bytes, etag, fault));
        }
    }

    /// Toggles simulated global network offline state.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Registry fetcher reference.
    /// - `bool` - When `true`, all fetch calls return `NetworkOffline`.
    pub fn set_offline(&self, is_offline: bool) {
        let Self { offline, .. } = self;
        if let Ok(mut guard) = offline.try_borrow_mut() {
            *guard = is_offline;
        }
    }

    /// Returns whether simulated offline mode is currently enabled.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Registry fetcher reference.
    ///
    /// # Returns
    ///
    /// - `bool` - Offline flag.
    #[must_use]
    pub fn is_offline(&self) -> bool {
        let Self { offline, .. } = self;
        offline
            .try_borrow()
            .map(|green_val: Ref<'_, bool>| *green_val)
            .unwrap_or(false)
    }
}

/// `WasmFetcher` implementation serving verified `.wasm` payloads and deterministic fault cases across all target platforms.
impl WasmFetcher for RegistryWasmFetcher {
    /// Fetches a registered `.wasm` module with realistic chunked progress notifications and fault injection.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Registry fetcher reference.
    /// - `&WasmDownloadRequest` - Download request.
    /// - `u32` - Retry attempt number.
    /// - `&mut dyn FnMut(u64, u64)` - Streaming progress callback.
    ///
    /// # Returns
    ///
    /// - `Result<WasmFetchedPayload, WasmDynamicError>` - Downloaded payload or injected transport error.
    fn fetch(
        &self,
        request: &WasmDownloadRequest,
        attempt: u32,
        on_progress: &mut dyn FnMut(u64, u64),
    ) -> Result<WasmFetchedPayload, WasmDynamicError> {
        if self.is_offline() {
            return Err(WasmDynamicError::NetworkOffline(request.get_url().clone()));
        }
        let url_str: &str = request.get_url().as_str();
        if url_str.starts_with(WASM_SCHEME_HTTP) || url_str.starts_with(WASM_SCHEME_FILE) {
            return HttpWasmFetcher::default().fetch(request, attempt, on_progress);
        }
        let Self { records, .. } = self;
        let rec_opt: Result<(Vec<u8>, String, WasmFaultKind), WasmDynamicError> = {
            let guard: Ref<'_, HashMap<String, RegistryWasmRecord>> = records
                .try_borrow()
                .map_err(|_| WasmDynamicError::HttpStatus {
                    status: 404,
                    url: request.get_url().clone(),
                })?;
            let rec: &RegistryWasmRecord =
                guard
                    .get(request.get_url())
                    .ok_or_else(|| WasmDynamicError::HttpStatus {
                        status: 404,
                        url: request.get_url().clone(),
                    })?;
            match rec.get_fault() {
                WasmFaultKind::NetworkOffline => {
                    return Err(WasmDynamicError::NetworkOffline(request.get_url().clone()));
                }
                WasmFaultKind::TimeoutOnceThenSucceed if attempt == 0 => {
                    return Err(WasmDynamicError::Timeout {
                        url: request.get_url().clone(),
                        timeout_ms: WASM_DEFAULT_TIMEOUT_MS,
                    });
                }
                WasmFaultKind::Http500 => {
                    return Err(WasmDynamicError::HttpStatus {
                        status: 500,
                        url: request.get_url().clone(),
                    });
                }
                fault => Ok((rec.get_bytes().clone(), rec.get_etag().clone(), fault)),
            }
        };
        let (mut bytes, etag, fault): (Vec<u8>, String, WasmFaultKind) = rec_opt?;
        if fault == WasmFaultKind::TamperedChecksum && !bytes.is_empty() {
            let last_idx: usize = bytes.len() - 1;
            bytes[last_idx] ^= 0xFF;
        }
        let total: u64 = bytes.len() as u64;
        on_progress(total / 2, total);
        on_progress(total, total);
        let mut payload: WasmFetchedPayload = WasmFetchedPayload::new(bytes);
        payload.set_etag(etag);
        Ok(payload)
    }
}

/// Pure-std `http://` and `file://` transport implementation for `HttpWasmFetcher`.
impl WasmFetcher for HttpWasmFetcher {
    /// Downloads a `.wasm` binary over real TCP HTTP or local `file://` path with socket timeout and progress streaming.
    ///
    /// # Arguments
    ///
    /// - `&Self` - HTTP fetcher reference.
    /// - `&WasmDownloadRequest` - Target download descriptor.
    /// - `u32` - Retry attempt counter.
    /// - `&mut dyn FnMut(u64, u64)` - Byte progress callback.
    ///
    /// # Returns
    ///
    /// - `Result<WasmFetchedPayload, WasmDynamicError>` - Downloaded bytes or typed transport error.
    fn fetch(
        &self,
        request: &WasmDownloadRequest,
        _attempt: u32,
        on_progress: &mut dyn FnMut(u64, u64),
    ) -> Result<WasmFetchedPayload, WasmDynamicError> {
        let url: &str = request.get_url().as_str();
        #[cfg(not(target_arch = "wasm32"))]
        {
            if let Some(path) = url.strip_prefix(WASM_SCHEME_FILE) {
                let bytes: Vec<u8> = fs::read(path).map_err(|_| WasmDynamicError::HttpStatus {
                    status: 404,
                    url: url.to_string(),
                })?;
                let total: u64 = bytes.len() as u64;
                on_progress(total, total);
                return Ok(WasmFetchedPayload::new(bytes));
            }
            if let Some(rest) = url.strip_prefix(WASM_SCHEME_HTTP) {
                let (host_port, req_path): (&str, String) = match rest.find('/') {
                    Some(idx) => (&rest[..idx], rest[idx..].to_string()),
                    None => (rest, "/".to_string()),
                };
                let connect_target: String = if host_port.contains(':') {
                    host_port.to_string()
                } else {
                    format!("{host_port}:80")
                };
                let timeout_ms: u64 = self.get_timeout_ms().max(1_000);
                let dur: Duration = Duration::from_millis(timeout_ms);
                let addr: SocketAddr = match connect_target.to_socket_addrs() {
                    Ok(mut it) => it.next(),
                    Err(_) => None,
                }
                .ok_or_else(|| WasmDynamicError::NetworkOffline(url.to_string()))?;
                let mut stream: TcpStream =
                    TcpStream::connect_timeout(&addr, dur).map_err(|_| {
                        WasmDynamicError::Timeout {
                            url: url.to_string(),
                            timeout_ms,
                        }
                    })?;
                let _: Result<(), io::Error> = stream.set_read_timeout(Some(dur));
                let _: Result<(), io::Error> = stream.set_write_timeout(Some(dur));
                let req_str: String = format!(
                    "GET {req_path} HTTP/1.1\r\nHost: {host_port}\r\nConnection: close\r\nAccept: application/wasm\r\n\r\n"
                );
                stream
                    .write_all(req_str.as_bytes())
                    .map_err(|_| WasmDynamicError::NetworkOffline(url.to_string()))?;
                let mut raw: Vec<u8> = Vec::new();
                let mut chunk: [u8; 4096] = [0; 4096];
                loop {
                    match stream.read(&mut chunk) {
                        Ok(0) => break,
                        Ok(item_count) => {
                            raw.extend_from_slice(&chunk[..item_count]);
                            on_progress(raw.len() as u64, 0);
                        }
                        Err(_) => {
                            return Err(WasmDynamicError::Timeout {
                                url: url.to_string(),
                                timeout_ms,
                            });
                        }
                    }
                }
                let sep_pos: usize = raw
                    .windows(4)
                    .position(|width_val: &[u8]| width_val == b"\r\n\r\n")
                    .ok_or_else(|| {
                        WasmDynamicError::InvalidWasmBinary("malformed HTTP response".to_string())
                    })?;
                let header_str: &str = from_utf8(&raw[..sep_pos]).unwrap_or("");
                let status_code: u16 = header_str
                    .lines()
                    .next()
                    .and_then(|line: &str| line.split_whitespace().nth(1))
                    .and_then(|code: &str| code.parse::<u16>().ok())
                    .unwrap_or(500);
                if !(200..300).contains(&status_code) {
                    return Err(WasmDynamicError::HttpStatus {
                        status: status_code,
                        url: url.to_string(),
                    });
                }
                let body: Vec<u8> = raw[sep_pos + 4..].to_vec();
                on_progress(body.len() as u64, body.len() as u64);
                return Ok(WasmFetchedPayload::new(body));
            }
            Err(WasmDynamicError::InvalidUrl(url.to_string()))
        }
        #[cfg(target_arch = "wasm32")]
        {
            let _: &mut dyn FnMut(u64, u64) = on_progress;
            Err(WasmDynamicError::NetworkOffline(url.to_string()))
        }
    }
}

/// Complete partial & global dynamic `.wasm` lifecycle orchestration for `WasmDynamicManager`.
impl WasmDynamicManager {
    /// Creates a `WasmDynamicManager` bound to `hub` and `fetcher` with `config`.
    ///
    /// # Arguments
    ///
    /// - `DynamicUpdateHub` - Target native scene dynamic update hub.
    /// - `Rc<dyn WasmFetcher>` - Transport fetcher for `.wasm` downloads.
    /// - `WasmSandboxConfig` - Sandbox limits and retry/cache configuration.
    ///
    /// # Returns
    ///
    /// - `Self` - Initialized dynamic WASM manager.
    #[must_use]
    pub fn new(
        hub: DynamicUpdateHub,
        fetcher: Rc<dyn WasmFetcher>,
        config: WasmSandboxConfig,
    ) -> Self {
        Self {
            inner: Rc::new(RefCell::new(WasmDynamicManagerState {
                hub,
                fetcher,
                config,
                next_request_id: 0,
                active_request_ids: HashMap::new(),
                cache: HashMap::new(),
                parsed_cache: HashMap::new(),
                partial_stacks: HashMap::new(),
                page_stacks: HashMap::new(),
                global_stack: Vec::new(),
                load_states: HashMap::new(),
                global_version: 0,
                telemetry: WasmDynamicTelemetry::default(),
                last_logs: Vec::new(),
                next_change_listener_id: 1,
                change_listeners: Vec::new(),
            })),
            extensions: Rc::new(RefCell::new(HashMap::new())),
        }
    }

    /// Returns the current `WasmLoadState` snapshot for `scope`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Manager reference.
    /// - `&WasmDynamicScope` - Target partial slot, page, or global scope.
    ///
    /// # Returns
    ///
    /// - `WasmLoadState` - Current lifecycle state (`Idle` when untouched).
    #[must_use]
    pub fn load_state(&self, scope: &WasmDynamicScope) -> WasmLoadState {
        let key: String = scope.key();
        let Self { inner, .. } = self;
        inner
            .try_borrow()
            .ok()
            .and_then(|guard: Ref<'_, WasmDynamicManagerState>| {
                guard.load_states.get(&key).cloned()
            })
            .unwrap_or(WasmLoadState::Idle)
    }

    /// Returns the active global WASM version (`0` = built-in native shell).
    ///
    /// # Arguments
    ///
    /// - `&Self` - Manager reference.
    ///
    /// # Returns
    ///
    /// - `u64` - Active global WASM version.
    #[must_use]
    pub fn global_version(&self) -> u64 {
        let Self { inner, .. } = self;
        inner
            .try_borrow()
            .map(|guard: Ref<'_, WasmDynamicManagerState>| guard.global_version)
            .unwrap_or(0)
    }

    /// Returns a snapshot of cumulative `WasmDynamicTelemetry` counters.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Manager reference.
    ///
    /// # Returns
    ///
    /// - `WasmDynamicTelemetry` - Current telemetry snapshot.
    #[must_use]
    pub fn telemetry_snapshot(&self) -> WasmDynamicTelemetry {
        let Self { inner, .. } = self;
        inner
            .try_borrow()
            .map(|guard: Ref<'_, WasmDynamicManagerState>| guard.telemetry)
            .unwrap_or_default()
    }

    /// Returns a cloned snapshot of diagnostic logs from the last executed WASM module.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Manager reference.
    ///
    /// # Returns
    ///
    /// - `Vec<String>` - Diagnostic log lines.
    #[must_use]
    pub fn last_logs_snapshot(&self) -> Vec<String> {
        let Self { inner, .. } = self;
        inner
            .try_borrow()
            .map(|guard: Ref<'_, WasmDynamicManagerState>| guard.last_logs.clone())
            .unwrap_or_default()
    }

    /// Registers an imperative listener invoked whenever scope state, global version, telemetry, or logs update.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Manager reference.
    /// - `CallbackFn` - Listener receiving `&WasmManagerChange`.
    ///
    /// # Returns
    ///
    /// - `u64` - Listener identifier accepted by `off_change`.
    pub fn on_change<CallbackFn>(&self, listener: CallbackFn) -> u64
    where
        CallbackFn: Fn(&WasmManagerChange) + 'static,
    {
        let cb: WasmManagerChangeCallback = Rc::new(listener);
        let Self { inner, .. } = self;
        if let Ok(mut guard) = inner.try_borrow_mut() {
            let id: u64 = guard.next_change_listener_id;
            guard.next_change_listener_id = guard.next_change_listener_id.saturating_add(1).max(1);
            guard.change_listeners.push((id, cb));
            return id;
        }
        0
    }

    /// Unregisters a previously registered `on_change` listener by identifier.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Manager reference.
    /// - `u64` - Listener identifier returned by `on_change`.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when a matching listener was removed.
    pub fn off_change(&self, listener_id: u64) -> bool {
        let Self { inner, .. } = self;
        if let Ok(mut guard) = inner.try_borrow_mut() {
            let before: usize = guard.change_listeners.len();
            guard
                .change_listeners
                .retain(|(id, _): &(u64, WasmManagerChangeCallback)| *id != listener_id);
            return guard.change_listeners.len() < before;
        }
        false
    }

    /// Retrieves or lazily initializes a typed per-manager extension without borrowing `inner` across `init`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Manager reference.
    /// - `CallbackFn` - Initializer invoked once if no extension of type `ExtType` is attached yet.
    ///
    /// # Returns
    ///
    /// - `Rc<ExtType>` - Shared handle to the attached typed extension.
    #[must_use]
    pub fn get_or_init_extension<ExtType, CallbackFn>(&self, init: CallbackFn) -> Rc<ExtType>
    where
        ExtType: 'static,
        CallbackFn: FnOnce() -> ExtType,
    {
        let Self { extensions, .. } = self;
        let type_id: TypeId = TypeId::of::<ExtType>();
        let existing: Option<Rc<ExtType>> =
            extensions
                .try_borrow()
                .ok()
                .and_then(|map: Ref<'_, HashMap<TypeId, Rc<dyn Any>>>| {
                    map.get(&type_id)
                        .and_then(|entry: &Rc<dyn Any>| Rc::clone(entry).downcast::<ExtType>().ok())
                });
        if let Some(found) = existing {
            return found;
        }
        let created: Rc<ExtType> = Rc::new(init());
        if let Ok(mut map) = extensions.try_borrow_mut() {
            if let Some(raced) = map
                .get(&type_id)
                .and_then(|entry: &Rc<dyn Any>| Rc::clone(entry).downcast::<ExtType>().ok())
            {
                return raced;
            }
            let cloned: Rc<ExtType> = Rc::clone(&created);
            let erased: Rc<dyn Any> = cloned;
            let _: Option<Rc<dyn Any>> = map.insert(type_id, erased);
        }
        created
    }

    /// Returns `true` when at least one `on_change` listener is registered on this manager.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Manager reference.
    ///
    /// # Returns
    ///
    /// - `bool` - Whether progress notifications have listeners.
    #[must_use]
    fn has_change_listeners(&self) -> bool {
        let Self { inner, .. } = self;
        inner
            .try_borrow()
            .map(|guard: Ref<'_, WasmDynamicManagerState>| !guard.change_listeners.is_empty())
            .unwrap_or(false)
    }

    /// Emits `changes` to all registered `on_change` listeners outside any state borrow inside a coalesced update batch.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Manager reference.
    /// - `&[WasmManagerChange]` - Ordered change events.
    fn notify_changes(&self, changes: &[WasmManagerChange]) {
        if changes.is_empty() {
            return;
        }
        let listeners: Vec<WasmManagerChangeCallback> = {
            let Self { inner, .. } = self;
            inner
                .try_borrow()
                .map(|guard: Ref<'_, WasmDynamicManagerState>| {
                    guard
                        .change_listeners
                        .iter()
                        .map(|(_, cb): &(u64, WasmManagerChangeCallback)| Rc::clone(cb))
                        .collect()
                })
                .unwrap_or_default()
        };
        if listeners.is_empty() {
            return;
        }
        core_batch_updates(|| {
            for change in changes.iter() {
                for listener in listeners.iter() {
                    listener(change);
                }
            }
        });
    }

    /// Stores `state` for `scope_key` and notifies listeners when updated.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Manager reference.
    /// - `&str` - Canonical scope key.
    /// - `WasmLoadState` - Next load state.
    fn set_scope_state(&self, scope_key: &str, state: WasmLoadState) {
        let Self { inner, .. } = self;
        let notify_state: Option<WasmLoadState> = if let Ok(mut guard) = inner.try_borrow_mut() {
            if guard.change_listeners.is_empty() {
                if let Some(slot) = guard.load_states.get_mut(scope_key) {
                    *slot = state;
                } else {
                    let _: Option<WasmLoadState> =
                        guard.load_states.insert(scope_key.to_string(), state);
                }
                None
            } else {
                let stored: WasmLoadState = state.clone();
                if let Some(slot) = guard.load_states.get_mut(scope_key) {
                    *slot = stored;
                } else {
                    let _: Option<WasmLoadState> =
                        guard.load_states.insert(scope_key.to_string(), stored);
                }
                Some(state)
            }
        } else {
            None
        };
        if let Some(state_val) = notify_state {
            let changes: [WasmManagerChange; 1] = [WasmManagerChange::ScopeState {
                scope_key: scope_key.to_string(),
                state: state_val,
            }];
            self.notify_changes(&changes);
        }
    }

    /// Updates `telemetry` in place via `mutator` and notifies listeners outside the state borrow.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Manager reference.
    /// - `CallbackFn` - Closure updating `&mut WasmDynamicTelemetry`.
    fn mutate_telemetry<CallbackFn>(&self, mutator: CallbackFn)
    where
        CallbackFn: FnOnce(&mut WasmDynamicTelemetry),
    {
        let updated: Option<WasmDynamicTelemetry> = {
            let Self { inner, .. } = self;
            inner.try_borrow_mut().ok().and_then(
                |mut guard: RefMut<'_, WasmDynamicManagerState>| {
                    mutator(&mut guard.telemetry);
                    if guard.change_listeners.is_empty() {
                        None
                    } else {
                        Some(guard.telemetry)
                    }
                },
            )
        };
        if let Some(tel) = updated {
            let changes: [WasmManagerChange; 1] = [WasmManagerChange::Telemetry(tel)];
            self.notify_changes(&changes);
        }
    }

    /// Returns the number of verified cached `.wasm` entries.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Manager reference.
    ///
    /// # Returns
    ///
    /// - `usize` - Cached module count.
    #[must_use]
    pub fn cache_len(&self) -> usize {
        let Self { inner, .. } = self;
        inner
            .try_borrow()
            .map(|green_val: Ref<'_, WasmDynamicManagerState>| green_val.cache.len())
            .unwrap_or(0)
    }

    /// Cancels any active request for `scope`, advancing its generation ID so stale responses are discarded.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Manager reference.
    /// - `&WasmDynamicScope` - Scope to cancel.
    ///
    /// # Returns
    ///
    /// - `u64` - Newly allocated cancellation generation ID.
    pub fn cancel_scope(&self, scope: &WasmDynamicScope) -> u64 {
        let key: String = scope.key();
        let Self { inner, .. } = self;
        let next_id: u64 = if let Ok(mut guard) = inner.try_borrow_mut() {
            guard.next_request_id = guard.next_request_id.saturating_add(1);
            let id: u64 = guard.next_request_id;
            let _: Option<u64> = guard.active_request_ids.insert(key.clone(), id);
            id
        } else {
            0
        };
        self.set_scope_state(
            &key,
            WasmLoadState::Failed(WasmDynamicError::Cancelled {
                request_id: next_id,
            }),
        );
        next_id
    }

    /// Downloads, verifies, compiles, executes in sandbox, and natively mounts a partial or global `.wasm` module.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Manager reference.
    /// - `WasmDownloadRequest` - Target URL, scope, version, checksum, and signature policy.
    /// - `&str` - Signing key used when verifying `expected_signature`.
    ///
    /// # Returns
    ///
    /// - `Result<u64, WasmDynamicError>` - Mounted version number on success, or typed error (with automatic global LKG rollback).
    pub fn load_and_mount(
        &self,
        request: WasmDownloadRequest,
        signing_key: &str,
    ) -> Result<u64, WasmDynamicError> {
        let url_str: &str = request.get_url().trim();
        let valid_scheme: bool = url_str.starts_with("https://")
            || url_str.starts_with(WASM_SCHEME_HTTP)
            || url_str.starts_with("euv-cdn://")
            || url_str.starts_with(WASM_SCHEME_FILE);
        if url_str.is_empty() || !valid_scheme {
            let err: WasmDynamicError = WasmDynamicError::InvalidUrl(request.get_url().clone());
            self.record_failure(request.get_scope(), &err);
            return Err(err);
        }
        let scope: WasmDynamicScope = request.get_scope().clone();
        let scope_key: String = scope.key();
        let (req_id, config, fetcher, active_ver, next_tel): (
            u64,
            WasmSandboxConfig,
            Rc<dyn WasmFetcher>,
            u64,
            Option<WasmDynamicTelemetry>,
        ) = {
            let Self { inner, .. } = self;
            let mut guard: RefMut<'_, WasmDynamicManagerState> = inner
                .try_borrow_mut()
                .map_err(|_| WasmDynamicError::ExecutionTrap("manager re-entrancy".to_string()))?;
            if !guard.load_states.contains_key(scope_key.as_str()) {
                let _: Option<WasmLoadState> = guard
                    .load_states
                    .insert(scope_key.clone(), WasmLoadState::Idle);
            }
            guard.next_request_id = guard.next_request_id.saturating_add(1);
            let id: u64 = guard.next_request_id;
            if let Some(slot) = guard.active_request_ids.get_mut(scope_key.as_str()) {
                *slot = id;
            } else {
                let _: Option<u64> = guard.active_request_ids.insert(scope_key.clone(), id);
            }
            let cur_v: u64 = match &scope {
                WasmDynamicScope::Partial { slot_id } => guard
                    .partial_stacks
                    .get(slot_id)
                    .and_then(|source_val: &Vec<WasmMountedSnapshot>| source_val.last())
                    .map(WasmMountedSnapshot::get_version)
                    .unwrap_or(0),
                WasmDynamicScope::Page { route } => guard
                    .page_stacks
                    .get(route)
                    .and_then(|source_val: &Vec<WasmMountedSnapshot>| source_val.last())
                    .map(WasmMountedSnapshot::get_version)
                    .unwrap_or(0),
                WasmDynamicScope::Global => guard
                    .global_stack
                    .last()
                    .map(WasmMountedSnapshot::get_version)
                    .unwrap_or(0),
            };
            guard.telemetry.downloads_started = guard.telemetry.downloads_started.saturating_add(1);
            let notify_tel: Option<WasmDynamicTelemetry> = if guard.change_listeners.is_empty() {
                None
            } else {
                Some(guard.telemetry)
            };
            (id, guard.config, guard.fetcher.clone(), cur_v, notify_tel)
        };
        if let Some(tel) = next_tel {
            self.notify_changes(&[WasmManagerChange::Telemetry(tel)]);
        }
        if !request.get_allow_downgrade() && active_ver > 0 && request.get_version() <= active_ver {
            let err: WasmDynamicError = WasmDynamicError::VersionRegression {
                current: active_ver,
                incoming: request.get_version(),
            };
            self.record_failure(&scope, &err);
            return Err(err);
        }
        if self.has_change_listeners() {
            self.set_scope_state(
                &scope_key,
                WasmLoadState::Downloading {
                    received_bytes: 0,
                    total_bytes: 0,
                },
            );
        }
        let (fetched, cached_parsed_opt): (WasmFetchedShare, Option<Rc<WasmParsedModule>>) =
            match self.fetch_with_retry(&request, config, &fetcher, &scope_key) {
                Ok(res) => res,
                Err(err) => {
                    self.record_failure(&scope, &err);
                    return Err(err);
                }
            };
        let current_active_id: u64 = self.active_request_id(&scope_key);
        if current_active_id != req_id {
            let err: WasmDynamicError = WasmDynamicError::StaleResponse {
                request_id: req_id,
                active_request_id: current_active_id,
            };
            return Err(err);
        }
        if self.has_change_listeners() {
            self.set_scope_state(&scope_key, WasmLoadState::Verifying);
        }
        let raw_bytes: &[u8] = fetched.bytes.as_slice();
        if raw_bytes.len() > config.get_max_binary_bytes() {
            let err: WasmDynamicError = WasmDynamicError::BinaryTooLarge {
                actual: raw_bytes.len(),
                limit: config.get_max_binary_bytes(),
            };
            self.record_failure(&scope, &err);
            return Err(err);
        }
        let computed_checksum: u64 = compute_wasm_checksum(raw_bytes);
        if request.get_expected_checksum() != 0
            && computed_checksum != request.get_expected_checksum()
        {
            let err: WasmDynamicError = WasmDynamicError::ChecksumMismatch {
                expected: request.get_expected_checksum(),
                actual: computed_checksum,
            };
            self.record_failure(&scope, &err);
            return Err(err);
        }
        if config.get_require_signature() || !request.get_expected_signature().is_empty() {
            let computed_sig: String =
                compute_wasm_signature(raw_bytes, request.get_version(), signing_key);
            if computed_sig != *request.get_expected_signature() {
                let err: WasmDynamicError = WasmDynamicError::SignatureInvalid {
                    expected: request.get_expected_signature().clone(),
                    actual: computed_sig,
                };
                self.record_failure(&scope, &err);
                return Err(err);
            }
        }
        if self.has_change_listeners() {
            self.set_scope_state(&scope_key, WasmLoadState::Compiling);
        }
        let cached_module: Option<Rc<WasmParsedModule>> = cached_parsed_opt.or_else(|| {
            self.lookup_cached_parsed_module(
                request.resolved_cache_key(),
                request.get_url().as_str(),
                computed_checksum,
            )
        });
        let (parsed, abi_preverified): (Rc<WasmParsedModule>, bool) = match cached_module {
            Some(hit) => (hit, true),
            None => match parse_wasm_binary(raw_bytes, &config) {
                Ok(matrix_elems) => (Rc::new(matrix_elems), false),
                Err(err) => {
                    self.record_failure(&scope, &err);
                    return Err(err);
                }
            },
        };
        if !abi_preverified && parsed.get_exports().contains_key(WASM_EXPORT_ABI) {
            let abi_res: Result<WasmExecutionOutput, WasmDynamicError> =
                execute_wasm_export(parsed.as_ref(), WASM_EXPORT_ABI, &[], &config);
            match abi_res {
                Ok(abi_out) => {
                    let mod_abi: u32 = abi_out.get_return_value().max(0) as u32;
                    if mod_abi != WASM_ABI_VERSION {
                        let err: WasmDynamicError = WasmDynamicError::AbiMismatch {
                            expected: WASM_ABI_VERSION,
                            actual: mod_abi,
                        };
                        self.record_failure(&scope, &err);
                        return Err(err);
                    }
                }
                Err(err) => {
                    self.record_failure(&scope, &err);
                    return Err(err);
                }
            }
        }
        if self.has_change_listeners() {
            self.set_scope_state(&scope_key, WasmLoadState::Executing);
        }
        let exec_out: WasmExecutionOutput =
            match execute_wasm_export(parsed.as_ref(), WASM_EXPORT_RENDER, &[0], &config) {
                Ok(out) => out,
                Err(err) => {
                    self.record_failure(&scope, &err);
                    return Err(err);
                }
            };
        self.commit_mounted_output(
            &request,
            fetched,
            computed_checksum,
            parsed,
            exec_out,
            &scope_key,
        )
    }

    /// Validates, executes, and atomically mounts pre-verified `.wasm` bytes directly into `scope` without transport I/O.
    ///
    /// # Arguments
    ///
    /// - `WasmDynamicScope` - Target partial slot or global shell scope.
    /// - `u64` - Monotonic release version number (`>= 1`).
    /// - `Vec<u8>` - Raw WebAssembly binary bytes.
    /// - `&str` - Diagnostic source label (local path, release asset name, or URL).
    ///
    /// # Returns
    ///
    /// - `Result<u64, WasmDynamicError>` - Mounted version number on success, or typed validation or sandbox error.
    pub fn mount_verified_bytes(
        &self,
        scope: WasmDynamicScope,
        version: u64,
        wasm_bytes: Vec<u8>,
        source_label: &str,
    ) -> Result<u64, WasmDynamicError> {
        let scope_key: String = scope.key();
        let (config, next_tel): (WasmSandboxConfig, Option<WasmDynamicTelemetry>) = {
            let Self { inner, .. } = self;
            let mut guard: RefMut<'_, WasmDynamicManagerState> =
                inner.try_borrow_mut().map_err(|_| {
                    WasmDynamicError::ExecutionTrap(WASM_ERR_MANAGER_BORROW.to_string())
                })?;
            if !guard.load_states.contains_key(scope_key.as_str()) {
                let _: Option<WasmLoadState> = guard
                    .load_states
                    .insert(scope_key.clone(), WasmLoadState::Idle);
            }
            guard.next_request_id = guard.next_request_id.saturating_add(1);
            let id: u64 = guard.next_request_id;
            if let Some(slot) = guard.active_request_ids.get_mut(scope_key.as_str()) {
                *slot = id;
            } else {
                let _: Option<u64> = guard.active_request_ids.insert(scope_key.clone(), id);
            }
            guard.telemetry.downloads_started = guard.telemetry.downloads_started.saturating_add(1);
            let notify_tel: Option<WasmDynamicTelemetry> = if guard.change_listeners.is_empty() {
                None
            } else {
                Some(guard.telemetry)
            };
            (guard.config, notify_tel)
        };
        if let Some(tel) = next_tel {
            self.notify_changes(&[WasmManagerChange::Telemetry(tel)]);
        }
        if self.has_change_listeners() {
            self.set_scope_state(&scope_key, WasmLoadState::Verifying);
        }
        if wasm_bytes.len() > config.get_max_binary_bytes() {
            let err: WasmDynamicError = WasmDynamicError::BinaryTooLarge {
                actual: wasm_bytes.len(),
                limit: config.get_max_binary_bytes(),
            };
            self.record_failure(&scope, &err);
            return Err(err);
        }
        let computed_checksum: u64 = compute_wasm_checksum(&wasm_bytes);
        let trimmed_label: &str = source_label.trim();
        let label: String = if trimmed_label.is_empty() {
            "mem".to_string()
        } else {
            trimmed_label.to_string()
        };
        let mut request: WasmDownloadRequest =
            WasmDownloadRequest::new(label, scope.clone(), version.max(1));
        let _: &mut WasmDownloadRequest = request
            .set_expected_checksum(computed_checksum)
            .set_allow_downgrade(true);
        if self.has_change_listeners() {
            self.set_scope_state(&scope_key, WasmLoadState::Compiling);
        }
        let cached_module: Option<Rc<WasmParsedModule>> = self.lookup_cached_parsed_module(
            request.resolved_cache_key(),
            request.get_url().as_str(),
            computed_checksum,
        );
        let (parsed, abi_preverified): (Rc<WasmParsedModule>, bool) = match cached_module {
            Some(hit) => (hit, true),
            None => match parse_wasm_binary(&wasm_bytes, &config) {
                Ok(module) => (Rc::new(module), false),
                Err(err) => {
                    self.record_failure(&scope, &err);
                    return Err(err);
                }
            },
        };
        if !abi_preverified && parsed.get_exports().contains_key(WASM_EXPORT_ABI) {
            let abi_res: Result<WasmExecutionOutput, WasmDynamicError> =
                execute_wasm_export(parsed.as_ref(), WASM_EXPORT_ABI, &[], &config);
            match abi_res {
                Ok(abi_out) => {
                    let mod_abi: u32 = abi_out.get_return_value().max(0) as u32;
                    if mod_abi != WASM_ABI_VERSION {
                        let err: WasmDynamicError = WasmDynamicError::AbiMismatch {
                            expected: WASM_ABI_VERSION,
                            actual: mod_abi,
                        };
                        self.record_failure(&scope, &err);
                        return Err(err);
                    }
                }
                Err(err) => {
                    self.record_failure(&scope, &err);
                    return Err(err);
                }
            }
        }
        if !parsed.get_exports().contains_key(WASM_EXPORT_RENDER) {
            let err: WasmDynamicError =
                WasmDynamicError::MissingExport(WASM_EXPORT_RENDER.to_string());
            self.record_failure(&scope, &err);
            return Err(err);
        }
        if self.has_change_listeners() {
            self.set_scope_state(&scope_key, WasmLoadState::Executing);
        }
        let exec_out: WasmExecutionOutput =
            match execute_wasm_export(parsed.as_ref(), WASM_EXPORT_RENDER, &[0], &config) {
                Ok(out) => out,
                Err(err) => {
                    self.record_failure(&scope, &err);
                    return Err(err);
                }
            };
        let fetched: WasmFetchedShare = WasmFetchedShare {
            bytes: Rc::new(wasm_bytes),
            etag: String::new(),
            from_cache: false,
        };
        match self.commit_mounted_output(
            &request,
            fetched,
            computed_checksum,
            parsed,
            exec_out,
            &scope_key,
        ) {
            Ok(mounted_ver) => Ok(mounted_ver),
            Err(err) => {
                self.record_failure(&scope, &err);
                Err(err)
            }
        }
    }

    /// Executes an interactive click/event inside a mounted WASM module (`euv_on_event`), re-rendering native UI live.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Manager reference.
    /// - `&WasmDynamicScope` - Mounted partial or global WASM scope.
    /// - `i32` - Action code passed into `euv_on_event`.
    ///
    /// # Returns
    ///
    /// - `Result<i32, WasmDynamicError>` - Updated WASM module state value or sandbox error.
    pub fn dispatch_wasm_event(
        &self,
        scope: &WasmDynamicScope,
        action_code: i32,
    ) -> Result<i32, WasmDynamicError> {
        let (config, hub, snap_version, snap_state, snap_module): (
            WasmSandboxConfig,
            DynamicUpdateHub,
            u64,
            i32,
            Rc<WasmParsedModule>,
        ) = {
            let Self { inner, .. } = self;
            let guard: Ref<'_, WasmDynamicManagerState> = inner.try_borrow().map_err(|_| {
                WasmDynamicError::ExecutionTrap(WASM_ERR_MANAGER_BORROW.to_string())
            })?;
            let snap: &WasmMountedSnapshot = match scope {
                WasmDynamicScope::Partial { slot_id } => guard
                    .partial_stacks
                    .get(slot_id)
                    .and_then(|source_val: &Vec<WasmMountedSnapshot>| source_val.last())
                    .ok_or(WasmDynamicError::NoRollbackSnapshot)?,
                WasmDynamicScope::Page { route } => guard
                    .page_stacks
                    .get(route)
                    .and_then(|source_val: &Vec<WasmMountedSnapshot>| source_val.last())
                    .ok_or(WasmDynamicError::NoRollbackSnapshot)?,
                WasmDynamicScope::Global => guard
                    .global_stack
                    .last()
                    .ok_or(WasmDynamicError::NoRollbackSnapshot)?,
            };
            (
                guard.config,
                guard.hub.clone(),
                snap.get_version(),
                snap.get_state_value(),
                Rc::clone(snap.get_module()),
            )
        };
        let next_state: i32 = if snap_module.get_exports().contains_key(WASM_EXPORT_ON_EVENT) {
            let ev_out: WasmExecutionOutput = execute_wasm_export(
                snap_module.as_ref(),
                WASM_EXPORT_ON_EVENT,
                &[snap_state],
                &config,
            )?;
            let _: i32 = action_code;
            ev_out.get_return_value() % 2
        } else {
            (snap_state + 1) % 2
        };
        let render_out: WasmExecutionOutput = execute_wasm_export(
            snap_module.as_ref(),
            WASM_EXPORT_RENDER,
            &[next_state],
            &config,
        )?;
        let WasmExecutionOutput {
            emitted_spec,
            emitted_bundle,
            ..
        } = render_out;
        match scope {
            WasmDynamicScope::Partial { slot_id } => {
                if let Some(spec) = emitted_spec {
                    let mut upd: DynamicComponentUpdate =
                        DynamicComponentUpdate::new(slot_id.clone(), snap_version, spec);
                    upd.set_allow_downgrade(true);
                    upd.sign();
                    let _: Result<u64, DynamicUpdateError> = hub.apply_component(upd);
                }
            }
            WasmDynamicScope::Page { route } => {
                if let Some(spec) = emitted_spec {
                    let mut upd: DynamicPageUpdate =
                        DynamicPageUpdate::new(route.clone(), route.clone(), snap_version, spec);
                    upd.set_allow_downgrade(true);
                    upd.sign();
                    let _: Result<u64, DynamicUpdateError> = hub.apply_page(upd);
                }
            }
            WasmDynamicScope::Global => {
                if let Some(mut patched) = emitted_bundle {
                    for comp in patched.get_mut_components().iter_mut() {
                        comp.set_allow_downgrade(true);
                        comp.sign();
                    }
                    for page in patched.get_mut_pages().iter_mut() {
                        page.set_allow_downgrade(true);
                        page.sign();
                    }
                    let _: Result<DynamicTelemetry, DynamicUpdateError> = hub.apply_bundle(patched);
                }
            }
        }
        let Self { inner, .. } = self;
        let next_tel: Option<WasmDynamicTelemetry> = if let Ok(mut guard) = inner.try_borrow_mut() {
            match scope {
                WasmDynamicScope::Partial { slot_id } => {
                    if let Some(stack) = guard.partial_stacks.get_mut(slot_id)
                        && let Some(top) = stack.last_mut()
                    {
                        top.set_state_value(next_state);
                    }
                }
                WasmDynamicScope::Page { route } => {
                    if let Some(stack) = guard.page_stacks.get_mut(route)
                        && let Some(top) = stack.last_mut()
                    {
                        top.set_state_value(next_state);
                    }
                }
                WasmDynamicScope::Global => {
                    if let Some(top) = guard.global_stack.last_mut() {
                        top.set_state_value(next_state);
                    }
                }
            }
            guard.telemetry.events_handled = guard.telemetry.events_handled.saturating_add(1);
            if guard.change_listeners.is_empty() {
                None
            } else {
                Some(guard.telemetry)
            }
        } else {
            None
        };
        if let Some(tel) = next_tel {
            self.notify_changes(&[WasmManagerChange::Telemetry(tel)]);
        }
        Ok(next_state)
    }

    /// Rolls back a partial slot to its previous verified WASM version or compiled native fallback.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Manager reference.
    /// - `&str` - Target partial slot ID.
    /// - `&str` - Human-readable rollback reason.
    ///
    /// # Returns
    ///
    /// - `Result<u64, WasmDynamicError>` - Active version after rollback (`0` = compiled fallback).
    pub fn rollback_partial(&self, slot_id: &str, reason: &str) -> Result<u64, WasmDynamicError> {
        let scope: WasmDynamicScope = WasmDynamicScope::Partial {
            slot_id: slot_id.to_string(),
        };
        let scope_key: String = scope.key();
        let (hub, next_ver, next_tel): (DynamicUpdateHub, u64, WasmDynamicTelemetry) = {
            let Self { inner, .. } = self;
            let mut guard: RefMut<'_, WasmDynamicManagerState> =
                inner.try_borrow_mut().map_err(|_| {
                    WasmDynamicError::ExecutionTrap(WASM_ERR_MANAGER_BORROW.to_string())
                })?;
            let stack: &mut Vec<WasmMountedSnapshot> = guard
                .partial_stacks
                .get_mut(slot_id)
                .ok_or(WasmDynamicError::NoRollbackSnapshot)?;
            if stack.pop().is_none() {
                return Err(WasmDynamicError::NoRollbackSnapshot);
            }
            let ver: u64 = stack
                .last()
                .map(WasmMountedSnapshot::get_version)
                .unwrap_or(0);
            guard.telemetry.rollbacks_executed =
                guard.telemetry.rollbacks_executed.saturating_add(1);
            (guard.hub.clone(), ver, guard.telemetry)
        };
        let _: Result<u64, DynamicUpdateError> = hub.rollback_component(slot_id);
        let rolled_state: WasmLoadState = WasmLoadState::RolledBack {
            active_version: next_ver,
            reason: reason.to_string(),
        };
        {
            let Self { inner, .. } = self;
            if let Ok(mut guard) = inner.try_borrow_mut() {
                let _: Option<WasmLoadState> = guard
                    .load_states
                    .insert(scope_key.clone(), rolled_state.clone());
            }
        }
        let changes: [WasmManagerChange; 2] = [
            WasmManagerChange::Telemetry(next_tel),
            WasmManagerChange::ScopeState {
                scope_key,
                state: rolled_state,
            },
        ];
        self.notify_changes(&changes);
        Ok(next_ver)
    }

    /// Unmounts a partial WASM slot completely, freeing its snapshot stack and restoring the compiled native fallback.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Manager reference.
    /// - `&str` - Target partial slot ID.
    pub fn unmount_partial(&self, slot_id: &str) {
        let scope: WasmDynamicScope = WasmDynamicScope::Partial {
            slot_id: slot_id.to_string(),
        };
        let scope_key: String = scope.key();
        let hub: Option<DynamicUpdateHub> = {
            let Self { inner, .. } = self;
            if let Ok(mut guard) = inner.try_borrow_mut() {
                let _: Option<Vec<WasmMountedSnapshot>> = guard.partial_stacks.remove(slot_id);
                Some(guard.hub.clone())
            } else {
                None
            }
        };
        if let Some(height_val) = hub {
            while height_val.rollback_component(slot_id).is_ok() {}
        }
        self.set_scope_state(&scope_key, WasmLoadState::Idle);
    }

    /// Returns the currently mounted dynamic WASM version for page `route` (`0` = built-in native page).
    ///
    /// # Arguments
    ///
    /// - `&Self` - Manager reference.
    /// - `&str` - Target page route path.
    ///
    /// # Returns
    ///
    /// - `u64` - Active page revision number (`0` when using compiled native fallback).
    #[must_use]
    pub fn active_page_version(&self, route: &str) -> u64 {
        let WasmDynamicScope::Page { route: norm_route } = WasmDynamicScope::page(route) else {
            return 0;
        };
        let Self { inner, .. } = self;
        inner
            .try_borrow()
            .ok()
            .and_then(|guard: Ref<'_, WasmDynamicManagerState>| {
                guard
                    .page_stacks
                    .get(&norm_route)
                    .and_then(|stack: &Vec<WasmMountedSnapshot>| stack.last())
                    .map(WasmMountedSnapshot::get_version)
            })
            .unwrap_or(0)
    }

    /// Rolls back a page-tier route to its previous verified WASM snapshot or compiled native fallback.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Manager reference.
    /// - `&str` - Target page route path.
    /// - `&str` - Human-readable rollback reason.
    ///
    /// # Returns
    ///
    /// - `Result<u64, WasmDynamicError>` - Active page version after rollback (`0` = compiled fallback).
    pub fn rollback_page(&self, route: &str, reason: &str) -> Result<u64, WasmDynamicError> {
        let scope: WasmDynamicScope = WasmDynamicScope::page(route);
        let WasmDynamicScope::Page {
            route: ref norm_route,
        } = scope
        else {
            return Err(WasmDynamicError::NoRollbackSnapshot);
        };
        let scope_key: String = scope.key();
        let (hub, next_ver, next_tel): (DynamicUpdateHub, u64, WasmDynamicTelemetry) = {
            let Self { inner, .. } = self;
            let mut guard: RefMut<'_, WasmDynamicManagerState> =
                inner.try_borrow_mut().map_err(|_| {
                    WasmDynamicError::ExecutionTrap(WASM_ERR_MANAGER_BORROW.to_string())
                })?;
            let stack: &mut Vec<WasmMountedSnapshot> = guard
                .page_stacks
                .get_mut(norm_route)
                .ok_or(WasmDynamicError::NoRollbackSnapshot)?;
            if stack.pop().is_none() {
                return Err(WasmDynamicError::NoRollbackSnapshot);
            }
            let ver: u64 = stack
                .last()
                .map(WasmMountedSnapshot::get_version)
                .unwrap_or(0);
            guard.telemetry.rollbacks_executed =
                guard.telemetry.rollbacks_executed.saturating_add(1);
            (guard.hub.clone(), ver, guard.telemetry)
        };
        let _: Result<u64, DynamicUpdateError> = hub.rollback_page(norm_route);
        let rolled_state: WasmLoadState = WasmLoadState::RolledBack {
            active_version: next_ver,
            reason: reason.to_string(),
        };
        {
            let Self { inner, .. } = self;
            if let Ok(mut guard) = inner.try_borrow_mut() {
                let _: Option<WasmLoadState> = guard
                    .load_states
                    .insert(scope_key.clone(), rolled_state.clone());
            }
        }
        let changes: [WasmManagerChange; 2] = [
            WasmManagerChange::Telemetry(next_tel),
            WasmManagerChange::ScopeState {
                scope_key,
                state: rolled_state,
            },
        ];
        self.notify_changes(&changes);
        Ok(next_ver)
    }

    /// Unmounts a page-tier WASM route completely, freeing its snapshot stack and restoring the compiled native page.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Manager reference.
    /// - `&str` - Target page route path.
    pub fn unmount_page(&self, route: &str) {
        let scope: WasmDynamicScope = WasmDynamicScope::page(route);
        let WasmDynamicScope::Page {
            route: ref norm_route,
        } = scope
        else {
            return;
        };
        let scope_key: String = scope.key();
        let hub: Option<DynamicUpdateHub> = {
            let Self { inner, .. } = self;
            if let Ok(mut guard) = inner.try_borrow_mut() {
                let _: Option<Vec<WasmMountedSnapshot>> = guard.page_stacks.remove(norm_route);
                Some(guard.hub.clone())
            } else {
                None
            }
        };
        if let Some(hub_ref) = hub {
            while hub_ref.rollback_page(norm_route).is_ok() {}
        }
        self.set_scope_state(&scope_key, WasmLoadState::Idle);
    }

    /// Rolls back the global full-app WASM shell to the previous LKG snapshot (or built-in native shell when empty).
    ///
    /// # Arguments
    ///
    /// - `&Self` - Manager reference.
    /// - `&str` - Rollback reason string.
    ///
    /// # Returns
    ///
    /// - `Result<u64, WasmDynamicError>` - Remaining global version (`0` = built-in native shell).
    pub fn rollback_global(&self, reason: &str) -> Result<u64, WasmDynamicError> {
        let scope_key: String = WasmDynamicScope::Global.key();
        let (hub, next_ver, next_tel): (DynamicUpdateHub, u64, WasmDynamicTelemetry) = {
            let Self { inner, .. } = self;
            let mut guard: RefMut<'_, WasmDynamicManagerState> =
                inner.try_borrow_mut().map_err(|_| {
                    WasmDynamicError::ExecutionTrap(WASM_ERR_MANAGER_BORROW.to_string())
                })?;
            if guard.global_stack.pop().is_none() {
                return Err(WasmDynamicError::NoRollbackSnapshot);
            }
            let ver: u64 = guard
                .global_stack
                .last()
                .map(WasmMountedSnapshot::get_version)
                .unwrap_or(0);
            guard.global_version = ver;
            guard.telemetry.rollbacks_executed =
                guard.telemetry.rollbacks_executed.saturating_add(1);
            (guard.hub.clone(), ver, guard.telemetry)
        };
        let _: Result<u64, DynamicUpdateError> = hub.rollback_component(WASM_GLOBAL_ROOT_SLOT);
        let rolled_state: WasmLoadState = WasmLoadState::RolledBack {
            active_version: next_ver,
            reason: reason.to_string(),
        };
        {
            let Self { inner, .. } = self;
            if let Ok(mut guard) = inner.try_borrow_mut() {
                let _: Option<WasmLoadState> = guard
                    .load_states
                    .insert(scope_key.clone(), rolled_state.clone());
            }
        }
        let changes: [WasmManagerChange; 3] = [
            WasmManagerChange::GlobalVersion(next_ver),
            WasmManagerChange::Telemetry(next_tel),
            WasmManagerChange::ScopeState {
                scope_key,
                state: rolled_state,
            },
        ];
        self.notify_changes(&changes);
        Ok(next_ver)
    }

    /// Restores the built-in compiled native application shell, clearing all global WASM overlays cleanly.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Manager reference.
    pub fn restore_native_global(&self) {
        let scope_key: String = WasmDynamicScope::Global.key();
        let pair: Option<(DynamicUpdateHub, WasmDynamicTelemetry)> = {
            let Self { inner, .. } = self;
            if let Ok(mut guard) = inner.try_borrow_mut() {
                guard.global_stack.clear();
                guard.global_version = 0;
                guard.telemetry.rollbacks_executed =
                    guard.telemetry.rollbacks_executed.saturating_add(1);
                Some((guard.hub.clone(), guard.telemetry))
            } else {
                None
            }
        };
        if let Some((hub, tel)) = pair {
            while hub.rollback_component(WASM_GLOBAL_ROOT_SLOT).is_ok() {}
            let rolled_state: WasmLoadState = WasmLoadState::RolledBack {
                active_version: 0,
                reason: "restored built-in native shell".to_string(),
            };
            {
                let Self { inner, .. } = self;
                if let Ok(mut guard) = inner.try_borrow_mut() {
                    let _: Option<WasmLoadState> = guard
                        .load_states
                        .insert(scope_key.clone(), rolled_state.clone());
                }
            }
            let changes: [WasmManagerChange; 3] = [
                WasmManagerChange::GlobalVersion(0),
                WasmManagerChange::Telemetry(tel),
                WasmManagerChange::ScopeState {
                    scope_key,
                    state: rolled_state,
                },
            ];
            self.notify_changes(&changes);
        }
    }

    /// Returns the currently active request generation ID for `scope_key`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Manager reference.
    /// - `&str` - Scope registry key.
    ///
    /// # Returns
    ///
    /// - `u64` - Active request ID.
    #[must_use]
    fn active_request_id(&self, scope_key: &str) -> u64 {
        let Self { inner, .. } = self;
        inner
            .try_borrow()
            .ok()
            .and_then(|green_val: Ref<'_, WasmDynamicManagerState>| {
                green_val.active_request_ids.get(scope_key).copied()
            })
            .unwrap_or(0)
    }

    /// Looks up a previously validated `Rc<WasmParsedModule>` matching `(url, checksum)` without re-parsing binary bytes.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Manager reference.
    /// - `&str` - Resolved cache key.
    /// - `&str` - Source module URL.
    /// - `u64` - Verified FNV-1a checksum of the incoming bytes.
    ///
    /// # Returns
    ///
    /// - `Option<Rc<WasmParsedModule>>` - Shared cached parsed module if `(url, checksum)` already validated.
    #[must_use]
    fn lookup_cached_parsed_module(
        &self,
        cache_key: &str,
        url: &str,
        checksum: u64,
    ) -> Option<Rc<WasmParsedModule>> {
        let Self { inner, .. } = self;
        let guard: Ref<'_, WasmDynamicManagerState> = inner.try_borrow().ok()?;
        if let Some(entry) = guard.cache.get(cache_key)
            && entry.get_checksum() == checksum
            && entry.get_url().as_str() == url
        {
            return Some(Rc::clone(entry.get_parsed()));
        }
        if guard.parsed_cache.is_empty() {
            return None;
        }
        guard
            .parsed_cache
            .get(url)
            .and_then(|bucket: &Vec<(u64, Rc<WasmParsedModule>)>| {
                bucket
                    .iter()
                    .find(|(cs, _): &&(u64, Rc<WasmParsedModule>)| *cs == checksum)
                    .map(|(_, module): &(u64, Rc<WasmParsedModule>)| Rc::clone(module))
            })
    }

    /// Executes the download with exponential retry on transient failures and zero-clone verified offline cache fallback.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Manager reference.
    /// - `&WasmDownloadRequest` - Target download request.
    /// - `WasmSandboxConfig` - Retry and offline cache settings.
    /// - `&Rc<dyn WasmFetcher>` - Transport implementation.
    /// - `&str` - Canonical scope key for progress updates.
    ///
    /// # Returns
    ///
    /// - `Result<(WasmFetchedShare, Option<Rc<WasmParsedModule>>), WasmDynamicError>` - Shared payload bundle and optional cached parsed module.
    fn fetch_with_retry(
        &self,
        request: &WasmDownloadRequest,
        config: WasmSandboxConfig,
        fetcher: &Rc<dyn WasmFetcher>,
        scope_key: &str,
    ) -> Result<(WasmFetchedShare, Option<Rc<WasmParsedModule>>), WasmDynamicError> {
        let mut last_err: WasmDynamicError =
            WasmDynamicError::NetworkOffline(request.get_url().clone());
        let max_attempts: u32 = config.get_max_retries().saturating_add(1);
        for attempt in 0..max_attempts {
            if attempt > 0 {
                self.mutate_telemetry(|tel: &mut WasmDynamicTelemetry| {
                    tel.retries_performed = tel.retries_performed.saturating_add(1);
                });
            }
            match fetcher.fetch(request, attempt, &mut |received: u64, total: u64| {
                if self.has_change_listeners() {
                    self.set_scope_state(
                        scope_key,
                        WasmLoadState::Downloading {
                            received_bytes: received,
                            total_bytes: total,
                        },
                    );
                }
            }) {
                Ok(payload) => {
                    let WasmFetchedPayload {
                        bytes,
                        etag,
                        from_cache,
                    } = payload;
                    let shared: WasmFetchedShare = WasmFetchedShare {
                        bytes: Rc::new(bytes),
                        etag,
                        from_cache,
                    };
                    return Ok((shared, None));
                }
                Err(err) => {
                    let retryable: bool = matches!(
                        err,
                        WasmDynamicError::Timeout { .. }
                            | WasmDynamicError::HttpStatus {
                                status: 500..=599,
                                ..
                            }
                    );
                    last_err = err;
                    if !retryable {
                        break;
                    }
                }
            }
        }
        if config.get_allow_offline_cache() {
            let hit: Option<(WasmFetchedShare, Rc<WasmParsedModule>, WasmDynamicTelemetry)> = {
                let Self { inner, .. } = self;
                if let Ok(mut guard) = inner.try_borrow_mut() {
                    if let Some(cached) = guard.cache.get(request.resolved_cache_key()).cloned() {
                        guard.telemetry.cache_hits = guard.telemetry.cache_hits.saturating_add(1);
                        let shared: WasmFetchedShare = WasmFetchedShare {
                            bytes: Rc::clone(cached.get_bytes()),
                            etag: cached.get_etag().clone(),
                            from_cache: true,
                        };
                        Some((shared, Rc::clone(cached.get_parsed()), guard.telemetry))
                    } else {
                        None
                    }
                } else {
                    None
                }
            };
            if let Some((shared, parsed, tel)) = hit {
                self.notify_changes(&[WasmManagerChange::Telemetry(tel)]);
                return Ok((shared, Some(parsed)));
            }
        }
        Err(last_err)
    }

    /// Commits a verified executed WASM output into `DynamicUpdateHub`, updates cache & rollback stacks, and emits telemetry.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Manager reference.
    /// - `&WasmDownloadRequest` - Origin request.
    /// - `WasmFetchedShare` - Shared verified `.wasm` payload bundle.
    /// - `u64` - Verified FNV-1a checksum.
    /// - `Rc<WasmParsedModule>` - Shared validated `.wasm` module.
    /// - `WasmExecutionOutput` - Executed render output.
    /// - `&str` - Canonical scope key.
    ///
    /// # Returns
    ///
    /// - `Result<u64, WasmDynamicError>` - Mounted version number.
    fn commit_mounted_output(
        &self,
        request: &WasmDownloadRequest,
        fetched: WasmFetchedShare,
        checksum: u64,
        parsed: Rc<WasmParsedModule>,
        exec_out: WasmExecutionOutput,
        scope_key: &str,
    ) -> Result<u64, WasmDynamicError> {
        let WasmFetchedShare {
            bytes: fetched_bytes,
            etag: fetched_etag,
            from_cache,
        } = fetched;
        let ver: u64 = request.get_version();
        let WasmExecutionOutput {
            fuel_used,
            emitted_spec,
            emitted_bundle,
            logs,
            ..
        } = exec_out;
        let hub: DynamicUpdateHub = {
            let Self { inner, .. } = self;
            inner
                .try_borrow()
                .map(|green_val: Ref<'_, WasmDynamicManagerState>| green_val.hub.clone())
                .map_err(|_| WasmDynamicError::ExecutionTrap(WASM_ERR_MANAGER_BORROW.to_string()))?
        };
        let (spec_opt, bundle_opt): (Option<DynamicNodeSpec>, Option<DynamicUpdateBundle>) =
            match request.get_scope() {
                WasmDynamicScope::Partial { slot_id } => {
                    let spec: DynamicNodeSpec = emitted_spec.ok_or_else(|| {
                        WasmDynamicError::InvalidUiPayload(
                            "partial wasm did not call env::euv_emit_ui".to_string(),
                        )
                    })?;
                    let mut upd: DynamicComponentUpdate =
                        DynamicComponentUpdate::new(slot_id.clone(), ver, spec.clone());
                    upd.set_allow_downgrade(request.get_allow_downgrade());
                    upd.sign();
                    hub.apply_component(upd)
                        .map_err(|event_ref: DynamicUpdateError| {
                            WasmDynamicError::InvalidUiPayload(event_ref.to_string())
                        })?;
                    (Some(spec), None)
                }
                WasmDynamicScope::Page { route } => {
                    let spec: DynamicNodeSpec = emitted_spec.ok_or_else(|| {
                        WasmDynamicError::InvalidUiPayload(
                            "page wasm did not call env::euv_emit_ui".to_string(),
                        )
                    })?;
                    let mut upd: DynamicPageUpdate =
                        DynamicPageUpdate::new(route.clone(), route.clone(), ver, spec.clone());
                    upd.set_allow_downgrade(request.get_allow_downgrade());
                    upd.sign();
                    hub.apply_page(upd)
                        .map_err(|event_ref: DynamicUpdateError| {
                            WasmDynamicError::InvalidUiPayload(event_ref.to_string())
                        })?;
                    (Some(spec), None)
                }
                WasmDynamicScope::Global => {
                    let bundle: DynamicUpdateBundle = emitted_bundle.ok_or_else(|| {
                        WasmDynamicError::InvalidUiPayload(
                            "global wasm did not call env::euv_emit_bundle".to_string(),
                        )
                    })?;
                    let mut patched: DynamicUpdateBundle = bundle.clone();
                    if request.get_allow_downgrade() {
                        for comp in patched.get_mut_components().iter_mut() {
                            comp.set_allow_downgrade(true);
                        }
                        for page in patched.get_mut_pages().iter_mut() {
                            page.set_allow_downgrade(true);
                        }
                    }
                    let _: DynamicTelemetry =
                        hub.apply_bundle(patched)
                            .map_err(|error_val: DynamicUpdateError| {
                                WasmDynamicError::InvalidUiPayload(error_val.to_string())
                            })?;
                    (None, Some(bundle))
                }
            };
        let snap: WasmMountedSnapshot = WasmMountedSnapshot {
            version: ver,
            url: request.get_url().clone(),
            checksum,
            module: Rc::clone(&parsed),
            state_value: 0,
            spec: spec_opt,
            bundle: bundle_opt,
        };
        let mounted_state: WasmLoadState = WasmLoadState::Mounted {
            version: ver,
            from_cache,
            fuel_used,
        };
        let mut changes: Vec<WasmManagerChange> = Vec::new();
        {
            let Self { inner, .. } = self;
            if let Ok(mut guard) = inner.try_borrow_mut() {
                let has_listeners: bool = !guard.change_listeners.is_empty();
                let cache_key: &str = request.resolved_cache_key();
                let same_cached: bool =
                    guard
                        .cache
                        .get(cache_key)
                        .is_some_and(|entry_ref: &WasmCachedEntry| {
                            entry_ref.get_checksum() == checksum
                                && entry_ref.get_url() == request.get_url()
                        });
                if same_cached {
                    if let Some(existing) = guard.cache.get_mut(cache_key) {
                        existing.set_version(ver);
                        existing.set_etag(fetched_etag);
                    }
                } else {
                    let cache_entry: WasmCachedEntry = WasmCachedEntry::new(
                        request.get_url().clone(),
                        ver,
                        checksum,
                        fetched_bytes,
                        Rc::clone(&parsed),
                        fetched_etag,
                    );
                    if let Some(slot) = guard.cache.get_mut(cache_key) {
                        *slot = cache_entry;
                    } else {
                        let _: Option<WasmCachedEntry> =
                            guard.cache.insert(cache_key.to_string(), cache_entry);
                    }
                    let url_str: &str = request.get_url().as_str();
                    if let Some(bucket) = guard.parsed_cache.get_mut(url_str) {
                        if let Some((_, existing_mod)) = bucket
                            .iter_mut()
                            .find(|(cs, _): &&mut (u64, Rc<WasmParsedModule>)| *cs == checksum)
                        {
                            *existing_mod = parsed;
                        } else {
                            bucket.push((checksum, parsed));
                        }
                    } else {
                        let _: Option<Vec<(u64, Rc<WasmParsedModule>)>> = guard
                            .parsed_cache
                            .insert(request.get_url().clone(), vec![(checksum, parsed)]);
                    }
                }
                match request.get_scope() {
                    WasmDynamicScope::Partial { slot_id } => {
                        if let Some(stack) = guard.partial_stacks.get_mut(slot_id.as_str()) {
                            stack.push(snap);
                        } else {
                            let _: Option<Vec<WasmMountedSnapshot>> =
                                guard.partial_stacks.insert(slot_id.clone(), vec![snap]);
                        }
                    }
                    WasmDynamicScope::Page { route } => {
                        if let Some(stack) = guard.page_stacks.get_mut(route.as_str()) {
                            stack.push(snap);
                        } else {
                            let _: Option<Vec<WasmMountedSnapshot>> =
                                guard.page_stacks.insert(route.clone(), vec![snap]);
                        }
                    }
                    WasmDynamicScope::Global => {
                        guard.global_stack.push(snap);
                        if guard.global_version != ver {
                            guard.global_version = ver;
                            if has_listeners {
                                changes.push(WasmManagerChange::GlobalVersion(ver));
                            }
                        }
                    }
                }
                if guard.last_logs != logs {
                    if has_listeners {
                        guard.last_logs = logs.clone();
                        changes.push(WasmManagerChange::LastLogs(logs));
                    } else {
                        guard.last_logs = logs;
                    }
                }
                guard.telemetry.downloads_succeeded =
                    guard.telemetry.downloads_succeeded.saturating_add(1);
                if has_listeners {
                    changes.push(WasmManagerChange::Telemetry(guard.telemetry));
                    let stored_state: WasmLoadState = mounted_state.clone();
                    if let Some(slot) = guard.load_states.get_mut(scope_key) {
                        *slot = stored_state;
                    } else {
                        let _: Option<WasmLoadState> = guard
                            .load_states
                            .insert(scope_key.to_string(), stored_state);
                    }
                    changes.push(WasmManagerChange::ScopeState {
                        scope_key: scope_key.to_string(),
                        state: mounted_state,
                    });
                } else if let Some(slot) = guard.load_states.get_mut(scope_key) {
                    *slot = mounted_state;
                } else {
                    let _: Option<WasmLoadState> = guard
                        .load_states
                        .insert(scope_key.to_string(), mounted_state);
                }
            }
        }
        if !changes.is_empty() {
            self.notify_changes(&changes);
        }
        Ok(ver)
    }

    /// Records telemetry counters and updates scope state (with automatic Global LKG rollback signaling).
    ///
    /// # Arguments
    ///
    /// - `&Self` - Manager reference.
    /// - `&WasmDynamicScope` - Failing scope.
    /// - `&WasmDynamicError` - Typed error.
    fn record_failure(&self, scope: &WasmDynamicScope, err: &WasmDynamicError) {
        let scope_key: String = scope.key();
        let mut changes: Vec<WasmManagerChange> = Vec::new();
        {
            let Self { inner, .. } = self;
            if let Ok(mut guard) = inner.try_borrow_mut() {
                let has_listeners: bool = !guard.change_listeners.is_empty();
                match err {
                    WasmDynamicError::OutOfFuel { .. } => {
                        guard.telemetry.fuel_exhaustions_caught =
                            guard.telemetry.fuel_exhaustions_caught.saturating_add(1);
                    }
                    WasmDynamicError::ExecutionTrap(_)
                    | WasmDynamicError::MemoryOutOfBounds { .. }
                    | WasmDynamicError::MemoryLimitExceeded { .. } => {
                        guard.telemetry.sandbox_traps_caught =
                            guard.telemetry.sandbox_traps_caught.saturating_add(1);
                    }
                    WasmDynamicError::ChecksumMismatch { .. }
                    | WasmDynamicError::SignatureInvalid { .. }
                    | WasmDynamicError::InvalidWasmBinary(_)
                    | WasmDynamicError::AbiMismatch { .. }
                    | WasmDynamicError::MissingExport(_)
                    | WasmDynamicError::BinaryTooLarge { .. }
                    | WasmDynamicError::VersionRegression { .. } => {
                        guard.telemetry.integrity_rejections =
                            guard.telemetry.integrity_rejections.saturating_add(1);
                    }
                    _ => {}
                }
                let active_global_lkg: u64 = match scope {
                    WasmDynamicScope::Global => guard
                        .global_stack
                        .last()
                        .map(WasmMountedSnapshot::get_version)
                        .unwrap_or(0),
                    WasmDynamicScope::Page { route } => guard
                        .page_stacks
                        .get(route)
                        .and_then(|stack: &Vec<WasmMountedSnapshot>| stack.last())
                        .map(WasmMountedSnapshot::get_version)
                        .unwrap_or(0),
                    WasmDynamicScope::Partial { .. } => 0,
                };
                let next_state: WasmLoadState = if matches!(
                    scope,
                    WasmDynamicScope::Global | WasmDynamicScope::Page { .. }
                ) && active_global_lkg > 0
                {
                    guard.telemetry.rollbacks_executed =
                        guard.telemetry.rollbacks_executed.saturating_add(1);
                    WasmLoadState::RolledBack {
                        active_version: active_global_lkg,
                        reason: format!("auto-kept LKG v{active_global_lkg} after error: {err}"),
                    }
                } else {
                    WasmLoadState::Failed(err.clone())
                };
                if has_listeners {
                    let _: Option<WasmLoadState> = guard
                        .load_states
                        .insert(scope_key.clone(), next_state.clone());
                    changes.push(WasmManagerChange::Telemetry(guard.telemetry));
                    changes.push(WasmManagerChange::ScopeState {
                        scope_key,
                        state: next_state,
                    });
                } else if let Some(slot) = guard.load_states.get_mut(scope_key.as_str()) {
                    *slot = next_state;
                } else {
                    let _: Option<WasmLoadState> = guard.load_states.insert(scope_key, next_state);
                }
            }
        }
        if !changes.is_empty() {
            self.notify_changes(&changes);
        }
    }
}

/// Static associated API wrappers on `WasmSandboxConfig`.
impl WasmSandboxConfig {
    /// Computes a deterministic 64-bit FNV-1a checksum over raw `.wasm` binary bytes.
    ///
    /// # Arguments
    ///
    /// - `&[u8]` - Raw `.wasm` binary slice.
    ///
    /// # Returns
    ///
    /// - `u64` - Deterministic non-zero digest.
    #[must_use]
    #[inline]
    pub fn compute_checksum(bytes: &[u8]) -> u64 {
        compute_wasm_checksum(bytes)
    }

    /// Computes a deterministic keyed integrity signature tag for a `.wasm` binary and release version.
    ///
    /// # Arguments
    ///
    /// - `&[u8]` - Raw `.wasm` binary bytes.
    /// - `u64` - Release version number.
    /// - `&str` - Shared verification key or signing secret.
    ///
    /// # Returns
    ///
    /// - `String` - Formatted signature tag (`"euv-sig-v1:<hex>"`).
    #[must_use]
    pub fn compute_signature(bytes: &[u8], version: u64, signing_key: &str) -> String {
        compute_wasm_signature(bytes, version, signing_key)
    }

    /// Parses and validates a standard WebAssembly binary (`.wasm`) into a `WasmParsedModule`.
    ///
    /// # Arguments
    ///
    /// - `&[u8]` - Raw `.wasm` binary bytes.
    /// - `&WasmSandboxConfig` - Sandbox memory and binary limits enforced during validation.
    ///
    /// # Returns
    ///
    /// - `Result<WasmParsedModule, WasmDynamicError>` - Validated executable module or typed error.
    pub fn parse_binary(
        bytes: &[u8],
        config: &WasmSandboxConfig,
    ) -> Result<WasmParsedModule, WasmDynamicError> {
        parse_wasm_binary(bytes, config)
    }

    /// Executes an exported WebAssembly function inside a fuel-metered, memory-bounded sandbox.
    ///
    /// # Arguments
    ///
    /// - `&WasmParsedModule` - Validated `.wasm` module.
    /// - `&str` - Exported function name (e.g. `"euv_render"`, `"euv_on_event"`, `"euv_abi_version"`).
    /// - `&[i32]` - Positional `i32` arguments passed to the export.
    /// - `&WasmSandboxConfig` - Fuel and memory limits.
    ///
    /// # Returns
    ///
    /// - `Result<WasmExecutionOutput, WasmDynamicError>` - Execution output including emitted native UI spec or bundle.
    pub fn execute_export(
        module: &WasmParsedModule,
        export_name: &str,
        args: &[i32],
        config: &WasmSandboxConfig,
    ) -> Result<WasmExecutionOutput, WasmDynamicError> {
        execute_wasm_export(module, export_name, args, config)
    }

    /// Builds a genuine signed partial-slot `.wasm` binary rendering a rich native `DynamicNodeSpec` with live interactive state.
    ///
    /// # Arguments
    ///
    /// - `&str` - Display title rendered by the WASM widget.
    /// - `u64` - Release version number.
    /// - `u32` - Accent RGB hex color.
    ///
    /// # Returns
    ///
    /// - `Vec<u8>` - Spec-compliant executable `.wasm` binary bytes.
    #[must_use]
    pub fn build_partial_widget_wasm(title: &str, version: u64, accent_hex: u32) -> Vec<u8> {
        build_partial_widget_wasm(title, version, accent_hex)
    }

    /// Builds a genuine global full-app `.wasm` binary emitting a complete `DynamicUpdateBundle` that atomically takes over the root shell.
    ///
    /// # Arguments
    ///
    /// - `&str` - Global release title.
    /// - `u64` - Monotonic global release version.
    ///
    /// # Returns
    ///
    /// - `Vec<u8>` - Spec-compliant executable global `.wasm` binary bytes.
    #[must_use]
    pub fn build_global_app_wasm(title: &str, version: u64) -> Vec<u8> {
        build_global_app_wasm(title, version)
    }

    /// Builds a faulty `.wasm` binary exercising a specific security, integrity, ABI, or sandbox trap case.
    ///
    /// # Arguments
    ///
    /// - `WasmFaultKind` - Specific failure case to compile into the test binary.
    ///
    /// # Returns
    ///
    /// - `Vec<u8>` - Crafted `.wasm` binary bytes triggering `fault`.
    #[must_use]
    pub fn build_faulty_wasm(fault: WasmFaultKind) -> Vec<u8> {
        build_faulty_wasm(fault)
    }
}
