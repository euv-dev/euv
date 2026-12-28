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
    /// Creates an empty pure imperative `DynamicUpdateHub`.
    ///
    /// # Returns
    ///
    /// - `Self` - Initialized hub.
    fn default() -> Self {
        let state: DynamicHubState = DynamicHubState {
            components: HashMap::new(),
            component_revisions: HashMap::new(),
            pages: HashMap::new(),
            page_revisions: HashMap::new(),
            routes_revision: 0,
            telemetry: DynamicTelemetry::default(),
            last_action: None,
            next_action_handler_id: 1,
            action_handlers: Vec::new(),
            next_change_listener_id: 1,
            change_listeners: Vec::new(),
            hot_update_worker: None,
            hot_update_cache_dir: None,
            hot_update_sandbox: WasmSandboxConfig::default(),
            deferred_hot_candidate: None,
            hot_update_status: HotUpdateLiveStatus::default(),
            hot_update_connected: false,
            guest_hot_swap: None,
        };
        Self {
            inner: Rc::new(RefCell::new(state)),
            extensions: Rc::new(RefCell::new(HashMap::new())),
            hot_update_attention: Arc::new(AtomicBool::new(false)),
        }
    }
}

/// Stops any active hot-update background worker when the final `DynamicUpdateHub` reference drops.
impl Drop for DynamicHubState {
    /// Stops the background hot-update worker cleanly on hub teardown.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Hub interior state being dropped.
    fn drop(&mut self) {
        let Self {
            hot_update_worker, ..
        } = self;
        if let Some(mut worker) = hot_update_worker.take() {
            worker.stop();
        }
    }
}

/// Component-level, page-level, and atomic bundle dynamic update orchestration on `DynamicUpdateHub`.
impl DynamicUpdateHub {
    /// Applies a validated component-level dynamic update and notifies subscribed slots and listeners.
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
        let res: Result<(u64, DynamicTelemetry), DynamicUpdateError> =
            self.with_state_mut(|state: &mut DynamicHubState| {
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
                state.components.entry(id.clone()).or_default().push(record);
                let rev_entry: &mut u64 = state.component_revisions.entry(id.clone()).or_insert(0);
                *rev_entry = rev_entry.wrapping_add(1);
                let next_rev: u64 = *rev_entry;
                let next_applied: u64 = state.telemetry.get_components_applied().saturating_add(1);
                let _: &mut DynamicTelemetry = state.telemetry.set_components_applied(next_applied);
                Ok((next_rev, state.telemetry))
            });
        match res {
            Ok((next_rev, tel)) => {
                let changes: [DynamicHubChange; 2] = [
                    DynamicHubChange::Component {
                        id,
                        revision: next_rev,
                    },
                    DynamicHubChange::Telemetry(tel),
                ];
                self.notify_changes(&changes);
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
        let res: Result<(u64, DynamicTelemetry), DynamicUpdateError> =
            self.with_state_mut(|state: &mut DynamicHubState| {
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
                let rev_entry: &mut u64 = state
                    .component_revisions
                    .entry(trimmed.clone())
                    .or_insert(0);
                *rev_entry = rev_entry.wrapping_add(1);
                let next_rev: u64 = *rev_entry;
                let next_applied: u64 = state.telemetry.get_components_applied().saturating_add(1);
                let _: &mut DynamicTelemetry = state.telemetry.set_components_applied(next_applied);
                Ok((next_rev, state.telemetry))
            });
        match res {
            Ok((next_rev, tel)) => {
                let changes: [DynamicHubChange; 2] = [
                    DynamicHubChange::Component {
                        id: trimmed,
                        revision: next_rev,
                    },
                    DynamicHubChange::Telemetry(tel),
                ];
                self.notify_changes(&changes);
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
        let key: String = id.trim().to_string();
        let res: Result<(u64, u64, DynamicTelemetry), DynamicUpdateError> =
            self.with_state_mut(|state: &mut DynamicHubState| {
                let popped: bool = state
                    .components
                    .get_mut(&key)
                    .and_then(|stack: &mut Vec<DynamicSlotRecord>| stack.pop())
                    .is_some();
                if !popped {
                    return Err(DynamicUpdateError::NoHistoryToRollback(key.clone()));
                }
                let next_ver: u64 = state
                    .components
                    .get(&key)
                    .and_then(|stack: &Vec<DynamicSlotRecord>| stack.last())
                    .map(|rec: &DynamicSlotRecord| rec.version)
                    .unwrap_or(0);
                let rev_entry: &mut u64 = state.component_revisions.entry(key.clone()).or_insert(0);
                *rev_entry = rev_entry.wrapping_add(1);
                let next_rev: u64 = *rev_entry;
                let next_rb: u64 = state.telemetry.get_rollbacks().saturating_add(1);
                let _: &mut DynamicTelemetry = state.telemetry.set_rollbacks(next_rb);
                Ok((next_ver, next_rev, state.telemetry))
            });
        let (next_ver, next_rev, tel): (u64, u64, DynamicTelemetry) = res?;
        let changes: [DynamicHubChange; 2] = [
            DynamicHubChange::Component {
                id: key,
                revision: next_rev,
            },
            DynamicHubChange::Telemetry(tel),
        ];
        self.notify_changes(&changes);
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
        let res: Result<(u64, Option<u64>, DynamicTelemetry), DynamicUpdateError> = self
            .with_state_mut(|state: &mut DynamicHubState| {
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
                let rev_entry: &mut u64 = state.page_revisions.entry(route.clone()).or_insert(0);
                *rev_entry = rev_entry.wrapping_add(1);
                let next_rev: u64 = *rev_entry;
                let routes_rev: Option<u64> = if is_new_route {
                    state.routes_revision = state.routes_revision.wrapping_add(1);
                    Some(state.routes_revision)
                } else {
                    None
                };
                let next_pages: u64 = state.telemetry.get_pages_applied().saturating_add(1);
                let _: &mut DynamicTelemetry = state.telemetry.set_pages_applied(next_pages);
                Ok((next_rev, routes_rev, state.telemetry))
            });
        match res {
            Ok((next_rev, routes_rev, tel)) => {
                let mut changes: Vec<DynamicHubChange> = Vec::with_capacity(3);
                changes.push(DynamicHubChange::Page {
                    route,
                    revision: next_rev,
                });
                if let Some(r_rev) = routes_rev {
                    changes.push(DynamicHubChange::Routes { revision: r_rev });
                }
                changes.push(DynamicHubChange::Telemetry(tel));
                self.notify_changes(&changes);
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
        let res: Result<(u64, Option<u64>, DynamicTelemetry), DynamicUpdateError> = self
            .with_state_mut(|state: &mut DynamicHubState| {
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
                let rev_entry: &mut u64 =
                    state.page_revisions.entry(normalized.clone()).or_insert(0);
                *rev_entry = rev_entry.wrapping_add(1);
                let next_rev: u64 = *rev_entry;
                let routes_rev: Option<u64> = if is_new_route {
                    state.routes_revision = state.routes_revision.wrapping_add(1);
                    Some(state.routes_revision)
                } else {
                    None
                };
                let next_pages: u64 = state.telemetry.get_pages_applied().saturating_add(1);
                let _: &mut DynamicTelemetry = state.telemetry.set_pages_applied(next_pages);
                Ok((next_rev, routes_rev, state.telemetry))
            });
        match res {
            Ok((next_rev, routes_rev, tel)) => {
                let mut changes: Vec<DynamicHubChange> = Vec::with_capacity(3);
                changes.push(DynamicHubChange::Page {
                    route: normalized,
                    revision: next_rev,
                });
                if let Some(r_rev) = routes_rev {
                    changes.push(DynamicHubChange::Routes { revision: r_rev });
                }
                changes.push(DynamicHubChange::Telemetry(tel));
                self.notify_changes(&changes);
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
        let res: Result<(u64, u64, Option<u64>, DynamicTelemetry), DynamicUpdateError> = self
            .with_state_mut(|state: &mut DynamicHubState| {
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
                let rev_entry: &mut u64 =
                    state.page_revisions.entry(normalized.clone()).or_insert(0);
                *rev_entry = rev_entry.wrapping_add(1);
                let next_rev: u64 = *rev_entry;
                let routes_rev: Option<u64> = if next_ver == 0 {
                    state.routes_revision = state.routes_revision.wrapping_add(1);
                    Some(state.routes_revision)
                } else {
                    None
                };
                let next_rb: u64 = state.telemetry.get_rollbacks().saturating_add(1);
                let _: &mut DynamicTelemetry = state.telemetry.set_rollbacks(next_rb);
                Ok((next_ver, next_rev, routes_rev, state.telemetry))
            });
        let (next_ver, next_rev, routes_rev, tel): (u64, u64, Option<u64>, DynamicTelemetry) = res?;
        let mut changes: Vec<DynamicHubChange> = Vec::with_capacity(3);
        changes.push(DynamicHubChange::Page {
            route: normalized,
            revision: next_rev,
        });
        if let Some(r_rev) = routes_rev {
            changes.push(DynamicHubChange::Routes { revision: r_rev });
        }
        changes.push(DynamicHubChange::Telemetry(tel));
        self.notify_changes(&changes);
        Ok(next_ver)
    }

    /// Validates all component and page entries in `bundle` before committing them atomically.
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
        let validation: Result<(Vec<DynamicHubChange>, DynamicTelemetry), DynamicUpdateError> =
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
                    let _: Option<u64> = staged_comp_vers.insert(id, comp.get_version());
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
                    let _: Option<u64> = staged_page_vers.insert(route, page.get_version());
                    page_checksums.push(actual);
                }
                let mut changes: Vec<DynamicHubChange> =
                    Vec::with_capacity(bundle.components.len() + bundle.pages.len() + 2);
                for (comp, digest) in bundle.components.into_iter().zip(comp_checksums) {
                    let id: String = comp.get_id().trim().to_string();
                    let record: DynamicSlotRecord = DynamicSlotRecord {
                        version: comp.version,
                        title: String::new(),
                        checksum: digest,
                        payload: DynamicPayload::Spec(comp.spec),
                    };
                    state.components.entry(id.clone()).or_default().push(record);
                    let rev_entry: &mut u64 =
                        state.component_revisions.entry(id.clone()).or_insert(0);
                    *rev_entry = rev_entry.wrapping_add(1);
                    changes.push(DynamicHubChange::Component {
                        id,
                        revision: *rev_entry,
                    });
                    let next_applied: u64 =
                        state.telemetry.get_components_applied().saturating_add(1);
                    let _: &mut DynamicTelemetry =
                        state.telemetry.set_components_applied(next_applied);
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
                    let rev_entry: &mut u64 =
                        state.page_revisions.entry(route.clone()).or_insert(0);
                    *rev_entry = rev_entry.wrapping_add(1);
                    changes.push(DynamicHubChange::Page {
                        route,
                        revision: *rev_entry,
                    });
                    let next_pages: u64 = state.telemetry.get_pages_applied().saturating_add(1);
                    let _: &mut DynamicTelemetry = state.telemetry.set_pages_applied(next_pages);
                }
                if added_route {
                    state.routes_revision = state.routes_revision.wrapping_add(1);
                    changes.push(DynamicHubChange::Routes {
                        revision: state.routes_revision,
                    });
                }
                let tel: DynamicTelemetry = state.telemetry;
                changes.push(DynamicHubChange::Telemetry(tel));
                Ok((changes, tel))
            });
        match validation {
            Ok((changes, tel)) => {
                self.notify_changes(&changes);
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
        let (handlers, next_tel): (Vec<DynamicActionCallback>, DynamicTelemetry) = self
            .with_state_mut(|state: &mut DynamicHubState| {
                let next_count: u64 = state.telemetry.get_actions_dispatched().saturating_add(1);
                let _: &mut DynamicTelemetry = state.telemetry.set_actions_dispatched(next_count);
                state.last_action = Some(event.clone());
                let active_handlers: Vec<DynamicActionCallback> = state
                    .action_handlers
                    .iter()
                    .map(|(_, cb): &(u64, DynamicActionCallback)| Rc::clone(cb))
                    .collect();
                (active_handlers, state.telemetry)
            });
        let changes: [DynamicHubChange; 2] = [
            DynamicHubChange::LastAction(Some(event.clone())),
            DynamicHubChange::Telemetry(next_tel),
        ];
        self.notify_changes(&changes);
        for callback_fn in handlers.into_iter() {
            if let Ok(mut func) = callback_fn.try_borrow_mut() {
                func(&event);
            }
        }
    }

    /// Returns the monotonic revision counter for component slot `id`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Hub reference.
    /// - `&str` - Component slot identifier.
    ///
    /// # Returns
    ///
    /// - `u64` - Current component revision counter.
    #[must_use]
    pub fn component_revision(&self, id: &str) -> u64 {
        let key: &str = id.trim();
        self.with_state(|state: &DynamicHubState| {
            state.component_revisions.get(key).copied().unwrap_or(0)
        })
    }

    /// Returns the monotonic revision counter for page `route`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Hub reference.
    /// - `&str` - Target route path.
    ///
    /// # Returns
    ///
    /// - `u64` - Current page revision counter.
    #[must_use]
    pub fn page_revision(&self, route: &str) -> u64 {
        let key: String = normalize_dynamic_route(route);
        self.with_state(|state: &DynamicHubState| {
            state.page_revisions.get(&key).copied().unwrap_or(0)
        })
    }

    /// Returns the monotonic revision counter for the registered dynamic route table.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Hub reference.
    ///
    /// # Returns
    ///
    /// - `u64` - Route-table revision counter.
    #[must_use]
    pub fn routes_revision(&self) -> u64 {
        self.with_state(|state: &DynamicHubState| state.routes_revision)
    }

    /// Registers an imperative listener invoked whenever hub revisions, telemetry, actions, or hot-update status change.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Hub reference.
    /// - `CallbackFn` - Listener receiving `&DynamicHubChange`.
    ///
    /// # Returns
    ///
    /// - `u64` - Listener identifier accepted by `off_change`.
    pub fn on_change<CallbackFn>(&self, listener: CallbackFn) -> u64
    where
        CallbackFn: Fn(&DynamicHubChange) + 'static,
    {
        let cb: DynamicHubChangeCallback = Rc::new(listener);
        self.with_state_mut(|state: &mut DynamicHubState| {
            let id: u64 = state.next_change_listener_id;
            state.next_change_listener_id = state.next_change_listener_id.saturating_add(1).max(1);
            state.change_listeners.push((id, cb));
            id
        })
    }

    /// Unregisters a previously registered `on_change` listener by identifier.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Hub reference.
    /// - `u64` - Listener identifier returned by `on_change`.
    ///
    /// # Returns
    ///
    /// - `bool` - `true` when a matching listener was removed.
    pub fn off_change(&self, listener_id: u64) -> bool {
        self.with_state_mut(|state: &mut DynamicHubState| {
            let before: usize = state.change_listeners.len();
            state
                .change_listeners
                .retain(|(id, _): &(u64, DynamicHubChangeCallback)| *id != listener_id);
            state.change_listeners.len() < before
        })
    }

    /// Retrieves or lazily initializes a typed per-hub extension without borrowing `inner` across `init`.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Hub reference.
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

    /// Notifies all registered `on_change` listeners of `changes` inside a coalesced update batch outside any state borrow.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Hub reference.
    /// - `&[DynamicHubChange]` - Ordered change notifications to emit.
    pub(crate) fn notify_changes(&self, changes: &[DynamicHubChange]) {
        if changes.is_empty() {
            return;
        }
        let listeners: Vec<DynamicHubChangeCallback> =
            self.with_state(|state: &DynamicHubState| {
                state
                    .change_listeners
                    .iter()
                    .map(|(_, cb): &(u64, DynamicHubChangeCallback)| Rc::clone(cb))
                    .collect()
            });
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

    /// Returns a snapshot of cumulative `DynamicTelemetry` counters.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Hub reference.
    ///
    /// # Returns
    ///
    /// - `DynamicTelemetry` - Current dynamic update telemetry snapshot.
    #[must_use]
    pub fn telemetry_snapshot(&self) -> DynamicTelemetry {
        self.with_state(|state: &DynamicHubState| state.telemetry)
    }

    /// Returns the number of currently registered imperative action handlers on this hub.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Hub reference.
    ///
    /// # Returns
    ///
    /// - `usize` - Active action handler count.
    #[must_use]
    pub fn action_handler_count(&self) -> usize {
        self.with_state(|state: &DynamicHubState| state.action_handlers.len())
    }

    /// Returns the most recently dispatched `DynamicActionEvent`, if any.
    ///
    /// # Arguments
    ///
    /// - `&Self` - Hub reference.
    ///
    /// # Returns
    ///
    /// - `Option<DynamicActionEvent>` - Cloned latest action event.
    #[must_use]
    pub fn last_action_event(&self) -> Option<DynamicActionEvent> {
        self.with_state(|state: &DynamicHubState| state.last_action.clone())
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
        let next_tel: DynamicTelemetry = self.with_state_mut(|state: &mut DynamicHubState| {
            let next_rej: u64 = state.telemetry.get_rejected().saturating_add(1);
            let _: &mut DynamicTelemetry = state.telemetry.set_rejected(next_rej);
            state.telemetry
        });
        let changes: [DynamicHubChange; 1] = [DynamicHubChange::Telemetry(next_tel)];
        self.notify_changes(&changes);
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
            component_revisions: HashMap::new(),
            pages: HashMap::new(),
            page_revisions: HashMap::new(),
            routes_revision: 0,
            telemetry: DynamicTelemetry::default(),
            last_action: None,
            next_action_handler_id: 1,
            action_handlers: Vec::new(),
            next_change_listener_id: 1,
            change_listeners: Vec::new(),
            hot_update_worker: None,
            hot_update_cache_dir: None,
            hot_update_sandbox: WasmSandboxConfig::default(),
            deferred_hot_candidate: None,
            hot_update_status: HotUpdateLiveStatus::default(),
            hot_update_connected: false,
            guest_hot_swap: None,
        };
        operation(&mut fallback)
    }
}

/// Imperative constructors for `DynamicPageOutlet`.
impl DynamicPageOutlet {
    /// Creates a `DynamicPageOutlet` driven by explicit pull and subscribe closures.
    ///
    /// # Arguments
    ///
    /// - `DynamicRouteReadFn` - Pull closure returning the active route path.
    /// - `DynamicRouteSubscribeFn` - Subscription installer invoking a trigger on route change and returning an unsubscribe closure.
    /// - `DynamicRouteFallbackFn` - Fallback route builder closure.
    ///
    /// # Returns
    ///
    /// - `Self` - Constructed dynamic page outlet.
    #[must_use]
    pub fn from_source(
        route_source: DynamicRouteReadFn,
        route_subscribe: DynamicRouteSubscribeFn,
        fallback: DynamicRouteFallbackFn,
    ) -> Self {
        Self {
            route_source,
            route_subscribe,
            fallback,
            hub: None,
            style: Style::default(),
        }
    }

    /// Creates a pure imperative `DynamicPageOutlet` bound directly to a `Router`.
    ///
    /// # Arguments
    ///
    /// - `Router` - Imperative navigation router.
    /// - `DynamicRouteFallbackFn` - Fallback route builder closure.
    ///
    /// # Returns
    ///
    /// - `Self` - Constructed dynamic page outlet.
    #[must_use]
    pub fn from_router(router: Router, fallback: DynamicRouteFallbackFn) -> Self {
        let router_read: Router = router.clone();
        let route_source: DynamicRouteReadFn = Rc::new(move || router_read.path());
        let route_subscribe: DynamicRouteSubscribeFn = Rc::new(move |trigger: Rc<dyn Fn()>| {
            let sub_id: u64 = router.on_change(move |_: &str| {
                trigger();
            });
            let router_unsub: Router = router.clone();
            Box::new(move || {
                let _: bool = router_unsub.off_change(sub_id);
            })
        });
        Self::from_source(route_source, route_subscribe, fallback)
    }
}

/// Default `Lifecycle` hooks for `DynamicComponentSlot`.
impl Lifecycle for DynamicComponentSlot {}

/// `Component` implementation mounting a surgically updatable component slot.
impl Component for DynamicComponentSlot {
    /// Renders the host container and subscribes imperatively to updates targeting this slot ID.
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
        let effective_style: Style = if host_style == Style::default() {
            Style::default().column().width(Length::Percent(100.0))
        } else {
            host_style
        };
        let host: NodeId = ctx.view(effective_style);
        let ctx_for_build: Context = ctx.clone();
        let hub_for_build: DynamicUpdateHub = active_hub.clone();
        let slot_for_build: String = slot_id.clone();
        let rebuild: Rc<dyn Fn()> = Rc::new(move || {
            let (owner_tag, cleanup_opt, children): CoreScopedMountOutput<Vec<NodeId>> =
                core_run_in_mount_scope(|| {
                    with_context(ctx_for_build.clone(), || {
                        let mounted: NodeId =
                            hub_for_build.mount_component_or_fallback(&slot_for_build, &node_id);
                        if slot_for_build == WASM_GLOBAL_ROOT_SLOT
                            && hub_for_build.component_version(&slot_for_build) > 0
                        {
                            let safe: SafeAreaInsets = ctx_for_build.safe_area();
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
                    })
                });
            let first_opt: Option<NodeId> = children.first().copied();
            ctx_for_build
                .get_scene()
                .replace_children_safe(host, children);
            if let Some(first) = first_opt {
                if owner_tag.is_some() || cleanup_opt.is_some() {
                    ctx_for_build
                        .get_scene()
                        .mutate(move |tree: &mut SceneTree| {
                            if let Some(tag) = owner_tag {
                                tree.set_owner_tag(first, Some(tag));
                            }
                            if let Some(cleanup) = cleanup_opt {
                                tree.attach_boxed_cleanup(first, cleanup);
                            }
                        });
                }
            } else if let Some(cleanup) = cleanup_opt {
                cleanup();
            }
        });
        rebuild();
        let rebuild_for_hub: Rc<dyn Fn()> = Rc::clone(&rebuild);
        let target_id: String = slot_id.clone();
        let hub_listener_id: u64 = active_hub.on_change(move |change: &DynamicHubChange| {
            if let DynamicHubChange::Component { id: changed_id, .. } = change
                && changed_id.as_str() == target_id.as_str()
            {
                rebuild_for_hub();
            }
        });
        let safe_listener_id: Option<u64> = if slot_id == WASM_GLOBAL_ROOT_SLOT {
            let rebuild_for_safe: Rc<dyn Fn()> = Rc::clone(&rebuild);
            let hub_for_safe: DynamicUpdateHub = active_hub.clone();
            Some(ctx.on_state_change(move |field: ContextStateField| {
                if field == ContextStateField::SafeArea
                    && hub_for_safe.component_version(WASM_GLOBAL_ROOT_SLOT) > 0
                {
                    rebuild_for_safe();
                }
            }))
        } else {
            None
        };
        let hub_for_cleanup: DynamicUpdateHub = active_hub;
        let ctx_for_cleanup: Context = ctx.clone();
        ctx.get_scene().attach_cleanup(host, move || {
            let _: bool = hub_for_cleanup.off_change(hub_listener_id);
            if let Some(safe_id) = safe_listener_id {
                let _: bool = ctx_for_cleanup.off_state_change(safe_id);
            }
        });
        host
    }
}

/// Default `Lifecycle` hooks for `DynamicPageSlot`.
impl Lifecycle for DynamicPageSlot {}

/// `Component` implementation mounting a surgically updatable page slot for a fixed route.
impl Component for DynamicPageSlot {
    /// Renders the page container and subscribes imperatively to updates targeting this route.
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
        let effective_style: Style = if host_style == Style::default() {
            Style::default().column().width(Length::Percent(100.0))
        } else {
            host_style
        };
        let host: NodeId = ctx.view(effective_style);
        let ctx_for_build: Context = ctx.clone();
        let hub_for_build: DynamicUpdateHub = active_hub.clone();
        let route_for_build: String = normalized.clone();
        let rebuild: Rc<dyn Fn()> = Rc::new(move || {
            let (owner_tag, cleanup_opt, page_node): CoreScopedMountOutput<NodeId> =
                core_run_in_mount_scope(|| {
                    with_context(ctx_for_build.clone(), || {
                        hub_for_build.mount_page_or_fallback(&route_for_build, &node_id)
                    })
                });
            ctx_for_build
                .get_scene()
                .replace_children_safe(host, vec![page_node]);
            if owner_tag.is_some() || cleanup_opt.is_some() {
                ctx_for_build
                    .get_scene()
                    .mutate(move |tree: &mut SceneTree| {
                        if let Some(tag) = owner_tag {
                            tree.set_owner_tag(page_node, Some(tag));
                        }
                        if let Some(cleanup) = cleanup_opt {
                            tree.attach_boxed_cleanup(page_node, cleanup);
                        }
                    });
            }
        });
        rebuild();
        let rebuild_for_hub: Rc<dyn Fn()> = Rc::clone(&rebuild);
        let target_route: String = normalized;
        let hub_listener_id: u64 = active_hub.on_change(move |change: &DynamicHubChange| {
            if let DynamicHubChange::Page {
                route: changed_route,
                ..
            } = change
                && changed_route.as_str() == target_route.as_str()
            {
                rebuild_for_hub();
            }
        });
        let hub_for_cleanup: DynamicUpdateHub = active_hub;
        ctx.get_scene().attach_cleanup(host, move || {
            let _: bool = hub_for_cleanup.off_change(hub_listener_id);
        });
        host
    }
}

/// Default `Lifecycle` hooks for `DynamicPageOutlet`.
impl Lifecycle for DynamicPageOutlet {}

/// `Component` implementation mounting a route-driven dynamic page outlet.
impl Component for DynamicPageOutlet {
    /// Renders a dynamic route outlet responding to both route switches and live page-level updates.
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
        let host_style: Style = self.get_style();
        let Self {
            route_source,
            route_subscribe,
            fallback,
            hub,
            ..
        } = self;
        let source_fn: DynamicRouteReadFn = Rc::clone(route_source);
        let fb_outer: Rc<dyn Fn(&str) -> NodeId> = Rc::clone(fallback);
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
        let ctx_for_build: Context = ctx.clone();
        let hub_for_build: DynamicUpdateHub = active_hub.clone();
        let source_for_build: DynamicRouteReadFn = Rc::clone(&source_fn);
        let prev_for_build: Rc<RefCell<Option<String>>> = Rc::clone(&prev_route_cell);
        let rebuild: Rc<dyn Fn()> = Rc::new(move || {
            let active_route: String = normalize_dynamic_route(&source_for_build());
            let fallback_c: Rc<dyn Fn(&str) -> NodeId> = Rc::clone(&fb_outer);
            let route_for_fb: String = active_route.clone();
            let (owner_tag, cleanup_opt, page_node): CoreScopedMountOutput<NodeId> =
                core_run_in_mount_scope(|| {
                    with_context(ctx_for_build.clone(), || {
                        let node_id: Rc<dyn Fn() -> NodeId> =
                            Rc::new(move || fallback_c(&route_for_fb));
                        hub_for_build.mount_page_or_fallback(&active_route, &node_id)
                    })
                });
            let should_animate: bool = match prev_for_build.try_borrow_mut() {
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
            ctx_for_build
                .get_scene()
                .replace_children_safe(host, vec![page_node]);
            if owner_tag.is_some() || cleanup_opt.is_some() {
                ctx_for_build
                    .get_scene()
                    .mutate(move |tree: &mut SceneTree| {
                        if let Some(tag) = owner_tag {
                            tree.set_owner_tag(page_node, Some(tag));
                        }
                        if let Some(cleanup) = cleanup_opt {
                            tree.attach_boxed_cleanup(page_node, cleanup);
                        }
                    });
            }
            if should_animate {
                scene_for_anim.start_transition(NodeTransition::route_enter(page_node));
            }
        });
        rebuild();
        let rebuild_for_hub: Rc<dyn Fn()> = Rc::clone(&rebuild);
        let source_for_hub: DynamicRouteReadFn = Rc::clone(&source_fn);
        let hub_listener_id: u64 = active_hub.on_change(move |change: &DynamicHubChange| {
            if let DynamicHubChange::Page {
                route: changed_route,
                ..
            } = change
            {
                let cur_route: String = normalize_dynamic_route(&source_for_hub());
                if changed_route.as_str() == cur_route.as_str() {
                    rebuild_for_hub();
                }
            }
        });
        let route_unsub: Box<dyn FnOnce()> = route_subscribe(Rc::clone(&rebuild));
        let hub_for_cleanup: DynamicUpdateHub = active_hub;
        ctx.get_scene().attach_cleanup(host, move || {
            let _: bool = hub_for_cleanup.off_change(hub_listener_id);
            route_unsub();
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
