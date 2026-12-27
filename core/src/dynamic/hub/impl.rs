use super::*;

/// Formatting implementation for `DynamicUpdateError`.
impl fmt::Display for DynamicUpdateError {
    /// Formats a human-readable dynamic update failure message.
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
            Self::EmptyTargetId => write!(
                factor_val,
                "dynamic update target ID or route cannot be empty"
            ),
            Self::ChecksumMismatch {
                target,
                expected,
                actual,
            } => write!(
                factor_val,
                "checksum mismatch for `{target}`: expected {expected:#018x}, computed {actual:#018x}"
            ),
            Self::VersionRegression {
                target,
                current,
                incoming,
            } => write!(
                factor_val,
                "version regression for `{target}`: active v{current}, incoming v{incoming}"
            ),
            Self::InvalidJson(msg) => {
                write!(factor_val, "invalid dynamic update JSON manifest: {msg}")
            }
            Self::NoHistoryToRollback(target) => {
                write!(
                    factor_val,
                    "no dynamic update history available to rollback for `{target}`"
                )
            }
        }
    }
}

/// Standard `Error` marker for `DynamicUpdateError`.
impl Error for DynamicUpdateError {}

/// Style accessor and `Style` conversion helpers for `DynamicStyleSpec`.
impl DynamicStyleSpec {
    /// Returns the optional explicit pixel width.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Style spec reference.
    ///
    /// # Returns
    ///
    /// - `Option<f32>` - Width in logical pixels if set.
    #[must_use]
    pub fn width_px(&self) -> Option<f32> {
        let Self { width, .. } = *self;
        width
    }

    /// Returns the optional explicit pixel height.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Style spec reference.
    ///
    /// # Returns
    ///
    /// - `Option<f32>` - Height in logical pixels if set.
    #[must_use]
    pub fn height_px(&self) -> Option<f32> {
        let Self { height, .. } = *self;
        height
    }

    /// Returns the optional uniform padding in logical pixels.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Style spec reference.
    ///
    /// # Returns
    ///
    /// - `Option<f32>` - Padding in logical pixels if set.
    #[must_use]
    pub fn padding_px(&self) -> Option<f32> {
        let Self { padding, .. } = *self;
        padding
    }

    /// Returns the optional child gap in logical pixels.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Style spec reference.
    ///
    /// # Returns
    ///
    /// - `Option<f32>` - Gap in logical pixels if set.
    #[must_use]
    pub fn gap_px(&self) -> Option<f32> {
        let Self { gap, .. } = *self;
        gap
    }

    /// Returns the optional uniform corner radius in logical pixels.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Style spec reference.
    ///
    /// # Returns
    ///
    /// - `Option<f32>` - Corner radius in logical pixels if set.
    #[must_use]
    pub fn radius_px(&self) -> Option<f32> {
        let Self { radius, .. } = *self;
        radius
    }

    /// Returns the optional font size in logical pixels.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Style spec reference.
    ///
    /// # Returns
    ///
    /// - `Option<f32>` - Font size in logical pixels if set.
    #[must_use]
    pub fn font_size_px(&self) -> Option<f32> {
        let Self { font_size, .. } = *self;
        font_size
    }

    /// Returns the optional 24-bit RGB hex background fill color.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Style spec reference.
    ///
    /// # Returns
    ///
    /// - `Option<u32>` - RGB hex color if set.
    #[must_use]
    pub fn background_hex_value(&self) -> Option<u32> {
        let Self { background_hex, .. } = *self;
        background_hex
    }

    /// Returns the optional 24-bit RGB hex text foreground color.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Style spec reference.
    ///
    /// # Returns
    ///
    /// - `Option<u32>` - RGB hex color if set.
    #[must_use]
    pub fn color_hex_value(&self) -> Option<u32> {
        let Self { color_hex, .. } = *self;
        color_hex
    }

    /// Returns the optional border stroke width in logical pixels.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Style spec reference.
    ///
    /// # Returns
    ///
    /// - `Option<f32>` - Border width if set.
    #[must_use]
    pub fn border_width_px(&self) -> Option<f32> {
        let Self { border_width, .. } = *self;
        border_width
    }

    /// Returns the optional 24-bit RGB hex border stroke color.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Style spec reference.
    ///
    /// # Returns
    ///
    /// - `Option<u32>` - RGB hex border color if set.
    #[must_use]
    pub fn border_hex_value(&self) -> Option<u32> {
        let Self { border_hex, .. } = *self;
        border_hex
    }

    /// Applies all configured style overrides directly in place onto `style` without copying `Style` by value.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Style override specification.
    /// - `&mut Style` - Target mutable native style to update in place.
    #[inline]
    pub fn apply_in_place(&self, style: &mut Style) {
        if self.get_full_width() {
            style.get_mut_layout().set_width(Length::Percent(100.0));
        }
        if let Some(width_val) = self.width_px() {
            style.get_mut_layout().set_width(Length::Number(width_val));
        }
        if let Some(height_val) = self.height_px() {
            style
                .get_mut_layout()
                .set_height(Length::Number(height_val));
        }
        if let Some(point_val) = self.padding_px() {
            style.get_mut_layout().set_padding(Edges::all(point_val));
        }
        if let Some(green_val) = self.gap_px() {
            let clamped: f32 = green_val.max(0.0);
            let layout: &mut LayoutStyle = style.get_mut_layout();
            layout.set_row_gap(clamped);
            layout.set_column_gap(clamped);
        }
        if let Some(red_val) = self.radius_px() {
            style
                .get_mut_paint()
                .set_radius(CornerRadius::all(red_val.max(0.0)));
        }
        if let Some(sz) = self.font_size_px() {
            style.get_mut_text().set_font_size(sz.max(6.0));
        }
        if self.get_bold() {
            style.get_mut_text().set_weight(FontWeight::Bold);
        }
        if let Some(bg) = self.background_hex_value() {
            style.get_mut_paint().set_background(Some(Color::hex(bg)));
        }
        if let Some(fg) = self.color_hex_value() {
            style.get_mut_text().set_color(Color::hex(fg));
        }
        if let (Some(bloom_width), Some(bc)) = (self.border_width_px(), self.border_hex_value()) {
            style
                .get_mut_paint()
                .set_border(Border::new(bloom_width.max(0.0), Color::hex(bc)));
        }
        if self.get_flex_grow() > 0.0 {
            style.get_mut_layout().set_flex_grow(self.get_flex_grow());
        }
    }

    /// Applies all configured style overrides onto `base` and returns the resolved native `Style`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Style override specification.
    /// - `Style` - Base native style for the node kind.
    ///
    /// # Returns
    ///
    /// - `Style` - Compiled native style.
    #[must_use]
    pub fn apply_to(&self, mut base: Style) -> Style {
        self.apply_in_place(&mut base);
        base
    }
}

/// Declarative builders and deterministic checksum helpers for `DynamicNodeSpec`.
impl DynamicNodeSpec {
    /// Creates a vertical flexbox column node specification.
    ///
    /// # Returns
    ///
    /// - `Self` - Column specification.
    #[must_use]
    pub fn column() -> Self {
        Self::new(DynamicNodeKind::Column)
    }

    /// Creates a horizontal flexbox row node specification.
    ///
    /// # Returns
    ///
    /// - `Self` - Row specification.
    #[must_use]
    pub fn row() -> Self {
        Self::new(DynamicNodeKind::Row)
    }

    /// Creates a grid container node specification with `columns` equal-width columns.
    ///
    /// # Arguments
    ///
    /// - `u16` - Number of grid columns.
    ///
    /// # Returns
    ///
    /// - `Self` - Grid specification.
    #[must_use]
    pub fn grid(columns: u16) -> Self {
        let mut node: Self = Self::new(DynamicNodeKind::Grid);
        node.get_mut_style().set_columns(columns.max(1));
        node
    }

    /// Creates a styled card surface node specification with an optional title.
    ///
    /// # Arguments
    ///
    /// - `String` - Card heading text.
    ///
    /// # Returns
    ///
    /// - `Self` - Card specification.
    #[must_use]
    pub fn card(title: String) -> Self {
        let mut node: Self = Self::new(DynamicNodeKind::Card);
        node.set_text(title);
        node
    }

    /// Creates a native text node specification.
    ///
    /// # Arguments
    ///
    /// - `String` - UTF-8 text content.
    ///
    /// # Returns
    ///
    /// - `Self` - Text specification.
    #[must_use]
    pub fn text(content: String) -> Self {
        let mut node: Self = Self::new(DynamicNodeKind::Text);
        node.set_text(content);
        node
    }

    /// Creates an interactive button node specification dispatching `action` when clicked.
    ///
    /// # Arguments
    ///
    /// - `String` - Visible button label.
    /// - `String` - Action identifier emitted as `DynamicActionEvent`.
    ///
    /// # Returns
    ///
    /// - `Self` - Interactive button specification.
    #[must_use]
    pub fn button(label: String, action: String) -> Self {
        let mut node: Self = Self::new(DynamicNodeKind::Button);
        node.set_text(label).set_action(Some(action));
        node
    }

    /// Creates a compact pill badge node specification.
    ///
    /// # Arguments
    ///
    /// - `String` - Badge label text.
    ///
    /// # Returns
    ///
    /// - `Self` - Badge specification.
    #[must_use]
    pub fn badge(label: String) -> Self {
        let mut node: Self = Self::new(DynamicNodeKind::Badge);
        node.set_text(label);
        node
    }

    /// Creates a horizontal hairline divider node specification.
    ///
    /// # Returns
    ///
    /// - `Self` - Divider specification.
    #[must_use]
    pub fn divider() -> Self {
        Self::new(DynamicNodeKind::Divider)
    }

    /// Returns the optional action identifier attached to this node.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Node specification reference.
    ///
    /// # Returns
    ///
    /// - `Option<&str>` - Action identifier if interactive.
    #[must_use]
    pub fn action_name(&self) -> Option<&str> {
        let Self { action, .. } = self;
        action.as_deref()
    }

    /// Appends a child `DynamicNodeSpec` and returns `self` for fluent composition.
    ///
    /// # Arguments
    ///
    /// - `Self` - Parent specification.
    /// - `Self` - Child specification to append.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated parent specification.
    #[must_use]
    pub fn child(mut self, child: Self) -> Self {
        self.get_mut_children().push(child);
        self
    }

    /// Computes the deterministic cross-platform 64-bit FNV-1a checksum of this node tree.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Node specification reference.
    ///
    /// # Returns
    ///
    /// - `u64` - Deterministic checksum digest.
    #[must_use]
    pub fn checksum(&self) -> u64 {
        compute_spec_checksum(self)
    }
}

/// Signing and JSON serialization helpers for `DynamicComponentUpdate`.
impl DynamicComponentUpdate {
    /// Computes and stores the deterministic FNV-1a checksum of `self.spec`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable component update.
    ///
    /// # Returns
    ///
    /// - `&mut Self` - Mutable reference for chaining.
    pub fn sign(&mut self) -> &mut Self {
        let digest: u64 = self.get_spec().checksum();
        self.set_checksum(digest);
        self
    }

    /// Serializes this component update to JSON for OTA / remote delivery.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Component update reference.
    ///
    /// # Returns
    ///
    /// - `Result<String, DynamicUpdateError>` - JSON manifest string.
    pub fn to_json(&self) -> Result<String, DynamicUpdateError> {
        match to_string(self) {
            Ok(json) => Ok(json),
            Err(err) => Err(DynamicUpdateError::InvalidJson(err.to_string())),
        }
    }

    /// Deserializes a `DynamicComponentUpdate` from a JSON string.
    ///
    /// # Arguments
    ///
    /// - `&str` - JSON payload.
    ///
    /// # Returns
    ///
    /// - `Result<Self, DynamicUpdateError>` - Parsed component update.
    pub fn from_json(raw: &str) -> Result<Self, DynamicUpdateError> {
        match from_str(raw) {
            Ok(parsed) => Ok(parsed),
            Err(err) => Err(DynamicUpdateError::InvalidJson(err.to_string())),
        }
    }
}

/// Signing and JSON serialization helpers for `DynamicPageUpdate`.
impl DynamicPageUpdate {
    /// Computes and stores the deterministic FNV-1a checksum of `self.spec`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Mutable page update.
    ///
    /// # Returns
    ///
    /// - `&mut Self` - Mutable reference for chaining.
    pub fn sign(&mut self) -> &mut Self {
        let digest: u64 = self.get_spec().checksum();
        self.set_checksum(digest);
        self
    }

    /// Serializes this page update to JSON for OTA / remote delivery.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Page update reference.
    ///
    /// # Returns
    ///
    /// - `Result<String, DynamicUpdateError>` - JSON manifest string.
    pub fn to_json(&self) -> Result<String, DynamicUpdateError> {
        match to_string(self) {
            Ok(json) => Ok(json),
            Err(err) => Err(DynamicUpdateError::InvalidJson(err.to_string())),
        }
    }

    /// Deserializes a `DynamicPageUpdate` from a JSON string.
    ///
    /// # Arguments
    ///
    /// - `&str` - JSON payload.
    ///
    /// # Returns
    ///
    /// - `Result<Self, DynamicUpdateError>` - Parsed page update.
    pub fn from_json(raw: &str) -> Result<Self, DynamicUpdateError> {
        match from_str(raw) {
            Ok(parsed) => Ok(parsed),
            Err(err) => Err(DynamicUpdateError::InvalidJson(err.to_string())),
        }
    }
}

/// Builder and JSON manifest helpers for `DynamicUpdateBundle`.
impl DynamicUpdateBundle {
    /// Appends a component-level update to this atomic bundle.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source bundle.
    /// - `DynamicComponentUpdate` - Component update entry.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated bundle.
    #[must_use]
    pub fn push_component(mut self, update: DynamicComponentUpdate) -> Self {
        self.get_mut_components().push(update);
        self
    }

    /// Appends a page-level update to this atomic bundle.
    ///
    /// # Arguments
    ///
    /// - `Self` - Source bundle.
    /// - `DynamicPageUpdate` - Page update entry.
    ///
    /// # Returns
    ///
    /// - `Self` - Updated bundle.
    #[must_use]
    pub fn push_page(mut self, update: DynamicPageUpdate) -> Self {
        self.get_mut_pages().push(update);
        self
    }

    /// Serializes the complete bundle manifest to pretty-printed JSON.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Bundle reference.
    ///
    /// # Returns
    ///
    /// - `Result<String, DynamicUpdateError>` - JSON manifest string.
    pub fn to_json(&self) -> Result<String, DynamicUpdateError> {
        match to_string_pretty(self) {
            Ok(json) => Ok(json),
            Err(err) => Err(DynamicUpdateError::InvalidJson(err.to_string())),
        }
    }

    /// Deserializes a `DynamicUpdateBundle` from a JSON manifest string.
    ///
    /// # Arguments
    ///
    /// - `&str` - JSON bundle manifest.
    ///
    /// # Returns
    ///
    /// - `Result<Self, DynamicUpdateError>` - Parsed bundle manifest.
    pub fn from_json(raw: &str) -> Result<Self, DynamicUpdateError> {
        match from_str(raw) {
            Ok(parsed) => Ok(parsed),
            Err(err) => Err(DynamicUpdateError::InvalidJson(err.to_string())),
        }
    }
}

/// Default empty `DynamicUpdateHub`.
impl Default for DynamicUpdateHub {
    /// Creates an empty `DynamicUpdateHub` backed by fresh reactive signals.
    ///
    /// # Returns
    ///
    /// - `Self` - Initialized hub.
    fn default() -> Self {
        let state: DynamicHubState = DynamicHubState {
            components: HashMap::new(),
            component_signals: HashMap::new(),
            pages: HashMap::new(),
            page_signals: HashMap::new(),
            routes_signal: Signal::new_detached(0),
            telemetry_signal: Signal::new_detached(DynamicTelemetry::default()),
            last_action: Signal::new_detached(None),
            next_action_handler_id: 1,
            action_handlers: Vec::new(),
            hot_update_worker: None,
            hot_update_cache_dir: None,
            hot_update_sandbox: WasmSandboxConfig::default(),
            deferred_hot_candidate: None,
            hot_update_status: Signal::new_detached(HotUpdateLiveStatus::default()),
            hot_update_connected: false,
            guest_hot_swap: None,
            runtime_epoch: current_runtime_epoch(),
        };
        Self {
            inner: Rc::new(RefCell::new(state)),
            hot_update_attention: Arc::new(AtomicBool::new(false)),
        }
    }
}

/// Disposes all hub-owned detached signals when the final `DynamicUpdateHub` reference drops.
impl Drop for DynamicHubState {
    /// Releases every detached signal registered by this hub so repeated lifecycle cycles retain zero heap entries.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Hub interior state being dropped.
    fn drop(&mut self) {
        let Self {
            component_signals,
            page_signals,
            routes_signal,
            telemetry_signal,
            last_action,
            hot_update_worker,
            hot_update_status,
            runtime_epoch,
            ..
        } = self;
        if let Some(mut worker) = hot_update_worker.take() {
            worker.stop();
        }
        if *runtime_epoch != current_runtime_epoch() {
            return;
        }
        routes_signal.dispose();
        telemetry_signal.dispose();
        last_action.dispose();
        hot_update_status.dispose();
        for sig in component_signals.values() {
            sig.dispose();
        }
        for sig in page_signals.values() {
            sig.dispose();
        }
    }
}

/// Component-level, page-level, and atomic bundle dynamic update orchestration on `DynamicUpdateHub`.
impl DynamicUpdateHub {
    /// Applies a validated component-level dynamic update and surgically re-renders only that component slot.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Hub reference.
    /// - `DynamicComponentUpdate` - Incoming versioned component update.
    ///
    /// # Returns
    ///
    /// - `Result<u64, DynamicUpdateError>` - Newly active component version on success.
    pub fn apply_component(
        &self,
        update: DynamicComponentUpdate,
    ) -> Result<u64, DynamicUpdateError> {
        let id: String = update.get_id().trim().to_string();
        if id.is_empty() {
            self.record_rejection();
            return Err(DynamicUpdateError::EmptyTargetId);
        }
        let actual_checksum: u64 = update.get_spec().checksum();
        let expected_checksum: u64 = update.get_checksum();
        if expected_checksum != 0 && expected_checksum != actual_checksum {
            self.record_rejection();
            return Err(DynamicUpdateError::ChecksumMismatch {
                target: id,
                expected: expected_checksum,
                actual: actual_checksum,
            });
        }
        let incoming_ver: u64 = update.get_version();
        let allow_downgrade: bool = update.get_allow_downgrade();
        let rev_sig_opt: Result<
            (Signal<u64>, Signal<DynamicTelemetry>, DynamicTelemetry),
            DynamicUpdateError,
        > = self.with_state_mut(|state: &mut DynamicHubState| {
            let active_ver: u64 = state
                .components
                .get(&id)
                .and_then(|stack: &Vec<DynamicSlotRecord>| stack.last())
                .map(|rec: &DynamicSlotRecord| rec.version)
                .unwrap_or(0);
            if !allow_downgrade && incoming_ver <= active_ver {
                return Err(DynamicUpdateError::VersionRegression {
                    target: id.clone(),
                    current: active_ver,
                    incoming: incoming_ver,
                });
            }
            let record: DynamicSlotRecord = DynamicSlotRecord {
                version: incoming_ver,
                title: String::new(),
                checksum: actual_checksum,
                payload: DynamicPayload::Spec(update.spec),
            };
            if let Some(stack) = state.components.get_mut(&id) {
                stack.push(record);
            } else {
                let _: Option<Vec<DynamicSlotRecord>> =
                    state.components.insert(id.clone(), vec![record]);
            }
            let sig: Signal<u64> = if let Some(existing) = state.component_signals.get(&id) {
                *existing
            } else {
                let created: Signal<u64> = Signal::new_detached(0);
                let _: Option<Signal<u64>> = state.component_signals.insert(id, created);
                created
            };
            let mut tel: DynamicTelemetry = state.telemetry_signal.get_untracked();
            tel.set_components_applied(tel.get_components_applied().saturating_add(1));
            Ok((sig, state.telemetry_signal, tel))
        });
        match rev_sig_opt {
            Ok((sig, tel_sig, tel)) => {
                if tel_sig.has_subscribers() {
                    batch(|| {
                        let _: bool = {
                            if let Some(mut updated_value) = sig.try_get_untracked() {
                                {
                                    let item_val: &mut u64 = &mut updated_value;
                                    *item_val = item_val.wrapping_add(1);
                                }
                                sig.set(updated_value)
                            } else {
                                false
                            }
                        };
                        let _: bool = tel_sig.set(tel);
                    });
                } else {
                    let _: bool = tel_sig.set(tel);
                    let _: bool = {
                        if let Some(mut updated_value) = sig.try_get_untracked() {
                            {
                                let tex_v: &mut u64 = &mut updated_value;
                                *tex_v = tex_v.wrapping_add(1);
                            }
                            sig.set(updated_value)
                        } else {
                            false
                        }
                    };
                }
                Ok(incoming_ver)
            }
            Err(err) => {
                self.record_rejection();
                Err(err)
            }
        }
    }

    /// Parses and applies a JSON-encoded component-level dynamic update manifest.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Hub reference.
    /// - `&str` - JSON string encoding a `DynamicComponentUpdate`.
    ///
    /// # Returns
    ///
    /// - `Result<u64, DynamicUpdateError>` - Newly active component version on success.
    pub fn apply_component_json(&self, json: &str) -> Result<u64, DynamicUpdateError> {
        let update: DynamicComponentUpdate = match DynamicComponentUpdate::from_json(json) {
            Ok(parsed) => parsed,
            Err(err) => {
                self.record_rejection();
                return Err(err);
            }
        };
        self.apply_component(update)
    }

    /// Hot-swaps a component slot with a native Rust builder closure without rebuilding sibling UI.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Hub reference.
    /// - `String` - Target component slot ID.
    /// - `u64` - Monotonic version number.
    /// - `CallbackFn` - Zero-context native Rust UI builder closure.
    ///
    /// # Returns
    ///
    /// - `Result<u64, DynamicUpdateError>` - Newly active component version on success.
    pub fn swap_component_builder<CallbackFn>(
        &self,
        id: String,
        version: u64,
        builder: CallbackFn,
    ) -> Result<u64, DynamicUpdateError>
    where
        CallbackFn: Fn() -> NodeId + 'static,
    {
        let trimmed: String = id.trim().to_string();
        if trimmed.is_empty() {
            self.record_rejection();
            return Err(DynamicUpdateError::EmptyTargetId);
        }
        let builder_rc: Rc<dyn Fn() -> NodeId> = Rc::new(builder);
        let res: Result<
            (Signal<u64>, Signal<DynamicTelemetry>, DynamicTelemetry),
            DynamicUpdateError,
        > = self.with_state_mut(|state: &mut DynamicHubState| {
            let active_ver: u64 = state
                .components
                .get(&trimmed)
                .and_then(|stack: &Vec<DynamicSlotRecord>| stack.last())
                .map(|rec: &DynamicSlotRecord| rec.version)
                .unwrap_or(0);
            if version <= active_ver {
                return Err(DynamicUpdateError::VersionRegression {
                    target: trimmed.clone(),
                    current: active_ver,
                    incoming: version,
                });
            }
            let record: DynamicSlotRecord = DynamicSlotRecord {
                version,
                title: String::new(),
                checksum: 0,
                payload: DynamicPayload::Native(builder_rc),
            };
            state
                .components
                .entry(trimmed.clone())
                .or_default()
                .push(record);
            let sig: Signal<u64> = *state
                .component_signals
                .entry(trimmed)
                .or_insert_with(|| Signal::new_detached(0));
            let mut tel: DynamicTelemetry = state.telemetry_signal.get_untracked();
            tel.set_components_applied(tel.get_components_applied().saturating_add(1));
            Ok((sig, state.telemetry_signal, tel))
        });
        match res {
            Ok((sig, tel_sig, tel)) => {
                batch(|| {
                    let _: bool = {
                        if let Some(mut updated_value) = sig.try_get_untracked() {
                            {
                                let item_val: &mut u64 = &mut updated_value;
                                *item_val = item_val.wrapping_add(1);
                            }
                            sig.set(updated_value)
                        } else {
                            false
                        }
                    };
                    let _: bool = tel_sig.set(tel);
                });
                Ok(version)
            }
            Err(err) => {
                self.record_rejection();
                Err(err)
            }
        }
    }

    /// Rolls back a component slot to its previous revision (or `0` compiled fallback when the stack empties).
    ///
    /// # Arguments
    ///
    /// - `&Self` - Hub reference.
    /// - `&str` - Target component slot ID.
    ///
    /// # Returns
    ///
    /// - `Result<u64, DynamicUpdateError>` - Restored active version (`0` means compiled fallback).
    pub fn rollback_component(&self, id: &str) -> Result<u64, DynamicUpdateError> {
        let key: &str = id.trim();
        let res: Result<
            (u64, Signal<u64>, Signal<DynamicTelemetry>, DynamicTelemetry),
            DynamicUpdateError,
        > = self.with_state_mut(|state: &mut DynamicHubState| {
            let popped: bool = state
                .components
                .get_mut(key)
                .and_then(|stack: &mut Vec<DynamicSlotRecord>| stack.pop())
                .is_some();
            if !popped {
                return Err(DynamicUpdateError::NoHistoryToRollback(key.to_string()));
            }
            let next_ver: u64 = state
                .components
                .get(key)
                .and_then(|stack: &Vec<DynamicSlotRecord>| stack.last())
                .map(|rec: &DynamicSlotRecord| rec.version)
                .unwrap_or(0);
            let sig: Signal<u64> = if let Some(existing) = state.component_signals.get(key) {
                *existing
            } else {
                let created: Signal<u64> = Signal::new_detached(0);
                let _: Option<Signal<u64>> =
                    state.component_signals.insert(key.to_string(), created);
                created
            };
            let mut tel: DynamicTelemetry = state.telemetry_signal.get_untracked();
            tel.set_rollbacks(tel.get_rollbacks().saturating_add(1));
            Ok((next_ver, sig, state.telemetry_signal, tel))
        });
        let (next_ver, sig, tel_sig, tel): (
            u64,
            Signal<u64>,
            Signal<DynamicTelemetry>,
            DynamicTelemetry,
        ) = res?;
        if tel_sig.has_subscribers() {
            batch(|| {
                let _: bool = {
                    if let Some(mut updated_value) = sig.try_get_untracked() {
                        {
                            let item_val: &mut u64 = &mut updated_value;
                            *item_val = item_val.wrapping_add(1);
                        }
                        sig.set(updated_value)
                    } else {
                        false
                    }
                };
                let _: bool = tel_sig.set(tel);
            });
        } else {
            let _: bool = tel_sig.set(tel);
            let _: bool = {
                if let Some(mut updated_value) = sig.try_get_untracked() {
                    {
                        let tex_v: &mut u64 = &mut updated_value;
                        *tex_v = tex_v.wrapping_add(1);
                    }
                    sig.set(updated_value)
                } else {
                    false
                }
            };
        }
        Ok(next_ver)
    }

    /// Applies a validated page-level dynamic update (overriding an existing route or injecting a new one).
    ///
    /// # Arguments
    ///
    /// - `&Self` - Hub reference.
    /// - `DynamicPageUpdate` - Incoming versioned page update.
    ///
    /// # Returns
    ///
    /// - `Result<u64, DynamicUpdateError>` - Newly active page version on success.
    pub fn apply_page(&self, update: DynamicPageUpdate) -> Result<u64, DynamicUpdateError> {
        let route: String = normalize_dynamic_route(update.get_route());
        if route.is_empty() {
            self.record_rejection();
            return Err(DynamicUpdateError::EmptyTargetId);
        }
        let actual_checksum: u64 = update.get_spec().checksum();
        let expected_checksum: u64 = update.get_checksum();
        if expected_checksum != 0 && expected_checksum != actual_checksum {
            self.record_rejection();
            return Err(DynamicUpdateError::ChecksumMismatch {
                target: route,
                expected: expected_checksum,
                actual: actual_checksum,
            });
        }
        let incoming_ver: u64 = update.get_version();
        let allow_downgrade: bool = update.get_allow_downgrade();
        let res: Result<PageApplyCommit, DynamicUpdateError> =
            self.with_state_mut(|state: &mut DynamicHubState| {
                let is_new_route: bool = state
                    .pages
                    .get(&route)
                    .map(|stack: &Vec<DynamicSlotRecord>| stack.is_empty())
                    .unwrap_or(true);
                let active_ver: u64 = state
                    .pages
                    .get(&route)
                    .and_then(|stack: &Vec<DynamicSlotRecord>| stack.last())
                    .map(|rec: &DynamicSlotRecord| rec.version)
                    .unwrap_or(0);
                if !allow_downgrade && incoming_ver <= active_ver {
                    return Err(DynamicUpdateError::VersionRegression {
                        target: route.clone(),
                        current: active_ver,
                        incoming: incoming_ver,
                    });
                }
                let record: DynamicSlotRecord = DynamicSlotRecord {
                    version: incoming_ver,
                    title: update.title,
                    checksum: actual_checksum,
                    payload: DynamicPayload::Spec(update.spec),
                };
                state.pages.entry(route.clone()).or_default().push(record);
                let page_sig: Signal<u64> = *state
                    .page_signals
                    .entry(route)
                    .or_insert_with(|| Signal::new_detached(0));
                let mut tel: DynamicTelemetry = state.telemetry_signal.get_untracked();
                tel.set_pages_applied(tel.get_pages_applied().saturating_add(1));
                Ok(PageApplyCommit {
                    page_sig,
                    routes_sig: state.routes_signal,
                    tel_sig: state.telemetry_signal,
                    tel,
                    is_new_route,
                })
            });
        match res {
            Ok(PageApplyCommit {
                page_sig,
                routes_sig,
                tel_sig,
                tel,
                is_new_route,
            }) => {
                batch(|| {
                    let _: bool = {
                        if let Some(mut updated_value) = page_sig.try_get_untracked() {
                            {
                                let item_val: &mut u64 = &mut updated_value;
                                *item_val = item_val.wrapping_add(1);
                            }
                            page_sig.set(updated_value)
                        } else {
                            false
                        }
                    };
                    if is_new_route {
                        let _: bool = {
                            if let Some(mut updated_value) = routes_sig.try_get_untracked() {
                                {
                                    let tex_v: &mut u64 = &mut updated_value;
                                    *tex_v = tex_v.wrapping_add(1);
                                }
                                routes_sig.set(updated_value)
                            } else {
                                false
                            }
                        };
                    }
                    let _: bool = tel_sig.set(tel);
                });
                Ok(incoming_ver)
            }
            Err(err) => {
                self.record_rejection();
                Err(err)
            }
        }
    }

    /// Parses and applies a JSON-encoded page-level dynamic update manifest.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Hub reference.
    /// - `&str` - JSON string encoding a `DynamicPageUpdate`.
    ///
    /// # Returns
    ///
    /// - `Result<u64, DynamicUpdateError>` - Newly active page version on success.
    pub fn apply_page_json(&self, json: &str) -> Result<u64, DynamicUpdateError> {
        let update: DynamicPageUpdate = match DynamicPageUpdate::from_json(json) {
            Ok(parsed) => parsed,
            Err(err) => {
                self.record_rejection();
                return Err(err);
            }
        };
        self.apply_page(update)
    }

    /// Hot-swaps a page route with a native Rust page builder closure.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Hub reference.
    /// - `String` - Target route path.
    /// - `String` - Page title.
    /// - `u64` - Monotonic page version number.
    /// - `CallbackFn` - Zero-context native Rust page builder closure.
    ///
    /// # Returns
    ///
    /// - `Result<u64, DynamicUpdateError>` - Newly active page version on success.
    pub fn swap_page_builder<CallbackFn>(
        &self,
        route: String,
        title: String,
        version: u64,
        builder: CallbackFn,
    ) -> Result<u64, DynamicUpdateError>
    where
        CallbackFn: Fn() -> NodeId + 'static,
    {
        let normalized: String = normalize_dynamic_route(&route);
        if normalized.is_empty() {
            self.record_rejection();
            return Err(DynamicUpdateError::EmptyTargetId);
        }
        let builder_rc: Rc<dyn Fn() -> NodeId> = Rc::new(builder);
        let res: Result<PageApplyCommit, DynamicUpdateError> =
            self.with_state_mut(|state: &mut DynamicHubState| {
                let is_new_route: bool = state
                    .pages
                    .get(&normalized)
                    .map(|stack: &Vec<DynamicSlotRecord>| stack.is_empty())
                    .unwrap_or(true);
                let active_ver: u64 = state
                    .pages
                    .get(&normalized)
                    .and_then(|stack: &Vec<DynamicSlotRecord>| stack.last())
                    .map(|rec: &DynamicSlotRecord| rec.version)
                    .unwrap_or(0);
                if version <= active_ver {
                    return Err(DynamicUpdateError::VersionRegression {
                        target: normalized.clone(),
                        current: active_ver,
                        incoming: version,
                    });
                }
                let record: DynamicSlotRecord = DynamicSlotRecord {
                    version,
                    title,
                    checksum: 0,
                    payload: DynamicPayload::Native(builder_rc),
                };
                state
                    .pages
                    .entry(normalized.clone())
                    .or_default()
                    .push(record);
                let page_sig: Signal<u64> = *state
                    .page_signals
                    .entry(normalized)
                    .or_insert_with(|| Signal::new_detached(0));
                let mut tel: DynamicTelemetry = state.telemetry_signal.get_untracked();
                tel.set_pages_applied(tel.get_pages_applied().saturating_add(1));
                Ok(PageApplyCommit {
                    page_sig,
                    routes_sig: state.routes_signal,
                    tel_sig: state.telemetry_signal,
                    tel,
                    is_new_route,
                })
            });
        match res {
            Ok(PageApplyCommit {
                page_sig,
                routes_sig,
                tel_sig,
                tel,
                is_new_route,
            }) => {
                batch(|| {
                    let _: bool = {
                        if let Some(mut updated_value) = page_sig.try_get_untracked() {
                            {
                                let item_val: &mut u64 = &mut updated_value;
                                *item_val = item_val.wrapping_add(1);
                            }
                            page_sig.set(updated_value)
                        } else {
                            false
                        }
                    };
                    if is_new_route {
                        let _: bool = {
                            if let Some(mut updated_value) = routes_sig.try_get_untracked() {
                                {
                                    let tex_v: &mut u64 = &mut updated_value;
                                    *tex_v = tex_v.wrapping_add(1);
                                }
                                routes_sig.set(updated_value)
                            } else {
                                false
                            }
                        };
                    }
                    let _: bool = tel_sig.set(tel);
                });
                Ok(version)
            }
            Err(err) => {
                self.record_rejection();
                Err(err)
            }
        }
    }

    /// Rolls back a dynamically updated page to its previous revision (or `0` compiled fallback).
    ///
    /// # Arguments
    ///
    /// - `&Self` - Hub reference.
    /// - `&str` - Target route path.
    ///
    /// # Returns
    ///
    /// - `Result<u64, DynamicUpdateError>` - Restored page version (`0` means fallback / removed).
    pub fn rollback_page(&self, route: &str) -> Result<u64, DynamicUpdateError> {
        let normalized: String = normalize_dynamic_route(route);
        let res: Result<PageRollbackCommit, DynamicUpdateError> =
            self.with_state_mut(|state: &mut DynamicHubState| {
                let popped: bool = state
                    .pages
                    .get_mut(&normalized)
                    .and_then(|stack: &mut Vec<DynamicSlotRecord>| stack.pop())
                    .is_some();
                if !popped {
                    return Err(DynamicUpdateError::NoHistoryToRollback(normalized.clone()));
                }
                let next_ver: u64 = state
                    .pages
                    .get(&normalized)
                    .and_then(|stack: &Vec<DynamicSlotRecord>| stack.last())
                    .map(|rec: &DynamicSlotRecord| rec.version)
                    .unwrap_or(0);
                let route_removed: bool = next_ver == 0;
                let page_sig: Signal<u64> = *state
                    .page_signals
                    .entry(normalized)
                    .or_insert_with(|| Signal::new_detached(0));
                let mut tel: DynamicTelemetry = state.telemetry_signal.get_untracked();
                tel.set_rollbacks(tel.get_rollbacks().saturating_add(1));
                Ok(PageRollbackCommit {
                    next_ver,
                    page_sig,
                    routes_sig: state.routes_signal,
                    tel_sig: state.telemetry_signal,
                    tel,
                    route_removed,
                })
            });
        let PageRollbackCommit {
            next_ver,
            page_sig,
            routes_sig,
            tel_sig,
            tel,
            route_removed,
        } = res?;
        batch(|| {
            let _: bool = {
                if let Some(mut updated_value) = page_sig.try_get_untracked() {
                    {
                        let item_val: &mut u64 = &mut updated_value;
                        *item_val = item_val.wrapping_add(1);
                    }
                    page_sig.set(updated_value)
                } else {
                    false
                }
            };
            if route_removed {
                let _: bool = {
                    if let Some(mut updated_value) = routes_sig.try_get_untracked() {
                        {
                            let tex_v: &mut u64 = &mut updated_value;
                            *tex_v = tex_v.wrapping_add(1);
                        }
                        routes_sig.set(updated_value)
                    } else {
                        false
                    }
                };
            }
            let _: bool = tel_sig.set(tel);
        });
        Ok(next_ver)
    }

    /// Validates all component and page entries in `bundle` before committing them atomically in a single `batch`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Hub reference.
    /// - `DynamicUpdateBundle` - Multi-target atomic release bundle.
    ///
    /// # Returns
    ///
    /// - `Result<DynamicTelemetry, DynamicUpdateError>` - Updated telemetry snapshot on full commit, or error with zero partial mutation.
    pub fn apply_bundle(
        &self,
        bundle: DynamicUpdateBundle,
    ) -> Result<DynamicTelemetry, DynamicUpdateError> {
        let validation: Result<BundleApplyCommit, DynamicUpdateError> =
            self.with_state_mut(|state: &mut DynamicHubState| {
                let mut staged_comp_vers: HashMap<String, u64> = HashMap::new();
                let mut comp_checksums: Vec<u64> = Vec::with_capacity(bundle.components.len());
                for comp in bundle.components.iter() {
                    let id: String = comp.get_id().trim().to_string();
                    if id.is_empty() {
                        return Err(DynamicUpdateError::EmptyTargetId);
                    }
                    let actual: u64 = comp.get_spec().checksum();
                    let expected: u64 = comp.get_checksum();
                    if expected != 0 && expected != actual {
                        return Err(DynamicUpdateError::ChecksumMismatch {
                            target: id,
                            expected,
                            actual,
                        });
                    }
                    let cur: u64 = staged_comp_vers.get(&id).copied().unwrap_or_else(|| {
                        state
                            .components
                            .get(&id)
                            .and_then(|source_val: &Vec<DynamicSlotRecord>| source_val.last())
                            .map(|red_val: &DynamicSlotRecord| red_val.version)
                            .unwrap_or(0)
                    });
                    if !comp.get_allow_downgrade() && comp.get_version() <= cur {
                        return Err(DynamicUpdateError::VersionRegression {
                            target: id,
                            current: cur,
                            incoming: comp.get_version(),
                        });
                    }
                    staged_comp_vers.insert(id, comp.get_version());
                    comp_checksums.push(actual);
                }
                let mut staged_page_vers: HashMap<String, u64> = HashMap::new();
                let mut page_checksums: Vec<u64> = Vec::with_capacity(bundle.pages.len());
                for page in bundle.pages.iter() {
                    let route: String = normalize_dynamic_route(page.get_route());
                    if route.is_empty() {
                        return Err(DynamicUpdateError::EmptyTargetId);
                    }
                    let actual: u64 = page.get_spec().checksum();
                    let expected: u64 = page.get_checksum();
                    if expected != 0 && expected != actual {
                        return Err(DynamicUpdateError::ChecksumMismatch {
                            target: route,
                            expected,
                            actual,
                        });
                    }
                    let cur: u64 = staged_page_vers.get(&route).copied().unwrap_or_else(|| {
                        state
                            .pages
                            .get(&route)
                            .and_then(|scale_val: &Vec<DynamicSlotRecord>| scale_val.last())
                            .map(|radius_val: &DynamicSlotRecord| radius_val.version)
                            .unwrap_or(0)
                    });
                    if !page.get_allow_downgrade() && page.get_version() <= cur {
                        return Err(DynamicUpdateError::VersionRegression {
                            target: route,
                            current: cur,
                            incoming: page.get_version(),
                        });
                    }
                    staged_page_vers.insert(route, page.get_version());
                    page_checksums.push(actual);
                }
                let mut dirty_signals: Vec<Signal<u64>> =
                    Vec::with_capacity(bundle.components.len() + bundle.pages.len());
                let mut tel: DynamicTelemetry = state.telemetry_signal.get_untracked();
                for (comp, digest) in bundle.components.into_iter().zip(comp_checksums) {
                    let id: String = comp.get_id().trim().to_string();
                    let record: DynamicSlotRecord = DynamicSlotRecord {
                        version: comp.version,
                        title: String::new(),
                        checksum: digest,
                        payload: DynamicPayload::Spec(comp.spec),
                    };
                    state.components.entry(id.clone()).or_default().push(record);
                    let sig: Signal<u64> = *state
                        .component_signals
                        .entry(id)
                        .or_insert_with(|| Signal::new_detached(0));
                    dirty_signals.push(sig);
                    tel.set_components_applied(tel.get_components_applied().saturating_add(1));
                }
                let mut added_route: bool = false;
                for (page, digest) in bundle.pages.into_iter().zip(page_checksums) {
                    let route: String = normalize_dynamic_route(page.get_route());
                    let is_new: bool = state
                        .pages
                        .get(&route)
                        .map(|series_item: &Vec<DynamicSlotRecord>| series_item.is_empty())
                        .unwrap_or(true);
                    if is_new {
                        added_route = true;
                    }
                    let record: DynamicSlotRecord = DynamicSlotRecord {
                        version: page.version,
                        title: page.title,
                        checksum: digest,
                        payload: DynamicPayload::Spec(page.spec),
                    };
                    state.pages.entry(route.clone()).or_default().push(record);
                    let sig: Signal<u64> = *state
                        .page_signals
                        .entry(route)
                        .or_insert_with(|| Signal::new_detached(0));
                    dirty_signals.push(sig);
                    tel.set_pages_applied(tel.get_pages_applied().saturating_add(1));
                }
                Ok(BundleApplyCommit {
                    dirty_signals,
                    added_route,
                    routes_sig: state.routes_signal,
                    tel_sig: state.telemetry_signal,
                    tel,
                })
            });
        match validation {
            Ok(BundleApplyCommit {
                dirty_signals,
                added_route,
                routes_sig,
                tel_sig,
                tel,
            }) => {
                batch(|| {
                    for sig in dirty_signals.into_iter() {
                        let _: bool = {
                            if let Some(mut updated_value) = sig.try_get_untracked() {
                                {
                                    let item_val: &mut u64 = &mut updated_value;
                                    *item_val = item_val.wrapping_add(1);
                                }
                                sig.set(updated_value)
                            } else {
                                false
                            }
                        };
                    }
                    if added_route {
                        let _: bool = {
                            if let Some(mut updated_value) = routes_sig.try_get_untracked() {
                                {
                                    let tex_v: &mut u64 = &mut updated_value;
                                    *tex_v = tex_v.wrapping_add(1);
                                }
                                routes_sig.set(updated_value)
                            } else {
                                false
                            }
                        };
                    }
                    let _: bool = tel_sig.set(tel);
                });
                Ok(tel)
            }
            Err(err) => {
                self.record_rejection();
                Err(err)
            }
        }
    }

    /// Parses and atomically applies a JSON-encoded `DynamicUpdateBundle` manifest.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Hub reference.
    /// - `&str` - JSON bundle manifest string.
    ///
    /// # Returns
    ///
    /// - `Result<DynamicTelemetry, DynamicUpdateError>` - Updated telemetry snapshot on success.
    pub fn apply_bundle_json(&self, json: &str) -> Result<DynamicTelemetry, DynamicUpdateError> {
        let bundle: DynamicUpdateBundle = match DynamicUpdateBundle::from_json(json) {
            Ok(parsed) => parsed,
            Err(err) => {
                self.record_rejection();
                return Err(err);
            }
        };
        self.apply_bundle(bundle)
    }

    /// Registers an action callback invoked whenever a button inside a dynamically updated component or page is clicked.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Hub reference.
    /// - `CallbackFn` - Action callback receiving `&DynamicActionEvent`.
    ///
    /// # Returns
    ///
    /// - `u64` - Unique listener handle passed to `off_action` to unsubscribe.
    pub fn on_action<CallbackFn>(&self, handler: CallbackFn) -> u64
    where
        CallbackFn: FnMut(&DynamicActionEvent) + 'static,
    {
        let callback_fn: DynamicActionCallback = Rc::new(RefCell::new(handler));
        self.with_state_mut(|state: &mut DynamicHubState| {
            let listener_id: u64 = state.next_action_handler_id;
            state.next_action_handler_id = state.next_action_handler_id.saturating_add(1).max(1);
            state.action_handlers.push((listener_id, callback_fn));
            listener_id
        })
    }

    /// Unsubscribes a previously registered action listener by its handle returned from `on_action`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Hub reference.
    /// - `u64` - Listener handle returned by `on_action`.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when a matching listener was removed.
    pub fn off_action(&self, listener_id: u64) -> bool {
        self.with_state_mut(|state: &mut DynamicHubState| {
            let before: usize = state.action_handlers.len();
            state
                .action_handlers
                .retain(|(id, _): &(u64, DynamicActionCallback)| *id != listener_id);
            state.action_handlers.len() < before
        })
    }

    /// Dispatches a `DynamicActionEvent` to all registered handlers and updates `last_action` + telemetry.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Hub reference.
    /// - `DynamicActionEvent` - Action event emitted by a dynamic control.
    pub fn dispatch_action(&self, event: DynamicActionEvent) {
        let (handlers, last_sig, tel_sig, next_tel): (
            Vec<DynamicActionCallback>,
            Signal<Option<DynamicActionEvent>>,
            Signal<DynamicTelemetry>,
            DynamicTelemetry,
        ) = self.with_state_mut(|state: &mut DynamicHubState| {
            let mut tel: DynamicTelemetry = state.telemetry_signal.get_untracked();
            tel.set_actions_dispatched(tel.get_actions_dispatched().saturating_add(1));
            let active_handlers: Vec<DynamicActionCallback> = state
                .action_handlers
                .iter()
                .map(|(_, cb): &(u64, DynamicActionCallback)| Rc::clone(cb))
                .collect();
            (
                active_handlers,
                state.last_action,
                state.telemetry_signal,
                tel,
            )
        });
        batch(|| {
            let _: bool = last_sig.set(Some(event.clone()));
            let _: bool = tel_sig.set(next_tel);
        });
        for callback_fn in handlers.into_iter() {
            if let Ok(mut func) = callback_fn.try_borrow_mut() {
                func(&event);
            }
        }
    }

    /// Returns the dedicated reactive revision signal for component slot `id`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Hub reference.
    /// - `&str` - Component slot identifier.
    ///
    /// # Returns
    ///
    /// - `Signal<u64>` - Surgical revision signal bumped only when `id` updates.
    #[must_use]
    pub fn component_revision_signal(&self, id: &str) -> Signal<u64> {
        let key: String = id.trim().to_string();
        self.with_state_mut(|state: &mut DynamicHubState| {
            *state
                .component_signals
                .entry(key)
                .or_insert_with(|| Signal::new_detached(0))
        })
    }

    /// Returns the dedicated reactive revision signal for page `route`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Hub reference.
    /// - `&str` - Target route path.
    ///
    /// # Returns
    ///
    /// - `Signal<u64>` - Surgical revision signal bumped only when `route` updates.
    #[must_use]
    pub fn page_revision_signal(&self, route: &str) -> Signal<u64> {
        let key: String = normalize_dynamic_route(route);
        self.with_state_mut(|state: &mut DynamicHubState| {
            *state
                .page_signals
                .entry(key)
                .or_insert_with(|| Signal::new_detached(0))
        })
    }

    /// Returns the currently active dynamic version for component slot `id` (`0` means compiled fallback).
    ///
    /// # Arguments
    ///
    /// - `&Self` - Hub reference.
    /// - `&str` - Component slot identifier.
    ///
    /// # Returns
    ///
    /// - `u64` - Active component version.
    #[must_use]
    pub fn component_version(&self, id: &str) -> u64 {
        let key: &str = id.trim();
        self.with_state(|state: &DynamicHubState| {
            state
                .components
                .get(key)
                .and_then(|stack: &Vec<DynamicSlotRecord>| stack.last())
                .map(|rec: &DynamicSlotRecord| rec.version)
                .unwrap_or(0)
        })
    }

    /// Returns the number of stacked dynamic revisions retained for component slot `id`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Hub reference.
    /// - `&str` - Component slot identifier.
    ///
    /// # Returns
    ///
    /// - `usize` - Number of revisions on the rollback stack.
    #[must_use]
    pub fn component_history_len(&self, id: &str) -> usize {
        let key: &str = id.trim();
        self.with_state(|state: &DynamicHubState| {
            state
                .components
                .get(key)
                .map(|stack: &Vec<DynamicSlotRecord>| stack.len())
                .unwrap_or(0)
        })
    }

    /// Returns the currently active dynamic version for page `route` (`0` means compiled fallback).
    ///
    /// # Arguments
    ///
    /// - `&Self` - Hub reference.
    /// - `&str` - Page route path.
    ///
    /// # Returns
    ///
    /// - `u64` - Active page version.
    #[must_use]
    pub fn page_version(&self, route: &str) -> u64 {
        let key: String = normalize_dynamic_route(route);
        self.with_state(|state: &DynamicHubState| {
            state
                .pages
                .get(&key)
                .and_then(|stack: &Vec<DynamicSlotRecord>| stack.last())
                .map(|rec: &DynamicSlotRecord| rec.version)
                .unwrap_or(0)
        })
    }

    /// Returns the active dynamic page title for `route` if a dynamic page is mounted for it.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Hub reference.
    /// - `&str` - Page route path.
    ///
    /// # Returns
    ///
    /// - `Option<String>` - Active dynamic page title if any.
    #[must_use]
    pub fn page_title(&self, route: &str) -> Option<String> {
        let key: String = normalize_dynamic_route(route);
        self.with_state(|state: &DynamicHubState| {
            state
                .pages
                .get(&key)
                .and_then(|stack: &Vec<DynamicSlotRecord>| stack.last())
                .map(|rec: &DynamicSlotRecord| rec.title.clone())
        })
    }

    /// Returns `true` when `route` currently has an active dynamic page override or injected page.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Hub reference.
    /// - `&str` - Page route path.
    ///
    /// # Returns
    ///
    /// - `bool` - True when a dynamic page payload is active for `route`.
    #[must_use]
    pub fn has_dynamic_page(&self, route: &str) -> bool {
        self.page_version(route) > 0
    }

    /// Returns the sorted list of all routes currently carrying active dynamic page payloads.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Hub reference.
    ///
    /// # Returns
    ///
    /// - `Vec<String>` - Sorted active dynamic route paths.
    #[must_use]
    pub fn registered_routes(&self) -> Vec<String> {
        self.with_state(|state: &DynamicHubState| {
            let mut routes: Vec<String> = state
                .pages
                .iter()
                .filter(|(_, stack): &(&String, &Vec<DynamicSlotRecord>)| !stack.is_empty())
                .map(|(route, _): (&String, &Vec<DynamicSlotRecord>)| route.clone())
                .collect();
            routes.sort();
            routes
        })
    }

    /// Returns the reactive signal bumped whenever dynamic routes are added or removed.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Hub reference.
    ///
    /// # Returns
    ///
    /// - `Signal<u64>` - Reactive route-set revision signal.
    #[must_use]
    pub fn routes_signal(&self) -> Signal<u64> {
        let Self { inner, .. } = self;
        inner
            .try_borrow()
            .map(|state: Ref<'_, DynamicHubState>| state.routes_signal)
            .unwrap_or_else(|_| Signal::new_detached(0))
    }

    /// Returns the reactive telemetry snapshot signal.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Hub reference.
    ///
    /// # Returns
    ///
    /// - `Signal<DynamicTelemetry>` - Reactive dynamic update telemetry signal.
    #[must_use]
    pub fn telemetry(&self) -> Signal<DynamicTelemetry> {
        let Self { inner, .. } = self;
        inner
            .try_borrow()
            .map(|state: Ref<'_, DynamicHubState>| state.telemetry_signal)
            .unwrap_or_else(|_| Signal::new_detached(DynamicTelemetry::default()))
    }

    /// Returns the reactive signal storing the most recently dispatched `DynamicActionEvent`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Hub reference.
    ///
    /// # Returns
    ///
    /// - `Signal<Option<DynamicActionEvent>>` - Reactive latest action signal.
    #[must_use]
    pub fn last_action(&self) -> Signal<Option<DynamicActionEvent>> {
        let Self { inner, .. } = self;
        inner
            .try_borrow()
            .map(|state: Ref<'_, DynamicHubState>| state.last_action)
            .unwrap_or_else(|_| Signal::new_detached(None))
    }

    /// Mounts the active dynamic payload for component slot `id`, or executes `fallback` if none is active.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Hub reference.
    /// - `&str` - Component slot identifier.
    /// - `&DynamicSlotFallback` - Compiled fallback builder closure.
    ///
    /// # Returns
    ///
    /// - `NodeId` - Mounted native scene node handle.
    #[must_use]
    pub fn mount_component_or_fallback(&self, id: &str, node_id: &DynamicSlotFallback) -> NodeId {
        let key: &str = id.trim();
        let Self { inner, .. } = self;
        let native_builder: Option<DynamicSlotFallback> = if let Ok(state) = inner.try_borrow() {
            match state
                .components
                .get(key)
                .and_then(|stack: &Vec<DynamicSlotRecord>| stack.last())
                .map(|rec: &DynamicSlotRecord| &rec.payload)
            {
                Some(DynamicPayload::Spec(spec)) => {
                    return mount_dynamic_spec(spec, key, self);
                }
                Some(DynamicPayload::Native(builder)) => Some(Rc::clone(builder)),
                None => None,
            }
        } else {
            None
        };
        if let Some(builder) = native_builder {
            builder()
        } else {
            node_id()
        }
    }

    /// Mounts the active dynamic payload for page `route`, or executes `fallback` if none is active.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Hub reference.
    /// - `&str` - Target route path.
    /// - `&DynamicSlotFallback` - Compiled fallback page builder closure.
    ///
    /// # Returns
    ///
    /// - `NodeId` - Mounted native page node handle.
    #[must_use]
    pub fn mount_page_or_fallback(&self, route: &str, fallback: &DynamicSlotFallback) -> NodeId {
        let trimmed: &str = route.trim();
        let owned_key: String = if trimmed.is_empty() || trimmed.starts_with('/') {
            String::new()
        } else {
            format!("/{trimmed}")
        };
        let key: &str = if owned_key.is_empty() {
            trimmed
        } else {
            owned_key.as_str()
        };
        let Self { inner, .. } = self;
        let native_builder: Option<Rc<dyn Fn() -> NodeId>> = if let Ok(state) = inner.try_borrow() {
            match state
                .pages
                .get(key)
                .and_then(|stack: &Vec<DynamicSlotRecord>| stack.last())
                .map(|rec: &DynamicSlotRecord| &rec.payload)
            {
                Some(DynamicPayload::Spec(spec)) => {
                    return mount_dynamic_spec(spec, key, self);
                }
                Some(DynamicPayload::Native(builder)) => Some(Rc::clone(builder)),
                None => None,
            }
        } else {
            None
        };
        if let Some(builder) = native_builder {
            builder()
        } else {
            fallback()
        }
    }

    /// Increments the rejected-update telemetry counter safely outside any active state borrow.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Hub reference.
    fn record_rejection(&self) {
        let tel_sig: Signal<DynamicTelemetry> = self.telemetry();
        let mut next_tel: DynamicTelemetry = tel_sig.get_untracked();
        next_tel.set_rejected(next_tel.get_rejected().saturating_add(1));
        let _: bool = tel_sig.set(next_tel);
    }

    /// Executes a read-only closure on the internal `DynamicHubState` via safe `try_borrow`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Hub reference.
    /// - `CallbackFn` - Reader closure.
    ///
    /// # Returns
    ///
    /// - `ReturnValue` - Closure return value or `R::default()` if re-entrantly borrowed.
    fn with_state<CallbackFn, ReturnValue>(&self, operation: CallbackFn) -> ReturnValue
    where
        CallbackFn: FnOnce(&DynamicHubState) -> ReturnValue,
        ReturnValue: Default,
    {
        let Self { inner, .. } = self;
        match inner.try_borrow() {
            Ok(guard) => operation(&guard),
            Err(_) => ReturnValue::default(),
        }
    }

    /// Executes a mutable closure on the internal `DynamicHubState` via safe `try_borrow_mut`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Hub reference.
    /// - `CallbackFn` - Mutator closure.
    ///
    /// # Returns
    ///
    /// - `ReturnValue` - Closure return value.
    fn with_state_mut<CallbackFn, ReturnValue>(&self, operation: CallbackFn) -> ReturnValue
    where
        CallbackFn: FnOnce(&mut DynamicHubState) -> ReturnValue,
    {
        let Self { inner, .. } = self;
        if let Ok(mut guard) = inner.try_borrow_mut() {
            return operation(&mut guard);
        }
        let mut fallback: DynamicHubState = DynamicHubState {
            components: HashMap::new(),
            component_signals: HashMap::new(),
            pages: HashMap::new(),
            page_signals: HashMap::new(),
            routes_signal: Signal::new_detached(0),
            telemetry_signal: Signal::new_detached(DynamicTelemetry::default()),
            last_action: Signal::new_detached(None),
            next_action_handler_id: 1,
            action_handlers: Vec::new(),
            hot_update_worker: None,
            hot_update_cache_dir: None,
            hot_update_sandbox: WasmSandboxConfig::default(),
            deferred_hot_candidate: None,
            hot_update_status: Signal::new_detached(HotUpdateLiveStatus::default()),
            hot_update_connected: false,
            guest_hot_swap: None,
            runtime_epoch: current_runtime_epoch(),
        };
        operation(&mut fallback)
    }
}

/// Default `Lifecycle` hooks for `DynamicComponentSlot`.
impl Lifecycle for DynamicComponentSlot {}

/// `Component` implementation mounting a surgically updatable component slot.
impl Component for DynamicComponentSlot {
    /// Renders the host container and subscribes ONLY to this slot's dedicated revision signal.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Component slot descriptor.
    ///
    /// # Returns
    ///
    /// - `NodeId` - Mounted slot host handle.
    fn render(&self) -> NodeId {
        let mut ctx: Context = current_context();
        let host_style: Style = self.get_style();
        let Self {
            id, fallback, hub, ..
        } = self;
        let slot_id: String = id.clone();
        let node_id: Rc<dyn Fn() -> NodeId> = fallback.clone();
        let active_hub: DynamicUpdateHub =
            hub.clone().unwrap_or_else(|| ctx.get_dynamic_hub().clone());
        let rev_sig: Signal<u64> = active_hub.component_revision_signal(&slot_id);
        let effective_style: Style = if host_style == Style::default() {
            Style::default().column().width(Length::Percent(100.0))
        } else {
            host_style
        };
        let host: NodeId = ctx.view(effective_style);
        let safe_sig: Signal<SafeAreaInsets> = ctx.get_safe_area();
        ctx.bind_children(host, move || {
            let _: u64 = rev_sig.get();
            let mounted: NodeId = active_hub.mount_component_or_fallback(&slot_id, &node_id);
            if slot_id == WASM_GLOBAL_ROOT_SLOT && active_hub.component_version(&slot_id) > 0 {
                let safe: SafeAreaInsets = safe_sig.get();
                let mut ui_context: Context = current_context();
                let scroller: NodeId = ui_context.scroll_view(
                    Style::default()
                        .column()
                        .width(Length::Percent(100.0))
                        .height(Length::Percent(100.0))
                        .align(AlignItems::Center)
                        .background(Color::hex(0xF8FAFC))
                        .padding(Edges::new(
                            safe.get_top() + 16.0,
                            safe.get_right() + 16.0,
                            safe.get_bottom() + 24.0,
                            safe.get_left() + 16.0,
                        )),
                );
                let container: NodeId = ui_context.view(
                    Style::default()
                        .column()
                        .width(Length::Percent(100.0))
                        .max_width(Length::Number(1040.0)),
                );
                ui_context.append(container, mounted);
                ui_context.append(scroller, container);
                vec![scroller]
            } else {
                vec![mounted]
            }
        });
        host
    }
}

/// Default `Lifecycle` hooks for `DynamicPageSlot`.
impl Lifecycle for DynamicPageSlot {}

/// `Component` implementation mounting a surgically updatable page slot for a fixed route.
impl Component for DynamicPageSlot {
    /// Renders the page container and subscribes ONLY to this route's dedicated revision signal.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Page slot descriptor.
    ///
    /// # Returns
    ///
    /// - `NodeId` - Mounted page slot host handle.
    fn render(&self) -> NodeId {
        let mut ctx: Context = current_context();
        let host_style: Style = self.get_style();
        let Self {
            route,
            fallback,
            hub,
            ..
        } = self;
        let normalized: String = normalize_dynamic_route(route);
        let node_id: Rc<dyn Fn() -> NodeId> = fallback.clone();
        let active_hub: DynamicUpdateHub =
            hub.clone().unwrap_or_else(|| ctx.get_dynamic_hub().clone());
        let rev_sig: Signal<u64> = active_hub.page_revision_signal(&normalized);
        let effective_style: Style = if host_style == Style::default() {
            Style::default().column().width(Length::Percent(100.0))
        } else {
            host_style
        };
        let host: NodeId = ctx.view(effective_style);
        ctx.bind_children(host, move || {
            let _: u64 = rev_sig.get();
            vec![active_hub.mount_page_or_fallback(&normalized, &node_id)]
        });
        host
    }
}

/// Default `Lifecycle` hooks for `DynamicPageOutlet`.
impl Lifecycle for DynamicPageOutlet {}

/// `Component` implementation mounting a reactive route-driven dynamic page outlet.
impl Component for DynamicPageOutlet {
    /// Renders a dynamic route outlet reacting to both route switches and live page-level updates.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Page outlet descriptor.
    ///
    /// # Returns
    ///
    /// - `NodeId` - Mounted outlet host handle.
    fn render(&self) -> NodeId {
        let mut ctx: Context = current_context();
        let route_sig: Signal<String> = self.get_route();
        let host_style: Style = self.get_style();
        let Self { fallback, hub, .. } = self;
        let fb_outer: Rc<dyn Fn(&str) -> NodeId> = fallback.clone();
        let active_hub: DynamicUpdateHub =
            hub.clone().unwrap_or_else(|| ctx.get_dynamic_hub().clone());
        let effective_style: Style = if host_style == Style::default() {
            Style::default().column().width(Length::Percent(100.0))
        } else {
            host_style
        };
        let host: NodeId = ctx.view(effective_style);
        let scene_for_anim: SceneHandle = ctx.get_scene().clone();
        let prev_route_cell: Rc<RefCell<Option<String>>> = Rc::new(RefCell::new(None));
        ctx.bind_children(host, move || {
            let active_route: String = normalize_dynamic_route(&route_sig.get());
            let page_rev_sig: Signal<u64> = active_hub.page_revision_signal(&active_route);
            let _: u64 = page_rev_sig.get();
            let fallback_c: Rc<dyn Fn(&str) -> NodeId> = fb_outer.clone();
            let route_for_fb: String = active_route.clone();
            let node_id: Rc<dyn Fn() -> NodeId> = Rc::new(move || fallback_c(&route_for_fb));
            let page_node: NodeId = active_hub.mount_page_or_fallback(&active_route, &node_id);
            let should_animate: bool = match prev_route_cell.try_borrow_mut() {
                Ok(mut slot) => {
                    let changed: bool = slot
                        .as_deref()
                        .map(|prev: &str| prev != active_route.as_str())
                        .unwrap_or(false);
                    *slot = Some(active_route.clone());
                    changed
                }
                Err(_) => false,
            };
            if should_animate {
                scene_for_anim.start_transition(NodeTransition::route_enter(page_node));
            }
            vec![page_node]
        });
        host
    }
}

/// Extended static associated API wrappers on `DynamicUpdateHub`.
impl DynamicUpdateHub {
    /// Returns the active ambient `DynamicUpdateHub` attached to the current `Context`.
    ///
    /// # Returns
    ///
    /// - `DynamicUpdateHub` - Shared dynamic update hub handle.
    #[must_use]
    pub fn current() -> DynamicUpdateHub {
        current_dynamic_hub()
    }
}
